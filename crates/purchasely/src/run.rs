//! Owner: P5a
use crate::{
    Program, Register,
    cli::{self, Command, Parsed},
    commands,
    core::{
        credentials::credential_display,
        deps::{Deps, Host},
        errors::{CliError, EXIT},
        real::RealHost,
        runtime::Runtime,
    },
};
use std::{
    collections::BTreeMap,
    io::{self, IsTerminal, Write},
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

pub struct RunResult {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

fn rewrite(argv: Vec<String>) -> Vec<String> {
    let args =
        if argv.first().is_some_and(|s| s == "help") && argv.get(1).is_some_and(|s| s == "--all") {
            let mut changed = vec!["reference".to_owned()];
            changed.extend_from_slice(&argv[2..]);
            changed
        } else {
            argv
        };
    args.into_iter()
        .map(|arg| {
            if arg == "--app-id" {
                "--app".into()
            } else if let Some(value) = arg.strip_prefix("--app-id=") {
                format!("--app={value}")
            } else {
                arg
            }
        })
        .collect()
}

/// The built-in modules, in the order of `MODULES` in `run.ts`. A hand-written command registers before the
/// Management commands and takes a generated name.
const MODULES: [Register; 25] = [
    commands::auth::register,
    commands::usage::register,
    commands::search::register,
    commands::reference::register,
    commands::ai::register,
    commands::update::register,
    commands::games::register,
    commands::completion::register,
    commands::api::register,
    commands::apply::register,
    commands::doctor::register,
    commands::dashboard::register,
    commands::demo::register,
    commands::screens_ai::register,
    commands::screens_restore::register,
    commands::catalog::register,
    commands::support::register,
    commands::retention::register,
    crate::management::register::register,
    commands::apps::register,
    commands::products::register,
    commands::open::register,
    commands::placements::register,
    commands::storekit::register,
    commands::status::register,
];

/// Tops that need no key, no update check and no status line (`run.ts` preAction).
const OFFLINE: [&str; 6] = ["games", "play", "completion", "reference", "demo", "grep"];

/// The root with the built-in modules, then the modules of the extension. Returns the root and the number of
/// built-in top-level commands: the ones after it come from the extension and use its surface.
pub fn build(rt: &mut Runtime) -> (Command, usize) {
    let mut root = root_command(&rt.d.name, &rt.d.version);
    // TS defineSurface() of an extension: its surfaces exist before any command runs.
    if let Some(ext) = &rt.d.ext {
        for (id, def) in &ext.surface_defs {
            crate::core::credentials::define_surface(*id, *def);
        }
    }
    // commander `copyInheritedSettings`: a command made after `program.enablePositionalOptions()` (run by the
    // dashboard module) inherits positional options from its parent. Names of the commands made before.
    let mut before_positional = Vec::new();
    for register in MODULES {
        register(&mut root, rt);
        if std::ptr::fn_addr_eq(register, commands::dashboard::register as Register) {
            before_positional = root.commands.iter().map(|c| c.name.clone()).collect();
        }
    }
    let builtin = root.commands.len();
    let ext =
        rt.d.ext
            .as_ref()
            .map(|ext| ext.modules.clone())
            .unwrap_or_default();
    for register in ext {
        register(&mut root, rt);
    }
    for command in root
        .commands
        .iter_mut()
        .filter(|c| !before_positional.contains(&c.name))
    {
        inherit_positional(command);
    }
    // TS `rt.extTop`: the top-level commands that an extension module added.
    rt.extension_top = root.commands[builtin..]
        .iter()
        .map(|c| c.name.clone())
        .collect();
    // TS reads the live `program` in an action: the tree holds every module, the extension ones too.
    rt.command_tree = Some(root.clone());
    (root, builtin)
}

fn root_command(name: &str, version: &str) -> Command {
    // TS: `menuGroup` (dashboard) calls `program.enablePositionalOptions()`.
    let root = Command::new(name)
        .description("Purchasely command line tool")
        .version(version)
        .positional_options();
    // TS has no root option but -V and -h: an option before the subcommand is an unknown option.
    root.after_help(intro(name))
}

/// A command and every command under it were made under a parent with positional options.
fn inherit_positional(command: &mut Command) {
    command.positional_options = true;
    command.commands.iter_mut().for_each(inherit_positional);
}

/// TS `intro` of `run.ts`.
fn intro(name: &str) -> String {
    format!(
        "
Conventions:
  JSON goes to stdout. An error goes to stderr as one JSON object.
  A command is <resource> <action>. The resource is the lowercase tag of the spec (ab-tests, custom-events).
  The action is list, get, create, update, delete, or a verb such as start or make-default. apps is an alias of applications.
  --app <id> is the application id (--app-id is an alias). A command that exists with and without an application
  (placements list) calls the global endpoint when you omit --app.
  The other path parameters are flags: --id, --plan-id, --store.
  The query parameters are flags in kebab case. An array takes --fields id,name or a repeated flag.
  --data '<json>', --data @file.json or --data - (stdin) is the body.
  --dry-run prints {{ method, url, headers, body }} and sends nothing. It needs no key.
  --env is mandatory on every write (POST, PUT, PATCH, DELETE), also with --dry-run. Exit 10 without it.
  A risky change returns CONFIRMATION_REQUIRED with its impact and a confirm_token (valid 5 minutes, tied to the exact request).
  A JSON output over 200 KB is not printed. It goes to a file in the cache directory and the CLI prints {{\"file\": \"...\", \"bytes\": 123}}.
  --out <file> chooses the file. --out - forces stdout.

Examples:
  {name} placements list --app app_xxx --fields id,vendor_id | jq -r '.placements[].id'
  {name} screens list --app app_xxx
  {name} placements get --app app_xxx --id <placement>
  {name} placements update --app app_xxx --id plc_xxx --data @placement.json --env prod --dry-run
  {name} reference --format man"
    )
}

fn fail(rt: &Runtime, error: &CliError) -> i32 {
    rt.d.host.stderr(&format!("{}\n", error.to_json()));
    error.exit
}

pub fn run(argv: Vec<String>, d: Deps) -> i32 {
    let mut rt = Runtime::new(d);
    let (root, builtin) = build(&mut rt);
    // commander `getOutHelpWidth`: the columns of stdout when stdout is a terminal, else 80.
    let width = if rt.d.stdout_tty {
        rt.d.columns.unwrap_or(80) as usize
    } else {
        80
    };
    let argv = rewrite(argv);
    let parsed = match cli::parse(&root, &argv) {
        Ok(parsed) => parsed,
        Err(error) if error.0.starts_with("HELP:") => {
            // The path below the root of the command whose help commander prints.
            let path: Vec<String> = error.0["HELP:".len()..]
                .split(' ')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            let command = root.find(&path).unwrap_or(&root);
            let ancestors: Vec<&str> = std::iter::once(root.name.as_str())
                .chain(
                    path.iter()
                        .take(path.len().saturating_sub(1))
                        .map(String::as_str),
                )
                .collect();
            let ancestors = if path.is_empty() { vec![] } else { ancestors };
            rt.d.host
                .stdout(&cli::help::help(command, &ancestors, width));
            return EXIT::OK;
        }
        Err(error) if error.0 == rt.d.version => {
            rt.d.host.stdout(&format!("{}\n", rt.d.version));
            return EXIT::OK;
        }
        Err(error) => {
            let message = error.0.strip_prefix("error: ").unwrap_or(&error.0);
            return fail(
                &rt,
                &CliError::new(EXIT::USAGE, "USAGE", vec![message.to_owned()]),
            );
        }
    };
    // commander: the root has no action, so a parse that succeeds always names a command.
    match dispatch(&root, builtin, &parsed, &mut rt, width) {
        Ok(()) => EXIT::OK,
        Err(error) => fail(&rt, &error),
    }
}

/// Runs the action of the parsed command after the preAction rules of `run.ts`.
fn dispatch(
    root: &Command,
    builtin: usize,
    parsed: &Parsed,
    rt: &mut Runtime,
    width: usize,
) -> Result<(), CliError> {
    let path = parsed.command.join(" ");
    let command = root.find(&parsed.command).ok_or_else(|| {
        CliError::new(
            EXIT::GENERIC,
            "INTERNAL_ERROR",
            vec![format!("no command {path}")],
        )
    })?;
    rt.command = Some(path.clone());
    let Some(action) = command.action.clone() else {
        // A group with no subcommand prints its help on stdout and exits 0.
        if !command.commands.is_empty() {
            let mut ancestors = vec![root.name.as_str()];
            ancestors.extend(
                parsed.command[..parsed.command.len() - 1]
                    .iter()
                    .map(String::as_str),
            );
            rt.d.host
                .stdout(&cli::help::help(command, &ancestors, width));
            return Ok(());
        }
        return Err(CliError::new(
            EXIT::GENERIC,
            "NOT_IMPLEMENTED",
            vec![format!("{path} is not ported yet.")],
        ));
    };
    let top = parsed.command[0].as_str();
    if !OFFLINE.contains(&top) {
        let env = rt.env(parsed.opt("env"))?;
        if let Some(output) = parsed.opt("output")
            && output != "json"
            && output != "table"
        {
            return Err(CliError::new(
                EXIT::USAGE,
                "USAGE",
                vec!["--output must be json or table.".into()],
            ));
        }
        crate::core::update::auto_update(rt, top);
        let from_ext = root
            .commands
            .iter()
            .position(|c| c.name == top)
            .is_some_and(|i| i >= builtin);
        // A browser-login command prints this line itself, once it has read its login (no probe here).
        if !rt.oauth_commands.contains(&path) {
            let surface = rt.surface(top, from_ext);
            let credential = rt
                .credential(&env, &surface)
                .map_err(|m| CliError::new(EXIT::GENERIC, "INTERNAL_ERROR", vec![m]))?;
            let key = credential_display(&surface, credential.as_ref().map(|c| c.key.as_str()));
            status_line(rt, &env, &surface, &format!("key={key}"));
        }
    }
    (action.0)(parsed, rt)
}

/// The stderr status line of a command: env, surface, identity, then its credential (`key=…` or `login=…`).
pub(crate) fn status_line(rt: &Runtime, env: &str, surface: &str, credential: &str) {
    let identity = match &rt.d.ext {
        Some(ext) if ext.identity => rt.cfg.identity_email.as_deref().unwrap_or("-"),
        _ => "-",
    };
    let demo = if rt.d.env.get("PURCHASELY_DEMO").is_some_and(|v| v == "1") {
        " demo=on (sample data, not real)"
    } else {
        ""
    };
    rt.d.host.stderr(&format!(
        "{} env={env} surface={surface} identity={identity} {credential}{demo}\n",
        rt.d.name
    ));
}

fn default_deps(program: Program) -> Deps {
    let env = crate::core::real::process_env();
    let [config_dir, state_dir, cache_dir] = data_dirs(&env, account_home);
    let host: Box<dyn Host> = Box::new(RealHost::new(env.clone()));
    let columns = terminal_columns(&env);
    let platform = platform_name(std::env::consts::OS);
    Deps {
        host,
        env: env.clone(),
        is_tty: io::stdin().is_terminal() && io::stderr().is_terminal(),
        config_dir,
        state_dir,
        cache_dir,
        version: program.version.to_owned(),
        pid: std::process::id(),
        name: program.name.to_owned(),
        host_url: program.host.to_owned(),
        ext: program.ext,
        self_exe: std::env::current_exe().unwrap_or_default(),
        platform,
        stdout_tty: io::stdout().is_terminal(),
        stdin_tty: io::stdin().is_terminal(),
        columns,
    }
}

/// The `platform` value of the CLI for a `std::env::consts::OS` name.
fn platform_name(os: &str) -> &'static str {
    match os {
        "macos" => "darwin",
        "windows" => "windows",
        _ => "linux",
    }
}

/// The home directory of the account: `HOME` or the user profile (std), else the user database on unix.
pub(crate) fn account_home() -> PathBuf {
    std::env::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

/// TS `main.ts`: `join(env.XDG_CONFIG_HOME || join(homedir(), ".config"), "purchasely")`, and the same for state
/// and cache. `homedir()` reads HOME when it is set, else the account database.
fn data_dirs(
    env: &BTreeMap<String, String>,
    account_home: impl FnOnce() -> PathBuf,
) -> [PathBuf; 3] {
    let home = env
        .get("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(account_home);
    let xdg = |name: &str, fallback: PathBuf| {
        env.get(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or(fallback)
            .join("purchasely")
    };
    if cfg!(windows) {
        // `%APPDATA%` for config and state, `%LOCALAPPDATA%` for the cache, when the XDG variable is unset.
        let known = |name: &str, fallback: &str| {
            env.get(name)
                .filter(|v| !v.is_empty())
                .map_or_else(|| home.join(fallback), PathBuf::from)
        };
        let (roaming, local) = (
            known("APPDATA", "AppData/Roaming"),
            known("LOCALAPPDATA", "AppData/Local"),
        );
        return [
            xdg("XDG_CONFIG_HOME", roaming.clone()),
            xdg("XDG_STATE_HOME", roaming),
            xdg("XDG_CACHE_HOME", local),
        ];
    }
    [
        xdg("XDG_CONFIG_HOME", home.join(".config")),
        xdg("XDG_STATE_HOME", home.join(".local/state")),
        xdg("XDG_CACHE_HOME", home.join(".cache")),
    ]
}

/// The terminal width: the console (TIOCGWINSZ, or the Windows console window), else `COLUMNS` on Windows.
fn terminal_columns(env: &BTreeMap<String, String>) -> Option<u16> {
    #[cfg(unix)]
    let size = {
        let mut size = std::mem::MaybeUninit::<libc::winsize>::zeroed();
        // SAFETY: ioctl fills `size`, which is read only when the call succeeds.
        (unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, size.as_mut_ptr()) } == 0)
            .then(|| unsafe { size.assume_init().ws_col })
    };
    #[cfg(windows)]
    let size = crate::games::term::console_size().map(|(cols, _)| cols as u16);
    pick_columns(size, env, cfg!(windows))
}

/// The console width, else `COLUMNS` on Windows only: off a console, unix keeps its default width.
fn pick_columns(
    console: Option<u16>,
    env: &BTreeMap<String, String>,
    windows: bool,
) -> Option<u16> {
    console.filter(|columns| *columns > 0).or_else(|| {
        env.get("COLUMNS")
            .filter(|_| windows)
            .and_then(|v| v.trim().parse().ok())
            .filter(|columns| *columns > 0)
    })
}

pub fn main(program: Program) {
    let deps = default_deps(program);
    let output = catch_run(|| {
        run(
            std::env::args_os()
                .skip(1)
                .map(|a| a.to_string_lossy().into_owned())
                .collect(),
            deps,
        )
    });
    if !output.stderr.is_empty() {
        let _ = io::stderr().write_all(output.stderr.as_bytes());
    }
    std::process::exit(output.code);
}

fn catch_run(f: impl FnOnce() -> i32) -> RunResult {
    static PANIC_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let _guard = PANIC_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let old_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    std::panic::set_hook(old_hook);
    match result {
        Ok(code) => RunResult {
            code,
            stdout: String::new(),
            stderr: String::new(),
        },
        Err(payload) => {
            let message = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_else(|| "unknown error".into());
            let error = CliError::new(EXIT::GENERIC, "INTERNAL_ERROR", vec![message]);
            RunResult {
                code: EXIT::GENERIC,
                stdout: String::new(),
                stderr: format!("{}\n", error.to_json()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use crate::core::{deps::ExecOpts, real::RealHost};

    fn env_of(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    /// The console width wins. Without a console, only Windows reads `COLUMNS`: a unix pipe keeps the
    /// default width, as before the Windows port.
    #[test]
    fn width_comes_from_the_console_else_columns_on_windows_only() {
        let env = env_of(&[("COLUMNS", "40")]);
        assert_eq!(pick_columns(Some(90), &env, false), Some(90));
        assert_eq!(pick_columns(Some(90), &env, true), Some(90));
        assert_eq!(pick_columns(None, &env, false), None);
        assert_eq!(pick_columns(Some(0), &env, false), None);
        assert_eq!(pick_columns(None, &env, true), Some(40));
        assert_eq!(pick_columns(Some(0), &env, true), Some(40));
        assert_eq!(pick_columns(None, &env_of(&[("COLUMNS", "0")]), true), None);
        assert_eq!(pick_columns(None, &env_of(&[("COLUMNS", "x")]), true), None);
        assert_eq!(pick_columns(None, &BTreeMap::new(), true), None);
    }

    #[test]
    fn windows_platform_name() {
        assert_eq!(platform_name("windows"), "windows");
        assert_eq!(platform_name("macos"), "darwin");
        assert_eq!(platform_name("linux"), "linux");
        assert_eq!(platform_name("freebsd"), "linux");
    }

    /// TS `main.ts` uses `env.XDG_CONFIG_HOME || ...`: an empty value falls back to the home directory.
    #[test]
    fn empty_xdg_values_fall_back_to_the_home_dirs() {
        let env = env_of(&[
            ("HOME", "/h"),
            ("XDG_CONFIG_HOME", ""),
            ("XDG_STATE_HOME", ""),
            ("XDG_CACHE_HOME", ""),
        ]);
        assert_eq!(data_dirs(&env, || unreachable!()), defaults("/h"));
        if cfg!(windows) {
            let env = env_of(&[("HOME", "/h"), ("APPDATA", "/r"), ("LOCALAPPDATA", "/l")]);
            assert_eq!(
                data_dirs(&env, || unreachable!()),
                [
                    PathBuf::from("/r/purchasely"),
                    PathBuf::from("/r/purchasely"),
                    PathBuf::from("/l/purchasely"),
                ]
            );
        }
        let env = env_of(&[
            ("HOME", "/h"),
            ("XDG_CONFIG_HOME", "/c"),
            ("XDG_STATE_HOME", "/s"),
            ("XDG_CACHE_HOME", "/k"),
        ]);
        assert_eq!(
            data_dirs(&env, || unreachable!()),
            [
                PathBuf::from("/c/purchasely"),
                PathBuf::from("/s/purchasely"),
                PathBuf::from("/k/purchasely"),
            ]
        );
    }

    /// TS `homedir()` reads the account database when HOME is not set.
    #[test]
    fn no_home_uses_the_account_home() {
        let env = env_of(&[("XDG_CONFIG_HOME", "")]);
        assert_eq!(
            data_dirs(&env, || PathBuf::from("/account")),
            defaults("/account")
        );
    }

    /// The data directories under a home when no XDG variable is set: the roaming and local
    /// application data on Windows, the XDG defaults elsewhere.
    fn defaults(home: &str) -> [PathBuf; 3] {
        let home = PathBuf::from(home);
        if cfg!(windows) {
            [
                home.join("AppData/Roaming/purchasely"),
                home.join("AppData/Roaming/purchasely"),
                home.join("AppData/Local/purchasely"),
            ]
        } else {
            [
                home.join(".config/purchasely"),
                home.join(".local/state/purchasely"),
                home.join(".cache/purchasely"),
            ]
        }
    }

    #[test]
    fn plumbing_group_reuses_command_and_keeps_apps_alias() {
        let mut program = crate::cli::Command::new("purchasely");
        let first = crate::core::runtime::group(&mut program, "applications") as *const _;
        let second = crate::core::runtime::group(&mut program, "applications") as *const _;
        assert_eq!(first, second);
        assert_eq!(program.commands.len(), 1);
        assert_eq!(program.commands[0].aliases, ["apps"]);
    }

    #[cfg(unix)]
    #[test]
    fn plumbing_real_exec_handles_input_status_timeout_and_missing_binary() {
        let host = RealHost::default();
        let input = host
            .exec(
                "sh",
                &["-c".into(), "cat".into()],
                ExecOpts {
                    input: Some("hello".into()),
                    timeout_ms: 5_000,
                    ..ExecOpts::default()
                },
            )
            .unwrap();
        assert_eq!(
            (input.code, input.stdout.as_str(), input.timed_out),
            (0, "hello", false)
        );
        let status = host
            .exec("sh", &["-c".into(), "exit 3".into()], ExecOpts::default())
            .unwrap();
        assert_eq!((status.code, status.timed_out), (3, false));
        let timeout = host
            .exec(
                "sh",
                &["-c".into(), "sleep 5".into()],
                ExecOpts {
                    timeout_ms: 20,
                    ..ExecOpts::default()
                },
            )
            .unwrap();
        assert!(timeout.timed_out);
        assert_eq!(
            host.exec("no-such-binary-xyz", &[], ExecOpts::default()),
            Err(crate::core::deps::ExecError::NotFound)
        );
    }

    #[test]
    fn dispatch_runs_the_action_and_maps_its_error_to_stderr_json() {
        use crate::core::deps::*;
        use std::{cell::RefCell, rc::Rc};
        type Out = Rc<RefCell<(String, String)>>;
        struct H(Out);
        impl Host for H {
            fn fetch(&self, _: Request) -> Result<Response, NetError> {
                Ok(Response::default())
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
            fn now(&self) -> i64 {
                0
            }
            fn wall_now(&self) -> i64 {
                0
            }
            fn pid_alive(&self, _: u32) -> bool {
                false
            }
            fn sleep(&self, _: i64) {}
            fn stdout(&self, s: &str) {
                self.0.borrow_mut().0.push_str(s);
            }
            fn stderr(&self, s: &str) {
                self.0.borrow_mut().1.push_str(s);
            }
            fn keychain(&self) -> Option<&dyn Keychain> {
                None
            }
            fn io(&self) -> Option<&dyn Io> {
                None
            }
        }
        fn boom(program: &mut Command, _: &mut Runtime) {
            program.commands.push(
                Command::new("boom")
                    .action(|p, rt| {
                        let line = format!(
                            "ran {} {:?}\n",
                            rt.command.as_deref().unwrap_or(""),
                            p.arguments
                        );
                        rt.d.host.stdout(&line);
                        Err(CliError::new(
                            EXIT::NOT_FOUND,
                            "NOT_FOUND",
                            vec!["nothing here".into()],
                        ))
                    })
                    .argument(cli::Argument::optional("[x]", "x")),
            );
        }
        let out: Out = Rc::default();
        let deps = Deps {
            host: Box::new(H(out.clone())),
            env: BTreeMap::from([("PURCHASELY_API_KEY".into(), "pk_mgmt_live_SECRET123".into())]),
            is_tty: false,
            config_dir: PathBuf::from("/nonexistent"),
            state_dir: PathBuf::from("/nonexistent"),
            cache_dir: PathBuf::from("/nonexistent"),
            version: "1.0.0".into(),
            pid: 1,
            name: "purchasely".into(),
            host_url: String::new(),
            ext: Some(crate::Extension {
                modules: vec![boom],
                surface: "management",
                surfaces: vec![],
                surface_defs: vec![],
                identity: false,
                section: ("", ""),
                latest: None,
                npm_update: None,
            }),
            self_exe: PathBuf::new(),
            platform: "linux",
            stdout_tty: false,
            stdin_tty: false,
            columns: None,
        };
        let code = run(vec!["boom".into(), "a".into()], deps);
        let (stdout, stderr) = out.borrow().clone();
        assert_eq!(code, EXIT::NOT_FOUND);
        assert_eq!(stdout, "ran boom [\"a\"]\n");
        assert_eq!(
            stderr,
            "purchasely env=prod surface=management identity=- key=\u{2026}T123\n{\"error\":{\"code\":\"NOT_FOUND\",\"messages\":[\"nothing here\"]}}\n"
        );
    }

    #[test]
    fn panic_maps_to_internal_error() {
        let result = catch_run(|| panic!("controlled panic"));
        assert_eq!(result.code, 1);
        assert_eq!(
            result.stderr,
            "{\"error\":{\"code\":\"INTERNAL_ERROR\",\"messages\":[\"controlled panic\"]}}\n"
        );
    }

    /// The project rule: a hand-written command registers before the Management (spec) commands.
    #[test]
    fn the_ai_screen_commands_register_before_the_management_commands() {
        let at = |module: Register| {
            MODULES
                .iter()
                .position(|r| std::ptr::fn_addr_eq(*r, module))
                .unwrap()
        };
        assert!(at(commands::screens_ai::register) < at(crate::management::register::register));
    }
}
