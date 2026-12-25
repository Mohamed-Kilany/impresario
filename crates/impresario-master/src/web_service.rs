//! Persistent web-console service lifecycle (`impresario web-service`).
//!
//! The installable desktop experience keeps one loopback web console running
//! on a stable port (preferred `55555`, falling back to the next free port
//! when that one is already held by another program). The service is additive
//! to the foreground `impresario web` command: the same embedded server runs
//! in a detached child, with a small state file and log under
//! `$IMPRESARIO_HOME/service/`.
//!
//! Logon autostart is never installed implicitly. The installer only enables
//! it when the user explicitly opts in (`install --autostart` / the installer
//! checkbox), and `web-service autostart enable` is the explicit CLI consent.

use std::ffi::OsString;
use std::fs;
use std::io::{Read as _, Write as _};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use clap::{Args, Subcommand};
use impresario_core::home::Home;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Preferred port for the installed persistent web console.
pub const DEFAULT_SERVICE_PORT: u16 = 55555;
/// How many consecutive ports to try when the preferred `55555` is busy.
const PORT_FALLBACK_SPAN: u16 = 20;

/// `impresario web-service ...`
#[derive(Debug, Args)]
pub struct WebServiceArgs {
    #[command(subcommand)]
    pub command: WebServiceCommand,
}

/// Subcommands for the persistent web console.
#[derive(Debug, Subcommand)]
pub enum WebServiceCommand {
    /// Start the web console in the background (idempotent when healthy).
    Start(StartWebServiceArgs),
    /// Stop the background web console.
    Stop,
    /// Restart the background web console.
    Restart(StartWebServiceArgs),
    /// Show the background web console state.
    Status {
        /// Machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Print the tail of the web service log.
    Logs {
        /// Number of trailing lines to print.
        #[arg(long, default_value_t = 40)]
        lines: usize,
    },
    /// Open the running web console in the default browser.
    Open,
    /// Manage the optional logon autostart hook (explicit consent only).
    Autostart {
        #[command(subcommand)]
        command: AutostartCommand,
    },
}

/// Options accepted by `start` and `restart`.
#[derive(Debug, Clone, Args)]
pub struct StartWebServiceArgs {
    /// Preferred port; `0` asks the OS for any free port.
    #[arg(long, default_value_t = DEFAULT_SERVICE_PORT)]
    pub port: u16,
    /// Loopback bind address.
    #[arg(long, default_value = crate::web::DEFAULT_BIND, value_name = "ADDR")]
    pub bind: String,
    /// Allow a non-loopback bind (trusted networks only).
    #[arg(long)]
    pub allow_remote: bool,
    /// Open the console in the default browser after start.
    #[arg(long)]
    pub open: bool,
}

impl Default for StartWebServiceArgs {
    fn default() -> Self {
        Self {
            port: DEFAULT_SERVICE_PORT,
            bind: crate::web::DEFAULT_BIND.to_string(),
            allow_remote: false,
            open: false,
        }
    }
}

/// Autostart hook management (only runs on explicit user action).
#[derive(Debug, Subcommand)]
pub enum AutostartCommand {
    /// Install the per-user logon hook for the web service.
    Enable(StartWebServiceArgs),
    /// Remove the per-user logon hook.
    Disable,
    /// Report whether the logon hook is installed.
    Status {
        /// Machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
}

/// Persisted state of the detached web service.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebServiceState {
    pub pid: u32,
    pub port: u16,
    pub bind: String,
    pub url: String,
    pub workspace: String,
    pub started_at: String,
    pub version: String,
}

/// `$IMPRESARIO_HOME/service/web.json`
#[must_use]
pub fn state_path(home: &Home) -> PathBuf {
    home.service_dir().join("web.json")
}

/// `$IMPRESARIO_HOME/service/web.log`
#[must_use]
pub fn log_path(home: &Home) -> PathBuf {
    home.service_dir().join("web.log")
}

fn now_rfc3339() -> String {
    crate::time_fmt::rfc3339_utc(crate::time_fmt::now_millis())
}

/// Entry point for `impresario web-service`.
#[must_use]
pub fn run(
    args: &WebServiceArgs,
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
) -> i32 {
    match &args.command {
        WebServiceCommand::Start(start) => {
            match start_service(home, base, config_path, devices_path, start) {
                Ok(outcome) => {
                    println!("{}", outcome.message);
                    if let Some(state) = outcome.state.as_ref() {
                        println!("  url         {}", state.url);
                        println!("  pid         {}", state.pid);
                        if outcome.already_running {
                            println!("  status      already running");
                        }
                    }
                    if start.open {
                        if let Some(state) = outcome.state.as_ref() {
                            if let Err(error) = crate::web::open_url(&state.url) {
                                eprintln!("web-service: cannot open the browser: {error}");
                            }
                        }
                    }
                    crate::cli::EXIT_OK
                }
                Err(error) => {
                    eprintln!("web-service: {error}");
                    crate::cli::EXIT_INFRA
                }
            }
        }
        WebServiceCommand::Stop => match stop_service(home) {
            Ok(Stopped::Stopped(state)) => {
                println!("web console stopped (pid {})", state.pid);
                crate::cli::EXIT_OK
            }
            Ok(Stopped::NotRunning) => {
                println!("web console is not running");
                crate::cli::EXIT_OK
            }
            Err(error) => {
                eprintln!("web-service: {error}");
                crate::cli::EXIT_INFRA
            }
        },
        WebServiceCommand::Restart(start) => {
            match stop_service(home) {
                Ok(Stopped::Stopped(state)) => {
                    println!("web console stopped (pid {})", state.pid);
                }
                Ok(Stopped::NotRunning) => {}
                Err(error) => {
                    eprintln!("web-service: {error}");
                    return crate::cli::EXIT_INFRA;
                }
            }
            match start_service(home, base, config_path, devices_path, start) {
                Ok(outcome) => {
                    println!("{}", outcome.message);
                    if let Some(state) = outcome.state.as_ref() {
                        println!("  url         {}", state.url);
                        println!("  pid         {}", state.pid);
                    }
                    if start.open {
                        if let Some(state) = outcome.state.as_ref() {
                            if let Err(error) = crate::web::open_url(&state.url) {
                                eprintln!("web-service: cannot open the browser: {error}");
                            }
                        }
                    }
                    crate::cli::EXIT_OK
                }
                Err(error) => {
                    eprintln!("web-service: {error}");
                    crate::cli::EXIT_INFRA
                }
            }
        }
        WebServiceCommand::Status { json } => exit_on(status_command(home, *json)),
        WebServiceCommand::Logs { lines } => exit_on(logs_command(home, *lines)),
        WebServiceCommand::Open => exit_on(open_command(home, base, config_path, devices_path)),
        WebServiceCommand::Autostart { command } => exit_on(autostart_command(
            home,
            base,
            config_path,
            devices_path,
            command,
        )),
    }
}

fn exit_on(result: Result<(), String>) -> i32 {
    match result {
        Ok(()) => crate::cli::EXIT_OK,
        Err(error) => {
            eprintln!("web-service: {error}");
            crate::cli::EXIT_INFRA
        }
    }
}

/// Result of a start call.
pub struct StartOutcome {
    pub state: Option<WebServiceState>,
    pub already_running: bool,
    pub message: String,
}

/// Read the persisted state; a missing or malformed file is `None`.
#[must_use]
pub fn read_state(home: &Home) -> Option<WebServiceState> {
    let text = fs::read_to_string(state_path(home)).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_state(home: &Home, state: &WebServiceState) -> Result<(), String> {
    let path = state_path(home);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(state)
        .map_err(|error| format!("cannot encode web service state: {error}"))?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, text)
        .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|error| format!("cannot replace {}: {error}", path.display()))?;
    }
    fs::rename(&temporary, &path)
        .map_err(|error| format!("cannot rename {}: {error}", path.display()))
}

