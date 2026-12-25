//! First-run PATH setup and the optional desktop installer integration.
//!
//! The user-facing contract is simple: running the binary once makes
//! `impresario` available in a new shell. We copy the running executable into
//! `$IMPRESARIO_HOME/bin` and add that directory to the user PATH. Nothing here
//! is allowed to make a command fail; callers report a warning and continue.
//!
//! `impresario install` is the explicit installer integration: it copies an
//! unpacked payload (master, connector, all agents and stubs) under the home,
//! updates PATH, creates launcher entries and starts the persistent web
//! console. Logon autostart only happens when the caller passes `--autostart`.
//!
//! `IMPRESARIO_HOME` is deliberately treated as an opt-out for the implicit
//! first-run setup. Test harnesses and portable installs set it, and they must
//! not mutate the real user PATH.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use clap::Args;
use impresario_core::home::Home;

/// `impresario install`: integrate an unpacked payload into the user home.
#[derive(Debug, Args)]
pub struct InstallArgs {
    /// Unpacked payload directory laid out like `~/.impresario` (`bin/`,
    /// `agents/`, `apple/products/`, `fixtures/`, `sdk/`). Omit when the
    /// files are already extracted into the home (the native installer path).
    #[arg(long, value_name = "DIR")]
    pub from: Option<PathBuf>,
    /// Preferred port for the persistent web console.
    #[arg(long, default_value_t = crate::web_service::DEFAULT_SERVICE_PORT)]
    pub port: u16,
    /// Explicit opt-in: install the per-user logon autostart hook.
    #[arg(long)]
    pub autostart: bool,
    /// Do not start the persistent web console.
    #[arg(long)]
    pub no_start: bool,
    /// Do not create Start Menu/Desktop/application launcher entries.
    #[arg(long)]
    pub no_launchers: bool,
    /// Machine-readable summary.
    #[arg(long)]
    pub json: bool,
}

/// What the setup did, for the one-line notice printed by the CLI.
#[derive(Debug, Clone)]
pub struct Report {
    /// Directory containing the installed executable.
    pub bin_dir: PathBuf,
    /// Whether the user PATH (registry/profile) was changed.
    pub path_updated: bool,
    /// Whether a new executable was copied into the bin directory.
    pub copied: bool,
}

/// Ensure `impresario` is available on PATH.
///
/// Returns `Ok(None)` when setup is deliberately disabled. Errors are returned
/// for the caller to log; they never abort the actual command.
pub fn ensure_on_path(home: &Home) -> Result<Option<Report>, String> {
    if env::var_os("IMPRESARIO_NO_PATH_INSTALL").is_some()
        || env::var_os("IMPRESARIO_HOME").is_some()
    {
        return Ok(None);
    }
    ensure_on_path_inner(home).map(Some)
}

fn ensure_on_path_inner(home: &Home) -> Result<Report, String> {
    let current = env::current_exe()
        .map_err(|error| format!("cannot locate the running executable: {error}"))?;
    let bin_dir = home.bin_dir();
    fs::create_dir_all(&bin_dir)
        .map_err(|error| format!("cannot create {}: {error}", bin_dir.display()))?;
    let destination = bin_dir.join(executable_name());
    let copied = if same_path(&current, &destination) {
        false
    } else {
        fs::copy(&current, &destination).map_err(|error| {
            format!(
                "cannot install {} to {}: {error}",
                current.display(),
                destination.display()
            )
        })?;
        set_executable(&destination)?;
        true
    };

    let path_updated = update_user_path(&bin_dir)?;
    update_process_path(&bin_dir);

    Ok(Report {
        bin_dir,
        path_updated,
        copied,
    })
}

/// Explicit install PATH setup: ignores the `IMPRESARIO_HOME` opt-out because
/// `impresario install` is itself the user's request, but still honors
/// `IMPRESARIO_NO_PATH_INSTALL` for automated harnesses.
fn ensure_path_for_install(home: &Home) -> Result<Option<Report>, String> {
    if env::var_os("IMPRESARIO_NO_PATH_INSTALL").is_some() {
        return Ok(None);
    }
    ensure_on_path_inner(home).map(Some)
}

