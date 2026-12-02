//! `screens generate`, `screens ai-edit`, `screens copy` and `screens generation-status`: the AI screen tools of
//! the Backend's client MCP, with the browser login. The Backend runs the AI and saves the draft; nothing publishes.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        app, demo,
        errors::{CliError, EXIT, usage},
        http::read_only_error,
        json::{self, Value},
        mcp, oauth,
        output::{self, EmitOptions},
        runtime::{self, Runtime},
    },
    management::{
        exec::allowlist,
        request::{base_url, encode_component},
    },
};

/// The enums of `ScreenGenerationRun` in the Backend.
const LAYOUTS: [&str; 4] = ["sticky_bottom", "scroll", "fill_height", "header_sticky"];
const DISPLAY_MODES: [&str; 6] = [
    "full_screen",
    "push",
    "modal",
    "drawer",
    "popin",
    "inline_paywall",
];
const COPY_MODES: [&str; 2] = ["identical", "adapted"];
/// The wait between two reads of a run when the Backend gives no `check_again_in_seconds`.
const POLL_MS: i64 = 3_000;
const WAIT_MS: i64 = 10 * 60 * 1000;

fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}
fn text(v: &Value, key: &str) -> Option<String> {
    get(v, key).and_then(Value::as_str)
}
fn string(s: &str) -> Value {
    Value::from(s.to_owned())
}

/// One tool call of a command: its arguments without `application_id`, and whether it writes.
struct Call {
    tool: &'static str,
    args: Vec<(String, Value)>,
    write: bool,
}

fn optional(args: &mut Vec<(String, Value)>, p: &Parsed, flag: &str, key: &str) {
    if let Some(v) = p.opt(flag) {
        args.push((key.into(), string(v)));
    }
}

/// Runs the call and prints the status line once: `login=browser` (or `-`) after the command read its
/// login, `login=unread` when it ends before that (a dry run, a refusal, a usage error).
fn run(p: &Parsed, rt: &mut Runtime, call: Call) -> Result<(), CliError> {
    let printed = std::cell::Cell::new(false);
    let result = run_call(p, rt, call, &printed);
    if !printed.get()
        && let Ok(env) = rt.env(p.opt("env"))
    {
        crate::run::status_line(rt, &env, "oauth", "login=unread");
    }
    result
}

