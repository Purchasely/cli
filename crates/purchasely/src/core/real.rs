//! Owner: P5a
use super::{deps::*, exec};
use std::{
    collections::BTreeMap,
    io::{self, Read, Write},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub struct RealHost {
    env: BTreeMap<String, String>,
    warned_tls: AtomicBool,
    /// One agent per process: requests share its connection pool.
    agent: std::sync::OnceLock<ureq::Agent>,
    /// TS `main.ts` `keychain: defaultKeychain()`: the real keychain belongs to the real host only.
    keychain: Option<super::credentials::SecurityKeychain>,
}

impl Default for RealHost {
    fn default() -> Self {
        Self::new(process_env())
    }
}

/// The environment as Node `process.env` gives it: an invalid UTF-8 byte becomes U+FFFD. `std::env::vars`
/// panics on such an entry, with its value in the message.
pub fn process_env() -> BTreeMap<String, String> {
    env_map(std::env::vars_os(), cfg!(windows))
}

/// Windows names are case-insensitive: the keys are upper-cased, and every lookup uses upper case.
fn env_map(
    vars: impl Iterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
    windows: bool,
) -> BTreeMap<String, String> {
    vars.map(|(k, v)| {
        let k = k.to_string_lossy();
        (
            if windows {
                k.to_uppercase()
            } else {
                k.into_owned()
            },
            v.to_string_lossy().into_owned(),
        )
    })
    .collect()
}

impl RealHost {
    pub fn new(env: BTreeMap<String, String>) -> Self {
        Self {
            env,
            warned_tls: AtomicBool::new(false),
            agent: std::sync::OnceLock::new(),
            keychain: super::credentials::default_keychain(if cfg!(target_os = "macos") {
                "darwin"
            } else {
                "linux"
            }),
        }
    }

    fn agent(&self) -> &ureq::Agent {
        self.agent.get_or_init(|| {
            let tls = super::tls::config(&self.env, |s| {
                if !self.warned_tls.swap(true, Ordering::Relaxed) {
                    let _ = writeln!(io::stderr(), "{s}");
                }
            });
            ureq::Agent::config_builder()
                // Node `fetch` read no proxy variable: ureq would read ALL_PROXY, HTTPS_PROXY, HTTP_PROXY.
                .proxy(None)
                .http_status_as_error(false)
                .tls_config(tls)
                .build()
                .new_agent()
        })
    }

    fn write_stdout(&self, value: &str) {
        if let Err(error) = io::stdout().write_all(value.as_bytes())
            && stdout_error_is_fatal(&error)
        {
            let _ = writeln!(io::stderr(), "{error}");
            std::process::exit(1);
        }
    }
}

/// The terminal echo of stdin: turned off for a secret, and put back afterwards.
#[cfg(unix)]
mod echo {
    pub type Saved = libc::termios;

    pub fn off() -> Option<Saved> {
        let mut old = std::mem::MaybeUninit::<libc::termios>::uninit();
        // SAFETY: tcgetattr fills `old`, which is read only when the call succeeds.
        if unsafe { libc::tcgetattr(libc::STDIN_FILENO, old.as_mut_ptr()) } != 0 {
            return None;
        }
        let old = unsafe { old.assume_init() };
        let mut new = old;
        new.c_lflag &= !libc::ECHO;
        unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSAFLUSH, &new) };
        Some(old)
    }

    pub fn restore(old: Saved) {
        unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSAFLUSH, &old) };
    }
}

#[cfg(windows)]
mod echo {
    use windows_sys::Win32::System::Console::{
        ENABLE_ECHO_INPUT, GetConsoleMode, GetStdHandle, STD_INPUT_HANDLE, SetConsoleMode,
    };
    pub type Saved = u32;

    /// `None`: the echo is still on. Stdin is not a console (a pipe, an MSYS or Cygwin pty), or the
    /// console refused the new mode.
    pub fn off() -> Option<Saved> {
        // SAFETY: the handle is the process stdin; a non-console stdin fails GetConsoleMode and is left alone.
        unsafe {
            let handle = GetStdHandle(STD_INPUT_HANDLE);
            let mut mode = 0;
            if GetConsoleMode(handle, &mut mode) == 0 {
                return None;
            }
            (SetConsoleMode(handle, mode & !ENABLE_ECHO_INPUT) != 0).then_some(mode)
        }
    }

    pub fn restore(mode: Saved) {
        unsafe { SetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), mode) };
    }
}

/// Is the process with this id running? A process of another user counts as running.
#[cfg(unix)]
fn process_alive(pid: u32) -> bool {
    // SAFETY: signal 0 only checks that the process exists.
    unsafe {
        libc::kill(pid as i32, 0) == 0
            || io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }
}