/// What seeding the embedded fixture suite did.
#[derive(Debug, Clone)]
pub struct StubSuiteReport {
    /// Directory holding the seeded suite.
    pub dir: PathBuf,
    /// Files written because they did not exist yet.
    pub written: usize,
    /// Files left untouched because the user already had them.
    pub kept: usize,
}

/// The fixture suite shipped inside the binary. Paths are relative to
/// `$IMPRESARIO_HOME/stub-tests`; the value is the exact file content.
const STUB_SUITE: &[(&str, &str)] = &[
    (
        "README.md",
        include_str!("../resources/stub-tests/README.md"),
    ),
    (
        "plays/stub.play",
        include_str!("../resources/stub-tests/plays/stub.play"),
    ),
    (
        "scenes/StubBasic.scene",
        include_str!("../resources/stub-tests/scenes/StubBasic.scene"),
    ),
    (
        "scenes/StubFlags.scene",
        include_str!("../resources/stub-tests/scenes/StubFlags.scene"),
    ),
    (
        "scenes/StubHome.scene",
        include_str!("../resources/stub-tests/scenes/StubHome.scene"),
    ),
    (
        "scenes/StubInfo.scene",
        include_str!("../resources/stub-tests/scenes/StubInfo.scene"),
    ),
    (
        "scenes/StubKeys.scene",
        include_str!("../resources/stub-tests/scenes/StubKeys.scene"),
    ),
    (
        "scenes/StubMedia.scene",
        include_str!("../resources/stub-tests/scenes/StubMedia.scene"),
    ),
    (
        "scenes/StubScroll.scene",
        include_str!("../resources/stub-tests/scenes/StubScroll.scene"),
    ),
    (
        "scenes/StubSelection.scene",
        include_str!("../resources/stub-tests/scenes/StubSelection.scene"),
    ),
    (
        "scenes/StubText.scene",
        include_str!("../resources/stub-tests/scenes/StubText.scene"),
    ),
    (
        "theatres/stub-common.theatre",
        include_str!("../resources/stub-tests/theatres/stub-common.theatre"),
    ),
    (
        "theatres/stub-remote.theatre",
        include_str!("../resources/stub-tests/theatres/stub-remote.theatre"),
    ),
    (
        "theatres/stub-touch.theatre",
        include_str!("../resources/stub-tests/theatres/stub-touch.theatre"),
    ),
];