fn run_call(
    p: &Parsed,
    rt: &mut Runtime,
    call: Call,
    printed: &std::cell::Cell<bool>,
) -> Result<(), CliError> {
    let env = rt.env(p.opt("env"))?;
    let banner = |rt: &Runtime, login: &str| {
        crate::run::status_line(rt, &env, "oauth", &format!("login={login}"));
        printed.set(true);
    };
    if call.write && p.opt("env").is_none() {
        return Err(CliError::new(
            EXIT::REFUSED,
            "REFUSED",
            vec!["A write needs --env prod or --env staging. Add it, also with --dry-run.".into()],
        ));
    }
    let resolved = app::saved_app(&rt.d.env, &rt.cfg, p.opt("app"), &env).ok_or_else(|| {
        usage(format!(
            "--app is required for screens {}: the browser login does not read the first app of a key.",
            rt.command
                .as_deref()
                .and_then(|c| c.split(' ').nth(1))
                .unwrap_or("")
        ))
    })?;
    if resolved.source != "flag" {
        rt.d.host
            .stderr(&format!("app={} source={}\n", resolved.id, resolved.source));
    }
    let app = resolved.id;
    if call.write {
        // The allowlist reads the app in a Management URL path.
        allowlist(
            rt,
            &env,
            &format!(
                "{}/management/v1/applications/{}",
                base_url(&env),
                encode_component(&app)
            ),
        )?;
    }
    let mut arguments = vec![("application_id".into(), string(&app))];
    arguments.extend(call.args);
    let arguments = Value::Object(arguments);
    if p.flag("dry-run") {
        banner(rt, "unread");
        let request = Value::Object(vec![
            ("method".into(), string("POST")),
            ("url".into(), Value::from(mcp::url(&env))),
            (
                "headers".into(),
                Value::Object(vec![(
                    "Authorization".into(),
                    string("Bearer <browser login>"),
                )]),
            ),
            (
                "body".into(),
                mcp::request(2, "tools/call", mcp::tool_params(call.tool, arguments)),
            ),
        ]);
        rt.d.host.stdout(&format!(
            "{}\n",
            json::stringify_pretty(&request).unwrap_or_default()
        ));
        return Ok(());
    }
    // Refused before the login is read: a refresh or an initialize would already be a request.
    if demo::enabled(&rt.d) {
        return Err(if call.write {
            demo::write_error()
        } else {
            CliError::new(
                EXIT::NOT_FOUND,
                "NOT_FOUND",
                vec![format!(
                    "Demo mode (PURCHASELY_DEMO=1) has no sample data for {} runs. Run `{} demo` for the commands to try.",
                    call.tool, rt.d.name
                )],
            )
        });
    }
    if call.write && rt.read_only() {
        return Err(read_only_error(&rt.d));
    }
    let login = match oauth::access_token(rt, &env) {
        Ok(login) => {
            banner(rt, "browser");
            login
        }
        Err(e) => {
            banner(
                rt,
                if e.code == "UNAUTHORIZED" {
                    "-"
                } else {
                    "unreadable"
                },
            );
            return Err(e);
        }
    };
    let rate = rt.rate("management", p.opt("rate"), p.flag("i-asked-backend"))?;
    let client = mcp::Client::connect(
        rt,
        &env,
        login.access_token,
        login.client_id,
        p.opt("reason").map(str::to_owned),
        rate,
    )?;
    let mut answer = client.call(call.tool, arguments, call.write)?;
    if call.write && !p.flag("no-wait") {
        answer = wait(rt, &client, &app, &env, answer)?;
    }
    let table = output::wants_table(&rt.d, p.opt("output"), p.opt("out"));
    // A person at a terminal scans the QR code: it prints as its lines after the table. Elsewhere (JSON, a
    // pipe) it stays in the data.
    let qr = if table && rt.d.stdout_tty {
        take_qr(&mut answer)
    } else {
        None
    };
    output::emit(
        &rt.d,
        &answer,
        &EmitOptions {
            table,
            out: p.opt("out").map(str::to_owned),
            env,
            name: format!("screens-{}", call.tool),
            width: rt.d.columns.unwrap_or(120) as usize,
            ..EmitOptions::default()
        },
    )?;
    if let Some(qr) = qr {
        rt.d.host.stdout(&format!("{qr}\n"));
    }
    Ok(())
}

/// Removes `preview_qr` from the run and returns it.
fn take_qr(answer: &mut Value) -> Option<String> {
    let Value::Object(root) = answer else {
        return None;
    };
    let (_, Value::Object(run)) = root.iter_mut().find(|(k, _)| k == "screen_generation")? else {
        return None;
    };
    let at = run.iter().position(|(k, _)| k == "preview_qr")?;
    run.remove(at).1.as_str()
}