fn remove_state(home: &Home) {
    let _ = fs::remove_file(state_path(home));
}

fn log_line(home: &Home, line: &str) {
    let path = log_path(home);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "{} {line}", now_rfc3339());
    }
}

fn connect_host(bind: &IpAddr) -> String {
    match bind {
        IpAddr::V4(ip) if ip.is_unspecified() => "127.0.0.1".to_string(),
        IpAddr::V6(ip) if ip.is_unspecified() => "::1".to_string(),
        IpAddr::V4(ip) => ip.to_string(),
        IpAddr::V6(ip) => ip.to_string(),
    }
}

fn url_host(bind: &IpAddr) -> String {
    match bind {
        IpAddr::V6(ip) => format!("[{ip}]"),
        IpAddr::V4(ip) => ip.to_string(),
    }
}

/// Build the browser URL for a bind address and port.
#[must_use]
pub fn service_url(bind: &str, port: u16) -> String {
    match bind.parse::<IpAddr>() {
        Ok(ip) => match ip {
            IpAddr::V4(ip) if ip.is_unspecified() => format!("http://127.0.0.1:{port}/"),
            IpAddr::V6(ip) if ip.is_unspecified() => format!("http://[::1]:{port}/"),
            ip => format!("http://{}:{port}/", url_host(&ip)),
        },
        Err(_) => format!("http://{bind}:{port}/"),
    }
}

/// Minimal HTTP GET used only for loopback health checks.
fn http_get(host: &str, port: u16, path: &str) -> Result<String, String> {
    let host_literal = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_string()
    };
    let address = format!("{host_literal}:{port}");
    let socket = address
        .parse::<SocketAddr>()
        .map_err(|error| format!("invalid probe address {address}: {error}"))?;
    let mut stream = TcpStream::connect_timeout(&socket, Duration::from_millis(500))
        .map_err(|error| format!("cannot connect to {address}: {error}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1000)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1000)));
    let request =
        format!("GET {path} HTTP/1.1\r\nHost: {host_literal}:{port}\r\nConnection: close\r\n\r\n");
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("cannot send health request: {error}"))?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|error| format!("cannot read health response: {error}"))?;
    Ok(response)
}

fn health_ok(host: &str, port: u16) -> bool {
    match http_get(host, port, "/api/meta") {
        Ok(response) => {
            let status_ok = response
                .lines()
                .next()
                .is_some_and(|line| line.contains(" 200 "));
            status_ok && response.contains("\"product\":\"impresario\"")
        }
        Err(_) => false,
    }
}

fn state_healthy(state: &WebServiceState) -> bool {
    let host = match state.bind.parse::<IpAddr>() {
        Ok(ip) => connect_host(&ip),
        Err(_) => state.bind.clone(),
    };
    health_ok(&host, state.port)
}

/// Whether the recorded process is alive and answering as Impresario.
#[must_use]
pub fn state_running(state: &WebServiceState) -> bool {
    crate::jobs::pid_alive(state.pid) && state_healthy(state)
}