/// Seed `$IMPRESARIO_HOME/stub-tests` on first run.
///
/// Existing files are never overwritten: a user's edit to a scene or play is
/// more valuable than an upgrade's copy. Missing files are added, so a partial
/// deletion heals without clobbering the rest.
pub fn ensure_stub_tests(home: &Home) -> Result<StubSuiteReport, String> {
    let dir = home.stub_tests_dir();
    fs::create_dir_all(&dir)
        .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    let mut written = 0;
    let mut kept = 0;
    for (relative, content) in STUB_SUITE {
        let path = dir.join(relative);
        if path.exists() {
            kept += 1;
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::write(&path, content)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        written += 1;
    }
    Ok(StubSuiteReport { dir, written, kept })
}

fn executable_name() -> &'static str {
    if cfg!(windows) {
        "impresario.exe"
    } else {
        "impresario"
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

fn set_executable(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mut permissions = fs::metadata(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions)
            .map_err(|error| format!("cannot mark {} executable: {error}", path.display()))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn path_list_contains(value: &OsStr, wanted: &Path) -> bool {
    env::split_paths(value).any(|entry| same_path(&entry, wanted))
}

#[cfg(any(windows, test))]
fn append_path_entry(existing: &str, entry: &str) -> String {
    if existing.trim().is_empty() {
        entry.to_string()
    } else if existing.ends_with(';') {
        // Keep an intentional trailing separator (it means "current directory"
        // on Windows) rather than silently changing the user's PATH semantics.
        format!("{existing}{entry}")
    } else {
        format!("{existing};{entry}")
    }
}

fn update_process_path(bin_dir: &Path) {
    let Some(current) = env::var_os("PATH") else {
        env::set_var("PATH", bin_dir.as_os_str());
        return;
    };
    if path_list_contains(&current, bin_dir) {
        return;
    }
    if let Ok(joined) = env::join_paths(env::split_paths(&current).chain([bin_dir.to_path_buf()])) {
        env::set_var("PATH", joined);
    }
}

#[cfg(windows)]
fn update_user_path(bin_dir: &Path) -> Result<bool, String> {
    use std::ffi::OsString;

    use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_READ, KEY_WRITE, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let subkey = wide("Environment");
    let value_name = wide("Path");
    let mut key: HKEY = std::ptr::null_mut();
    // SAFETY: the key and value names are NUL-terminated UTF-16 buffers.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_READ | KEY_WRITE,
            &mut key,
        )
    };
    if status != 0 {
        return Err(format!(
            "cannot open HKCU\\Environment (Windows error {status})"
        ));
    }

    let mut kind: REG_VALUE_TYPE = REG_SZ;
    let mut size = 0u32;
    // SAFETY: a null data pointer with size 0 asks the API for the byte size.
    let query = unsafe {
        RegQueryValueExW(
            key,
            value_name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    let existing = if query == 0 {
        let mut bytes = vec![0u8; size as usize];
        // SAFETY: `bytes` is writable for exactly `size` bytes.
        let status = unsafe {
            RegQueryValueExW(
                key,
                value_name.as_ptr(),
                std::ptr::null(),
                &mut kind,
                bytes.as_mut_ptr(),
                &mut size,
            )
        };
        if status != 0 {
            unsafe { RegCloseKey(key) };
            return Err(format!(
                "cannot read HKCU\\Environment\\Path (Windows error {status})"
            ));
        }
        let utf16: Vec<u16> = bytes
            .chunks_exact(2)
            .filter_map(|pair| <[u8; 2]>::try_from(pair).ok())
            .map(u16::from_le_bytes)
            .take_while(|unit| *unit != 0)
            .collect();
        String::from_utf16_lossy(&utf16)
    } else if query == ERROR_FILE_NOT_FOUND {
        String::new()
    } else {
        unsafe { RegCloseKey(key) };
        return Err(format!(
            "cannot query HKCU\\Environment\\Path (Windows error {query})"
        ));
    };

    let current = OsString::from(&existing);
    if path_list_contains(&current, bin_dir) {
        unsafe { RegCloseKey(key) };
        update_process_path(bin_dir);
        return Ok(false);
    }

    let value = append_path_entry(&existing, &bin_dir.display().to_string());
    let data: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let data_bytes = unsafe {
        std::slice::from_raw_parts(
            data.as_ptr().cast::<u8>(),
            data.len() * std::mem::size_of::<u16>(),
        )
    };
    let value_type = if kind == REG_EXPAND_SZ {
        REG_EXPAND_SZ
    } else {
        REG_SZ
    };
    // SAFETY: `data_bytes` is a valid byte buffer for its length.
    let status = unsafe {
        RegSetValueExW(
            key,
            value_name.as_ptr(),
            0,
            value_type,
            data_bytes.as_ptr(),
            u32::try_from(data_bytes.len()).unwrap_or(u32::MAX),
        )
    };
    unsafe { RegCloseKey(key) };
    if status != 0 {
        return Err(format!(
            "cannot write HKCU\\Environment\\Path (Windows error {status})"
        ));
    }

    let environment = wide("Environment");
    let mut result = 0usize;
    // SAFETY: HWND_BROADCAST and a NUL-terminated "Environment" string are valid.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            environment.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            1000,
            &mut result,
        );
    }
    Ok(true)
}

#[cfg(unix)]
fn update_user_path(bin_dir: &Path) -> Result<bool, String> {
    use std::io::Write as _;

    let home = env::var_os("HOME").ok_or_else(|| "HOME is not set".to_string())?;
    let line = format!("export PATH=\"{}:$PATH\"", bin_dir.display());
    let marker = "# impresario: PATH setup";
    let candidates = [
        PathBuf::from(&home).join(".profile"),
        PathBuf::from(&home).join(".bashrc"),
        PathBuf::from(&home).join(".zshrc"),
    ];
    let mut updated = false;
    for path in candidates {
        if !path.exists() && path.file_name().is_some_and(|name| name != ".profile") {
            continue;
        }
        let existing = fs::read_to_string(&path).unwrap_or_default();
        if existing.contains(marker) {
            continue;
        }
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|error| format!("cannot open {}: {error}", path.display()))?;
        writeln!(file, "\n{marker}\n{line}")
            .map_err(|error| format!("cannot update {}: {error}", path.display()))?;
        updated = true;
    }
    Ok(updated)
}