/// Reads the run until it ends: after `check_again_in_seconds` when the Backend gives it, else every 3 s.
/// One deadline, 10 minutes after the start: a read starts only before it, and waits at most for the time
/// left. A read that comes back in time counts, a completion too.
fn wait(
    rt: &Runtime,
    client: &mcp::Client<'_>,
    app: &str,
    env: &str,
    mut answer: Value,
) -> Result<Value, CliError> {
    let deadline = rt.d.host.now() + WAIT_MS;
    // Every read of the wait, with its limiter waits and its 429 and 401 retries, ends by the deadline.
    client.set_deadline(deadline);
    loop {
        let run = get(&answer, "screen_generation")
            .cloned()
            .unwrap_or(Value::Null);
        let id = text(&run, "id").unwrap_or_default();
        let status = text(&run, "status").unwrap_or_default();
        let read_later = format!(
            "Read run {id} later with `{} screens generation-status {id} --app {app} --env {env}`.",
            rt.d.name
        );
        let ended = |code: &str, message: String| {
            let mut e = CliError::new(EXIT::GENERIC, code, vec![message]);
            e.extra.insert("run_id".into(), string(&id));
            e
        };
        if id.is_empty() {
            let mut e = CliError::new(
                EXIT::GENERIC,
                "RUN_ID_MISSING",
                vec!["The answer has no run id (screen_generation.id), so the CLI cannot follow the run.".into()],
            );
            e.extra.insert("answer".into(), answer);
            return Err(e);
        }
        match status.as_str() {
            "completed" => return Ok(answer),
            "failed" => {
                let reason = match get(&run, "error") {
                    Some(Value::String(_)) => text(&run, "error").unwrap_or_default(),
                    Some(Value::Null) | None => "no reason given".into(),
                    Some(other) => json::stringify(other, None).unwrap_or_default(),
                };
                return Err(ended("RUN_FAILED", format!("Run {id} failed: {reason}")));
            }
            _ => {}
        }
        let timeout = || {
            ended(
                "TIMEOUT",
                format!("Run {id} is still {status} after 10 minutes. {read_later}"),
            )
        };
        let left = deadline - rt.d.host.now();
        if left <= 0 {
            return Err(timeout());
        }
        rt.d.host.stderr(&format!("run={id} status={status}\n"));
        let pause = match get(&run, "check_again_in_seconds") {
            Some(Value::Number(n)) if *n > 0.0 => (*n * 1000.0) as i64,
            _ => POLL_MS,
        };
        rt.d.host.sleep(pause.min(left));
        let left = deadline - rt.d.host.now();
        if left <= 0 {
            return Err(timeout());
        }
        answer = client
            .call(
                "screens_generation_status",
                Value::Object(vec![
                    ("application_id".into(), string(app)),
                    ("id".into(), string(&id)),
                ]),
                false,
            )
            // The write was accepted: a failed read must not lose the run. Its own code stays.
            .map_err(|mut e| {
                e.messages.push(read_later.clone());
                e.extra.insert("run_id".into(), string(&id));
                e.extra.insert("app".into(), string(app));
                e.extra.insert("env".into(), string(env));
                e
            })?;
    }
}

fn generate(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let brief = match (p.opt("brief"), p.opt("brief-file")) {
        (Some(b), None) => b.to_owned(),
        (None, Some("-")) => rt.d.host.read_stdin(),
        (None, Some(file)) => std::fs::read_to_string(file)
            .map_err(|e| usage(format!("Cannot read --brief-file {file}: {e}.")))?,
        _ => return Err(usage("Pass --brief or --brief-file, not both.")),
    };
    if brief.trim().is_empty() {
        return Err(usage("The brief is empty."));
    }
    let mut args = vec![("brief".into(), Value::from(brief))];
    optional(&mut args, p, "layout", "layout");
    optional(&mut args, p, "display-mode", "display_mode");
    optional(&mut args, p, "name", "name");
    optional(&mut args, p, "idempotency-key", "idempotency_key");
    run(
        p,
        rt,
        Call {
            tool: "screens_generate",
            args,
            write: true,
        },
    )
}

fn ai_edit(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let id = p
        .arguments
        .first()
        .ok_or_else(|| usage("screens ai-edit needs a screen id."))?;
    let prompt = p
        .opt("prompt")
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| usage("screens ai-edit needs --prompt."))?;
    let mut args = vec![
        ("id".into(), string(id)),
        ("instruction".into(), string(prompt)),
    ];
    optional(&mut args, p, "idempotency-key", "idempotency_key");
    run(
        p,
        rt,
        Call {
            tool: "screens_edit",
            args,
            write: true,
        },
    )
}

fn copy(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let shots = p.options.get("screenshot").cloned().unwrap_or_default();
    if shots.is_empty() {
        return Err(usage("screens copy needs --screenshot <https url>."));
    }
    // The AI service reads each screenshot at its URL: a local file must be uploaded first.
    if let Some(bad) = shots.iter().find(|s| !s.starts_with("https://")) {
        return Err(usage(format!(
            "--screenshot takes an https URL, got \"{bad}\". Upload a local file first."
        )));
    }
    let mode = p
        .opt("mode")
        .ok_or_else(|| usage("screens copy needs --mode identical or --mode adapted."))?;
    let mut args = vec![
        (
            "screenshots".into(),
            Value::Array(shots.into_iter().map(Value::from).collect()),
        ),
        ("mode".into(), string(mode)),
    ];
    optional(&mut args, p, "message", "message");
    optional(&mut args, p, "name", "name");
    optional(&mut args, p, "idempotency-key", "idempotency_key");
    run(
        p,
        rt,
        Call {
            tool: "screens_copy",
            args,
            write: true,
        },
    )
}