#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, ERROR_ACCESS_DENIED, WAIT_TIMEOUT},
        System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    };
    // SAFETY: the handle is closed here. A zero wait only asks whether the process has ended: an exit
    // code can equal STILL_ACTIVE (259).
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if handle == 0 {
            return io::Error::last_os_error().raw_os_error() == Some(ERROR_ACCESS_DENIED as i32);
        }
        let running = WaitForSingleObject(handle, 0) == WAIT_TIMEOUT;
        CloseHandle(handle);
        running
    }
}

/// TS `main()`: EPIPE on stdout (`reference | head`) is ignored; any other stdout error is fatal.
fn stdout_error_is_fatal(error: &io::Error) -> bool {
    error.kind() != io::ErrorKind::BrokenPipe
}

impl Host for RealHost {
    fn fetch(&self, req: Request) -> Result<Response, NetError> {
        let agent = self.agent();
        let mut request = ureq::http::Request::builder()
            .method(req.method.as_str())
            .uri(req.url.as_str());
        for (name, value) in req.headers {
            request = request.header(name, value);
        }
        let request = request
            .body(req.body.unwrap_or_default())
            .map_err(|e| NetError {
                message: e.to_string(),
                ..NetError::default()
            })?;
        let request = agent
            .configure_request(request)
            .max_redirects(if req.refuse_redirect { 0 } else { 20 })
            .timeout_global(Some(Duration::from_millis(req.timeout_ms)))
            .build();
        let response = agent.run(request).map_err(net_error)?;
        let (parts, body) = response.into_parts();
        let headers = parts
            .headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();
        let mut bytes = Vec::new();
        body.into_reader()
            .read_to_end(&mut bytes)
            .map_err(|e| NetError {
                timed_out: e.kind() == io::ErrorKind::TimedOut,
                code: io_code(&e),
                message: e.to_string(),
            })?;
        Ok(Response {
            status: parts.status.as_u16(),
            headers,
            body: bytes,
        })
    }

    fn exec(&self, file: &str, args: &[String], opts: ExecOpts) -> Result<ExecResult, ExecError> {
        exec::run(file, args, opts)
    }

    fn prompt(&self, question: &str, hidden: bool) -> String {
        // The echo goes off before the question shows, so no typed key is ever echoed.
        let echo = hidden.then(echo::off).flatten();
        if cfg!(windows) && hidden && echo.is_none() {
            let _ = writeln!(
                io::stderr(),
                "This terminal cannot hide what you type. Pipe the key on stdin instead."
            );
            return String::new();
        }
        let _ = io::stderr().write_all(question.as_bytes());
        let _ = io::stderr().flush();
        let mut answer = String::new();
        let _ = io::stdin().read_line(&mut answer);
        if let Some(echo) = echo {
            echo::restore(echo);
            let _ = writeln!(io::stderr());
        }
        answer.trim_end_matches(['\r', '\n']).to_owned()
    }

    fn read_stdin(&self) -> String {
        let mut value = String::new();
        let _ = io::stdin().read_to_string(&mut value);
        value
    }
    fn now(&self) -> i64 {
        self.wall_now()
    }
    fn wall_now(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(i64::MAX as u128) as i64
    }
    fn pid_alive(&self, pid: u32) -> bool {
        pid != 0 && process_alive(pid)
    }
    fn sleep(&self, ms: i64) {
        if ms > 0 {
            std::thread::sleep(Duration::from_millis(ms as u64));
        }
    }
    fn stdout(&self, s: &str) {
        self.write_stdout(s);
    }
    fn stderr(&self, s: &str) {
        let _ = io::stderr().write_all(s.as_bytes());
    }
    fn keychain(&self) -> Option<&dyn Keychain> {
        self.keychain.as_ref().map(|k| k as &dyn Keychain)
    }
    fn io(&self) -> Option<&dyn Io> {
        None
    }
}

fn net_error(error: ureq::Error) -> NetError {
    NetError {
        timed_out: matches!(error, ureq::Error::Timeout(_)),
        code: match &error {
            ureq::Error::HostNotFound => Some("ENOTFOUND".into()),
            ureq::Error::Io(e) => io_code(e),
            _ => None,
        },
        message: error.to_string(),
    }
}