fn installed_executable(home: &Home) -> PathBuf {
    home.bin_dir().join(executable_name())
}

fn connector_name() -> String {
    format!("impresario-connector{}", env::consts::EXE_SUFFIX)
}

/// Directories copied verbatim from an unpacked payload into the home.
const PAYLOAD_DIRS: &[&str] = &["bin", "agents", "fixtures", "sdk", "hooks"];

/// `impresario install`: integrate the payload, PATH, launchers and service.
#[must_use]
pub fn run_install(
    args: &InstallArgs,
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
) -> i32 {
    if let Err(error) = home.ensure_dirs() {
        eprintln!("install: {error}");
        return crate::cli::EXIT_INFRA;
    }
    let mut copied_files = 0usize;
    let mut warnings = Vec::new();
    if let Some(source) = &args.from {
        match copy_payload(source, home) {
            Ok(count) => copied_files = count,
            Err(error) => {
                eprintln!("install: {error}");
                return crate::cli::EXIT_INFRA;
            }
        }
    }

    // The installed bin must always carry the running binary, even when a
    // caller extracts only part of the payload or updates from a downloaded
    // executable.
    let exe_path = installed_executable(home);
    if !exe_path.is_file() {
        match env::current_exe() {
            Ok(current) => {
                if let Some(parent) = exe_path.parent() {
                    if let Err(error) = fs::create_dir_all(parent) {
                        eprintln!("install: cannot create {}: {error}", parent.display());
                        return crate::cli::EXIT_INFRA;
                    }
                }
                if let Err(error) = fs::copy(&current, &exe_path) {
                    eprintln!(
                        "install: cannot copy {} to {}: {error}",
                        current.display(),
                        exe_path.display()
                    );
                    return crate::cli::EXIT_INFRA;
                }
                if let Err(error) = set_executable(&exe_path) {
                    warnings.push(error);
                }
                copied_files += 1;
            }
            Err(error) => warnings.push(format!("cannot locate the running executable: {error}")),
        }
    }

    match ensure_stub_tests(home) {
        Ok(report) if report.written > 0 => copied_files += report.written,
        Ok(_) => {}
        Err(error) => warnings.push(format!("stub tests: {error}")),
    }

    let path_report = match ensure_path_for_install(home) {
        Ok(report) => report,
        Err(error) => {
            warnings.push(format!("PATH setup: {error}"));
            None
        }
    };

    verify_payload_inventory(home, &mut warnings);

    let start_args = crate::web_service::StartWebServiceArgs {
        port: args.port,
        ..crate::web_service::StartWebServiceArgs::default()
    };
    let mut service_state = None;
    let mut service_error = None;
    if !args.no_start {
        match crate::web_service::start_service(home, base, config_path, devices_path, &start_args)
        {
            Ok(outcome) => service_state = outcome.state,
            Err(error) => service_error = Some(error),
        }
    }
    let launcher_url = match service_state.as_ref() {
        Some(state) => state.url.clone(),
        None => crate::web_service::service_url(
            crate::web::DEFAULT_BIND,
            if args.port == 0 {
                crate::web_service::DEFAULT_SERVICE_PORT
            } else {
                args.port
            },
        ),
    };

    let mut autostart_path = None;
    if args.autostart {
        match crate::web_service::enable_autostart_for(
            &exe_path,
            home,
            base,
            config_path,
            devices_path,
            &start_args,
        ) {
            Ok(path) => autostart_path = Some(path),
            Err(error) => warnings.push(format!("autostart: {error}")),
        }
    }

    let launchers = if args.no_launchers {
        Vec::new()
    } else {
        match install_launchers(home, &launcher_url) {
            Ok(paths) => paths,
            Err(error) => {
                warnings.push(format!("launchers: {error}"));
                Vec::new()
            }
        }
    };

    let exit = if service_error.is_some() {
        crate::cli::EXIT_INFRA
    } else {
        crate::cli::EXIT_OK
    };

    if args.json {
        let payload = serde_json::json!({
            "home": home.root().display().to_string(),
            "workspace": base.display().to_string(),
            "from": args.from.as_ref().map(|path| path.display().to_string()),
            "copied_files": copied_files,
            "path_updated": path_report.as_ref().is_some_and(|report| report.path_updated),
            "path_bin": path_report.as_ref().map(|report| report.bin_dir.display().to_string()),
            "service": service_state,
            "service_error": service_error,
            "autostart": autostart_path.as_ref().map(|path| path.display().to_string()),
            "launchers": launchers.iter().map(|path| path.display().to_string()).collect::<Vec<_>>(),
            "warnings": warnings,
            "exit_code": exit,
        });
        match serde_json::to_string_pretty(&payload) {
            Ok(text) => println!("{text}"),
            Err(error) => eprintln!("install: cannot encode JSON: {error}"),
        }
    } else {
        println!("impresario installed in {}", home.root().display());
        println!("  bin         {}", home.bin_dir().display());
        println!("  files       {copied_files} copied");
        if let Some(report) = &path_report {
            println!(
                "  path        {}{}",
                report.bin_dir.display(),
                if report.path_updated {
                    " (added; restart your shell)"
                } else {
                    " (already present)"
                }
            );
        }
        match service_state.as_ref() {
            Some(state) => println!("  console     {} (pid {})", state.url, state.pid),
            None if args.no_start => println!("  console     not started (--no-start)"),
            None => println!("  console     failed to start"),
        }
        match autostart_path.as_ref() {
            Some(path) => println!("  autostart   enabled ({})", path.display()),
            None => println!("  autostart   disabled (pass --autostart to enable)"),
        }
        for path in &launchers {
            println!("  launcher    {}", path.display());
        }
        for warning in &warnings {
            eprintln!("install: warning: {warning}");
        }
        if let Some(error) = &service_error {
            eprintln!("install: the web console could not be started: {error}");
        }
    }
    exit
}

