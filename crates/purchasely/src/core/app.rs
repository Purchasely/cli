//! The app of a command: flag, `PURCHASELY_APP`, `.purchasely.json`, the saved default, then the first app.
use super::{
    config::Config,
    errors::CliError,
    json::{self, Value},
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    pub id: String,
    /// `flag`, `env`, `file`, `config` or `first`.
    pub source: &'static str,
}

/// How much of the order a command may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// A read: all five levels.
    Read,
    /// A read with `--dry-run`: levels 1-4 only, because a dry run sends nothing.
    DryRun,
    /// A write: levels 1-4 only, so it never lands on an app that nobody named.
    Write,
}

/// The string `key` of a JSON object.
pub fn member(v: &Value, key: &str) -> Option<String> {
    match v {
        Value::Object(items) => items.iter().find(|(k, _)| k == key)?.1.as_str(),
        _ => None,
    }
}

/// Where the search for `.purchasely.json` starts: `PWD`, else the current directory of the process.
fn start_dir(
    env: &BTreeMap<String, String>,
    cwd: Option<std::path::PathBuf>,
) -> Option<std::path::PathBuf> {
    match env.get("PWD").filter(|v| !v.is_empty()) {
        Some(pwd) => Some(pwd.into()),
        None => cwd,
    }
}

/// Levels 1 to 4. No request.
pub fn saved_app(
    env: &BTreeMap<String, String>,
    cfg: &Config,
    flag: Option<&str>,
    env_name: &str,
) -> Option<Resolved> {
    let found = |id: String, source| Some(Resolved { id, source });
    if let Some(flag) = flag {
        return found(flag.to_owned(), "flag");
    }
    if let Some(id) = env.get("PURCHASELY_APP").filter(|v| !v.is_empty()) {
        return found(id.clone(), "env");
    }
    let start = start_dir(env, std::env::current_dir().ok());
    let mut dir = start.as_deref();
    while let Some(d) = dir {
        let file = std::fs::read_to_string(d.join(".purchasely.json")).ok();
        if let Some(id) = file
            .and_then(|t| json::parse(&t).ok())
            .and_then(|v| member(&v, "app"))
        {
            return found(id, "file");
        }
        dir = d.parent();
    }
    cfg.default_app
        .as_ref()
        .and_then(|v| member(v, env_name))
        .and_then(|id| found(id, "config"))
}

/// `first` runs only for a read with no app at levels 1-4.
pub fn resolve_app(
    env: &BTreeMap<String, String>,
    cfg: &Config,
    flag: Option<&str>,
    env_name: &str,
    mode: Mode,
    first: impl FnOnce() -> Result<Option<String>, CliError>,
) -> Result<Option<Resolved>, CliError> {
    if let Some(saved) = saved_app(env, cfg, flag, env_name) {
        return Ok(Some(saved));
    }
    if mode != Mode::Read {
        return Ok(None);
    }
    Ok(first()?.map(|id| Resolved {
        id,
        source: "first",
    }))
}