fn port_available(bind: IpAddr, port: u16) -> bool {
    TcpListener::bind(SocketAddr::new(bind, port)).is_ok()
}

fn choose_port(bind: IpAddr, preferred: u16) -> Result<u16, String> {
    if preferred == 0 {
        let listener = TcpListener::bind(SocketAddr::new(bind, 0))
            .map_err(|error| format!("cannot allocate a free port on {bind}: {error}"))?;
        let port = listener
            .local_addr()
            .map_err(|error| format!("cannot read the allocated port: {error}"))?
            .port();
        drop(listener);
        return Ok(port);
    }
    if port_available(bind, preferred) {
        return Ok(preferred);
    }
    if preferred == DEFAULT_SERVICE_PORT {
        for offset in 1..=PORT_FALLBACK_SPAN {
            let candidate = preferred.saturating_add(offset);
            if port_available(bind, candidate) {
                return Ok(candidate);
            }
        }
        return Err(format!(
            "ports {preferred}..={} are all in use on {bind}",
            preferred.saturating_add(PORT_FALLBACK_SPAN)
        ));
    }
    Err(format!("port {preferred} on {bind} is already in use"))
}

fn spawn_web_service(
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    bind: IpAddr,
    port: u16,
    allow_remote: bool,
) -> Result<u32, String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("cannot locate the impresario executable: {error}"))?;
    let log = log_path(home);
    if let Some(parent) = log.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let mut args: Vec<OsString> = vec![
        "--workspace".into(),
        base.as_os_str().to_os_string(),
        "--config".into(),
        config_path.as_os_str().to_os_string(),
        "--devices-config".into(),
        devices_path.as_os_str().to_os_string(),
        "web".into(),
        "--port".into(),
        port.to_string().into(),
        "--bind".into(),
        bind.to_string().into(),
    ];
    if allow_remote {
        args.push("--allow-remote".into());
    }
    let host = connect_host(&bind);
    let deadline = Instant::now() + Duration::from_secs(12);
    #[cfg(windows)]
    {
        // A plain std `Command` spawn would inherit every inheritable handle
        // of this process, including the caller's stdout/stderr pipes when
        // `web-service start` or `install` itself runs under a pipe. The
        // detached web server would then keep those pipes open after the CLI
        // exits, hanging `.output()`/CI captures indefinitely. Restrict
        // inheritance to the log and null-input handles with a Win32 handle
        // list (PROC_THREAD_ATTRIBUTE_HANDLE_LIST).
        let pid = spawn_windows_detached(&exe, &args, base.is_dir().then_some(base), &log)?;
        loop {
            if health_ok(&host, port) {
                return Ok(pid);
            }
            if !crate::jobs::pid_alive(pid) {
                return Err(format!(
                    "the web console exited before becoming ready; see {}",
                    log.display()
                ));
            }
            if Instant::now() >= deadline {
                let _ = terminate_pid(pid);
                let _ = wait_pid_gone(pid, Duration::from_secs(2));
                return Err(format!(
                    "the web console did not answer on {host}:{port} within 12 s; see {}",
                    log.display()
                ));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    #[cfg(not(windows))]
    {
        use std::process::{Command as ProcessCommand, Stdio};
        let out = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .map_err(|error| format!("cannot open {}: {error}", log.display()))?;
        let err = out
            .try_clone()
            .map_err(|error| format!("cannot duplicate the log handle: {error}"))?;
        let mut command = ProcessCommand::new(&exe);
        command
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::from(out))
            .stderr(Stdio::from(err));
        if base.is_dir() {
            command.current_dir(base);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            // SAFETY: setsid() is async-signal-safe and only detaches the child
            // from the controlling terminal; no allocation happens after fork.
            unsafe {
                command.pre_exec(|| {
                    if libc::setsid() < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
        let mut child = command
            .spawn()
            .map_err(|error| format!("cannot start the web console: {error}"))?;
        let pid = child.id();
        loop {
            if health_ok(&host, port) {
                return Ok(pid);
            }
            if let Ok(Some(status)) = child.try_wait() {
                return Err(format!(
                    "the web console exited before becoming ready ({status}); see {}",
                    log.display()
                ));
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "the web console did not answer on {host}:{port} within 12 s; see {}",
                    log.display()
                ));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(windows)]
fn wide_zero_terminated(value: &std::ffi::OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt as _;
    value.encode_wide().chain(std::iter::once(0)).collect()
}

#[cfg(any(windows, test))]
fn quote_windows_arg_wide(arg: &std::ffi::OsStr, out: &mut Vec<u16>) {
    #[cfg(windows)]
    let units: Vec<u16> = {
        use std::os::windows::ffi::OsStrExt as _;
        arg.encode_wide().collect()
    };
    #[cfg(not(windows))]
    let units: Vec<u16> = arg.to_string_lossy().encode_utf16().collect();
    let space = u16::from(b' ');
    let tab = u16::from(b'\t');
    let quote = u16::from(b'"');
    let backslash = u16::from(b'\\');
    let needs_quotes = units.is_empty()
        || units
            .iter()
            .any(|&unit| unit == space || unit == tab || unit == quote);
    if !needs_quotes {
        out.extend_from_slice(&units);
        return;
    }
    out.push(quote);
    let mut backslashes = 0usize;
    for &unit in &units {
        if unit == backslash {
            backslashes += 1;
        } else if unit == quote {
            out.extend(std::iter::repeat_n(backslash, backslashes * 2 + 1));
            backslashes = 0;
            out.push(unit);
        } else {
            out.extend(std::iter::repeat_n(backslash, backslashes));
            backslashes = 0;
            out.push(unit);
        }
    }
    out.extend(std::iter::repeat_n(backslash, backslashes * 2));
    out.push(quote);
}

#[cfg(any(windows, test))]
fn build_windows_command_line(exe: &Path, args: &[OsString]) -> Vec<u16> {
    let mut line = Vec::new();
    quote_windows_arg_wide(exe.as_os_str(), &mut line);
    for arg in args {
        line.push(u16::from(b' '));
        quote_windows_arg_wide(arg.as_os_str(), &mut line);
    }
    line.push(0);
    line
}

#[cfg(windows)]
fn spawn_windows_detached(
    exe: &Path,
    args: &[OsString],
    current_dir: Option<&Path>,
    log: &Path,
) -> Result<u32, String> {
    use std::os::windows::io::AsRawHandle as _;
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT,
    };
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, DeleteProcThreadAttributeList, InitializeProcThreadAttributeList,
        UpdateProcThreadAttribute, CREATE_NO_WINDOW, EXTENDED_STARTUPINFO_PRESENT,
        PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, STARTF_USESTDHANDLES,
        STARTUPINFOEXW,
    };

    let out = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .map_err(|error| format!("cannot open {}: {error}", log.display()))?;
    let null_in = fs::OpenOptions::new()
        .read(true)
        .open(r"\\.\NUL")
        .or_else(|_| fs::OpenOptions::new().read(true).open("NUL"))
        .map_err(|error| format!("cannot open the null input device: {error}"))?;
    let out_handle: HANDLE = out.as_raw_handle();
    let in_handle: HANDLE = null_in.as_raw_handle();
    for handle in [out_handle, in_handle] {
        // SAFETY: both handles are live and owned by the File values above.
        let ok = unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
        if ok == 0 {
            let code = unsafe { GetLastError() };
            return Err(format!(
                "cannot mark a web console handle inheritable (Windows error {code})"
            ));
        }
    }

    // Only the log and null-input handles may cross into the detached child.
    let handles: Vec<HANDLE> = vec![out_handle, in_handle];
    let mut size = 0usize;
    // SAFETY: a null list with count 1 asks Windows for the required size.
    let _ = unsafe { InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut size) };
    if size == 0 {
        let code = unsafe { GetLastError() };
        return Err(format!(
            "cannot size the web console handle list (Windows error {code})"
        ));
    }
    let words = size.div_ceil(std::mem::size_of::<usize>()).max(1);
    let mut storage: Vec<usize> = vec![0; words];
    let attribute_list = storage.as_mut_ptr().cast::<core::ffi::c_void>();
    // SAFETY: `storage` is pointer-aligned and at least `size` bytes long.
    let initialized = unsafe { InitializeProcThreadAttributeList(attribute_list, 1, 0, &mut size) };
    if initialized == 0 {
        let code = unsafe { GetLastError() };
        return Err(format!(
            "cannot initialize the web console handle list (Windows error {code})"
        ));
    }
    // SAFETY: `attribute_list` is initialized; `handles` stays alive through
    // CreateProcessW because UpdateProcThreadAttribute keeps the pointer.
    let updated = unsafe {
        UpdateProcThreadAttribute(
            attribute_list,
            0,
            PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
            handles.as_ptr().cast(),
            handles.len() * std::mem::size_of::<HANDLE>(),
            std::ptr::null_mut(),
            std::ptr::null(),
        )
    };
    if updated == 0 {
        let code = unsafe { GetLastError() };
        unsafe { DeleteProcThreadAttributeList(attribute_list) };
        return Err(format!(
            "cannot restrict web console handle inheritance (Windows error {code})"
        ));
    }
    let mut command_line = build_windows_command_line(exe, args);
    let exe_wide = wide_zero_terminated(exe.as_os_str());
    let current_dir_wide = current_dir.map(|dir| wide_zero_terminated(dir.as_os_str()));
    let mut startup: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
    startup.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.StartupInfo.hStdInput = in_handle;
    startup.StartupInfo.hStdOutput = out_handle;
    startup.StartupInfo.hStdError = out_handle;
    startup.lpAttributeList = attribute_list;
    let mut process: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: all pointers reference live, NUL-terminated UTF-16 buffers or a
    // valid initialized attribute list for the duration of the call.
    let created = unsafe {
        CreateProcessW(
            exe_wide.as_ptr(),
            command_line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
            CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT,
            std::ptr::null(),
            current_dir_wide
                .as_ref()
                .map_or(std::ptr::null(), |dir| dir.as_ptr()),
            &startup.StartupInfo,
            &mut process,
        )
    };
    let error = (created == 0).then(|| unsafe { GetLastError() });
    unsafe { DeleteProcThreadAttributeList(attribute_list) };
    if let Some(code) = error {
        return Err(format!(
            "cannot start the web console (Windows error {code})"
        ));
    }
    let pid = process.dwProcessId;
    // SAFETY: on success both handles are owned by us and no longer needed.
    unsafe {
        let _ = CloseHandle(process.hThread);
        let _ = CloseHandle(process.hProcess);
    }
    Ok(pid)
}

/// Start the detached service, or return the healthy running one.
pub fn start_service(
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    args: &StartWebServiceArgs,
) -> Result<StartOutcome, String> {
    let bind: IpAddr = args
        .bind
        .parse()
        .map_err(|error| format!("invalid bind address '{}': {error}", args.bind))?;
    let loopback = bind.is_loopback();
    if !loopback && !args.allow_remote {
        return Err(format!(
            "{} is not a loopback address; pass --allow-remote to serve on a trusted network",
            bind
        ));
    }
    if let Some(state) = read_state(home) {
        if state_running(&state) {
            return Ok(StartOutcome {
                message: format!("web console already running at {}", state.url),
                state: Some(state),
                already_running: true,
            });
        }
        remove_state(home);
        log_line(home, "cleared stale web service state");
    }
    let port = choose_port(bind, args.port)?;
    log_line(
        home,
        &format!(
            "starting web console on {}:{} (workspace {})",
            bind,
            port,
            base.display()
        ),
    );
    let pid = spawn_web_service(
        home,
        base,
        config_path,
        devices_path,
        bind,
        port,
        args.allow_remote,
    )?;
    let state = WebServiceState {
        pid,
        port,
        bind: bind.to_string(),
        url: service_url(&bind.to_string(), port),
        workspace: base.display().to_string(),
        started_at: now_rfc3339(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    write_state(home, &state)?;
    log_line(
        home,
        &format!("web console started (pid {pid}) at {}", state.url),
    );
    Ok(StartOutcome {
        message: format!("web console started at {}", state.url),
        state: Some(state),
        already_running: false,
    })
}

/// Outcome of a stop request.
pub enum Stopped {
    Stopped(WebServiceState),
    NotRunning,
}

fn terminate_pid(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, TerminateProcess, PROCESS_TERMINATE,
        };
        // SAFETY: the handle is checked and closed; no pointers outlive the
        // call and the pid comes from our own service state file.
        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if handle.is_null() {
                return Err(format!("cannot open process {pid}"));
            }
            let ok = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
            if ok == 0 {
                return Err(format!("cannot terminate process {pid}"));
            }
        }
        Ok(())
    }
    #[cfg(unix)]
    {
        // SAFETY: kill() with a valid signal number is safe.
        let rc = unsafe { libc::kill(pid as i32, libc::SIGTERM) };
        if rc == 0 {
            Ok(())
        } else {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::NotFound {
                Ok(())
            } else {
                Err(format!("cannot terminate process {pid}: {error}"))
            }
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = pid;
        Err("stopping a process is not supported on this platform".to_string())
    }
}

fn wait_pid_gone(pid: u32, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if !crate::jobs::pid_alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    !crate::jobs::pid_alive(pid)
}

/// Stop the recorded service and remove its state file.
pub fn stop_service(home: &Home) -> Result<Stopped, String> {
    let Some(state) = read_state(home) else {
        return Ok(Stopped::NotRunning);
    };
    if !crate::jobs::pid_alive(state.pid) {
        remove_state(home);
        return Ok(Stopped::NotRunning);
    }
    if let Err(error) = terminate_pid(state.pid) {
        if crate::jobs::pid_alive(state.pid) {
            return Err(error);
        }
    }
    if !wait_pid_gone(state.pid, Duration::from_secs(5)) {
        #[cfg(unix)]
        {
            // SAFETY: force-stop a service that ignored SIGTERM.
            let _ = unsafe { libc::kill(state.pid as i32, libc::SIGKILL) };
            let _ = wait_pid_gone(state.pid, Duration::from_secs(2));
        }
    }
    remove_state(home);
    log_line(home, &format!("web console stopped (pid {})", state.pid));
    Ok(Stopped::Stopped(state))
}

fn status_command(home: &Home, json: bool) -> Result<(), String> {
    let state = read_state(home);
    let running = state.as_ref().is_some_and(state_running);
    let autostart = autostart_installed();
    if json {
        let payload = json!({
            "running": running,
            "state": state,
            "autostart": {
                "installed": autostart.0,
                "path": autostart.1.as_ref().map(|path| path.display().to_string()),
            },
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload)
                .map_err(|error| format!("cannot encode JSON: {error}"))?
        );
        return Ok(());
    }
    match state {
        Some(state) => {
            println!(
                "web console: {}",
                if running { "running" } else { "stopped" }
            );
            println!("  url         {}", state.url);
            println!("  pid         {}", state.pid);
            println!("  workspace   {}", state.workspace);
            println!("  started     {}", state.started_at);
            println!("  version     {}", state.version);
        }
        None => println!("web console: not running"),
    }
    match autostart {
        (true, Some(path)) => println!("logon autostart: enabled ({})", path.display()),
        _ => println!("logon autostart: disabled"),
    }
    Ok(())
}

fn logs_command(home: &Home, lines: usize) -> Result<(), String> {
    let path = log_path(home);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(());
        }
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    let all: Vec<&str> = text.lines().collect();
    let start = all.len().saturating_sub(lines);
    for line in all.iter().skip(start) {
        println!("{line}");
    }
    Ok(())
}

fn open_command(
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
) -> Result<(), String> {
    if let Some(state) = read_state(home) {
        if state_running(&state) {
            return crate::web::open_url(&state.url);
        }
        remove_state(home);
    }
    // A desktop/taskbar launcher must always work: if the background service
    // is not running yet, start it on the preferred port and open the console.
    let start = StartWebServiceArgs::default();
    let outcome = start_service(home, base, config_path, devices_path, &start)?;
    let state = outcome
        .state
        .ok_or_else(|| "the web console did not report a listening URL".to_string())?;
    crate::web::open_url(&state.url)
}

fn autostart_command(
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    command: &AutostartCommand,
) -> Result<(), String> {
    match command {
        AutostartCommand::Enable(start) => {
            let path = install_autostart(home, base, config_path, devices_path, start)?;
            println!("installed web-service logon autostart: {}", path.display());
            Ok(())
        }
        AutostartCommand::Disable => {
            let removed = disable_autostart()?;
            if removed.is_empty() {
                println!("no web-service logon autostart hook found");
            } else {
                for path in removed {
                    println!("removed web-service logon autostart: {}", path.display());
                }
            }
            Ok(())
        }
        AutostartCommand::Status { json } => {
            let (installed, path) = autostart_installed();
            if *json {
                let payload = json!({
                    "installed": installed,
                    "path": path.as_ref().map(|path| path.display().to_string()),
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload)
                        .map_err(|error| format!("cannot encode JSON: {error}"))?
                );
            } else if installed {
                println!(
                    "web-service logon autostart: enabled{}",
                    path.map(|path| format!(" ({})", path.display()))
                        .unwrap_or_default()
                );
            } else {
                println!("web-service logon autostart: disabled");
            }
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// Per-user logon autostart (explicit consent only)
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn autostart_primary_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup")
            .join("impresario-web-service.cmd"),
    )
}

#[cfg(target_os = "macos")]
fn autostart_primary_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("LaunchAgents")
            .join("com.impresario.web.plist"),
    )
}

#[cfg(all(unix, not(target_os = "macos")))]
fn linux_config_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn linux_systemd_available() -> bool {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .is_some_and(|runtime| runtime.join("systemd").is_dir())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn linux_web_unit_path(config: &Path) -> PathBuf {
    config
        .join("systemd")
        .join("user")
        .join("impresario-web.service")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn linux_web_wants_path(config: &Path) -> PathBuf {
    config
        .join("systemd")
        .join("user")
        .join("default.target.wants")
        .join("impresario-web.service")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn linux_web_desktop_path(config: &Path) -> PathBuf {
    config.join("autostart").join("impresario-web.desktop")
}

#[cfg(not(any(windows, unix)))]
fn autostart_primary_path() -> Option<PathBuf> {
    None
}

fn autostart_installed() -> (bool, Option<PathBuf>) {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let Some(config) = linux_config_dir() else {
            return (false, None);
        };
        let candidates = [
            linux_web_unit_path(&config),
            linux_web_desktop_path(&config),
        ];
        for path in &candidates {
            if path.is_file() {
                return (true, Some(path.clone()));
            }
        }
        (false, candidates.into_iter().next())
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        let path = autostart_primary_path();
        let installed = path.as_ref().is_some_and(|path| path.is_file());
        (installed, path)
    }
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn systemd_value(value: &str) -> String {
    let escaped = value
        .replace('%', "%%")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!("\"{escaped}\"")
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn systemd_arg(path: &Path) -> String {
    systemd_value(&path.to_string_lossy())
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn systemd_web_unit_text(
    exe: &Path,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    start: &StartWebServiceArgs,
) -> String {
    let mut extra = String::new();
    if !start.bind.is_empty() {
        extra.push_str(&format!(" --bind {}", systemd_value(&start.bind)));
    }
    if start.allow_remote {
        extra.push_str(" --allow-remote");
    }
    format!(
        "[Unit]\nDescription=impresario web console\nAfter=default.target\n\n[Service]\nType=oneshot\nRemainAfterExit=yes\nExecStart={} --workspace {} --config {} --devices-config {} web-service start --port {}{}\n\n[Install]\nWantedBy=default.target\n",
        systemd_arg(exe),
        systemd_arg(base),
        systemd_arg(config_path),
        systemd_arg(devices_path),
        start.port,
        extra
    )
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn desktop_value(value: &str) -> String {
    let escaped = value
        .replace('%', "%%")
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('`', "\\`")
        .replace('$', "\\$");
    format!("\"{escaped}\"")
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn desktop_arg(path: &Path) -> String {
    desktop_value(&path.to_string_lossy())
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn xdg_web_desktop_text(
    exe: &Path,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    start: &StartWebServiceArgs,
) -> String {
    let mut command = format!(
        "{} --workspace {} --config {} --devices-config {} web-service start --port {}",
        desktop_arg(exe),
        desktop_arg(base),
        desktop_arg(config_path),
        desktop_arg(devices_path),
        start.port
    );
    if !start.bind.is_empty() {
        command.push_str(&format!(" --bind {}", desktop_value(&start.bind)));
    }
    if start.allow_remote {
        command.push_str(" --allow-remote");
    }
    format!(
        "[Desktop Entry]\nType=Application\nName=Impresario web console\nComment=Start the Impresario web console at logon\nExec={command}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(any(target_os = "macos", test))]
fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(any(target_os = "macos", test))]
fn launch_agent_text(
    exe: &Path,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    start: &StartWebServiceArgs,
) -> String {
    let mut args = vec![
        exe.display().to_string(),
        "--workspace".to_string(),
        base.display().to_string(),
        "--config".to_string(),
        config_path.display().to_string(),
        "--devices-config".to_string(),
        devices_path.display().to_string(),
        "web-service".to_string(),
        "start".to_string(),
        "--port".to_string(),
        start.port.to_string(),
    ];
    if !start.bind.is_empty() {
        args.push("--bind".to_string());
        args.push(start.bind.clone());
    }
    if start.allow_remote {
        args.push("--allow-remote".to_string());
    }
    let items = args
        .iter()
        .map(|arg| format!("    <string>{}</string>", xml_escape(arg)))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n  <key>Label</key><string>com.impresario.web</string>\n  <key>ProgramArguments</key><array>\n{items}\n  </array>\n  <key>RunAtLoad</key><true/>\n  <key>KeepAlive</key><false/>\n</dict></plist>\n"
    )
}

#[cfg(any(windows, test))]
fn batch_value(value: &str) -> String {
    format!("\"{}\"", value.replace('%', "%%"))
}

#[cfg(any(windows, test))]
fn batch_arg(path: &Path) -> String {
    batch_value(&path.to_string_lossy())
}

#[cfg(any(windows, test))]
fn windows_web_startup_text(
    exe: &Path,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    start: &StartWebServiceArgs,
    log: &Path,
) -> String {
    let mut command = format!(
        "{} --workspace {} --config {} --devices-config {} web-service start --port {}",
        batch_arg(exe),
        batch_arg(base),
        batch_arg(config_path),
        batch_arg(devices_path),
        start.port
    );
    if !start.bind.is_empty() {
        command.push_str(&format!(" --bind {}", batch_value(&start.bind)));
    }
    if start.allow_remote {
        command.push_str(" --allow-remote");
    }
    format!("@echo off\r\n{command} >> {} 2>&1\r\n", batch_arg(log))
}

fn write_autostart_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn remove_autostart_file(path: &Path) -> Result<bool, String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}

fn install_autostart(
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    start: &StartWebServiceArgs,
) -> Result<PathBuf, String> {
    let exe =
        std::env::current_exe().map_err(|error| format!("cannot locate impresario: {error}"))?;
    install_autostart_for(&exe, home, base, config_path, devices_path, start)
}

/// Install the per-user logon hook for an explicit path (used by `install`).
pub fn enable_autostart_for(
    exe: &Path,
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    start: &StartWebServiceArgs,
) -> Result<PathBuf, String> {
    install_autostart_for(exe, home, base, config_path, devices_path, start)
}

/// Remove every web-service logon autostart hook.
pub fn disable_autostart() -> Result<Vec<PathBuf>, String> {
    uninstall_autostart()
}

fn install_autostart_for(
    exe: &Path,
    home: &Home,
    base: &Path,
    config_path: &Path,
    devices_path: &Path,
    start: &StartWebServiceArgs,
) -> Result<PathBuf, String> {
    // The Windows Startup command redirects to `service/web.log`; create the
    // directory now so logon works even before the first explicit `start`.
    let service_dir = home.service_dir();
    fs::create_dir_all(&service_dir)
        .map_err(|error| format!("cannot create {}: {error}", service_dir.display()))?;
    #[cfg(windows)]
    {
        let path = autostart_primary_path()
            .ok_or_else(|| "cannot determine the per-user Startup folder".to_string())?;
        write_autostart_file(
            &path,
            &windows_web_startup_text(exe, base, config_path, devices_path, start, &log_path(home)),
        )?;
        Ok(path)
    }
    #[cfg(target_os = "macos")]
    {
        let path = autostart_primary_path()
            .ok_or_else(|| "cannot determine the LaunchAgents directory".to_string())?;
        write_autostart_file(
            &path,
            &launch_agent_text(exe, base, config_path, devices_path, start),
        )?;
        Ok(path)
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let config = linux_config_dir()
            .ok_or_else(|| "cannot determine the XDG config directory".to_string())?;
        let unit = linux_web_unit_path(&config);
        let wants = linux_web_wants_path(&config);
        let desktop = linux_web_desktop_path(&config);
        if !linux_systemd_available() {
            remove_autostart_file(&unit)?;
            remove_autostart_file(&wants)?;
            write_autostart_file(
                &desktop,
                &xdg_web_desktop_text(exe, base, config_path, devices_path, start),
            )?;
            return Ok(desktop);
        }
        remove_autostart_file(&desktop)?;
        write_autostart_file(
            &unit,
            &systemd_web_unit_text(exe, base, config_path, devices_path, start),
        )?;
        if let Some(parent) = wants.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        remove_autostart_file(&wants)?;
        let target = std::path::absolute(&unit)
            .map_err(|error| format!("cannot resolve {}: {error}", unit.display()))?;
        std::os::unix::fs::symlink(&target, &wants)
            .map_err(|error| format!("cannot enable {}: {error}", wants.display()))?;
        Ok(unit)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = (exe, home, base, config_path, devices_path, start);
        Err("per-user autostart is not supported on this platform".to_string())
    }
}

fn uninstall_autostart() -> Result<Vec<PathBuf>, String> {
    #[cfg(windows)]
    {
        let Some(path) = autostart_primary_path() else {
            return Ok(Vec::new());
        };
        Ok(if remove_autostart_file(&path)? {
            vec![path]
        } else {
            Vec::new()
        })
    }
    #[cfg(target_os = "macos")]
    {
        let Some(path) = autostart_primary_path() else {
            return Ok(Vec::new());
        };
        Ok(if remove_autostart_file(&path)? {
            vec![path]
        } else {
            Vec::new()
        })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let Some(config) = linux_config_dir() else {
            return Ok(Vec::new());
        };
        let mut removed = Vec::new();
        for path in [
            linux_web_unit_path(&config),
            linux_web_wants_path(&config),
            linux_web_desktop_path(&config),
        ] {
            if remove_autostart_file(&path)? {
                removed.push(path);
            }
        }
        Ok(removed)
    }
    #[cfg(not(any(windows, unix)))]
    {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_start() -> StartWebServiceArgs {
        StartWebServiceArgs {
            port: 55555,
            bind: "127.0.0.1".to_string(),
            allow_remote: false,
            open: false,
        }
    }

    #[test]
    fn windows_command_line_quotes_paths_and_arguments() {
        let line = build_windows_command_line(
            Path::new(r"C:\Program Files\Impresario\impresario.exe"),
            &[
                OsString::from("--workspace"),
                OsString::from(r"C:\Users\A B\work"),
                OsString::from(r"C:\trailing slash\"),
                OsString::from("--allow-remote"),
            ],
        );
        assert_eq!(line.last(), Some(&0));
        let text = String::from_utf16(&line[..line.len() - 1]).expect("utf16 command line");
        assert_eq!(
            text,
            r#""C:\Program Files\Impresario\impresario.exe" --workspace "C:\Users\A B\work" "C:\trailing slash\\" --allow-remote"#
        );
    }

    #[test]
    fn windows_command_line_escapes_embedded_quotes() {
        let mut out = Vec::new();
        quote_windows_arg_wide(std::ffi::OsStr::new("say \"hi\""), &mut out);
        let text = String::from_utf16(&out).expect("utf16 argument");
        assert_eq!(text, r#""say \"hi\"""#);
    }

    #[test]
    fn service_url_normalizes_unspecified_binds() {
        assert_eq!(service_url("127.0.0.1", 55555), "http://127.0.0.1:55555/");
        assert_eq!(service_url("0.0.0.0", 55555), "http://127.0.0.1:55555/");
        assert_eq!(service_url("::", 55555), "http://[::1]:55555/");
        assert_eq!(service_url("::1", 55555), "http://[::1]:55555/");
    }

    #[test]
    fn windows_startup_command_quotes_paths_and_passes_service_flags() {
        let text = windows_web_startup_text(
            Path::new("C:/Program Files/Impresario/impresario.exe"),
            Path::new("C:/Users/A B/work"),
            Path::new("C:/Users/A B/work/impresario.config"),
            Path::new("C:/Users/A B/work/impresario.devices.config"),
            &sample_start(),
            Path::new("C:/Users/A B/.impresario/service/web.log"),
        );
        assert!(text.contains(
            "\"C:/Program Files/Impresario/impresario.exe\" --workspace \"C:/Users/A B/work\""
        ));
        assert!(text.contains("web-service start --port 55555 --bind \"127.0.0.1\""));
        assert!(text.contains(">> \"C:/Users/A B/.impresario/service/web.log\" 2>&1"));
    }

    #[test]
    fn linux_systemd_unit_enables_the_web_service() {
        let text = systemd_web_unit_text(
            Path::new("/opt/Impresario/impresario"),
            Path::new("/work/My Project"),
            Path::new("/work/My Project/impresario.config"),
            Path::new("/work/My Project/impresario.devices.config"),
            &sample_start(),
        );
        assert!(text.contains("ExecStart=\"/opt/Impresario/impresario\""));
        assert!(text.contains("--workspace \"/work/My Project\""));
        assert!(text.contains("web-service start --port 55555 --bind \"127.0.0.1\""));
        assert!(text.contains("WantedBy=default.target"));
    }

    #[test]
    fn linux_xdg_entry_enables_the_web_service() {
        let text = xdg_web_desktop_text(
            Path::new("/opt/Impresario/impresario"),
            Path::new("/work/My Project"),
            Path::new("/work/My Project/impresario.config"),
            Path::new("/work/My Project/impresario.devices.config"),
            &sample_start(),
        );
        assert!(text.contains("Type=Application"));
        assert!(text.contains("web-service start --port 55555"));
        assert!(text.contains("X-GNOME-Autostart-enabled=true"));
    }

    #[test]
    fn macos_launch_agent_escapes_paths_and_keeps_run_at_load() {
        let text = launch_agent_text(
            Path::new("/opt/Impresario & Co/impresario"),
            Path::new("/work/A <B>"),
            Path::new("/work/A <B>/impresario.config"),
            Path::new("/work/A <B>/impresario.devices.config"),
            &sample_start(),
        );
        assert!(text.contains("<string>com.impresario.web</string>"));
        assert!(text.contains("&amp; Co"));
        assert!(text.contains("A &lt;B&gt;"));
        assert!(text.contains("<key>RunAtLoad</key><true/>"));
    }

    #[test]
    fn state_round_trips_under_the_home() {
        let dir = std::env::temp_dir().join(format!(
            "impresario-web-state-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or(0)
        ));
        let home = Home::at(&dir);
        let state = WebServiceState {
            pid: 1234,
            port: 55555,
            bind: "127.0.0.1".to_string(),
            url: "http://127.0.0.1:55555/".to_string(),
            workspace: "C:/work".to_string(),
            started_at: "2026-12-25T00:00:00Z".to_string(),
            version: "1.0.0".to_string(),
        };
        write_state(&home, &state).expect("write state");
        assert_eq!(read_state(&home), Some(state));
        let _ = fs::remove_dir_all(&dir);
    }
}