fn copy_payload(source: &Path, home: &Home) -> Result<usize, String> {
    if !source.is_dir() {
        return Err(format!("payload {} is not a directory", source.display()));
    }
    if same_path(source, home.root()) {
        return Ok(0);
    }
    let mut copied = 0usize;
    let mut found = false;
    for name in PAYLOAD_DIRS {
        let from = source.join(name);
        if from.exists() {
            found = true;
            copied += copy_tree(&from, &home.root().join(name))?;
        }
    }
    let apple_source = source.join("apple").join("products");
    if apple_source.is_dir() {
        let apple_destination = home.root().join("apple").join("products");
        if let Err(error) = fs::create_dir_all(&apple_destination) {
            return Err(format!(
                "cannot create {}: {error}",
                apple_destination.display()
            ));
        }
        for entry in fs::read_dir(&apple_source)
            .map_err(|error| format!("cannot read {}: {error}", apple_source.display()))?
        {
            let entry = entry
                .map_err(|error| format!("cannot read {}: {error}", apple_source.display()))?;
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            let source_path = entry.path();
            let destination = apple_destination.join(&name);
            if source_path.is_dir() && destination.exists() {
                fs::remove_dir_all(&destination).map_err(|error| {
                    format!("cannot replace {}: {error}", destination.display())
                })?;
            }
            found = true;
            copied += copy_tree(&source_path, &destination)?;
        }
    }
    if !found {
        return Err(format!(
            "payload {} has none of {} or apple/products",
            source.display(),
            PAYLOAD_DIRS.join(", ")
        ));
    }
    Ok(copied)
}