fn status(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let id = p
        .arguments
        .first()
        .ok_or_else(|| usage("screens generation-status needs a run id."))?;
    run(
        p,
        rt,
        Call {
            tool: "screens_generation_status",
            args: vec![("id".into(), string(id))],
            write: false,
        },
    )
}

const AFTER_LOGIN: &str = "\nNeeds the browser login (`purchasely auth login --browser`): the Management API key does not reach the AI tools.\nThe app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.\n";
const AFTER_WAIT: &str = "Waits until the run ends (progress on stderr, at most 10 minutes), then prints the run: its id, the\nscreen id, the console link and a preview link. --no-wait prints the run id at once: read it later with\nscreens generation-status. Waiting reads the run with the experiences.screens:view scope of the login:\nwithout it, the error names the run to read later. The screen is a draft: nothing is published.\n";

fn leaf(name: &str, description: &str, write: bool) -> Command {
    let mut command = Command::new(name).description(description);
    runtime::add_globals(&mut command);
    command.options.push(OptionDef::value(
        "--app <app_id>",
        "application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps use`",
    ));
    if write {
        command.options.push(OptionDef::boolean(
            "--no-wait",
            "print the run at once, do not wait for its end",
        ));
        command.options.push(OptionDef::value(
            "--idempotency-key <key>",
            "a key unique to this request: the same key never starts a second run",
        ));
    }
    command
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    for name in ["generate", "ai-edit", "copy", "generation-status"] {
        rt.taken.insert(format!("screens {name}"));
        rt.oauth_commands.insert(format!("screens {name}"));
    }
    let mut generate_command = leaf(
        "generate",
        "Generate a new screen with AI from a brief",
        true,
    );
    generate_command.options.extend([
        OptionDef::value(
            "--brief <text>",
            "what the screen is for: purpose, audience, offers, tone, copy to keep",
        ),
        OptionDef::value(
            "--brief-file <path>",
            "read the brief from a file, or - for stdin",
        ),
        OptionDef::value("--layout <layout>", "how the screen is laid out").choices(&LAYOUTS),
        OptionDef::value("--display-mode <mode>", "how the screen is presented")
            .choices(&DISPLAY_MODES),
        OptionDef::value(
            "--name <name>",
            "the name of the screen in the Console (default: \"New screen\")",
        ),
    ]);
    generate_command = generate_command.after_help(format!(
        "{AFTER_LOGIN}\nWithout --layout or --display-mode the Backend starts nothing and answers NEEDS_CHOICE.\n{AFTER_WAIT}\nExample:\n  purchasely screens generate --app app_xxx --env staging --layout scroll --display-mode full_screen \\\n    --name \"Spring sale\" --brief \"A spring sale paywall with a yearly plan first\"\n"
    ));
    let mut edit_command = leaf("ai-edit", "Edit the draft of a screen with AI", true)
        .argument(Argument::required("<screen_id>", "screen public id"));
    edit_command.options.push(
        OptionDef::value(
            "--prompt <text>",
            "what to change: texts, colors, layout, elements",
        )
        .required(),
    );
    edit_command = edit_command.after_help(format!(
        "{AFTER_LOGIN}\nOnly the draft changes: the published screen stays as it is until screens publish.\n{AFTER_WAIT}\nExample:\n  purchasely screens ai-edit pres_xxx --app app_xxx --env staging --prompt \"Make the button green\"\n"
    ));
    let mut copy_command = leaf("copy", "Copy a screen from screenshots with AI", true);
    copy_command.options.extend([
        OptionDef::value(
            "--screenshot <url>",
            "https URL of a screenshot, in order (repeat it, at most 10)",
        )
        .repeat()
        .required(),
        OptionDef::value(
            "--mode <mode>",
            "identical keeps the look; adapted redraws it with the colors and fonts of the app",
        )
        .choices(&COPY_MODES)
        .required(),
        OptionDef::value("--message <text>", "what to change or keep in the copy"),
        OptionDef::value(
            "--name <name>",
            "the name of the screen in the Console (default: \"New screen\")",
        ),
    ]);
    copy_command = copy_command.after_help(format!(
        "{AFTER_LOGIN}\nEach screenshot is an https URL that the AI service reads. A local file must be uploaded first.\n{AFTER_WAIT}\nExample:\n  purchasely screens copy --app app_xxx --env staging --mode adapted \\\n    --screenshot https://example.com/top.png --screenshot https://example.com/bottom.png\n"
    ));
    let mut status_command = leaf(
        "generation-status",
        "Read a run of screens generate, ai-edit or copy",
        false,
    )
    .argument(Argument::required(
        "<run_id>",
        "run id printed by generate, ai-edit or copy",
    ));
    status_command = status_command.after_help(format!(
        "{AFTER_LOGIN}\nPrints the run once: pending or running, completed with the screen id and a preview link, or failed\nwith the reason.\n\nExample:\n  purchasely screens generation-status run_xxx --app app_xxx\n"
    ));
    let screens = runtime::group(program, "screens");
    screens.commands.extend([
        generate_command.action(generate),
        edit_command.action(ai_edit),
        copy_command.action(copy),
        status_command.action(status),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{
        app::testkit::{Answer, runtime_with},
        oauth::{Tokens, save},
    };

    const INIT: Answer = (
        "\"initialize\"",
        200,
        r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-03-26"}}"#,
    );
    const STARTED: Answer = (
        "\"screens_generate\"",
        200,
        r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_1\",\"kind\":\"creation\",\"status\":\"pending\",\"check_again_in_seconds\":30}}"}]}}"#,
    );
    const COMPLETED: Answer = (
        "screens_generation_status",
        200,
        r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_1\",\"status\":\"completed\",\"screen_id\":\"pres_9\",\"console_url\":\"https://console.purchasely.io/x\"}}"}]}}"#,
    );

    fn parsed(args: &[&str], opts: &[(&str, &str)]) -> Parsed {
        let mut p = Parsed {
            arguments: args.iter().map(|s| (*s).to_owned()).collect(),
            ..Parsed::default()
        };
        for (k, v) in opts {
            p.options
                .entry((*k).to_owned())
                .or_default()
                .push((*v).to_owned());
        }
        p
    }
    fn generate_opts() -> Vec<(&'static str, &'static str)> {
        vec![
            ("app", "app_1"),
            ("env", "prod"),
            ("brief", "A spring sale paywall"),
            ("layout", "scroll"),
            ("display-mode", "full_screen"),
        ]
    }
    fn login(rt: &Runtime) {
        save(
            &rt.d,
            "prod",
            &Tokens {
                access_token: "at_secret".into(),
                refresh_token: "rt_secret".into(),
                expires_at: 1_000_000 + 12 * 3_600_000,
                client_id: "cid".into(),
                redirect_uri: "http://127.0.0.1:5555/callback".into(),
            },
        )
        .unwrap();
    }
    fn bodies(reqs: &crate::core::app::testkit::Requests) -> Vec<String> {
        reqs.borrow()
            .iter()
            .map(|r| String::from_utf8(r.body.clone().unwrap_or_default()).unwrap())
            .collect()
    }

    #[test]
    fn generate_fails_clearly_with_only_a_key() {
        let (mut rt, urls, _, _) = runtime_with(&[], None, vec![]);
        let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::AUTH);
        assert!(e.message().contains("auth login --browser"), "{e:?}");
        assert!(urls.borrow().is_empty());
    }

    #[test]
    fn a_write_needs_env_and_app() {
        let (mut rt, urls, _, _) =
            runtime_with(&[("PWD", "/nonexistent-purchasely-dir")], None, vec![]);
        let mut no_env = generate_opts();
        no_env.retain(|(k, _)| *k != "env");
        let e = generate(&parsed(&[], &no_env), &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::REFUSED);
        let mut no_app = generate_opts();
        no_app.retain(|(k, _)| *k != "app");
        let e = generate(&parsed(&[], &no_app), &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::USAGE);
        assert!(e.message().contains("--app is required"), "{e:?}");
        assert!(urls.borrow().is_empty());
    }

    #[test]
    fn generate_dry_run_prints_the_call_and_sends_nothing() {
        let (mut rt, urls, _, out) = runtime_with(&[], None, vec![]);
        let mut opts = generate_opts();
        opts.push(("dry-run", "true"));
        opts.push(("name", "Spring"));
        generate(&parsed(&[], &opts), &mut rt).unwrap();
        assert!(urls.borrow().is_empty());
        let out = out.borrow().concat();
        let v = json::parse(&out).unwrap();
        assert_eq!(
            text(&v, "url").as_deref(),
            Some("https://api.purchasely.io/mcp/client")
        );
        let params = get(get(&v, "body").unwrap(), "params").unwrap();
        assert_eq!(text(params, "name").as_deref(), Some("screens_generate"));
        assert_eq!(
            json::stringify(get(params, "arguments").unwrap(), None).unwrap(),
            r#"{"application_id":"app_1","brief":"A spring sale paywall","layout":"scroll","display_mode":"full_screen","name":"Spring"}"#
        );
    }

    #[test]
    fn generate_starts_a_run_then_waits_until_it_ends() {
        let (mut rt, urls, reqs, out) = runtime_with(&[], None, vec![INIT, STARTED, COMPLETED]);
        login(&rt);
        generate(&parsed(&[], &generate_opts()), &mut rt).unwrap();
        let bodies = bodies(&reqs);
        assert_eq!(bodies.len(), 3, "{bodies:?}");
        assert!(bodies[1].contains(r#""name":"screens_generate","arguments":{"application_id":"app_1","brief":"A spring sale paywall","layout":"scroll","display_mode":"full_screen"}"#), "{}", bodies[1]);
        assert!(bodies[2].contains(r#""name":"screens_generation_status","arguments":{"application_id":"app_1","id":"run_1"}"#), "{}", bodies[2]);
        // The run asked to be read again after 30 s (the limiter adds its own short waits).
        let waited = rt.d.host.now() - 1_000_000;
        assert!((30_000..33_000).contains(&waited), "{waited}");
        let out = out.borrow().concat();
        assert!(
            out.contains("\"screen_id\": \"pres_9\"") && out.contains("\"id\": \"run_1\""),
            "{out}"
        );
        assert!(!out.contains("at_secret") && !out.contains("rt_secret"));
        assert!(urls.borrow().iter().all(|u| !u.contains("secret")));
    }

    #[test]
    fn no_wait_prints_the_run_at_once() {
        let (mut rt, _, reqs, out) = runtime_with(&[], None, vec![INIT, STARTED]);
        login(&rt);
        let mut opts = generate_opts();
        opts.push(("no-wait", "true"));
        generate(&parsed(&[], &opts), &mut rt).unwrap();
        assert_eq!(reqs.borrow().len(), 2);
        assert!(out.borrow().concat().contains("\"status\": \"pending\""));
    }

    #[test]
    fn a_run_still_running_after_ten_minutes_times_out() {
        let running: Answer = (
            "screens_generation_status",
            200,
            r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_1\",\"status\":\"running\"}}"}]}}"#,
        );
        let (mut rt, _, _, _) = runtime_with(&[], None, vec![INIT, STARTED, running]);
        login(&rt);
        let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
        assert_eq!(e.code, "TIMEOUT");
        assert!(
            e.message()
                .contains("screens generation-status run_1 --app app_1 --env prod"),
            "{e:?}"
        );
    }

    #[test]
    fn the_wait_never_goes_past_ten_minutes() {
        let slow: Answer = (
            "screens_generation_status",
            200,
            r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_1\",\"status\":\"running\",\"check_again_in_seconds\":900}}"}]}}"#,
        );
        let (mut rt, _, _, _) = runtime_with(&[], None, vec![INIT, STARTED, slow]);
        login(&rt);
        let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
        assert_eq!(e.code, "TIMEOUT");
        let waited = rt.d.host.now() - 1_000_000;
        assert!(waited <= WAIT_MS + 10_000, "{waited}");
    }

    #[test]
    fn an_answer_without_a_run_id_fails_at_once() {
        let odd: Answer = (
            "\"screens_generate\"",
            200,
            r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"{\"something\":{}}"}]}}"#,
        );
        let (mut rt, _, reqs, _) = runtime_with(&[], None, vec![INIT, odd]);
        login(&rt);
        let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
        assert_eq!(e.code, "RUN_ID_MISSING");
        assert_eq!(reqs.borrow().len(), 2, "no status read with an empty id");
    }

    fn started_with(seconds: u32) -> Answer {
        let text = format!(
            r#"{{"jsonrpc":"2.0","id":2,"result":{{"content":[{{"type":"text","text":"{{\"screen_generation\":{{\"id\":\"run_1\",\"status\":\"pending\",\"check_again_in_seconds\":{seconds}}}}}"}}]}}}}"#
        );
        (
            "\"screens_generate\"",
            200,
            Box::leak(text.into_boxed_str()),
        )
    }

    #[test]
    fn a_failed_poll_keeps_the_run_id_and_the_recovery_command() {
        let forbidden: Answer = (
            "screens_generation_status",
            200,
            r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"{\"ok\":false,\"error\":{\"code\":\"FORBIDDEN\",\"messages\":[\"missing scope experiences.screens:view\"]}}"}],"isError":true}}"#,
        );
        let (mut rt, _, _, _) = runtime_with(&[], None, vec![INIT, STARTED, forbidden]);
        login(&rt);
        let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::FORBIDDEN, "FORBIDDEN"));
        let all = e.message();
        assert!(all.contains("missing scope"), "{all}");
        assert!(
            all.contains("screens generation-status run_1 --app app_1 --env prod"),
            "{all}"
        );
        assert_eq!(e.extra.get("run_id"), Some(&string("run_1")));
    }

    #[test]
    fn no_poll_starts_once_the_deadline_has_passed() {
        // The run asks to be read again in 10 minutes: the sleep ends on the deadline.
        let (mut rt, _, reqs, _) = runtime_with(&[], None, vec![INIT, started_with(600)]);
        login(&rt);
        let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
        assert_eq!(e.code, "TIMEOUT", "{e:?}");
        assert_eq!(
            reqs.borrow().len(),
            2,
            "no status read at or after the deadline"
        );
    }

    #[test]
    fn the_last_poll_waits_only_for_the_time_left() {
        let (mut rt, _, reqs, out) =
            runtime_with(&[], None, vec![INIT, started_with(595), COMPLETED]);
        login(&rt);
        generate(&parsed(&[], &generate_opts()), &mut rt).unwrap();
        let reqs = reqs.borrow();
        assert_eq!(reqs.len(), 3);
        assert!(reqs[2].timeout_ms <= 5_000, "{}", reqs[2].timeout_ms);
        // A completion that comes back before the time is out counts.
        assert!(out.borrow().concat().contains("pres_9"));
    }

    const WITH_QR: Answer = (
        "screens_generation_status",
        200,
        r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_1\",\"status\":\"completed\",\"screen_id\":\"pres_9\",\"preview_url\":\"https://p.test/x\",\"preview_qr\":\"QR_TOP\\nQR_BOTTOM\"}}"}]}}"#,
    );

    #[test]
    fn a_person_gets_the_qr_code_as_lines_and_a_script_gets_it_in_the_json() {
        let mut opts = generate_opts();
        opts.push(("output", "table"));
        let (mut rt, _, _, out) = runtime_with(&[], None, vec![INIT, STARTED, WITH_QR]);
        rt.d.stdout_tty = true;
        login(&rt);
        generate(&parsed(&[], &opts), &mut rt).unwrap();
        let table = out.borrow().concat();
        assert!(table.contains("QR_TOP\nQR_BOTTOM\n"), "{table}");
        assert!(!table.contains("preview_qr"), "{table}");

        // --output table in a pipe: nobody scans it, the table keeps preview_qr.
        let (mut rt, _, _, out) = runtime_with(&[], None, vec![INIT, STARTED, WITH_QR]);
        login(&rt);
        generate(&parsed(&[], &opts), &mut rt).unwrap();
        assert!(out.borrow().concat().contains("preview_qr"));

        let (mut rt, _, _, out) = runtime_with(&[], None, vec![INIT, STARTED, WITH_QR]);
        login(&rt);
        generate(&parsed(&[], &generate_opts()), &mut rt).unwrap();
        let json = out.borrow().concat();
        assert!(
            json.contains(r#""preview_qr": "QR_TOP\nQR_BOTTOM""#),
            "{json}"
        );
    }

    #[test]
    fn a_rate_limit_pause_never_goes_past_the_deadline() {
        // 10 s are left when the read answers 429; the pause of a 429 is 60 s (no Retry-After: the fallback).
        let limited: Answer = ("screens_generation_status", 429, "{}");
        let (mut rt, _, _, _) = runtime_with(&[], None, vec![INIT, started_with(590), limited]);
        login(&rt);
        let start = rt.d.host.now();
        let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
        assert!(
            rt.d.host.now() - start <= WAIT_MS + 5_000,
            "slept past the deadline"
        );
        assert_eq!(e.code, "TIMEOUT", "{e:?}");
        assert!(
            e.message()
                .contains("screens generation-status run_1 --app app_1 --env prod"),
            "{e:?}"
        );
    }

    #[test]
    fn a_failed_run_exits_with_its_reason() {
        let failed: Answer = (
            "screens_generation_status",
            200,
            r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_1\",\"status\":\"failed\",\"error\":\"The brief names no offer.\"}}"}]}}"#,
        );
        let (mut rt, _, _, _) = runtime_with(&[], None, vec![INIT, STARTED, failed]);
        login(&rt);
        let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
        assert_eq!(e.code, "RUN_FAILED");
        assert!(e.message().contains("The brief names no offer."), "{e:?}");
    }

    #[test]
    fn ai_edit_sends_the_screen_and_the_instruction() {
        let started: Answer = (
            "\"screens_edit\"",
            200,
            r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_2\",\"status\":\"pending\"}}"}]}}"#,
        );
        let (mut rt, _, reqs, _) = runtime_with(&[], None, vec![INIT, started]);
        login(&rt);
        let p = parsed(
            &["pres_1"],
            &[
                ("app", "app_1"),
                ("env", "prod"),
                ("prompt", "Make it green"),
                ("no-wait", "true"),
            ],
        );
        ai_edit(&p, &mut rt).unwrap();
        assert!(bodies(&reqs)[1].contains(
            r#""arguments":{"application_id":"app_1","id":"pres_1","instruction":"Make it green"}"#
        ));
    }

    #[test]
    fn copy_takes_only_https_screenshots() {
        let (mut rt, urls, _, _) = runtime_with(&[], None, vec![]);
        login(&rt);
        let p = parsed(
            &[],
            &[
                ("app", "app_1"),
                ("env", "prod"),
                ("mode", "adapted"),
                ("screenshot", "https://x.test/a.png"),
                ("screenshot", "http://x.test/b.png"),
            ],
        );
        let e = copy(&p, &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::USAGE);
        assert!(urls.borrow().is_empty());
    }

    #[test]
    fn copy_sends_the_screenshots_in_order_and_the_mode() {
        let started: Answer = (
            "\"screens_copy\"",
            200,
            r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_3\",\"status\":\"pending\"}}"}]}}"#,
        );
        let (mut rt, _, reqs, _) = runtime_with(&[], None, vec![INIT, started]);
        login(&rt);
        let p = parsed(
            &[],
            &[
                ("app", "app_1"),
                ("env", "prod"),
                ("mode", "identical"),
                ("screenshot", "https://x.test/a.png"),
                ("screenshot", "https://x.test/b.png"),
                ("no-wait", "true"),
            ],
        );
        copy(&p, &mut rt).unwrap();
        assert!(bodies(&reqs)[1].contains(r#""arguments":{"application_id":"app_1","screenshots":["https://x.test/a.png","https://x.test/b.png"],"mode":"identical"}"#), "{:?}", bodies(&reqs));
    }

    #[test]
    fn generation_status_reads_one_run_without_env() {
        let (mut rt, _, reqs, out) = runtime_with(&[], None, vec![INIT, COMPLETED]);
        login(&rt);
        status(&parsed(&["run_1"], &[("app", "app_1")]), &mut rt).unwrap();
        assert_eq!(reqs.borrow().len(), 2);
        assert!(out.borrow().concat().contains("pres_9"));
    }

    #[test]
    fn read_only_and_demo_modes_send_nothing() {
        for (var, exit) in [
            ("PURCHASELY_READ_ONLY", EXIT::REFUSED),
            ("PURCHASELY_DEMO", EXIT::REFUSED),
        ] {
            let (mut rt, urls, _, _) = runtime_with(&[(var, "1")], None, vec![]);
            login(&rt);
            let e = generate(&parsed(&[], &generate_opts()), &mut rt).unwrap_err();
            assert_eq!(e.exit, exit, "{var}: {e:?}");
            assert!(urls.borrow().is_empty(), "{var}: {:?}", urls.borrow());
        }
        let (mut rt, urls, _, _) = runtime_with(&[("PURCHASELY_DEMO", "1")], None, vec![]);
        login(&rt);
        let e = status(&parsed(&["run_1"], &[("app", "app_1")]), &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::NOT_FOUND);
        assert!(urls.borrow().is_empty());
    }
}
