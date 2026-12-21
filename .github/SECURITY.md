# Security policy

## Supported versions

Security fixes land on `master` and the latest published build. Older commits,
release branches and preview artifacts are not supported.

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use GitHub's private
vulnerability reporting:

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability**.
3. Include the affected version or commit, the component, reproduction steps and
   the impact you believe is possible.

Private reporting is enabled for this repository, so the report stays visible
only to the maintainers until an advisory is published.

Do not include passwords, pairing tokens, device credentials, signing profiles,
`.p12` files or customer data in a report. Redact them from logs.

## Scope

In scope: the `impresario` master binary, the connector, the native agents, the
SDKs, the VS Code extension and the inspector server.

Out of scope: vulnerabilities in third-party devices or vendor apps that
Impresario only drives, and findings that require a modified local build with no
security impact on a supported configuration. Dependency advisories are tracked
in `REMAINING-TASKS.md` (SEC-R3 to SEC-R5 open; SEC-R1 and SEC-R2 closed, with
audits enforced in CI) and are handled through that process; report a new one
if you believe it is exploitable in Impresario.

## Response

This is a best-effort project. We will acknowledge a report, investigate it and
coordinate disclosure through a GitHub Security Advisory. No bug bounty is
offered.