fn copy_tree(source: &Path, destination: &Path) -> Result<usize, String> {
    let metadata = fs::metadata(source)
        .map_err(|error| format!("cannot read {}: {error}", source.display()))?;
    if metadata.is_file() {
        if destination.exists() && same_path(source, destination) {
            return Ok(0);
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::copy(source, destination).map_err(|error| {
            format!(
                "cannot copy {} to {}: {error}",
                source.display(),
                destination.display()
            )
        })?;
        set_executable(destination)?;
        return Ok(1);
    }
    fs::create_dir_all(destination)
        .map_err(|error| format!("cannot create {}: {error}", destination.display()))?;
    let mut copied = 0usize;
    for entry in fs::read_dir(source)
        .map_err(|error| format!("cannot read {}: {error}", source.display()))?
    {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", source.display()))?;
        let path = entry.path();
        let target = destination.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|error| format!("cannot stat {}: {error}", path.display()))?;
        if file_type.is_symlink() {
            match fs::remove_file(&target) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("cannot replace {}: {error}", target.display()));
                }
            }
            #[cfg(unix)]
            {
                let link = fs::read_link(&path)
                    .map_err(|error| format!("cannot read link {}: {error}", path.display()))?;
                std::os::unix::fs::symlink(&link, &target)
                    .map_err(|error| format!("cannot create {}: {error}", target.display()))?;
            }
            #[cfg(not(unix))]
            {
                copy_tree(&path, &target)?;
            }
            copied += 1;
        } else {
            copied += copy_tree(&path, &target)?;
        }
    }
    Ok(copied)
}

fn verify_payload_inventory(home: &Home, warnings: &mut Vec<String>) {
    let android = home.agents_dir().join("android");
    let expected = [
        ("connector binary", home.bin_dir().join(connector_name())),
        (
            "Android agent APK",
            android.join("agent/build/outputs/apk/debug/agent-debug.apk"),
        ),
        (
            "Android instrumentation APK",
            android.join(
                "agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk",
            ),
        ),
        (
            "Android target stub APK",
            android.join("agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk"),
        ),
        (
            "webOS TV stub",
            home.root().join("fixtures/tv-stub/build/stub.ipk"),
        ),
        (
            "Tizen TV stub",
            home.root().join("fixtures/tv-stub/build/stub.wgt"),
        ),
        (
            "web fixture pages",
            home.root().join("fixtures/web/index.html"),
        ),
    ];
    for (label, path) in expected {
        if !path.exists() {
            warnings.push(format!("{label} is missing at {}", path.display()));
        }
    }
    for (label, name) in [("tvOS", "tvos"), ("iOS", "ios")] {
        let dir = home.root().join("apple").join("products").join(name);
        match impresario_apple_device::products::ProductSet::load(&dir) {
            Ok(set) => {
                if set.stub().is_none() {
                    warnings.push(format!("{label} Apple product set has no stub.app"));
                }
            }
            Err(error) => warnings.push(format!(
                "{label} Apple product set at {} is not usable: {error}",
                dir.display()
            )),
        }
    }
}

fn write_launcher(path: &Path, content: &str, executable: bool) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(path, content)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    if executable {
        set_executable(path)?;
    }
    Ok(())
}

#[cfg(windows)]
fn install_launchers(home: &Home, url: &str) -> Result<Vec<PathBuf>, String> {
    let exe = installed_executable(home);
    let content = format!(
        "[InternetShortcut]\r\nURL={url}\r\nIconFile={}\r\nIconIndex=0\r\n",
        exe.display()
    );
    let mut paths = Vec::new();
    if let Some(appdata) = env::var_os("APPDATA") {
        let path = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Impresario Console.url");
        write_launcher(&path, &content, false)?;
        paths.push(path);
    }
    if let Some(profile) = env::var_os("USERPROFILE") {
        let desktop = PathBuf::from(&profile).join("Desktop");
        if desktop.is_dir() {
            let path = desktop.join("Impresario Console.url");
            write_launcher(&path, &content, false)?;
            paths.push(path);
        }
    }
    Ok(paths)
}