/// The Node `cause.code` of a socket error.
fn io_code(e: &io::Error) -> Option<String> {
    let code = match e.kind() {
        io::ErrorKind::ConnectionRefused => "ECONNREFUSED",
        io::ErrorKind::ConnectionReset => "ECONNRESET",
        _ => return None,
    };
    Some(code.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};

    /// main.test.ts "ignores EPIPE on stdout": EPIPE is ignored, EIO is still fatal. The binary test
    /// `reference_closed_stdout_exits_quietly` runs the EPIPE case end to end.
    #[cfg(unix)]
    #[test]
    fn epipe_on_stdout_is_ignored_and_another_error_is_fatal() {
        assert!(!stdout_error_is_fatal(&io::Error::from_raw_os_error(
            libc::EPIPE
        )));
        assert!(stdout_error_is_fatal(&io::Error::from_raw_os_error(
            libc::EIO
        )));
    }
    /// update.test.ts "detach > a blocked child does not delay the parent's exit".
    #[cfg(unix)]
    #[test]
    fn a_detached_child_that_blocks_does_not_delay_the_caller() {
        let start = std::time::Instant::now();
        let result = RealHost::default().exec(
            "sh",
            &["-c".into(), "sleep 20".into()],
            ExecOpts {
                timeout_ms: 0,
                detach: true,
                ..ExecOpts::default()
            },
        );
        assert_eq!(
            result,
            Ok(ExecResult {
                code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })
        );
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
    }
    /// Windows names are case-insensitive: `xdg_config_home` is XDG_CONFIG_HOME there, not on unix.
    #[test]
    fn windows_env_keys_are_upper_case() {
        let vars = || {
            [("xdg_config_home", "/x"), ("Path", "/p")]
                .map(|(k, v)| (k.into(), v.into()))
                .into_iter()
        };
        let windows = env_map(vars(), true);
        assert_eq!(
            windows.get("XDG_CONFIG_HOME").map(String::as_str),
            Some("/x")
        );
        assert_eq!(windows.get("PATH").map(String::as_str), Some("/p"));
        let unix = env_map(vars(), false);
        assert_eq!(unix.get("xdg_config_home").map(String::as_str), Some("/x"));
        assert_eq!(unix.get("XDG_CONFIG_HOME"), None);
    }

    #[test]
    fn net_error_carries_the_node_cause_code() {
        assert_eq!(
            net_error(ureq::Error::HostNotFound).code.as_deref(),
            Some("ENOTFOUND")
        );
        let refused = io::Error::from(io::ErrorKind::ConnectionRefused);
        assert_eq!(
            net_error(ureq::Error::Io(refused)).code.as_deref(),
            Some("ECONNREFUSED")
        );
        assert_eq!(net_error(ureq::Error::ConnectionFailed).code, None);
    }

    fn server(response: Vec<u8>, delay: Duration) -> String {
        server_requests(response, delay, 1)
    }

    fn server_requests(response: Vec<u8>, delay: Duration, requests: usize) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for _ in 0..requests {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = [0; 4096];
                let _ = stream.read(&mut request);
                thread::sleep(delay);
                let _ = stream.write_all(&response);
            }
        });
        format!("http://{addr}")
    }

    fn request(url: String) -> Request {
        Request {
            method: "GET".into(),
            url,
            ..Request::default()
        }
    }

    /// Node `fetch` ignored proxy variables: a proxy in the environment must not reroute or break requests.
    #[test]
    fn proxy_variables_change_nothing() {
        let names = [
            "ALL_PROXY",
            "HTTPS_PROXY",
            "HTTP_PROXY",
            "all_proxy",
            "https_proxy",
            "http_proxy",
        ];
        // SAFETY: a test-only write; the other tests of this crate do not read these variables.
        unsafe {
            for name in names {
                std::env::set_var(name, "http://127.0.0.1:9");
            }
        }
        let url = server(
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec(),
            Duration::ZERO,
        );
        let result = RealHost::default().fetch(request(url));
        unsafe {
            for name in names {
                std::env::remove_var(name);
            }
        }
        assert_eq!(result.unwrap().body, b"ok");
    }
    /// One agent per process: a second request reuses the agent (and its connection pool).
    #[test]
    fn one_agent_per_host() {
        let host = RealHost::default();
        let first: *const ureq::Agent = host.agent();
        assert!(std::ptr::eq(first, host.agent()));
        assert!(host.agent().config().proxy().is_none());
    }
    #[test]
    fn status_and_headers_are_preserved() {
        let url = server(b"HTTP/1.1 201 Created\r\nX-Trace: abc\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec(), Duration::ZERO);
        let result = RealHost::default().fetch(request(url)).unwrap();
        assert_eq!(result.status, 201);
        assert!(
            result
                .headers
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case("x-trace") && v == "abc")
        );
        assert_eq!(result.body, b"ok");
    }

    #[test]
    fn gzip_body_is_decoded() {
        let payload = b"hello";
        let body = [
            0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x03, 0xcb, 0x48, 0xcd, 0xc9,
            0xc9, 0x07, 0x00, 0x86, 0xa6, 0x10, 0x36, 0x05, 0x00, 0x00, 0x00,
        ];
        let mut response = format!("HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes();
        response.extend(body);
        let result = RealHost::default()
            .fetch(request(server(response, Duration::ZERO)))
            .unwrap();
        assert_eq!(result.body, payload);
    }

    #[test]
    fn redirects_are_followed_unless_refused() {
        let target = server(
            b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\ndone".to_vec(),
            Duration::ZERO,
        );
        let mut response = format!("HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").into_bytes();
        let source = server_requests(std::mem::take(&mut response), Duration::ZERO, 2);
        assert_eq!(
            RealHost::default()
                .fetch(request(source.clone()))
                .unwrap()
                .body,
            b"done"
        );
        let result = RealHost::default()
            .fetch(Request {
                refuse_redirect: true,
                ..request(source)
            })
            .unwrap();
        assert_eq!(result.status, 302);
    }

    #[test]
    fn timeout_covers_body_read() {
        let url = server(
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_vec(),
            Duration::from_millis(150),
        );
        let err = RealHost::default()
            .fetch(Request {
                timeout_ms: 20,
                ..request(url)
            })
            .unwrap_err();
        assert!(err.timed_out, "{err:?}");
    }

    #[test]
    fn exec_maps_missing_program_and_spawn_error() {
        assert_eq!(
            RealHost::default().exec("/missing/purchasely-test", &[], ExecOpts::default()),
            Err(ExecError::NotFound)
        );
        #[cfg(unix)]
        assert!(matches!(
            RealHost::default().exec("/", &[], ExecOpts::default()),
            Err(ExecError::Other(_))
        ));
    }

    #[test]
    fn exec_kills_child_after_termination_grace() {
        #[cfg(unix)]
        {
            let result = RealHost::default()
                .exec(
                    "sh",
                    &["-c".into(), "trap '' TERM; while :; do :; done".into()],
                    ExecOpts {
                        timeout_ms: 20,
                        ..ExecOpts::default()
                    },
                )
                .unwrap();
            assert!(result.timed_out);
        }
    }

    #[test]
    fn exec_rejects_output_above_limit() {
        #[cfg(unix)]
        assert!(matches!(
            RealHost::default().exec(
                "sh",
                &["-c".into(), "head -c 268435457 /dev/zero".into()],
                ExecOpts::default()
            ),
            Err(ExecError::Other(_))
        ));
    }

    /// Run by the `windows-check` CI job: a hidden prompt without a console (here a pipe, as under an
    /// MSYS pty) reads nothing and says to pipe the key, so the key is never shown.
    #[cfg(windows)]
    #[test]
    fn windows_hidden_prompt_without_a_console_reads_nothing() {
        use std::process::{Command, Stdio};
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "core::real::tests::hidden_prompt_child",
                "--nocapture",
            ])
            .env("HIDDEN_PROMPT_CHILD", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"pk_secret\n")
            .unwrap();
        let out = child.wait_with_output().unwrap();
        let (stdout, stderr) = (
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
        );
        assert!(out.status.success(), "{stdout}{stderr}");
        assert!(stdout.contains("answer=[]"), "{stdout}");
        assert!(!stdout.contains("pk_secret") && !stderr.contains("pk_secret"));
        assert!(stderr.contains("Pipe the key on stdin"), "{stderr}");
        assert!(
            !stderr.contains("Key: "),
            "no prompt before the echo is off: {stderr}"
        );
    }

    #[cfg(windows)]
    #[test]
    fn hidden_prompt_child() {
        if std::env::var_os("HIDDEN_PROMPT_CHILD").is_none() {
            return;
        }
        let answer = RealHost::new(BTreeMap::new()).prompt("Key: ", true);
        println!("answer=[{answer}]");
    }

    /// Run by the `windows-check` CI job: a process that ended with code 259 (STILL_ACTIVE) is dead,
    /// even while a handle keeps its process object.
    #[cfg(windows)]
    #[test]
    fn windows_a_process_that_exited_with_259_is_not_alive() {
        let host = RealHost::new(BTreeMap::new());
        assert!(host.pid_alive(std::process::id()));
        let mut child = std::process::Command::new("cmd")
            .args(["/c", "exit 259"])
            .spawn()
            .unwrap();
        assert_eq!(child.wait().unwrap().code(), Some(259));
        assert!(
            !host.pid_alive(child.id()),
            "the child handle is still open"
        );
        drop(child);
    }
}