/// The URL of a dry run that has no app: the target stays `{application_id}`.
pub fn unresolved_target(url: &str) -> String {
    url.replace("%7Bapplication_id%7D", "{application_id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(env: &str, id: &str) -> Config {
        Config {
            default_app: Some(Value::Object(vec![(
                env.into(),
                Value::from(id.to_owned()),
            )])),
            ..Config::default()
        }
    }
    fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }
    fn dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("app-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn first_app() -> Result<Option<String>, CliError> {
        Ok(Some("app_first".into()))
    }
    fn resolve(e: &BTreeMap<String, String>, c: &Config, flag: Option<&str>) -> Resolved {
        resolve_app(e, c, flag, "prod", Mode::Read, first_app)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn order_flag_env_file_config_first() {
        let d = dir("order");
        std::fs::write(d.join(".purchasely.json"), r#"{"app":"app_file"}"#).unwrap();
        let pwd = d.to_string_lossy().into_owned();
        let c = cfg("prod", "app_config");
        let all = env(&[("PURCHASELY_APP", "app_env"), ("PWD", &pwd)]);
        let got = |r: Resolved| (r.id, r.source);
        assert_eq!(
            got(resolve(&all, &c, Some("app_flag"))),
            ("app_flag".into(), "flag")
        );
        assert_eq!(got(resolve(&all, &c, None)), ("app_env".into(), "env"));
        let no_env = env(&[("PWD", &pwd)]);
        assert_eq!(got(resolve(&no_env, &c, None)), ("app_file".into(), "file"));
        let nowhere = env(&[("PWD", "/nonexistent-purchasely-dir")]);
        assert_eq!(
            got(resolve(&nowhere, &c, None)),
            ("app_config".into(), "config")
        );
        assert_eq!(
            got(resolve(&nowhere, &cfg("staging", "app_stg"), None)),
            ("app_first".into(), "first")
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn file_found_in_parent_dir() {
        let d = dir("parent");
        std::fs::write(d.join(".purchasely.json"), r#"{"app":"app_up"}"#).unwrap();
        let sub = d.join("a/b");
        std::fs::create_dir_all(&sub).unwrap();
        let e = env(&[("PWD", &sub.to_string_lossy())]);
        let r = saved_app(&e, &Config::default(), None, "prod").unwrap();
        assert_eq!((r.id.as_str(), r.source), ("app_up", "file"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn file_found_from_the_current_dir_when_pwd_is_unset() {
        let cwd = Some(std::path::PathBuf::from("/work/project"));
        let with_pwd = env(&[("PWD", "/from/shell")]);
        assert_eq!(
            start_dir(&with_pwd, cwd.clone()),
            Some("/from/shell".into())
        );
        assert_eq!(start_dir(&env(&[]), cwd.clone()), cwd);
        assert_eq!(start_dir(&env(&[("PWD", "")]), cwd.clone()), cwd);
        assert_eq!(start_dir(&env(&[]), None), None);
    }

    #[test]
    fn first_app_only_for_reads() {
        let e = env(&[("PWD", "/nonexistent-purchasely-dir")]);
        let c = Config::default();
        let read = resolve_app(&e, &c, None, "prod", Mode::Read, first_app).unwrap();
        assert_eq!(read.map(|r| r.source), Some("first"));
        for mode in [Mode::Write, Mode::DryRun] {
            let got = resolve_app(&e, &c, None, "prod", mode, || {
                panic!("level 5 must not run")
            });
            assert_eq!(got.unwrap(), None);
        }
    }

    #[test]
    fn write_without_saved_app_fails() {
        // The resolver names no app for a write; `build_request` then refuses with "--app is required".
        let got = resolve_app(
            &env(&[("PWD", "/nonexistent-purchasely-dir")]),
            &Config::default(),
            None,
            "prod",
            Mode::Write,
            || panic!("level 5 must not run"),
        );
        assert_eq!(got.unwrap(), None);
        let saved = resolve_app(
            &env(&[("PWD", "/nonexistent-purchasely-dir")]),
            &cfg("prod", "app_c"),
            None,
            "prod",
            Mode::Write,
            || panic!("level 5 must not run"),
        );
        assert_eq!(saved.unwrap().map(|r| r.id), Some("app_c".into()));
    }

    #[test]
    fn dry_run_sends_no_request_and_shows_unresolved_target() {
        let got = resolve_app(
            &env(&[("PWD", "/nonexistent-purchasely-dir")]),
            &Config::default(),
            None,
            "prod",
            Mode::DryRun,
            || panic!("a dry run must not look up the first app"),
        );
        assert_eq!(got.unwrap(), None);
        assert_eq!(
            unresolved_target(
                "https://h/management/v1/applications/%7Bapplication_id%7D/placements"
            ),
            "https://h/management/v1/applications/{application_id}/placements"
        );
    }
}

/// A runtime on a host that records its requests. Each applications list answers with one app; a test adds
/// `(url or body part, status, body)` answers, the first match wins.
#[cfg(test)]
pub(crate) mod testkit {
    use crate::core::{deps::*, runtime::Runtime};
    use std::{cell::RefCell, collections::BTreeMap, path::PathBuf, rc::Rc};

    pub type Log = Rc<RefCell<Vec<String>>>;
    pub type Requests = Rc<RefCell<Vec<Request>>>;
    pub type Answer = (&'static str, u16, &'static str);
    thread_local!(static STDERR: RefCell<Vec<String>> = const { RefCell::new(vec![]) });
    /// What the host wrote to stderr on this test thread since the last call.
    pub fn take_stderr() -> Vec<String> {
        STDERR.with(|e| std::mem::take(&mut *e.borrow_mut()))
    }
    struct Rec {
        urls: Log,
        reqs: Requests,
        out: Log,
        answers: Vec<Answer>,
        /// Each answer that matches is used once, in order; the last one repeats (`runtime_seq`).
        sequence: Option<RefCell<Vec<bool>>>,
        /// The `Retry-After` of every 429 answer.
        retry_after: Option<&'static str>,
        now: std::cell::Cell<i64>,
        keychain: Option<Box<dyn Keychain>>,
    }
    impl Host for Rec {
        fn fetch(&self, r: Request) -> Result<Response, NetError> {
            self.urls.borrow_mut().push(r.url.clone());
            self.reqs.borrow_mut().push(r.clone());
            // A part matches the URL or the body: the MCP calls share one URL.
            let body = String::from_utf8_lossy(r.body.as_deref().unwrap_or_default());
            let matching = |(part, _, _): &&Answer| r.url.contains(part) || body.contains(part);
            let found = match &self.sequence {
                None => self.answers.iter().find(matching),
                Some(used) => {
                    let mut used = used.borrow_mut();
                    let at = (0..self.answers.len())
                        .filter(|i| matching(&&self.answers[*i]))
                        .find(|i| !used[*i])
                        .or_else(|| {
                            (0..self.answers.len()).rfind(|i| matching(&&self.answers[*i]))
                        });
                    at.map(|i| {
                        used[i] = true;
                        &self.answers[i]
                    })
                }
            };
            let (status, body) = match found {
                Some((_, status, body)) => (*status, *body),
                None if r.url.contains("/applications?") || r.url.ends_with("/applications") => (
                    200,
                    r#"{"mobile_applications":[{"id":"app_first","name":"First"}]}"#,
                ),
                None => (200, "{}"),
            };
            // Status 0 is a network failure: nothing answered.
            if status == 0 {
                return Err(NetError {
                    message: "connection refused".into(),
                    timed_out: false,
                    code: Some("ECONNREFUSED".into()),
                });
            }
            let headers = match (status, self.retry_after) {
                (429, Some(v)) => vec![("Retry-After".to_owned(), v.to_owned())],
                _ => vec![],
            };
            Ok(Response {
                status,
                headers,
                body: body.as_bytes().to_vec(),
            })
        }
        fn exec(&self, _: &str, _: &[String], _: ExecOpts) -> Result<ExecResult, ExecError> {
            Ok(ExecResult::default())
        }
        fn prompt(&self, _: &str, _: bool) -> String {
            String::new()
        }
        fn read_stdin(&self) -> String {
            String::new()
        }
        // The limiter waits on this clock: a sleep must move it forward.
        fn now(&self) -> i64 {
            self.now.get()
        }
        fn wall_now(&self) -> i64 {
            self.now.get()
        }
        fn pid_alive(&self, _: u32) -> bool {
            false
        }
        fn sleep(&self, ms: i64) {
            self.now.set(self.now.get() + ms);
        }
        fn stdout(&self, s: &str) {
            self.out.borrow_mut().push(s.to_owned());
        }
        fn stderr(&self, s: &str) {
            STDERR.with(|e| e.borrow_mut().push(s.to_owned()));
        }
        fn keychain(&self) -> Option<&dyn Keychain> {
            self.keychain.as_deref()
        }
        fn io(&self) -> Option<&dyn Io> {
            None
        }
    }
    /// The runtime, the URLs it fetched and what it printed. `config` is the text of `config.json`.
    pub fn runtime(env: &[(&str, &str)], config: Option<&str>) -> (Runtime, Log, Log) {
        let (rt, urls, _, out) = runtime_with(env, config, vec![]);
        (rt, urls, out)
    }
    /// `runtime` on a host with this keychain.
    pub fn runtime_with_keychain(
        env: &[(&str, &str)],
        keychain: Box<dyn Keychain>,
    ) -> (Runtime, Log, Log) {
        let (rt, urls, _, out) = build(env, None, vec![], Some(keychain), false, None);
        (rt, urls, out)
    }
    pub fn runtime_with(
        env: &[(&str, &str)],
        config: Option<&str>,
        answers: Vec<Answer>,
    ) -> (Runtime, Log, Requests, Log) {
        build(env, config, answers, None, false, None)
    }
    /// `runtime_with` where the answers that match one request are used in order, the last one repeating.
    pub fn runtime_seq(
        env: &[(&str, &str)],
        answers: Vec<Answer>,
    ) -> (Runtime, Log, Requests, Log) {
        build(env, None, answers, None, true, None)
    }
    /// `runtime_seq` where every 429 answer carries this `Retry-After`.
    pub fn runtime_seq_retry_after(
        env: &[(&str, &str)],
        answers: Vec<Answer>,
        retry_after: &'static str,
    ) -> (Runtime, Log, Requests, Log) {
        build(env, None, answers, None, true, Some(retry_after))
    }
    fn build(
        env: &[(&str, &str)],
        config: Option<&str>,
        answers: Vec<Answer>,
        keychain: Option<Box<dyn Keychain>>,
        sequence: bool,
        retry_after: Option<&'static str>,
    ) -> (Runtime, Log, Requests, Log) {
        let root = std::env::temp_dir().join(format!(
            "testkit-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        if let Some(config) = config {
            std::fs::write(root.join("config.json"), config).unwrap();
        }
        let (urls, out, reqs) = (Log::default(), Log::default(), Requests::default());
        let mut env: BTreeMap<String, String> = env
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        env.insert("PURCHASELY_API_KEY".into(), "key".into());
        let d = Deps {
            host: Box::new(Rec {
                urls: urls.clone(),
                reqs: reqs.clone(),
                out: out.clone(),
                retry_after,
                sequence: sequence.then(|| RefCell::new(vec![false; answers.len()])),
                answers,
                now: std::cell::Cell::new(1_000_000),
                keychain,
            }),
            env,
            is_tty: false,
            config_dir: root.clone(),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            version: "1.0.0".into(),
            pid: 1,
            name: "purchasely".into(),
            host_url: String::new(),
            ext: None,
            self_exe: PathBuf::new(),
            platform: "linux",
            stdout_tty: false,
            stdin_tty: false,
            columns: None,
        };
        (Runtime::new(d), urls, reqs, out)
    }
}