#[cfg(target_os = "macos")]
fn install_launchers(home: &Home, _url: &str) -> Result<Vec<PathBuf>, String> {
    let exe = installed_executable(home);
    let Some(user_home) = env::var_os("HOME") else {
        return Ok(Vec::new());
    };
    let app = PathBuf::from(user_home)
        .join("Applications")
        .join("Impresario Console.app");
    let contents = app.join("Contents");
    let script_path = contents.join("MacOS").join("impresario-console");
    let escaped = exe.to_string_lossy().replace('"', "\\\"");
    let script = format!("#!/bin/sh\nexec \"{escaped}\" web-service open\n");
    write_launcher(&script_path, &script, true)?;
    let plist = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Impresario Console</string>
  <key>CFBundleIdentifier</key><string>com.impresario.console</string>
  <key>CFBundleExecutable</key><string>impresario-console</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>1.0</string>
</dict></plist>
"#;
    write_launcher(&contents.join("Info.plist"), plist, false)?;
    Ok(vec![app])
}

#[cfg(all(unix, not(target_os = "macos")))]
fn desktop_exec_arg(path: &Path) -> String {
    let value = path
        .to_string_lossy()
        .replace('%', "%%")
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('`', "\\`")
        .replace('$', "\\$");
    format!("\"{value}\"")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn install_launchers(home: &Home, _url: &str) -> Result<Vec<PathBuf>, String> {
    let exe = installed_executable(home);
    let Some(user_home) = env::var_os("HOME") else {
        return Ok(Vec::new());
    };
    let content = format!(
        "[Desktop Entry]\nType=Application\nName=Impresario Console\nComment=Open the impresario web console\nExec={} web-service open\nTerminal=false\nCategories=Development;\n",
        desktop_exec_arg(&exe)
    );
    let mut paths = Vec::new();
    let applications = PathBuf::from(&user_home)
        .join(".local")
        .join("share")
        .join("applications");
    let path = applications.join("impresario-console.desktop");
    write_launcher(&path, &content, false)?;
    paths.push(path);
    let desktop = PathBuf::from(&user_home).join("Desktop");
    if desktop.is_dir() {
        let path = desktop.join("impresario-console.desktop");
        write_launcher(&path, &content, false)?;
        paths.push(path);
    }
    Ok(paths)
}

#[cfg(not(any(windows, unix)))]
fn install_launchers(_home: &Home, _url: &str) -> Result<Vec<PathBuf>, String> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_list_detects_existing_directory() {
        let value = env::join_paths([Path::new("/one"), Path::new("/two")]).expect("path list");
        assert!(path_list_contains(&value, Path::new("/two")));
        assert!(!path_list_contains(&value, Path::new("/three")));
    }

    #[test]
    fn appending_a_path_entry_preserves_the_existing_separator() {
        assert_eq!(append_path_entry("one", "bin"), "one;bin");
        assert_eq!(append_path_entry("one;", "bin"), "one;bin");
        assert_eq!(append_path_entry("", "bin"), "bin");
        assert_eq!(append_path_entry("  ", "bin"), "bin");
    }

    #[test]
    fn stub_suite_is_written_once_and_edits_survive() {
        let dir = tempfile::tempdir().expect("temp home");
        let home = Home::at(dir.path());
        let first = ensure_stub_tests(&home).expect("seed");
        assert_eq!(first.written, STUB_SUITE.len());
        assert_eq!(first.kept, 0);
        assert!(first.dir.join("plays/stub.play").is_file());
        assert!(first.dir.join("scenes/StubHome.scene").is_file());
        assert!(first.dir.join("theatres/stub-remote.theatre").is_file());

        let play = first.dir.join("plays/stub.play");
        fs::write(&play, "Play: edited by the user\n").expect("edit");
        let second = ensure_stub_tests(&home).expect("re-seed");
        assert_eq!(second.written, 0);
        assert_eq!(second.kept, STUB_SUITE.len());
        assert_eq!(
            fs::read_to_string(&play).expect("play"),
            "Play: edited by the user\n"
        );
    }

    #[test]
    fn stub_suite_heals_a_missing_file() {
        let dir = tempfile::tempdir().expect("temp home");
        let home = Home::at(dir.path());
        let first = ensure_stub_tests(&home).expect("seed");
        let scene = first.dir.join("scenes/StubText.scene");
        fs::remove_file(&scene).expect("remove");
        let second = ensure_stub_tests(&home).expect("re-seed");
        assert_eq!(second.written, 1);
        assert!(scene.is_file());
    }
}
