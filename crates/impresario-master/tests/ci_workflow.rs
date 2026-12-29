//! Guard for the committed CI workflow: the workflow must stay valid YAML and
//! keep the documented gates as separate, named jobs (docs/STATUS.md, spec
//! 17/18). This host cannot run the full suite locally, so this test pins the
//! commands and runner choices that CI relies on.

use std::path::Path;

fn workflow() -> serde_yaml_ng::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml");
    let text = std::fs::read_to_string(&path).expect(".github/workflows/ci.yml exists");
    serde_yaml_ng::from_str(&text).expect("ci.yml is valid YAML")
}

fn job<'a>(doc: &'a serde_yaml_ng::Value, name: &str) -> &'a serde_yaml_ng::Value {
    doc.get("jobs")
        .and_then(|jobs| jobs.get(name))
        .unwrap_or_else(|| panic!("{name} job"))
}

fn run_commands(value: &serde_yaml_ng::Value) -> Vec<String> {
    value
        .get("steps")
        .and_then(|steps| steps.as_sequence())
        .map(|steps| {
            steps
                .iter()
                .filter_map(|step| step.get("run").and_then(|run| run.as_str()))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn assert_runs(job_name: &str, value: &serde_yaml_ng::Value, expected: &[&str]) {
    let runs = run_commands(value);
    for command in expected {
        assert!(
            runs.iter().any(|run| run.contains(*command)),
            "{job_name} job is missing `{command}`: {runs:?}"
        );
    }
}

fn assert_runs_on(value: &serde_yaml_ng::Value, expected: &str) {
    assert_eq!(
        value.get("runs-on").and_then(|runner| runner.as_str()),
        Some(expected)
    );
}

fn assert_staged_before(
    job_name: &str,
    value: &serde_yaml_ng::Value,
    staged: &[&str],
    packaged: &str,
) {
    let runs = run_commands(value);
    let package_idx = runs
        .iter()
        .position(|run| run.contains(packaged))
        .unwrap_or_else(|| panic!("{job_name} job does not run `{packaged}`: {runs:?}"));
    let stage_idx = runs
        .iter()
        .position(|run| staged.iter().all(|needle| run.contains(*needle)));
    let Some(stage_idx) = stage_idx else {
        panic!(
            "{job_name} job does not stage {staged:?} in a payload step before `{packaged}`: {runs:?}"
        );
    };
    assert!(
        stage_idx < package_idx,
        "{job_name} job stages {staged:?} after `{packaged}`; installer payloads must contain them"
    );
}

fn uploaded_artifacts(value: &serde_yaml_ng::Value) -> Vec<String> {
    value
        .get("steps")
        .and_then(|steps| steps.as_sequence())
        .map(|steps| {
            steps
                .iter()
                .filter(|step| {
                    step.get("uses")
                        .and_then(|uses| uses.as_str())
                        .is_some_and(|uses| uses.starts_with("actions/upload-artifact"))
                })
                .filter_map(|step| {
                    step.get("with")
                        .and_then(|with| with.get("name"))
                        .and_then(|name| name.as_str())
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn assert_uploads(job_name: &str, value: &serde_yaml_ng::Value, expected: &[&str]) {
    let uploads = uploaded_artifacts(value);
    for artifact in expected {
        assert!(
            uploads.iter().any(|name| name == artifact),
            "{job_name} job is missing upload `{artifact}`: {uploads:?}"
        );
    }
}

fn downloaded_artifacts(value: &serde_yaml_ng::Value) -> Vec<String> {
    value
        .get("steps")
        .and_then(|steps| steps.as_sequence())
        .map(|steps| {
            steps
                .iter()
                .filter(|step| {
                    step.get("uses")
                        .and_then(|uses| uses.as_str())
                        .is_some_and(|uses| uses.starts_with("actions/download-artifact"))
                })
                .filter_map(|step| {
                    step.get("with")
                        .and_then(|with| with.get("name"))
                        .and_then(|name| name.as_str())
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn assert_downloads(job_name: &str, value: &serde_yaml_ng::Value, expected: &[&str]) {
    let downloads = downloaded_artifacts(value);
    for artifact in expected {
        assert!(
            downloads.iter().any(|name| name == artifact),
            "{job_name} job is missing download `{artifact}`: {downloads:?}"
        );
    }
}

fn assert_needs(job_name: &str, value: &serde_yaml_ng::Value, expected: &[&str]) {
    let needs: Vec<&str> = value
        .get("needs")
        .and_then(|needs| needs.as_sequence())
        .map(|needs| needs.iter().filter_map(|need| need.as_str()).collect())
        .unwrap_or_default();
    for need in expected {
        assert!(
            needs.contains(need),
            "{job_name} job must depend on {need}: {needs:?}"
        );
    }
}

#[test]
fn ci_workflow_stays_valid_and_runs_the_documented_gates() {
    let doc = workflow();

    let fmt = job(&doc, "fmt");
    assert_runs_on(fmt, "ubuntu-latest");
    assert_runs("fmt", fmt, &["cargo fmt --all -- --check"]);

    let clippy = job(&doc, "clippy");
    assert_runs_on(clippy, "ubuntu-latest");
    assert_runs(
        "clippy",
        clippy,
        &["cargo clippy --workspace --all-targets --locked -- -D warnings"],
    );

    let test = job(&doc, "test");
    assert_runs_on(test, "ubuntu-latest");
    assert_runs("test", test, &["cargo test --workspace --locked --jobs 1"]);
    let test_env = test.get("env").expect("test job env");
    for key in ["CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_TEST_DEBUG"] {
        assert_eq!(
            test_env.get(key).and_then(|value| value.as_str()),
            Some("0"),
            "test job must disable debug info ({key})"
        );
    }

    let platform_check = job(&doc, "platform-check");
    let matrix = platform_check
        .get("strategy")
        .and_then(|value| value.get("matrix"))
        .and_then(|value| value.get("os"))
        .and_then(|value| value.as_sequence())
        .expect("platform-check matrix os");
    let matrix: Vec<&str> = matrix.iter().filter_map(|value| value.as_str()).collect();
    for os in ["windows-latest", "macos-15"] {
        assert!(
            matrix.contains(&os),
            "platform-check matrix must cover {os}: {matrix:?}"
        );
    }
    assert_runs(
        "platform-check",
        platform_check,
        &["cargo check --locked -p impresario-master -p impresario-connector"],
    );

    let windows_artifact = job(&doc, "windows-artifact");
    assert_runs_on(windows_artifact, "windows-latest");
    let condition = windows_artifact
        .get("if")
        .and_then(|value| value.as_str())
        .unwrap_or("");
    assert!(
        condition.contains("workflow_dispatch") && condition.contains("inputs.build_windows_artifact"),
        "windows-artifact must only run on manual dispatch with build_windows_artifact: {condition}"
    );
    assert_runs(
        "windows-artifact",
        windows_artifact,
        &["cargo build --locked -p impresario-master -p impresario-connector --release"],
    );
    assert_uploads(
        "windows-artifact",
        windows_artifact,
        &["impresario-windows-x64"],
    );

    let editor = job(&doc, "editor");
    assert_runs_on(editor, "ubuntu-latest");
    assert_runs(
        "editor",
        editor,
        &[
            "npm ci",
            "npm run build:wasm",
            "npm run check",
            "npm test",
            "npm run package",
        ],
    );
    assert_uploads("editor", editor, &["impresario-vscode-vsix"]);

    let android = job(&doc, "android");
    assert_runs_on(android, "ubuntu-latest");
    assert_runs(
        "android",
        android,
        &[
            "gradle --no-daemon test",
            "gradle --no-daemon assembleDebug",
            "bbaeb2fef8710818cf0e261201dab964c572f92b942812df0c3620d62a529a01",
            "repo.huaweicloud.com/gradle",
        ],
    );
    assert_uploads(
        "android",
        android,
        &["impresario-android-agent", "impresario-android-hook"],
    );

    let apple = job(&doc, "apple");
    assert_runs_on(apple, "ubuntu-24.04");
    assert_runs(
        "apple",
        apple,
        &["swift package resolve", "swift build", "swift test"],
    );

    let gate = job(&doc, "gate");
    let needs = gate
        .get("needs")
        .and_then(|value| value.as_sequence())
        .expect("gate job needs");
    let needs: Vec<&str> = needs.iter().filter_map(|value| value.as_str()).collect();
    for expected in [
        "fmt",
        "clippy",
        "test",
        "platform-check",
        "editor",
        "android",
        "apple",
    ] {
        assert!(
            needs.contains(&expected),
            "gate job must depend on {expected}: {needs:?}"
        );
    }
    assert!(
        !needs.contains(&"windows-artifact"),
        "the manual windows-artifact job must not gate pull requests"
    );
    assert!(
        !needs.contains(&"managed-chromium"),
        "the manual managed-chromium validation job must not gate pull requests"
    );
    assert_runs(
        "gate",
        gate,
        &[
            "needs.fmt.result",
            "needs.apple.result",
            "needs.platform-check.result",
        ],
    );
}

#[test]
fn managed_chromium_validation_is_a_manual_five_platform_matrix() {
    let doc = workflow();
    let input = doc
        .get("on")
        .and_then(|on| on.get("workflow_dispatch"))
        .and_then(|dispatch| dispatch.get("inputs"))
        .and_then(|inputs| inputs.get("validate_managed_chromium"))
        .expect("workflow_dispatch input validate_managed_chromium");
    assert_eq!(
        input.get("type").and_then(|value| value.as_str()),
        Some("boolean")
    );
    assert_eq!(
        input.get("default").and_then(|value| value.as_bool()),
        Some(false)
    );

    let job = job(&doc, "managed-chromium");
    let condition = job.get("if").and_then(|value| value.as_str()).unwrap_or("");
    assert!(
        condition.contains("workflow_dispatch")
            && condition.contains("inputs.validate_managed_chromium"),
        "managed-chromium must only run on manual dispatch with validate_managed_chromium: {condition}"
    );
    assert_runs_on(job, "${{ matrix.os }}");

    let include = job
        .get("strategy")
        .and_then(|strategy| strategy.get("matrix"))
        .and_then(|matrix| matrix.get("include"))
        .and_then(|include| include.as_sequence())
        .expect("managed-chromium matrix include");
    let mut pairs = std::collections::BTreeSet::new();
    for entry in include {
        let os = entry
            .get("os")
            .and_then(|value| value.as_str())
            .expect("matrix os");
        let platform = entry
            .get("platform")
            .and_then(|value| value.as_str())
            .expect("matrix platform");
        pairs.insert((os.to_string(), platform.to_string()));
    }
    let expected: std::collections::BTreeSet<(String, String)> = [
        ("ubuntu-24.04", "linux64"),
        ("ubuntu-24.04-arm", "linux-arm64"),
        ("macos-15", "mac-arm64"),
        ("macos-15-intel", "mac-x64"),
        ("windows-latest", "win64"),
    ]
    .into_iter()
    .map(|(os, platform)| (os.to_string(), platform.to_string()))
    .collect();
    assert_eq!(
        pairs, expected,
        "managed-chromium must cover Linux x64/arm64, macOS arm64/x64 and Windows x64"
    );

    assert_runs(
        "managed-chromium",
        job,
        &[
            "cargo build --locked -p impresario-master -p impresario-connector --release",
            "bash scripts/validate-managed-chromium.sh",
            "\"${{ matrix.platform }}\"",
            "target/release/impresario",
            "target/release/impresario-connector",
        ],
    );
    let steps = job
        .get("steps")
        .and_then(|steps| steps.as_sequence())
        .expect("managed-chromium steps");
    let libraries_step = steps
        .iter()
        .find(|step| {
            step.get("name")
                .and_then(|name| name.as_str())
                .is_some_and(|name| name == "Install headless Chromium runtime libraries")
        })
        .expect("managed-chromium Linux runtime library step");
    assert_eq!(
        libraries_step
            .get("if")
            .and_then(|condition| condition.as_str()),
        Some("startsWith(matrix.os, 'ubuntu')")
    );
    let libraries_run = libraries_step
        .get("run")
        .and_then(|run| run.as_str())
        .expect("runtime library install command");
    for package in [
        "--no-install-recommends",
        "libnss3",
        "libasound2t64",
        "libgbm1",
    ] {
        assert!(
            libraries_run.contains(package),
            "headless Chromium library install is missing `{package}`"
        );
    }
    let validate_step = steps
        .iter()
        .find(|step| {
            step.get("run")
                .and_then(|run| run.as_str())
                .is_some_and(|run| run.contains("validate-managed-chromium.sh"))
        })
        .expect("managed-chromium validation step");
    assert_eq!(
        validate_step.get("shell").and_then(|shell| shell.as_str()),
        Some("bash"),
        "the Windows matrix entry must run the validation script in Git Bash"
    );
    assert_eq!(
        validate_step
            .get("env")
            .and_then(|env| env.get("IMPRESARIO_ALLOW_SYSTEM_SETUP"))
            .and_then(|value| value.as_str()),
        Some("1"),
        "the managed-chromium job must explicitly enable the documented host setup"
    );
    assert_uploads(
        "managed-chromium",
        job,
        &["impresario-managed-chromium-${{ matrix.platform }}"],
    );
}

fn release_workflow() -> serde_yaml_ng::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/release.yml");
    let text = std::fs::read_to_string(&path).expect(".github/workflows/release.yml exists");
    serde_yaml_ng::from_str(&text).expect("release.yml is valid YAML")
}

#[test]
fn release_workflow_packages_every_distributable_artifact() {
    let doc = release_workflow();
    for name in [
        "macos",
        "linux",
        "windows",
        "windows-installer",
        "macos-installer",
        "linux-installer",
        "android",
        "vscode",
        "sdks",
        "apple",
        "apple-package",
        "release",
    ] {
        let _ = job(&doc, name);
    }

    let windows = job(&doc, "windows");
    assert_runs_on(windows, "windows-latest");
    assert_runs(
        "windows",
        windows,
        &["cargo build --locked -p impresario-master -p impresario-connector --release"],
    );
    assert_uploads("windows", windows, &["impresario-windows-x64"]);
    assert!(
        !run_commands(windows)
            .join("\n")
            .contains("impresario-windows-x64.zip"),
        "host-only Windows zip must not exist; the installer job builds the full-payload archive"
    );

    let installer = job(&doc, "windows-installer");
    assert_runs_on(installer, "windows-latest");
    assert_needs(
        "windows-installer",
        installer,
        &["windows", "apple", "android"],
    );
    assert_runs(
        "windows-installer",
        installer,
        &[
            "Expand-Archive",
            "android-zip/impresario-android-agent.zip",
            "android-hook-zip/impresario-android-hook.zip",
            "fixtures/tv-stub/build.ps1",
            "packaging/windows/impresario.iss",
            "impresario-setup-windows-x64.exe",
            "impresario-windows-x64.zip",
            "packaging/windows/install-from-archive.cmd",
            "Compress-Archive",
        ],
    );
    assert_downloads(
        "windows-installer",
        installer,
        &[
            "impresario-windows-x64",
            "impresario-apple-unsigned",
            "impresario-android-agent-zip",
            "impresario-android-hook-zip",
        ],
    );
    assert!(
        !run_commands(installer)
            .join("\n")
            .contains("gh run download"),
        "the Windows installer must consume the release Android artifacts, not query CI"
    );
    assert_uploads(
        "windows-installer",
        installer,
        &["impresario-windows-installer", "impresario-windows-x64-zip"],
    );

    let macos_installer = job(&doc, "macos-installer");
    assert_runs_on(macos_installer, "macos-15");
    assert_needs(
        "macos-installer",
        macos_installer,
        &["macos", "apple", "android"],
    );
    assert_runs(
        "macos-installer",
        macos_installer,
        &[
            "unzip -q android-zip/impresario-android-agent.zip",
            "unzip -q android-hook-zip/impresario-android-hook.zip",
            "packaging/unix/stage-payload.sh",
            "packaging/macos/build-pkg.sh",
            "impresario-setup-macos-universal.pkg",
            "impresario-macos-universal.zip",
            "packaging/unix/install-from-archive.sh",
        ],
    );
    assert_downloads(
        "macos-installer",
        macos_installer,
        &[
            "impresario-macos-universal-bin",
            "impresario-apple-unsigned",
            "impresario-android-agent-zip",
            "impresario-android-hook-zip",
        ],
    );
    assert!(
        !run_commands(macos_installer)
            .join("\n")
            .contains("gh run download"),
        "the macOS installer must consume the release Android artifacts, not query CI"
    );
    assert_uploads(
        "macos-installer",
        macos_installer,
        &[
            "impresario-macos-installer",
            "impresario-macos-universal-zip",
        ],
    );
    assert_staged_before(
        "macos-installer",
        macos_installer,
        &["README.md", "INSTALL.txt"],
        "packaging/macos/build-pkg.sh",
    );

    let linux_installer = job(&doc, "linux-installer");
    assert_runs_on(linux_installer, "ubuntu-24.04");
    assert_needs(
        "linux-installer",
        linux_installer,
        &["linux", "apple", "android"],
    );
    assert_runs(
        "linux-installer",
        linux_installer,
        &[
            "unzip -q android-zip/impresario-android-agent.zip",
            "unzip -q android-hook-zip/impresario-android-hook.zip",
            "packaging/unix/stage-payload.sh",
            "packaging/linux/build-deb.sh",
            "impresario-setup-linux-x64.deb",
            "impresario-linux-x64.zip",
            "packaging/unix/install-from-archive.sh",
        ],
    );
    assert_downloads(
        "linux-installer",
        linux_installer,
        &[
            "impresario-linux-x64-bin",
            "impresario-apple-unsigned",
            "impresario-android-agent-zip",
            "impresario-android-hook-zip",
        ],
    );
    assert!(
        !run_commands(linux_installer)
            .join("\n")
            .contains("gh run download"),
        "the Linux installer must consume the release Android artifacts, not query CI"
    );
    assert_uploads(
        "linux-installer",
        linux_installer,
        &["impresario-linux-installer", "impresario-linux-x64-zip"],
    );
    assert_staged_before(
        "linux-installer",
        linux_installer,
        &["README.md", "INSTALL.txt"],
        "packaging/linux/build-deb.sh",
    );

    assert_staged_before(
        "windows-installer",
        installer,
        &["README.md", "INSTALL.txt"],
        "packaging/windows/impresario.iss",
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (script, marker) in [
        (
            "packaging/macos/build-pkg.sh",
            "build-pkg: payload is missing",
        ),
        (
            "packaging/linux/build-deb.sh",
            "build-deb: payload is missing",
        ),
    ] {
        let text = std::fs::read_to_string(root.join(script))
            .unwrap_or_else(|err| panic!("{script} exists: {err}"));
        assert!(
            text.contains("README.md") && text.contains("INSTALL.txt") && text.contains(marker),
            "{script} must reject a payload missing README.md/INSTALL.txt before packaging"
        );
    }

    let macos = job(&doc, "macos");
    assert_runs_on(macos, "macos-15");
    assert_runs(
        "macos",
        macos,
        &[
            "cargo build --locked --release",
            "lipo -create",
            "codesign --force --sign -",
        ],
    );
    assert_uploads("macos", macos, &["impresario-macos-universal-bin"]);

    let linux = job(&doc, "linux");
    assert_runs_on(linux, "ubuntu-24.04");
    assert_runs("linux", linux, &["cargo build --locked --release"]);
    assert_uploads("linux", linux, &["impresario-linux-x64-bin"]);

    let android = job(&doc, "android");
    assert_runs(
        "android",
        android,
        &[
            "impresario-android-hook",
            "impresario-hook-debug.aar",
            "impresario-android-hook.zip",
        ],
    );
    assert_uploads(
        "android",
        android,
        &[
            "impresario-android-agent-zip",
            "impresario-android-hook-zip",
        ],
    );

    let vscode = job(&doc, "vscode");
    assert_runs("vscode", vscode, &["impresario-vscode-vsix", "*.vsix"]);
    assert_uploads("vscode", vscode, &["impresario-vscode-vsix"]);

    let sdks = job(&doc, "sdks");
    assert_runs(
        "sdks",
        sdks,
        &[
            "sdk/flutter/impresario_flutter",
            "sdk/web/impresario-hook.js",
            "agents/apple/Sources/ImpresarioHook/ImpresarioHook.swift",
            "impresario-flutter-sdk.zip",
            "impresario-web-hook.zip",
            "impresario-apple-hook.zip",
        ],
    );
    assert_uploads(
        "sdks",
        sdks,
        &[
            "impresario-flutter-sdk-zip",
            "impresario-web-hook-zip",
            "impresario-apple-hook-zip",
        ],
    );

    let release = job(&doc, "release");
    let needs: Vec<&str> = release
        .get("needs")
        .and_then(|value| value.as_sequence())
        .expect("release job needs")
        .iter()
        .filter_map(|value| value.as_str())
        .collect();
    for expected in [
        "macos",
        "linux",
        "windows",
        "windows-installer",
        "macos-installer",
        "linux-installer",
        "android",
        "vscode",
        "sdks",
        "apple-package",
    ] {
        assert!(
            needs.contains(&expected),
            "release job must depend on {expected}: {needs:?}"
        );
    }
    let commands = run_commands(release).join("\n");
    assert!(
        commands
            .contains("artifacts/impresario-macos-universal-zip/impresario-macos-universal.zip"),
        "release job must bundle the full macOS generic archive from the installer job"
    );
    for artifact in [
        "impresario-windows-x64.zip",
        "impresario-setup-windows-x64.exe",
        "impresario-macos-universal.zip",
        "impresario-setup-macos-universal.pkg",
        "impresario-linux-x64.zip",
        "impresario-setup-linux-x64.deb",
        "impresario-android-agent.zip",
        "impresario-android-hook.zip",
        "impresario-apple-unsigned.zip",
        "impresario-flutter-sdk.zip",
        "impresario-web-hook.zip",
        "impresario-apple-hook.zip",
        "*.vsix",
        "SHA256SUMS.txt",
    ] {
        assert!(
            commands.contains(artifact),
            "release job must bundle {artifact}: {commands}"
        );
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let unix_archive_installer =
        std::fs::read_to_string(root.join("packaging/unix/install-from-archive.sh"))
            .expect("packaging/unix/install-from-archive.sh exists");
    assert!(unix_archive_installer.contains("install --from \"$here\""));
    assert!(unix_archive_installer.contains("bin/impresario"));
    assert!(unix_archive_installer.contains("bin/impresario-connector"));
    let windows_archive_installer =
        std::fs::read_to_string(root.join("packaging/windows/install-from-archive.cmd"))
            .expect("packaging/windows/install-from-archive.cmd exists");
    assert!(windows_archive_installer.contains("install --from"));
    assert!(windows_archive_installer.contains("bin\\impresario.exe"));
    assert!(windows_archive_installer.contains("bin\\impresario-connector.exe"));
    let stage_payload = std::fs::read_to_string(root.join("packaging/unix/stage-payload.sh"))
        .expect("packaging/unix/stage-payload.sh exists");
    for expected in [
        "$payload/bin/impresario",
        "$payload/bin/impresario-connector",
        "agent-debug.apk",
        "agent-instrumentation-debug.apk",
        "agent-target-stub-debug.apk",
        "impresario-hook-debug.aar",
        "stub.ipk",
        "stub.wgt",
        "apple/products/tvos/host.app/Info.plist",
        "apple/products/ios/host.app/Info.plist",
    ] {
        assert!(
            stage_payload.contains(expected),
            "stage-payload.sh must include {expected}"
        );
    }
}
