//! `support`, `support new`, `support show` and `support reply`: the support conversations of the account, as
//! on the client portal. The browser login mints a 15-minute support token for each command; Percy and the
//! team answer in the conversation. The HTTP shapes are in `core/support_api.rs`.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        demo,
        errors::{CliError, EXIT, usage},
        http::{read_only_error, uuid},
        json::{self, Value},
        oauth,
        output::{self, EmitOptions, safe},
        runtime::{self, Runtime},
        support_api::{Api, Call, get, mint_url, support_url, text},
    },
    management::request::encode_component,
};
use std::collections::HashSet;

/// Between two reads of the conversation by `--wait`.
const POLL_MS: i64 = 5_000;
const WAIT_MINUTES: i64 = 10;
const MAX_WAIT_MINUTES: i64 = 30;
const MAX_CONTENT: usize = 10_000;
const MAX_TITLE: usize = 200;
/// The `context` of a ticket: flag, key of the body.
const CONTEXT: [(&str, &str); 6] = [
    ("audience", "audience_id"),
    ("screen", "screen_id"),
    ("placement", "placement_id"),
    ("flow", "flow_id"),
    ("campaign", "campaign_id"),
    ("ab-test", "ab_test_id"),
];

fn string(s: &str) -> Value {
    Value::from(s.to_owned())
}

/// An id or a context value goes in a path, a query or a body: the same alphabet as the server.
fn token(value: &str, what: &str) -> Result<(), CliError> {
    let ok = !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
        && value.bytes().any(|b| b != b'.');
    if ok {
        Ok(())
    } else {
        Err(usage(format!(
            "{what} takes letters, digits and _ . : - only (at most 128)."
        )))
    }
}

/// One shell word: plain when it is made of safe characters, else in single quotes.
fn sh(arg: &str) -> String {
    let plain = !arg.is_empty()
        && arg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:/=@%+-".contains(&b));
    if plain {
        arg.to_owned()
    } else {
        format!("'{}'", arg.replace('\'', "'\\''"))
    }
}

/// An id that the server sent: only the alphabet of an id we accept may reach a command or a cursor.
fn valid_id(id: &str) -> bool {
    token(id, "id").is_ok()
}
fn msg_id(m: &Value) -> Option<String> {
    text(m, "id").filter(|i| valid_id(i))
}

/// Runs a command and prints the status line once: `login=browser` after the login was read, else
/// `login=unread` (a dry run, a refusal, a usage error).
fn run(
    p: &Parsed,
    rt: &mut Runtime,
    write: bool,
    first: &Call,
    body: impl FnOnce(&Runtime, &Api, &str) -> Result<(), CliError>,
) -> Result<(), CliError> {
    let printed = std::cell::Cell::new(false);
    let result = run_call(p, rt, write, first, &printed, body);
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
    write: bool,
    first: &Call,
    printed: &std::cell::Cell<bool>,
    body: impl FnOnce(&Runtime, &Api, &str) -> Result<(), CliError>,
) -> Result<(), CliError> {
    let env = rt.env(p.opt("env"))?;
    if write && p.opt("env").is_none() {
        return Err(CliError::new(
            EXIT::REFUSED,
            "REFUSED",
            vec!["A write needs --env prod or --env staging. Add it, also with --dry-run.".into()],
        ));
    }
    if p.flag("dry-run") {
        crate::run::status_line(rt, &env, "oauth", "login=unread");
        printed.set(true);
        let request = |method: &str, url: String, bearer: &str, body: Option<&Value>| {
            let mut fields = vec![
                ("method".into(), string(method)),
                ("url".into(), Value::from(url)),
                (
                    "headers".into(),
                    Value::Object(vec![(
                        "Authorization".into(),
                        Value::from(format!("Bearer {bearer}")),
                    )]),
                ),
            ];
            if let Some(body) = body {
                fields.push(("body".into(), body.clone()));
            }
            Value::Object(fields)
        };
        let requests = Value::Array(vec![
            request("POST", mint_url(&env), "<browser login>", None),
            request(
                first.method,
                format!("{}{}", support_url(&env), first.path),
                "<support token>",
                first.body.as_ref(),
            ),
        ]);
        rt.d.host.stdout(&format!(
            "{}\n",
            json::stringify_pretty(&requests).unwrap_or_default()
        ));
        return Ok(());
    }
    // Refused before the login is read: a refresh or a mint would already be a request.
    if demo::enabled(&rt.d) {
        return Err(if write {
            demo::write_error()
        } else {
            CliError::new(
                EXIT::NOT_FOUND,
                "NOT_FOUND",
                vec![format!(
                    "Demo mode (PURCHASELY_DEMO=1) has no sample support conversations. Run `{} demo` for the commands to try.",
                    rt.d.name
                )],
            )
        });
    }
    if write && rt.read_only() {
        return Err(read_only_error(&rt.d));
    }
    let login = match oauth::access_token(rt, &env) {
        Ok(login) => {
            crate::run::status_line(rt, &env, "oauth", "login=browser");
            printed.set(true);
            login
        }
        Err(e) => {
            crate::run::status_line(
                rt,
                &env,
                "oauth",
                if e.code == "UNAUTHORIZED" {
                    "login=-"
                } else {
                    "login=unreadable"
                },
            );
            printed.set(true);
            return Err(support_login(rt, &env, e));
        }
    };
    let rate = rt.rate("support", p.opt("rate"), p.flag("i-asked-backend"))?;
    let api = Api::new(rt, &env, login, p.opt("reason").map(str::to_owned), rate);
    body(rt, &api, &env)
}

/// A missing or spent login: the support command to run, with the env of this command.
fn support_login(rt: &Runtime, env: &str, mut e: CliError) -> CliError {
    if e.code == "UNAUTHORIZED" {
        e.messages = vec![format!(
            "No browser login with the support consent. Run `{} auth login --browser --env {env}`.",
            rt.d.name
        )];
    }
    e
}

fn emit(
    p: &Parsed,
    rt: &Runtime,
    env: &str,
    value: &Value,
    columns: Option<&[&str]>,
) -> Result<(), CliError> {
    output::emit(
        &rt.d,
        value,
        &EmitOptions {
            table: output::wants_table(&rt.d, p.opt("output"), p.opt("out")),
            out: p.opt("out").map(str::to_owned),
            env: env.into(),
            name: "support".into(),
            columns: columns.map(|c| c.iter().map(|s| (*s).to_owned()).collect()),
            width: rt.d.columns.unwrap_or(120) as usize,
            ..EmitOptions::default()
        },
    )
}

fn messages(answer: &Value) -> Vec<Value> {
    match get(answer, "messages") {
        Some(Value::Array(items)) => items.clone(),
        _ => vec![],
    }
}
fn conversation_status(answer: &Value) -> String {
    get(answer, "conversation")
        .and_then(|c| text(c, "status"))
        .unwrap_or_default()
}
/// The cursor of an answer: its `anchor`, at the top or in the conversation.
fn anchor_of(answer: &Value) -> Option<String> {
    text(answer, "anchor")
        .or_else(|| get(answer, "conversation").and_then(|c| text(c, "anchor")))
        .filter(|a| valid_id(a))
}

fn show_call(id: &str, after: Option<&str>) -> Call {
    let query = after.map_or(String::new(), |a| format!("?after={}", encode_component(a)));
    Call {
        method: "GET",
        path: format!("/portal/api/conversations/{}{query}", encode_component(id)),
        template: "/portal/api/conversations/:id",
        body: None,
    }
}

/// What a wait ends with: the new messages, why it stopped, and the conversation of the last read.
type Waited = (Vec<Value>, &'static str, Option<Value>, Option<String>);

/// Reads the conversation after `after` and follows `has_more` to the end. A page whose anchor does not
/// move stops the loop: the server must never keep the CLI there.
fn thread(api: &Api, id: &str, after: Option<&str>) -> Result<Value, CliError> {
    let mut after = after.map(str::to_owned);
    let mut all = api.send(&show_call(id, after.as_deref()))?;
    while matches!(get(&all, "has_more"), Some(Value::Bool(true))) {
        let next = anchor_of(&all);
        if next.is_none() || next == after {
            break;
        }
        after = next;
        let mut page = api.send(&show_call(id, after.as_deref()))?;
        let mut merged = messages(&all);
        merged.extend(messages(&page));
        if let Value::Object(fields) = &mut page {
            fields.retain(|(k, _)| k != "messages");
            fields.push(("messages".into(), Value::Array(merged)));
        }
        all = page;
    }
    Ok(all)
}

/// The operation id of a write: the one of `--operation-id` (a resume), else a new one.
fn operation_id(p: &Parsed) -> Result<String, CliError> {
    match p.opt("operation-id") {
        Some(op) => {
            let groups: Vec<usize> = op.split('-').map(str::len).collect();
            if groups == [8, 4, 4, 4, 12] && op.bytes().all(|b| b == b'-' || b.is_ascii_hexdigit())
            {
                Ok(op.to_owned())
            } else {
                Err(usage("--operation-id is a UUID."))
            }
        }
        None if p.flag("dry-run") => Ok("<operation id>".into()),
        None => Ok(uuid()),
    }
}

/// The command that resumes a write with its operation id, every word quoted for a shell.
fn resume_command(rt: &Runtime, resume: &str, env: &str, op: &str) -> String {
    let words: Vec<String> = resume.split(' ').map(sh).collect();
    format!(
        "{} {} --env {} --operation-id {}",
        sh(&rt.d.name),
        words.join(" "),
        sh(env),
        sh(op)
    )
}

/// An error that follows a POST that left: unless the server refused it cleanly, the write may exist, so the
/// error keeps its code, and names the command that resumes with the same operation id.
fn after_post(
    rt: &Runtime,
    mut e: CliError,
    env: &str,
    op: &str,
    resume: &str,
    saved: bool,
) -> CliError {
    const CLEAN: [&str; 11] = [
        "VALIDATION_FAILED",
        "OPERATION_CONFLICT",
        "UNAUTHORIZED",
        "FORBIDDEN",
        "INSUFFICIENT_SCOPE",
        "SUPPORT_DISABLED",
        "FORBIDDEN_CLIENT",
        "NOT_FOUND",
        "RATE_LIMITED",
        "ADMINISTRATOR_UNKNOWN",
        "REFUSED",
    ];
    let dispatch = e.code == "DISPATCH_FAILED";
    if !(saved || dispatch || !CLEAN.contains(&e.code.as_str())) {
        return e;
    }
    let known = if saved || dispatch {
        "Support saved the request."
    } else {
        "Support may or may not have saved the request."
    };
    let mut messages = if dispatch { vec![] } else { e.messages.clone() };
    messages.push(format!(
        "{known} Run `{}` again with the same message and options to finish it.",
        resume_command(rt, resume, env, op)
    ));
    e.messages = messages;
    e.extra.insert("operation_id".into(), string(op));
    e
}

/// Sends a write. Support saved it but could not start Percy (503 dispatch_failed): the same request again
/// finishes the dispatch.
fn send_with(
    rt: &Runtime,
    env: &str,
    op: &str,
    resume: &str,
    mut send: impl FnMut() -> Result<Value, CliError>,
) -> Result<Value, CliError> {
    let mut committed = false;
    let mut result = send();
    if matches!(&result, Err(e) if e.code == "DISPATCH_FAILED") {
        committed = true;
        result = send();
    }
    result.map_err(|e| after_post(rt, e, env, op, resume, committed))
}

fn send_write(
    rt: &Runtime,
    api: &Api,
    env: &str,
    call: &Call,
    op: &str,
    resume: &str,
) -> Result<Value, CliError> {
    send_with(rt, env, op, resume, || api.send(call))
}

/// The write went through but its output failed (a file that cannot be written): the error keeps its code
/// and names the conversation, the operation id and a read-only command.
fn sent(rt: &Runtime, mut e: CliError, env: &str, id: &str, op: &str) -> CliError {
    if !e.extra.contains_key("conversation_id") {
        e.extra.insert("operation_id".into(), string(op));
        e.extra.insert("conversation_id".into(), string(id));
        e.messages.push(format!(
            "The request was sent. Read the conversation with `{} support show {} --env {}`.",
            sh(&rt.d.name),
            sh(id),
            sh(env)
        ));
    }
    e
}

/// The request went through: a failure of the follow-up keeps its code and names the conversation and a
/// read-only command to continue with, from the last anchor when the wait knew one.
fn recover(rt: &Runtime, mut e: CliError, env: &str, id: &str) -> CliError {
    if !e.extra.contains_key("conversation_id") {
        e.extra.insert("conversation_id".into(), string(id));
        let after = e
            .extra
            .get("anchor")
            .and_then(Value::as_str)
            .filter(|a| valid_id(a))
            .map(|a| format!(" --after {}", sh(&a)))
            .unwrap_or_default();
        e.messages.push(format!(
            "The request was sent. Read the conversation with `{} support show {} --wait{after} --env {}`.",
            sh(&rt.d.name),
            sh(id),
            sh(env)
        ));
    }
    e
}

/// What a human reads: the conversation line, then each message. Every text of the server is made safe.
fn render(id: &str, answer: &Value, new: &[Value]) -> String {
    let conversation = get(answer, "conversation").cloned().unwrap_or(Value::Null);
    let mut out = format!("conversation {}", safe(id, false));
    // A field that the answer does not carry is left out: a reply answers with the status only.
    for key in ["status", "state"] {
        if let Some(v) = text(&conversation, key) {
            out.push_str(&format!("  {key}={}", safe(&v, false)));
        }
    }
    if let Some(pending) = get(&conversation, "percy_pending") {
        let pending = json::stringify(pending, None).unwrap_or_default();
        out.push_str(&format!("  percy_pending={pending}"));
    }
    out.push('\n');
    // The answer of a write holds the message that was sent: it opens the transcript.
    let sent: Vec<Value> = get(answer, "message").cloned().into_iter().collect();
    for m in sent.iter().chain(messages(answer).iter()).chain(new) {
        out.push_str(&format!(
            "\n[{}] {}  {}\n{}\n",
            safe(&text(m, "role").unwrap_or_default(), false),
            safe(&text(m, "author_name").unwrap_or_default(), false),
            safe(&text(m, "created_at").unwrap_or_default(), false),
            safe(&text(m, "content").unwrap_or_default(), true)
        ));
    }
    out
}

fn is_human(p: &Parsed, rt: &Runtime) -> bool {
    output::wants_table(&rt.d, p.opt("output"), p.opt("out")) && p.opt("out").is_none()
}

/// Prints the answer of a command that reads or follows a conversation.
fn present(
    p: &Parsed,
    rt: &Runtime,
    env: &str,
    id: &str,
    mut answer: Value,
    waited: Option<Waited>,
) -> Result<(), CliError> {
    let new = waited.as_ref().map(|w| w.0.clone()).unwrap_or_default();
    let new_waited = waited.is_some();
    let errored = waited.as_ref().is_some_and(|w| w.1 == "status_error");
    if let (Some((new_messages, stopped, latest, last)), Value::Object(fields)) =
        (waited, &mut answer)
    {
        // The conversation of the read that stopped the wait, not of the first read.
        if let Some(latest) = latest {
            fields.retain(|(k, _)| k != "conversation");
            fields.push(("conversation".into(), latest));
        }
        // The root anchor is the last message that the command consumed, whenever the answer came.
        if let Some(last) = last {
            fields.retain(|(k, _)| k != "anchor");
            fields.push(("anchor".into(), string(&last)));
        }
        fields.push(("new_messages".into(), Value::Array(new_messages)));
        fields.push(("stopped_by".into(), string(stopped)));
    }
    if is_human(p, rt)
        && (errored || new_waited || matches!(rt.command.as_deref(), Some("support show")))
    {
        rt.d.host.stdout(&render(id, &answer, &new));
    } else {
        emit(p, rt, env, &answer, None)?;
    }
    if errored {
        let mut e = CliError::new(
            EXIT::GENERIC,
            "CONVERSATION_ERROR",
            vec![format!(
                "The conversation status is error and no answer came. Read it again with `{} support show {} --env {}`.",
                sh(&rt.d.name),
                sh(id),
                sh(env)
            )],
        );
        e.extra.insert("conversation_id".into(), string(id));
        return Err(e);
    }
    Ok(())
}

fn wait_minutes(p: &Parsed) -> Result<i64, CliError> {
    match p.opt("timeout") {
        None => Ok(WAIT_MINUTES),
        Some(v) => v
            .parse::<i64>()
            .ok()
            .filter(|m| (1..=MAX_WAIT_MINUTES).contains(m))
            .ok_or_else(|| {
                usage(format!(
                    "--timeout is a number of minutes, 1 to {MAX_WAIT_MINUTES}."
                ))
            }),
    }
}

/// What one read holds: its new messages (ids not in `seen`, which grows), whether one of them is from
/// Percy or the team, and the status.
fn inspect(answer: &Value, seen: &mut HashSet<String>) -> (Vec<Value>, bool, String) {
    let mut fresh = vec![];
    for m in messages(answer) {
        if let Some(mid) = msg_id(&m)
            && seen.insert(mid)
        {
            fresh.push(m);
        }
    }
    let answered = fresh
        .iter()
        .any(|m| text(m, "role").is_some_and(|r| r != "you"));
    (fresh, answered, conversation_status(answer))
}

/// Reads the conversation after `anchor` every 5 s. It stops on a new public message whose role is not `you`,
/// or on the status `error`, and it prints only what the server sent. `seen` holds the ids that the
/// command already has: a message with a seen id, or with no id, is not new. At the deadline it fails and
/// names the command that resumes the wait.
#[allow(clippy::too_many_arguments)]
fn wait(
    rt: &Runtime,
    api: &Api,
    env: &str,
    id: &str,
    mut anchor: Option<String>,
    mut seen: HashSet<String>,
    minutes: i64,
    mut new: Vec<Value>,
) -> Result<Waited, CliError> {
    let deadline = rt.d.host.now() + minutes * 60_000;
    api.set_deadline(deadline);
    let timeout = |anchor: &Option<String>| {
        let after = anchor
            .as_ref()
            .map(|a| format!(" --after {}", sh(a)))
            .unwrap_or_default();
        let mut e = CliError::new(
            EXIT::GENERIC,
            "TIMEOUT",
            vec![format!(
                "No answer after {minutes} minutes. Resume with `{} support show {} --wait{after} --env {}`.",
                sh(&rt.d.name),
                sh(id),
                sh(env)
            )],
        );
        e.extra.insert("conversation_id".into(), string(id));
        if let Some(a) = anchor {
            e.extra.insert("anchor".into(), string(a));
        }
        e
    };
    let mut printed = String::new();
    loop {
        let left = deadline - rt.d.host.now();
        if left <= 0 {
            return Err(timeout(&anchor));
        }
        rt.d.host.sleep(POLL_MS.min(left));
        if deadline - rt.d.host.now() <= 0 {
            return Err(timeout(&anchor));
        }
        let answer = match thread(api, id, anchor.as_deref()) {
            Ok(answer) => answer,
            Err(e) if e.code == "TIMEOUT" => return Err(timeout(&anchor)),
            // The last anchor goes with the error: the recovery command reads from it.
            Err(mut e) => {
                if let Some(a) = &anchor {
                    e.extra.insert("anchor".into(), string(a));
                }
                return Err(e);
            }
        };
        let (fresh, answered, status) = inspect(&answer, &mut seen);
        // The cursor only moves forward: the server's anchor, else the last message that came.
        if let Some(next) = anchor_of(&answer).or_else(|| fresh.last().and_then(msg_id)) {
            anchor = Some(next);
        }
        new.extend(fresh);
        // The status line shows once, then again only when the status changes.
        if status != printed {
            rt.d.host.stderr(&format!(
                "conversation={id} status={}\n",
                safe(&status, false)
            ));
            printed = status.clone();
        }
        let latest = get(&answer, "conversation").cloned();
        if answered {
            return Ok((new, "message", latest, anchor));
        }
        if status == "error" {
            return Ok((new, "status_error", latest, anchor));
        }
    }
}

fn list(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let mut query = vec![];
    for (flag, key) in [
        ("status", "status"),
        ("limit", "limit"),
        ("cursor", "cursor"),
    ] {
        if let Some(v) = p.opt(flag) {
            if flag == "limit" && v.parse::<u32>().ok().filter(|n| *n >= 1).is_none() {
                return Err(usage("--limit is a number above 0."));
            }
            query.push(format!("{key}={}", encode_component(v)));
        }
    }
    let path = if query.is_empty() {
        "/portal/api/conversations".to_owned()
    } else {
        format!("/portal/api/conversations?{}", query.join("&"))
    };
    let call = Call {
        method: "GET",
        path,
        template: "/portal/api/conversations",
        body: None,
    };
    run(p, rt, false, &call, |rt, api, env| {
        let answer = api.send(&call)?;
        // One list at the root, the cursor in `meta`: the table is the list.
        let cursor = get(&answer, "next_cursor").cloned().unwrap_or(Value::Null);
        let shaped = Value::Object(vec![
            (
                "conversations".into(),
                get(&answer, "conversations")
                    .cloned()
                    .unwrap_or(Value::Array(vec![])),
            ),
            (
                "meta".into(),
                Value::Object(vec![("next_cursor".into(), cursor)]),
            ),
        ]);
        emit(
            p,
            rt,
            env,
            &shaped,
            Some(&[
                "id",
                "title",
                "status",
                "last_activity_at",
                "unread_count",
                "mobile_application_name",
            ]),
        )?;
        // The cursor is in `meta`, which the table drops: a person needs the command for the next page.
        let human =
            output::wants_table(&rt.d, p.opt("output"), p.opt("out")) && p.opt("out").is_none();
        if human && let Some(cursor) = get(&answer, "next_cursor").and_then(Value::as_str) {
            let quoted = safe(&cursor, false).replace('\'', "'\\''");
            let mut line = format!("{} support list --env {}", sh(&rt.d.name), sh(env));
            for flag in ["status", "limit"] {
                if let Some(v) = p.opt(flag) {
                    line.push_str(&format!(
                        " --{flag} '{}'",
                        safe(v, false).replace('\'', "'\\''")
                    ));
                }
            }
            rt.d.host
                .stdout(&format!("\nNext page: {line} --cursor '{quoted}'\n"));
        }
        Ok(())
    })
}

fn message_text(p: &Parsed, rt: &Runtime) -> Result<String, CliError> {
    let message = match (p.opt("message"), p.opt("message-file")) {
        (Some(m), None) => m.to_owned(),
        (None, Some("-")) | (None, None) => rt.d.host.read_stdin(),
        (None, Some(file)) => std::fs::read_to_string(file)
            .map_err(|e| usage(format!("Cannot read --message-file {file}: {e}.")))?,
        _ => return Err(usage("Pass --message or --message-file, not both.")),
    };
    if message.trim().is_empty() {
        return Err(usage("The message is empty."));
    }
    if message.chars().count() > MAX_CONTENT {
        return Err(usage(format!(
            "The message is over {MAX_CONTENT} characters."
        )));
    }
    Ok(message)
}

/// Run after a write: print it, or follow it with `--wait`.
fn after_write(
    p: &Parsed,
    rt: &Runtime,
    api: &Api,
    env: &str,
    id: &str,
    answer: Value,
    minutes: i64,
) -> Result<(), CliError> {
    if !p.flag("wait") {
        if is_human(p, rt) {
            rt.d.host.stdout(&render(id, &answer, &[]));
            return Ok(());
        }
        return emit(p, rt, env, &answer, None);
    }
    if conversation_status(&answer) == "error" {
        let latest = get(&answer, "conversation").cloned();
        let last = anchor_of(&answer);
        return present(
            p,
            rt,
            env,
            id,
            answer,
            Some((vec![], "status_error", latest, last)),
        );
    }
    let mut seen = HashSet::new();
    if let Some(m) = get(&answer, "message").and_then(|m| text(m, "id")) {
        seen.insert(m);
    }
    let waited = wait(rt, api, env, id, anchor_of(&answer), seen, minutes, vec![])
        .map_err(|e| recover(rt, e, env, id))?;
    present(p, rt, env, id, answer, Some(waited))
}

fn new(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let content = message_text(p, rt)?;
    let title = match p.opt("title") {
        Some(t) => t.trim().to_owned(),
        None => content
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or_default()
            .trim()
            .chars()
            .take(80)
            .collect(),
    };
    if title.is_empty() || title.chars().count() > MAX_TITLE {
        return Err(usage(format!("--title is 1 to {MAX_TITLE} characters.")));
    }
    let minutes = wait_minutes(p)?;
    let op = operation_id(p)?;
    let mut fields = vec![
        ("operation_id".into(), string(&op)),
        ("title".into(), Value::from(title)),
        ("content".into(), Value::from(content)),
    ];
    if let Some(app) = p.opt("app") {
        token(app, "--app")?;
        fields.push(("mobile_application".into(), string(app)));
    }
    let mut context = vec![];
    for (flag, key) in CONTEXT {
        if let Some(v) = p.opt(flag) {
            token(v, &format!("--{flag}"))?;
            context.push((key.to_owned(), string(v)));
        }
    }
    if !context.is_empty() {
        fields.push(("context".into(), Value::Object(context)));
    }
    let call = Call {
        method: "POST",
        path: "/portal/api/tickets".into(),
        template: "/portal/api/tickets",
        body: Some(Value::Object(fields)),
    };
    run(p, rt, true, &call, |rt, api, env| {
        let answer = send_write(rt, api, env, &call, &op, "support new")?;
        let id = get(&answer, "conversation")
            .and_then(|c| text(c, "id"))
            .unwrap_or_default();
        // The id comes from the server and goes in a path and on stderr: the same alphabet as an id we take.
        if token(&id, "id").is_err() {
            return Err(after_post(
                rt,
                CliError::new(
                    EXIT::GENERIC,
                    "BAD_RESPONSE",
                    vec![
                        "Support answered with a conversation id that the CLI does not accept."
                            .into(),
                    ],
                ),
                env,
                &op,
                "support new",
                true,
            ));
        }
        after_write(p, rt, api, env, &id, answer, minutes).map_err(|e| sent(rt, e, env, &id, &op))
    })
}

fn conversation_id(p: &Parsed, command: &str) -> Result<String, CliError> {
    let id = p
        .arguments
        .first()
        .ok_or_else(|| usage(format!("support {command} needs a conversation id.")))?;
    token(id, "The conversation id")?;
    Ok(id.clone())
}

fn reply(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let id = conversation_id(p, "reply")?;
    let content = message_text(p, rt)?;
    let minutes = wait_minutes(p)?;
    let op = operation_id(p)?;
    let call = Call {
        method: "POST",
        path: format!(
            "/portal/api/conversations/{}/messages",
            encode_component(&id)
        ),
        template: "/portal/api/conversations/:id/messages",
        body: Some(Value::Object(vec![
            ("operation_id".into(), string(&op)),
            ("content".into(), Value::from(content)),
        ])),
    };
    run(p, rt, true, &call, |rt, api, env| {
        let answer = send_write(rt, api, env, &call, &op, &format!("support reply {id}"))?;
        after_write(p, rt, api, env, &id, answer, minutes).map_err(|e| sent(rt, e, env, &id, &op))
    })
}

fn show(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let id = conversation_id(p, "show")?;
    let minutes = wait_minutes(p)?;
    let after = p.opt("after");
    if let Some(a) = after {
        token(a, "--after")?;
    }
    let call = show_call(&id, after);
    run(p, rt, false, &call, |rt, api, env| {
        let answer = thread(api, &id, after)?;
        if !p.flag("wait") {
            return present(p, rt, env, &id, answer, None);
        }
        // A conversation that already ended, or an answer that came since `--after`, stops the wait at once.
        let mut seen = HashSet::new();
        let (fresh, answered, status) = inspect(&answer, &mut seen.clone());
        let latest = get(&answer, "conversation").cloned();
        let last = anchor_of(&answer).or_else(|| fresh.last().and_then(msg_id));
        // With --after, every message after it is new, from this read and from the polls alike.
        let mut answer = answer;
        let carried = if after.is_some() {
            if let Value::Object(fields) = &mut answer {
                fields.retain(|(k, _)| k != "messages");
                fields.push(("messages".into(), Value::Array(vec![])));
            }
            fresh
        } else {
            vec![]
        };
        if after.is_some() && answered {
            return present(
                p,
                rt,
                env,
                &id,
                answer,
                Some((carried, "message", latest, last)),
            );
        }
        if status == "error" {
            return present(
                p,
                rt,
                env,
                &id,
                answer,
                Some((carried, "status_error", latest, last)),
            );
        }
        seen.extend(carried.iter().filter_map(msg_id));
        seen.extend(messages(&answer).iter().filter_map(msg_id));
        let anchor = last.or_else(|| after.map(str::to_owned));
        let waited = wait(rt, api, env, &id, anchor, seen, minutes, carried)?;
        present(p, rt, env, &id, answer, Some(waited))
    })
}

const AFTER_LOGIN: &str = "\nNeeds the browser login with the support consent: `purchasely auth login --browser`, and Support conversations checked on the consent page. Each command asks the API for a support token that lasts 15 minutes and keeps it in memory. It reads and writes only your own tickets, as the support portal does.\n";
const AFTER_WAIT: &str = "--wait reads the conversation every 5 seconds. It stops on a new message of Percy or of the team, or when the status is error, and prints only what the server sent. --timeout sets the minutes to wait (default 10, at most 30). At the end of the time it prints the command that resumes the wait.\n";

fn leaf(name: &str, description: &str, write: bool, waits: bool) -> Command {
    let mut command = Command::new(name).description(description);
    runtime::add_globals(&mut command);
    if write {
        command.options.extend([
            OptionDef::value("--message <text>", "the text of the message"),
            OptionDef::value(
                "--operation-id <uuid>",
                "resume a write that failed: the id that the error names (default: a new one)",
            ),
            OptionDef::value(
                "--message-file <path>",
                "read the message from a file, or - for stdin (stdin is the default)",
            ),
        ]);
    }
    if waits {
        command.options.extend([
            OptionDef::boolean("--wait", "wait for the answer of Percy or of the team"),
            OptionDef::value(
                "--timeout <minutes>",
                "how long --wait waits (default 10, at most 30)",
            ),
        ]);
    }
    command
}

fn list_options(command: &mut Command) {
    command.options.extend([
        OptionDef::value(
            "--status <status>",
            "waiting_for_client, waiting_for_us, escalated, resolved, open or closed",
        ),
        OptionDef::value(
            "--limit <n>",
            "conversations per page (the server caps it at 50)",
        ),
        OptionDef::value(
            "--cursor <cursor>",
            "the meta.next_cursor of the previous page",
        ),
    ]);
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    for name in [
        "support",
        "support list",
        "support new",
        "support show",
        "support reply",
    ] {
        rt.oauth_commands.insert(name.into());
    }
    let mut list_command = leaf("list", "List your support conversations", false, false);
    list_options(&mut list_command);
    list_command = list_command
        .after_help(format!(
            "{AFTER_LOGIN}\nExample:\n  purchasely support list --status waiting_for_client\n"
        ))
        .action(list);
    let mut new_command = leaf("new", "Open a support conversation", true, true);
    new_command.options.extend([
        OptionDef::value(
            "--title <text>",
            "the title (default: the first line of the message)",
        ),
        OptionDef::value("--app <app_id>", "the application of the request"),
        OptionDef::value("--screen <id>", "the screen of the request"),
        OptionDef::value("--placement <id>", "the placement of the request"),
        OptionDef::value("--flow <id>", "the flow of the request"),
        OptionDef::value("--campaign <id>", "the campaign of the request"),
        OptionDef::value("--ab-test <id>", "the A/B test of the request"),
        OptionDef::value("--audience <id>", "the audience of the request"),
    ]);
    new_command = new_command
        .after_help(format!("{AFTER_LOGIN}\nA write: it needs --env prod or --env staging, and --dry-run shows the requests. The context flags are sent with the ticket. The ticket reaches Percy first, then the team, as on the portal.\n{AFTER_WAIT}\nExample:\n  purchasely support new --env prod --app app_xxx --placement onboarding --message \"The paywall does not show\" --wait\n"))
        .action(new);
    let mut show_command = leaf("show", "Read a support conversation", false, true);
    show_command.options.push(OptionDef::value(
        "--after <message_id>",
        "only the messages after this one (a timeout names the id to resume with)",
    ));
    show_command = show_command.argument(Argument::required("<id>", "conversation id"));
    show_command = show_command
        .after_help(format!("{AFTER_LOGIN}\nReading a conversation marks it as read, as the portal does.\n{AFTER_WAIT}\nExample:\n  purchasely support show 3f1c2a9e-0000-4000-8000-000000000000 --wait\n"))
        .action(show);
    let mut reply_command = leaf("reply", "Reply in a support conversation", true, true)
        .argument(Argument::required("<id>", "conversation id"));
    reply_command = reply_command
        .after_help(format!("{AFTER_LOGIN}\nA write: it needs --env prod or --env staging.\n{AFTER_WAIT}\nExample:\n  purchasely support reply 3f1c2a9e-0000-4000-8000-000000000000 --env prod --message \"Thanks, it works now\"\n"))
        .action(reply);
    let mut support =
        Command::new("support").description("Your support conversations: list, open, read, reply");
    runtime::add_globals(&mut support);
    list_options(&mut support);
    support = support
        .after_help(format!(
            "{AFTER_LOGIN}\nWithout a subcommand it lists the conversations (support list).\n"
        ))
        .action(list);
    support
        .commands
        .extend([list_command, new_command, show_command, reply_command]);
    program.commands.push(support);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{
        app::testkit::{Answer, Requests, runtime_seq, runtime_seq_retry_after, take_stderr},
        oauth::{Tokens, save},
    };

    const MINT: Answer = (
        "api.purchasely.io/support/portal_token",
        200,
        r#"{"portal_token":"pt_secret","expires_at":"2030-01-01T00:00:00Z"}"#,
    );
    const LIST: Answer = (
        "support.purchasely.io/portal/api/conversations",
        200,
        r#"{"conversations":[{"id":"c1","title":"Bad\u001b]0;pwned\u0007 title","status":"waiting_for_us","last_activity_at":"2026-12-01T10:00:00Z","unread_count":0,"mobile_application_name":"App"}],"next_cursor":"cur1"}"#,
    );
    const CREATED: Answer = (
        "support.purchasely.io/portal/api/tickets",
        201,
        r#"{"conversation":{"id":"c1","title":"t","status":"collecting","state":"open","percy_pending":true},"message":{"id":"m1","role":"you","author_name":"Me","content":"hi","created_at":"2026-12-01T10:00:00Z"},"anchor":"m1"}"#,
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
    fn session(answers: Vec<Answer>) -> (Runtime, Requests, crate::core::app::testkit::Log) {
        let (rt, _, reqs, out) = runtime_seq(&[], answers);
        login(&rt);
        (rt, reqs, out)
    }
    fn header(r: &crate::core::deps::Request, name: &str) -> Option<String> {
        r.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.clone())
    }
    fn body_of(r: &crate::core::deps::Request) -> Value {
        json::parse(&String::from_utf8(r.body.clone().unwrap_or_default()).unwrap()).unwrap()
    }
    fn conv(status: &str, messages: &str, anchor: &str) -> String {
        format!(
            r#"{{"conversation":{{"id":"c1","status":"{status}","state":"open","percy_pending":false}},"messages":[{messages}],"anchor":"{anchor}"}}"#
        )
    }
    fn msg(id: &str, role: &str, content: &str) -> String {
        format!(
            r#"{{"id":"{id}","role":"{role}","author_name":"A","content":"{content}","created_at":"2026-12-01T10:00:00Z"}}"#
        )
    }
    /// Leaks a test body: the fake answers are `&'static str`.
    fn leak(s: String) -> &'static str {
        Box::leak(s.into_boxed_str())
    }
    const SHOW: &str = "support.purchasely.io/portal/api/conversations/c1";

    #[test]
    fn dry_run_prints_the_mint_and_the_request_with_placeholders_and_sends_nothing() {
        let (mut rt, reqs, out) = session(vec![]);
        new(
            &parsed(
                &[],
                &[
                    ("env", "staging"),
                    ("message", "The paywall is blank"),
                    ("app", "app_1"),
                    ("screen", "pres_1"),
                    ("dry-run", "true"),
                ],
            ),
            &mut rt,
        )
        .unwrap();
        assert!(reqs.borrow().is_empty());
        let v = json::parse(&out.borrow().concat()).unwrap();
        let Value::Array(items) = v else { panic!() };
        assert_eq!(
            text(&items[0], "url").as_deref(),
            Some("https://api-staging.purchasely.io/support/portal_token")
        );
        assert_eq!(
            text(get(&items[0], "headers").unwrap(), "Authorization").as_deref(),
            Some("Bearer <browser login>")
        );
        assert_eq!(
            text(&items[1], "url").as_deref(),
            Some("https://support-staging.purchasely.io/portal/api/tickets")
        );
        assert_eq!(
            text(get(&items[1], "headers").unwrap(), "Authorization").as_deref(),
            Some("Bearer <support token>")
        );
        let body = get(&items[1], "body").unwrap();
        assert_eq!(
            text(body, "operation_id").as_deref(),
            Some("<operation id>")
        );
        assert_eq!(text(body, "mobile_application").as_deref(), Some("app_1"));
        assert_eq!(
            text(get(body, "context").unwrap(), "screen_id").as_deref(),
            Some("pres_1")
        );
        assert!(!out.borrow().concat().contains("at_secret"));
    }

    #[test]
    fn a_write_needs_env_and_is_refused_in_read_only_and_demo_before_any_request() {
        let (mut rt, reqs, _) = session(vec![MINT, CREATED]);
        let e = new(&parsed(&[], &[("message", "hi")]), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::REFUSED, "REFUSED"));
        assert!(e.message().contains("--env"), "{e:?}");
        let opts = [("env", "prod"), ("message", "hi")];
        for (var, value) in [("PURCHASELY_READ_ONLY", "1"), ("PURCHASELY_DEMO", "1")] {
            let (mut rt, reqs2, _) = {
                let (rt, _, reqs, out) = runtime_seq(&[(var, value)], vec![MINT, CREATED]);
                login(&rt);
                (rt, reqs, out)
            };
            for e in [
                new(&parsed(&[], &opts), &mut rt).unwrap_err(),
                reply(&parsed(&["c1"], &opts), &mut rt).unwrap_err(),
            ] {
                assert_eq!(e.exit, EXIT::REFUSED, "{var} {e:?}");
            }
            assert!(reqs2.borrow().is_empty(), "{var}");
        }
        assert!(reqs.borrow().is_empty());
    }

    #[test]
    fn list_mints_a_token_then_reads_with_it_and_refuses_redirects() {
        let (mut rt, reqs, out) = session(vec![MINT, LIST]);
        list(
            &parsed(&[], &[("status", "escalated"), ("limit", "5")]),
            &mut rt,
        )
        .unwrap();
        let reqs = reqs.borrow();
        assert_eq!(reqs.len(), 2);
        assert_eq!(reqs[0].method, "POST");
        assert_eq!(
            reqs[0].url,
            "https://api.purchasely.io/support/portal_token"
        );
        assert_eq!(
            header(&reqs[0], "authorization").as_deref(),
            Some("Bearer at_secret")
        );
        assert_eq!(reqs[1].method, "GET");
        assert_eq!(
            reqs[1].url,
            "https://support.purchasely.io/portal/api/conversations?status=escalated&limit=5"
        );
        assert_eq!(
            header(&reqs[1], "authorization").as_deref(),
            Some("Bearer pt_secret")
        );
        assert!(reqs.iter().all(|r| r.refuse_redirect));
        // JSON is raw: the control characters stay in the data, escaped by JSON itself.
        let v = json::parse(&out.borrow().concat()).unwrap();
        assert_eq!(
            text(get(&v, "meta").unwrap(), "next_cursor").as_deref(),
            Some("cur1")
        );
        assert!(out.borrow().concat().contains("\\u001b"));
    }

    #[test]
    fn the_mint_is_authentication_so_read_only_lets_a_list_through() {
        let (rt, _, reqs, out) = runtime_seq(&[("PURCHASELY_READ_ONLY", "1")], vec![MINT, LIST]);
        login(&rt);
        let mut rt = rt;
        list(&parsed(&[], &[]), &mut rt).unwrap();
        assert_eq!(reqs.borrow()[0].method, "POST");
        assert!(out.borrow().concat().contains("conversations"));
    }

    #[test]
    fn a_table_makes_the_server_text_terminal_safe() {
        let (mut rt, _, out) = session(vec![MINT, LIST]);
        list(&parsed(&[], &[("output", "table")]), &mut rt).unwrap();
        let table = out.borrow().concat();
        assert!(
            table.contains("Bad\u{fffd}]0;pwned\u{fffd} title"),
            "{table:?}"
        );
        assert!(!table.contains('\u{1b}') && !table.contains('\u{7}'));
    }

    #[test]
    fn a_missing_support_consent_asks_for_a_new_login() {
        let (mut rt, _, _) = session(vec![(
            "api.purchasely.io/support/portal_token",
            403,
            r#"{"error":"insufficient_scope","scope":"support:conversations"}"#,
        )]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::FORBIDDEN, "INSUFFICIENT_SCOPE")
        );
        assert!(e.message().contains("auth login --browser"), "{e:?}");
        assert!(e.message().contains("Support conversations"), "{e:?}");
    }

    #[test]
    fn an_unavailable_backend_is_not_a_login_problem() {
        let (mut rt, _, _) = session(vec![
            MINT,
            (SHOW, 503, r#"{"error":"backend_unavailable"}"#),
        ]);
        let e = show(&parsed(&["c1"], &[]), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::GENERIC, "UNAVAILABLE"));
        assert!(e.message().contains("not a login problem"), "{e:?}");
        assert!(!e.message().contains("auth login"), "{e:?}");
    }

    #[test]
    fn a_401_from_support_mints_again_once_and_a_write_keeps_its_operation_id() {
        let (mut rt, reqs, _) = session(vec![
            MINT,
            (
                "support.purchasely.io/portal/api/tickets",
                401,
                r#"{"error":"unauthorized"}"#,
            ),
            (
                "api.purchasely.io/support/portal_token",
                200,
                r#"{"portal_token":"pt_second","expires_at":"2030-01-01T00:00:00Z"}"#,
            ),
            CREATED,
        ]);
        new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap();
        let reqs = reqs.borrow();
        assert_eq!(
            reqs.len(),
            4,
            "{:?}",
            reqs.iter().map(|r| &r.url).collect::<Vec<_>>()
        );
        assert_eq!(
            header(&reqs[1], "authorization").as_deref(),
            Some("Bearer pt_secret")
        );
        assert_eq!(
            header(&reqs[3], "authorization").as_deref(),
            Some("Bearer pt_second")
        );
        let (a, b) = (body_of(&reqs[1]), body_of(&reqs[3]));
        assert_eq!(a, b);
        let op = text(&a, "operation_id").unwrap();
        assert_eq!(op.len(), 36, "{op}");
        assert_eq!(text(&a, "title").as_deref(), Some("hi"));
    }

    #[test]
    fn a_second_401_stops_with_the_login_hint() {
        let (mut rt, reqs, _) = session(vec![MINT, (SHOW, 401, r#"{}"#)]);
        let e = show(&parsed(&["c1"], &[]), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::AUTH, "UNAUTHORIZED"));
        assert!(e.message().contains("auth login --browser"), "{e:?}");
        // mint, call, mint, call: no third round.
        assert_eq!(reqs.borrow().len(), 4);
    }

    #[test]
    fn a_redirect_is_refused_on_the_mint_and_on_the_call() {
        let (mut rt, _, _) = session(vec![("api.purchasely.io/support/portal_token", 302, "")]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::REFUSED);
        let (mut rt, _, _) = session(vec![MINT, (SHOW, 307, "")]);
        let e = show(&parsed(&["c1"], &[]), &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::REFUSED);
    }

    #[test]
    fn show_prints_a_human_thread_without_terminal_controls_and_json_raw() {
        let thread = conv(
            "waiting_for_client",
            &msg("m1", "support", "Try\\u001b[2J this\\u202e"),
            "m1",
        );
        let (mut rt, _, out) = session(vec![MINT, (SHOW, 200, leak(thread.clone()))]);
        rt.command = Some("support show".into());
        show(&parsed(&["c1"], &[("output", "table")]), &mut rt).unwrap();
        let human = out.borrow().concat();
        assert!(human.contains("Try\u{fffd}[2J this\u{fffd}"), "{human:?}");
        assert!(!human.contains('\u{1b}') && !human.contains('\u{202e}'));
        let (mut rt, _, out) = session(vec![MINT, (SHOW, 200, leak(thread))]);
        show(&parsed(&["c1"], &[("output", "json")]), &mut rt).unwrap();
        assert!(out.borrow().concat().contains('\u{202e}'));
    }

    #[test]
    fn an_error_text_of_the_server_stays_raw_in_the_error_and_escaped_in_its_json() {
        let (mut rt, _, _) = session(vec![
            MINT,
            (
                "support.purchasely.io/portal/api/tickets",
                422,
                r#"{"errors":["bad \u001b]0;x\u0007"]}"#,
            ),
        ]);
        let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
        assert!(e.message().contains('\u{1b}'), "{e:?}");
        assert!(!e.to_json().contains('\u{1b}'), "{}", e.to_json());
    }

    fn waiting(answers: Vec<Answer>) -> (Runtime, Requests, crate::core::app::testkit::Log) {
        let mut all = vec![MINT, CREATED];
        all.extend(answers);
        session(all)
    }
    fn wait_opts() -> Vec<(&'static str, &'static str)> {
        vec![("env", "prod"), ("message", "hi"), ("wait", "true")]
    }

    #[test]
    fn wait_follows_the_anchor_and_stops_on_a_new_message_of_the_team() {
        let first = leak(conv("collecting", &msg("m1", "you", "hi"), "m1"));
        let second = leak(conv(
            "waiting_for_client",
            &msg("m2", "percy", "Hello"),
            "m2",
        ));
        let (mut rt, reqs, out) = waiting(vec![(SHOW, 200, first), (SHOW, 200, second)]);
        new(&parsed(&[], &wait_opts()), &mut rt).unwrap();
        let reqs = reqs.borrow();
        let polls: Vec<_> = reqs
            .iter()
            .filter(|r| r.method == "GET")
            .map(|r| r.url.clone())
            .collect();
        assert_eq!(
            polls,
            [
                "https://support.purchasely.io/portal/api/conversations/c1?after=m1",
                "https://support.purchasely.io/portal/api/conversations/c1?after=m1"
            ]
        );
        let v = json::parse(&out.borrow().concat()).unwrap();
        assert_eq!(text(&v, "stopped_by").as_deref(), Some("message"));
        let Some(Value::Array(new)) = get(&v, "new_messages") else {
            panic!()
        };
        // The echo of the user's own message m1 is a duplicate: only m2 is new.
        assert_eq!(new.len(), 1, "{v:?}");
        assert_eq!(text(&new[0], "id").as_deref(), Some("m2"));
    }

    #[test]
    fn wait_prints_the_status_once_and_again_only_when_it_changes() {
        let quiet = leak(conv("collecting", &msg("m1", "you", "hi"), "m1"));
        let answer = leak(conv(
            "waiting_for_client",
            &msg("m2", "percy", "Hello"),
            "m2",
        ));
        let (mut rt, _, _) = waiting(vec![
            (SHOW, 200, quiet),
            (SHOW, 200, quiet),
            (SHOW, 200, quiet),
            (SHOW, 200, answer),
        ]);
        take_stderr();
        new(&parsed(&[], &wait_opts()), &mut rt).unwrap();
        assert_eq!(
            take_stderr()
                .concat()
                .lines()
                .filter(|l| l.starts_with("conversation="))
                .collect::<Vec<_>>(),
            [
                "conversation=c1 status=collecting",
                "conversation=c1 status=waiting_for_client"
            ]
        );
    }

    #[test]
    fn reply_in_a_table_renders_the_message_and_the_conversation_not_raw_json() {
        let sent = (
            "support.purchasely.io/portal/api/conversations/c1/messages",
            201,
            r#"{"conversation":{"status":"collecting","percy_pending":true},"message":{"id":"m1","role":"you","author_name":"Me","content":"Thanks, test done","created_at":"2026-12-01T10:00:00Z"},"anchor":"m1"}"#,
        );
        let (mut rt, _, out) = session(vec![MINT, sent]);
        let opts = [("env", "prod"), ("message", "x"), ("output", "table")];
        reply(&parsed(&["c1"], &opts), &mut rt).unwrap();
        let human = out.borrow().concat();
        assert!(
            human.contains("[you] Me  2026-12-01T10:00:00Z\nThanks, test done"),
            "{human}"
        );
        assert!(
            human.contains("status=collecting") && human.contains("percy_pending=true"),
            "{human}"
        );
        assert!(!human.contains("{\""), "{human}");
        assert!(!human.contains("state="), "{human}");
        let (mut rt, _, out) = session(vec![MINT, sent]);
        let opts = [("env", "prod"), ("message", "x"), ("output", "json")];
        reply(&parsed(&["c1"], &opts), &mut rt).unwrap();
        let v = json::parse(&out.borrow().concat()).unwrap();
        assert_eq!(text(&v, "anchor").as_deref(), Some("m1"));
        assert!(get(&v, "message").is_some_and(|m| text(m, "id").as_deref() == Some("m1")));
    }

    #[test]
    fn wait_ignores_the_users_own_messages_and_the_poll_follows_a_moving_anchor() {
        let own = leak(conv("collecting", &msg("m2", "you", "again"), "m2"));
        let answer = leak(conv(
            "waiting_for_client",
            &msg("m3", "support", "Done"),
            "m3",
        ));
        let (mut rt, reqs, out) = waiting(vec![(SHOW, 200, own), (SHOW, 200, answer)]);
        new(&parsed(&[], &wait_opts()), &mut rt).unwrap();
        let reqs = reqs.borrow();
        let polls: Vec<_> = reqs
            .iter()
            .filter(|r| r.method == "GET")
            .map(|r| r.url.rsplit('=').next().unwrap().to_owned())
            .collect();
        assert_eq!(polls, ["m1", "m2"]);
        let v = json::parse(&out.borrow().concat()).unwrap();
        let Some(Value::Array(new)) = get(&v, "new_messages") else {
            panic!()
        };
        assert_eq!(new.len(), 2);
    }

    #[test]
    fn wait_stops_on_the_status_error_with_its_status_and_a_non_zero_exit() {
        // The first read says escalated; the read that stops the wait says error.
        let failed = leak(conv("error", "", "m1"));
        let (mut rt, _, out) = waiting(vec![(SHOW, 200, failed)]);
        let e = new(&parsed(&[], &wait_opts()), &mut rt).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::GENERIC, "CONVERSATION_ERROR")
        );
        let printed = out.borrow().concat();
        let v = json::parse(&printed).unwrap();
        assert_eq!(text(&v, "stopped_by").as_deref(), Some("status_error"));
        assert_eq!(
            text(get(&v, "conversation").unwrap(), "status").as_deref(),
            Some("error")
        );
        assert!(
            !printed.contains("team") && !printed.contains("email"),
            "{printed}"
        );
    }

    #[test]
    fn a_status_change_alone_does_not_stop_the_wait_and_the_timeout_names_the_resume_command() {
        // percy_pending turns false and the status becomes escalated, with no new message: keep waiting.
        let quiet = leak(conv("escalated", "", "m1"));
        let (mut rt, reqs, out) = waiting(vec![(SHOW, 200, quiet)]);
        let mut opts = wait_opts();
        opts.push(("timeout", "1"));
        let e = new(&parsed(&[], &opts), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::GENERIC, "TIMEOUT"));
        assert!(
            e.message()
                .contains("purchasely support show c1 --wait --after m1 --env prod"),
            "{e:?}"
        );
        assert_eq!(e.extra.get("anchor"), Some(&string("m1")));
        // Every 5 seconds for a minute, and nothing was invented on stdout.
        let polls = reqs.borrow().iter().filter(|r| r.method == "GET").count();
        assert!((11..=12).contains(&polls), "{polls}");
        assert!(out.borrow().concat().is_empty());
    }

    #[test]
    fn show_wait_waits_for_a_message_after_the_last_one() {
        let thread = leak(conv(
            "waiting_for_client",
            &msg("m5", "support", "Old"),
            "m5",
        ));
        let later = leak(conv(
            "waiting_for_client",
            &msg("m6", "support", "New"),
            "m6",
        ));
        let (mut rt, reqs, out) = session(vec![MINT, (SHOW, 200, thread), (SHOW, 200, later)]);
        show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap();
        let reqs = reqs.borrow();
        assert_eq!(
            reqs.last().unwrap().url,
            "https://support.purchasely.io/portal/api/conversations/c1?after=m5"
        );
        let v = json::parse(&out.borrow().concat()).unwrap();
        let Some(Value::Array(new)) = get(&v, "new_messages") else {
            panic!()
        };
        assert_eq!(text(&new[0], "id").as_deref(), Some("m6"));
    }

    #[test]
    fn a_bad_id_or_context_is_a_usage_error_before_any_request() {
        let (mut rt, reqs, _) = session(vec![MINT]);
        for id in ["../x", "a/b", "..", "a?b", ""] {
            let e = show(&parsed(&[id], &[]), &mut rt).unwrap_err();
            assert_eq!(e.exit, EXIT::USAGE, "{id}");
        }
        let e = new(
            &parsed(
                &[],
                &[("env", "prod"), ("message", "hi"), ("screen", "a b")],
            ),
            &mut rt,
        )
        .unwrap_err();
        assert_eq!(e.exit, EXIT::USAGE);
        assert!(reqs.borrow().is_empty());
    }

    const TICKETS: &str = "support.purchasely.io/portal/api/tickets";
    const REPLIES: &str = "support.purchasely.io/portal/api/conversations/c1/messages";

    fn page(messages: &str, anchor: &str, more: bool) -> &'static str {
        leak(conv("waiting_for_client", messages, anchor).replacen(
            "\"anchor\"",
            &format!("\"has_more\":{more},\"anchor\""),
            1,
        ))
    }

    #[test]
    fn a_dispatch_failure_is_sent_again_once_with_the_same_operation() {
        let (mut rt, reqs, _) = session(vec![
            MINT,
            (TICKETS, 503, r#"{"error":"dispatch_failed"}"#),
            CREATED,
        ]);
        new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap();
        let reqs = reqs.borrow();
        let posts: Vec<_> = reqs
            .iter()
            .filter(|r| r.url.ends_with("/tickets"))
            .collect();
        assert_eq!(posts.len(), 2);
        assert_eq!(body_of(posts[0]), body_of(posts[1]));
    }

    #[test]
    fn a_second_dispatch_failure_names_the_command_that_resumes() {
        let (mut rt, reqs, _) =
            session(vec![MINT, (REPLIES, 503, r#"{"error":"dispatch_failed"}"#)]);
        let e = reply(
            &parsed(&["c1"], &[("env", "prod"), ("message", "hi")]),
            &mut rt,
        )
        .unwrap_err();
        assert_eq!(e.code, "DISPATCH_FAILED");
        let sent = text(&body_of(reqs.borrow().last().unwrap()), "operation_id").unwrap();
        assert!(
            e.message().contains(&format!(
                "purchasely support reply c1 --env prod --operation-id {sent}"
            )),
            "{e:?}"
        );
        assert!(!e.message().contains("auth login"));
        assert_eq!(
            reqs.borrow()
                .iter()
                .filter(|r| r.url.ends_with("/messages"))
                .count(),
            2
        );
    }

    #[test]
    fn an_operation_id_resumes_a_write_and_must_be_a_uuid() {
        let op = "3f1c2a9e-0000-4000-8000-000000000000";
        let (mut rt, reqs, _) = session(vec![MINT, CREATED]);
        new(
            &parsed(
                &[],
                &[("env", "prod"), ("message", "hi"), ("operation-id", op)],
            ),
            &mut rt,
        )
        .unwrap();
        assert_eq!(
            text(&body_of(&reqs.borrow()[1]), "operation_id").as_deref(),
            Some(op)
        );
        for bad in ["x", "../../a", "3f1c2a9e-0000-4000-8000-00000000000g"] {
            let e = reply(
                &parsed(
                    &["c1"],
                    &[("env", "prod"), ("message", "hi"), ("operation-id", bad)],
                ),
                &mut rt,
            )
            .unwrap_err();
            assert_eq!(e.exit, EXIT::USAGE, "{bad}");
        }
    }

    #[test]
    fn show_follows_has_more_to_the_end() {
        let one = page(&msg("m1", "you", "a"), "m1", true);
        let two = page(&msg("m2", "support", "b"), "m2", false);
        let (mut rt, reqs, out) = session(vec![MINT, (SHOW, 200, one), (SHOW, 200, two)]);
        show(&parsed(&["c1"], &[]), &mut rt).unwrap();
        assert_eq!(
            reqs.borrow().last().unwrap().url,
            "https://support.purchasely.io/portal/api/conversations/c1?after=m1"
        );
        let v = json::parse(&out.borrow().concat()).unwrap();
        let Some(Value::Array(all)) = get(&v, "messages") else {
            panic!()
        };
        assert_eq!(all.len(), 2);
        assert_eq!(text(&v, "anchor").as_deref(), Some("m2"));
    }

    #[test]
    fn a_page_that_does_not_move_the_anchor_does_not_loop() {
        let stuck = page(&msg("m1", "you", "a"), "m1", true);
        let (mut rt, reqs, _) = session(vec![MINT, (SHOW, 200, stuck)]);
        show(&parsed(&["c1"], &[]), &mut rt).unwrap();
        assert_eq!(
            reqs.borrow().iter().filter(|r| r.method == "GET").count(),
            2
        );
    }

    #[test]
    fn wait_drains_the_pages_of_a_poll() {
        let start = page(&msg("m1", "you", "a"), "m1", false);
        let p1 = page(&msg("m2", "you", "b"), "m2", true);
        let p2 = page(&msg("m3", "percy", "c"), "m3", false);
        let (mut rt, reqs, out) = session(vec![
            MINT,
            (SHOW, 200, start),
            (SHOW, 200, p1),
            (SHOW, 200, p2),
        ]);
        show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap();
        let polls: Vec<_> = reqs
            .borrow()
            .iter()
            .filter(|r| r.method == "GET")
            .map(|r| r.url.rsplit('=').next().unwrap().to_owned())
            .collect();
        assert_eq!(&polls[1..], ["m1", "m2"]);
        let v = json::parse(&out.borrow().concat()).unwrap();
        let Some(Value::Array(new)) = get(&v, "new_messages") else {
            panic!()
        };
        assert_eq!(new.len(), 2);
    }

    fn failure(status: u16, body: &'static str, path: &'static str) -> CliError {
        let (mut rt, _, _) = session(vec![MINT, (path, status, body)]);
        if path == TICKETS {
            new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err()
        } else {
            show(&parsed(&["c1"], &[]), &mut rt).unwrap_err()
        }
    }

    #[test]
    fn each_server_error_has_its_code_and_no_login_hint_for_an_outage() {
        let e = failure(409, r#"{"error":"operation_conflict"}"#, TICKETS);
        assert_eq!(e.code, "OPERATION_CONFLICT");
        assert!(e.message().contains("--operation-id"), "{e:?}");
        let e = failure(422, r#"{"error":"invalid_after"}"#, SHOW);
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::VALIDATION, "INVALID_AFTER")
        );
        let e = failure(
            422,
            r#"{"errors":["Title is too long","Unknown app"]}"#,
            TICKETS,
        );
        assert_eq!(e.code, "VALIDATION_FAILED");
        assert!(
            e.message().contains("Title is too long; Unknown app"),
            "{e:?}"
        );
        for name in ["backend_unavailable", "limiter_unavailable"] {
            let body = leak(format!(r#"{{"error":"{name}"}}"#));
            let e = failure(503, body, SHOW);
            assert_eq!(e.code, "UNAVAILABLE");
            assert!(
                e.message().contains(name) && !e.message().contains("auth login"),
                "{e:?}"
            );
        }
        let e = failure(429, r#"{"error":"rate_limited"}"#, SHOW);
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::RATE_LIMITED, "RATE_LIMITED")
        );
    }

    #[test]
    fn each_mint_error_has_its_code() {
        for (status, body, code, login) in [
            (
                403,
                r#"{"error":"support_cli_disabled"}"#,
                "SUPPORT_DISABLED",
                false,
            ),
            (
                403,
                r#"{"error":"forbidden_client"}"#,
                "FORBIDDEN_CLIENT",
                false,
            ),
            (429, r#"{"error":"rate_limited"}"#, "RATE_LIMITED", false),
            (
                503,
                r#"{"error":"rate_limit_unavailable"}"#,
                "UNAVAILABLE",
                false,
            ),
            (401, r#"{"error":"invalid_token"}"#, "UNAUTHORIZED", true),
        ] {
            let (mut rt, _, _) = session(vec![(
                "api.purchasely.io/support/portal_token",
                status,
                body,
            )]);
            let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
            assert_eq!(e.code, code, "{status} {body}");
            assert_eq!(e.message().contains("auth login"), login, "{e:?}");
        }
    }

    #[test]
    fn the_audience_goes_in_the_context() {
        let (mut rt, reqs, _) = session(vec![MINT, CREATED]);
        new(
            &parsed(
                &[],
                &[("env", "prod"), ("message", "hi"), ("audience", "aud_1")],
            ),
            &mut rt,
        )
        .unwrap();
        let body = body_of(&reqs.borrow()[1]);
        assert_eq!(
            text(get(&body, "context").unwrap(), "audience_id").as_deref(),
            Some("aud_1")
        );
    }

    const MINT_URL: &str = "api.purchasely.io/support/portal_token";

    #[test]
    fn a_429_fails_at_once_without_a_pause_and_blocks_no_later_command() {
        let (rt, _, reqs, out) = runtime_seq_retry_after(
            &[],
            vec![MINT, (SHOW, 429, r#"{"error":"rate_limited"}"#), MINT, LIST],
            "3600",
        );
        login(&rt);
        let mut rt = rt;
        let start = rt.d.host.now();
        let e = show(&parsed(&["c1"], &[]), &mut rt).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::RATE_LIMITED, "RATE_LIMITED")
        );
        assert!(e.message().contains("3600"), "{e:?}");
        assert_eq!(e.extra.get("retry_after"), Some(&Value::Number(3600.0)));
        assert_eq!(reqs.borrow().len(), 2, "no retry");
        // A later command of the same login is not paused by the 429.
        list(&parsed(&[], &[]), &mut rt).unwrap();
        assert!(
            rt.d.host.now() - start < 60_000,
            "{}",
            rt.d.host.now() - start
        );
        assert!(out.borrow().concat().contains("conversations"));
        let _ = MINT_URL;
    }

    #[test]
    fn support_calls_keep_their_own_limiter_state_apart_from_management() {
        let (mut rt, _, _) = session(vec![MINT, LIST]);
        list(&parsed(&[], &[]), &mut rt).unwrap();
        let names: Vec<String> = std::fs::read_dir(&rt.d.state_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            names.iter().any(|n| n.starts_with("prod-support-")),
            "{names:?}"
        );
        assert!(
            !names.iter().any(|n| n.starts_with("prod-management-")),
            "{names:?}"
        );
    }

    #[test]
    fn an_unreachable_backend_is_a_network_problem_not_a_login_problem() {
        let (mut rt, _, _) = session(vec![("api.purchasely.io/support/portal_token", 0, "")]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert_eq!(e.code, "NETWORK_ERROR");
        assert!(e.message().contains("network problem"), "{e:?}");
        assert!(!e.message().contains("auth login"), "{e:?}");
    }

    #[test]
    fn an_unknown_administrator_is_not_a_reason_to_mint_again() {
        let (mut rt, reqs, _) = session(vec![
            MINT,
            (SHOW, 401, r#"{"error":"administrator_unknown"}"#),
        ]);
        let e = show(&parsed(&["c1"], &[]), &mut rt).unwrap_err();
        assert_eq!(e.code, "ADMINISTRATOR_UNKNOWN");
        assert!(
            e.message().contains("not yet known to Purchasely support"),
            "{e:?}"
        );
        assert_eq!(reqs.borrow().len(), 2);
    }

    #[test]
    fn the_support_hint_names_the_browser_login() {
        let (mut rt, _, _) = session(vec![(MINT_URL, 403, r#"{"error":"insufficient_scope"}"#)]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert!(e.message().contains("auth login --browser --env"), "{e:?}");
    }

    #[test]
    fn the_support_surface_sets_the_pace() {
        let elapsed = |rate: Option<f64>| {
            let (mut rt, _, _) = session(vec![MINT, LIST]);
            if let Some(r) = rate {
                rt.cfg.rate = Some(vec![("support".into(), r)]);
            }
            let start = rt.d.host.now();
            list(&parsed(&[], &[]), &mut rt).unwrap();
            rt.d.host.now() - start
        };
        // Two requests: the gap is 1 / rate. Default 0.5 per second, 0.25 when the user lowers it.
        assert!(elapsed(Some(0.25)) >= 4_000, "{}", elapsed(Some(0.25)));
        assert!(elapsed(None) < 4_000);
        // The Management pace does not apply.
        let (mut rt, _, _) = session(vec![MINT, LIST]);
        rt.cfg.rate = Some(vec![("management".into(), 0.1)]);
        let start = rt.d.host.now();
        list(&parsed(&[], &[]), &mut rt).unwrap();
        assert!(rt.d.host.now() - start < 4_000);
    }

    #[test]
    fn a_missing_login_names_the_support_login_command_with_the_env() {
        let (rt, _, _, _) = runtime_seq(&[], vec![]);
        let mut rt = rt;
        let e = list(&parsed(&[], &[("env", "staging")]), &mut rt).unwrap_err();
        assert!(
            e.message().contains("auth login --browser --env staging"),
            "{e:?}"
        );
        let (mut rt, _, _) = session(vec![(
            "api.purchasely.io/support/portal_token",
            401,
            r#"{"error":"invalid_token"}"#,
        )]);
        let e = list(&parsed(&[], &[("env", "prod")]), &mut rt).unwrap_err();
        assert!(
            e.message().contains("auth login --browser --env prod"),
            "{e:?}"
        );
    }

    #[test]
    fn a_created_id_with_controls_is_refused_before_it_is_printed_or_used() {
        let (mut rt, reqs, _) = session(vec![
            MINT,
            (
                TICKETS,
                201,
                r#"{"conversation":{"id":"x\u001b]0;pwned\u0007"},"message":{"id":"m1"},"anchor":"m1"}"#,
            ),
        ]);
        let e = new(&parsed(&[], &wait_opts()), &mut rt).unwrap_err();
        assert_eq!(e.code, "BAD_RESPONSE");
        assert!(e.extra.contains_key("operation_id"), "{e:?}");
        assert!(e.message().contains("--operation-id"), "{e:?}");
        assert!(
            !e.to_json().contains('\u{1b}') && !e.message().contains('\u{1b}'),
            "{e:?}"
        );
        // No poll on that id.
        assert_eq!(
            reqs.borrow().iter().filter(|r| r.method == "GET").count(),
            0
        );
    }

    fn resume_of(e: &CliError, op: &str) {
        assert!(
            e.message().contains(&format!("--operation-id {op}")),
            "{e:?}"
        );
        assert_eq!(e.extra.get("operation_id"), Some(&string(op)));
    }

    #[test]
    fn a_dispatch_failure_then_a_429_or_a_network_error_keeps_the_recovery() {
        for (status, body, code) in [
            (429, r#"{"error":"rate_limited"}"#, "RATE_LIMITED"),
            (0, "", "NETWORK_ERROR"),
        ] {
            let (mut rt, reqs, _) = session(vec![
                MINT,
                (TICKETS, 503, r#"{"error":"dispatch_failed"}"#),
                (TICKETS, status, body),
            ]);
            let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
            assert_eq!(e.code, code);
            let op = text(&body_of(reqs.borrow().last().unwrap()), "operation_id").unwrap();
            resume_of(&e, &op);
            assert!(e.message().contains("saved"), "{e:?}");
        }
    }

    #[test]
    fn an_ambiguous_first_failure_returns_the_operation_id_too() {
        let (mut rt, reqs, _) = session(vec![MINT, (TICKETS, 0, "")]);
        let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
        assert_eq!(e.code, "NETWORK_ERROR");
        let op = text(&body_of(reqs.borrow().last().unwrap()), "operation_id").unwrap();
        resume_of(&e, &op);
        // A clean refusal has nothing to resume.
        let (mut rt, _, _) = session(vec![MINT, (TICKETS, 422, r#"{"errors":["bad"]}"#)]);
        let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
        assert!(!e.extra.contains_key("operation_id"), "{e:?}");
    }

    #[test]
    fn a_poll_error_after_a_created_ticket_keeps_its_code_and_names_the_ticket() {
        for (status, body, code) in [
            (429, r#"{"error":"rate_limited"}"#, "RATE_LIMITED"),
            (503, r#"{"error":"backend_unavailable"}"#, "UNAVAILABLE"),
            (0, "", "NETWORK_ERROR"),
        ] {
            let (mut rt, _, _) = waiting(vec![(SHOW, status, body)]);
            let e = new(&parsed(&[], &wait_opts()), &mut rt).unwrap_err();
            assert_eq!(e.code, code);
            assert_eq!(e.extra.get("conversation_id"), Some(&string("c1")));
            assert!(
                e.message()
                    .contains("purchasely support show c1 --wait --after m1 --env prod"),
                "{e:?}"
            );
            assert_eq!(e.extra.get("anchor"), Some(&string("m1")));
        }
    }

    #[test]
    fn show_wait_after_a_message_sees_an_answer_that_came_between_the_commands() {
        let thread = page(&msg("m6", "percy", "Here"), "m6", false);
        let (mut rt, reqs, out) = session(vec![MINT, (SHOW, 200, thread)]);
        let start = rt.d.host.now();
        show(
            &parsed(&["c1"], &[("wait", "true"), ("after", "m5")]),
            &mut rt,
        )
        .unwrap();
        let reqs = reqs.borrow();
        let gets: Vec<_> = reqs
            .iter()
            .filter(|r| r.method == "GET")
            .map(|r| r.url.clone())
            .collect();
        assert_eq!(
            gets,
            ["https://support.purchasely.io/portal/api/conversations/c1?after=m5"]
        );
        assert!(rt.d.host.now() - start < 5_000, "no sleep");
        let v = json::parse(&out.borrow().concat()).unwrap();
        assert_eq!(text(&v, "stopped_by").as_deref(), Some("message"));
        shape_is(&v);
    }

    /// An answer in `new_messages` and the last consumed id as the root anchor, whenever the answer came.
    fn shape_is(v: &Value) {
        let Some(Value::Array(new)) = get(v, "new_messages") else {
            panic!("{v:?}")
        };
        assert_eq!(new.len(), 1, "{v:?}");
        assert_eq!(text(&new[0], "id").as_deref(), Some("m6"));
        assert_eq!(text(v, "anchor").as_deref(), Some("m6"), "{v:?}");
        let Some(Value::Array(rest)) = get(v, "messages") else {
            panic!("{v:?}")
        };
        assert!(
            rest.iter().all(|m| text(m, "id").as_deref() != Some("m6")),
            "{v:?}"
        );
    }

    #[test]
    fn an_answer_found_while_polling_has_the_same_shape() {
        let first = page(&msg("m5", "you", "q"), "m5", false);
        let later = page(&msg("m6", "percy", "Here"), "m6", false);
        let (mut rt, _, out) = session(vec![MINT, (SHOW, 200, first), (SHOW, 200, later)]);
        show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap();
        shape_is(&json::parse(&out.borrow().concat()).unwrap());
    }

    #[test]
    fn show_wait_stops_at_once_on_an_initial_error_status() {
        let failed = leak(conv("error", &msg("m1", "you", "hi"), "m1"));
        let (mut rt, reqs, out) = session(vec![MINT, (SHOW, 200, failed)]);
        let start = rt.d.host.now();
        let e = show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap_err();
        assert_eq!(e.code, "CONVERSATION_ERROR");
        assert_eq!(
            reqs.borrow().iter().filter(|r| r.method == "GET").count(),
            1
        );
        assert!(rt.d.host.now() - start < 5_000);
        assert!(out.borrow().concat().contains("status_error"));
    }

    #[test]
    fn a_waited_write_prints_the_answer_as_a_transcript_at_a_real_width() {
        let answer = leak(conv(
            "waiting_for_client",
            r#"{"id":"3f1c2a9e-0000-4000-8000-000000000001","role":"percy","author_name":"Purchasely Support Assistant","content":"The paywall is blank because the placement has no screen. Publish the screen again.\u001b[2J","created_at":"2026-12-01T10:00:00.123456Z"}"#,
            "3f1c2a9e-0000-4000-8000-000000000001",
        ));
        let (mut rt, _, out) = waiting(vec![(SHOW, 200, answer)]);
        rt.d.stdout_tty = true;
        rt.d.stdin_tty = true;
        rt.d.columns = Some(80);
        new(
            &parsed(
                &[],
                &[
                    ("env", "prod"),
                    ("message", "hi"),
                    ("wait", "true"),
                    ("output", "table"),
                ],
            ),
            &mut rt,
        )
        .unwrap();
        let printed = out.borrow().concat();
        assert!(printed.contains("The paywall is blank because the placement has no screen. Publish the screen again.\u{fffd}[2J"), "{printed}");
        assert!(
            printed.contains("[percy] Purchasely Support Assistant"),
            "{printed}"
        );
        assert!(!printed.contains("new_messages") && !printed.contains('\u{1b}'));
    }

    #[test]
    fn a_waited_write_that_starts_in_error_stops_at_once() {
        let created = leak(CREATED.2.replace("collecting", "error"));
        let (mut rt, reqs, _) = session(vec![MINT, (TICKETS, 201, created)]);
        let e = new(&parsed(&[], &wait_opts()), &mut rt).unwrap_err();
        assert_eq!(e.code, "CONVERSATION_ERROR");
        assert_eq!(
            reqs.borrow().iter().filter(|r| r.method == "GET").count(),
            0
        );
    }

    #[test]
    fn a_terminal_list_prints_the_next_page_command_and_json_keeps_its_shape() {
        let page = leak(LIST.2.replace("cur1", "cur\\u001b[2J'1"));
        let (mut rt, _, out) = session(vec![MINT, (LIST.0, 200, page)]);
        list(
            &parsed(
                &[],
                &[
                    ("output", "table"),
                    ("status", "escalated"),
                    ("env", "prod"),
                ],
            ),
            &mut rt,
        )
        .unwrap();
        let printed = out.borrow().concat();
        assert!(
            printed.contains("purchasely support list --env prod --status 'escalated' --cursor 'cur\u{fffd}[2J'\\''1'"),
            "{printed}"
        );
        assert!(!printed.contains('\u{1b}'));
        let (mut rt, _, out) = session(vec![MINT, LIST]);
        list(&parsed(&[], &[("output", "json")]), &mut rt).unwrap();
        let v = json::parse(&out.borrow().concat()).unwrap();
        assert_eq!(
            text(get(&v, "meta").unwrap(), "next_cursor").as_deref(),
            Some("cur1")
        );
        assert!(!out.borrow().concat().contains("Next page"));
    }

    #[test]
    fn a_recovery_command_never_carries_a_server_value_raw() {
        assert_eq!(sh("m1"), "m1");
        assert_eq!(sh("a b;rm"), "'a b;rm'");
        assert_eq!(sh("it's"), "'it'\\''s'");
        assert_eq!(sh(""), "''");
        // A malformed anchor is not used: the timeout names no --after, and never the raw text.
        let bad = leak(conv(
            "waiting_for_client",
            &msg("m1", "you", "q"),
            "a b;rm -rf x",
        ));
        let (mut rt, _, _) = session(vec![MINT, (SHOW, 200, bad)]);
        let e = show(
            &parsed(&["c1"], &[("wait", "true"), ("timeout", "1")]),
            &mut rt,
        )
        .unwrap_err();
        assert_eq!(e.code, "TIMEOUT");
        assert!(
            !e.message().contains("rm -rf") && !e.message().contains("a b;"),
            "{e:?}"
        );
    }

    #[test]
    fn a_failure_after_the_post_keeps_the_operation_id_whatever_its_code() {
        let (rt, _, _, _) = runtime_seq(&[], vec![]);
        let op = "3f1c2a9e-0000-4000-8000-000000000000";
        let internal = CliError::new(EXIT::GENERIC, "INTERNAL_ERROR", vec!["state".into()]);
        let mut calls = vec![Err(internal)].into_iter();
        let e = send_with(&rt, "prod", op, "support new", || calls.next().unwrap()).unwrap_err();
        assert_eq!(e.code, "INTERNAL_ERROR");
        assert!(
            e.message().contains(&format!("--operation-id {op}")),
            "{e:?}"
        );
        assert_eq!(e.extra.get("operation_id"), Some(&string(op)));
    }

    fn ids(v: &Value, key: &str) -> Vec<String> {
        match get(v, key) {
            Some(Value::Array(items)) => items.iter().filter_map(|m| text(m, "id")).collect(),
            _ => vec![],
        }
    }

    #[test]
    fn after_collects_every_later_message_the_same_way_whenever_it_came() {
        let both = leak(conv(
            "waiting_for_client",
            &format!("{},{}", msg("m6", "you", "a"), msg("m7", "percy", "b")),
            "m7",
        ));
        let (mut rt, _, out) = session(vec![MINT, (SHOW, 200, both)]);
        show(
            &parsed(&["c1"], &[("wait", "true"), ("after", "m5")]),
            &mut rt,
        )
        .unwrap();
        let first = json::parse(&out.borrow().concat()).unwrap();

        let one = leak(conv("waiting_for_client", &msg("m6", "you", "a"), "m6"));
        let two = leak(conv("waiting_for_client", &msg("m7", "percy", "b"), "m7"));
        let (mut rt, _, out) = session(vec![MINT, (SHOW, 200, one), (SHOW, 200, two)]);
        show(
            &parsed(&["c1"], &[("wait", "true"), ("after", "m5")]),
            &mut rt,
        )
        .unwrap();
        let polled = json::parse(&out.borrow().concat()).unwrap();

        for v in [&first, &polled] {
            assert_eq!(ids(v, "new_messages"), ["m6", "m7"], "{v:?}");
            assert_eq!(text(v, "anchor").as_deref(), Some("m7"), "{v:?}");
            assert!(ids(v, "messages").is_empty(), "{v:?}");
        }
    }

    #[test]
    fn an_output_failure_after_the_post_keeps_its_code_and_names_the_ticket() {
        let (mut rt, _, _) = session(vec![MINT, CREATED]);
        let bad = format!("{}/missing/dir/out.json", rt.d.state_dir.display());
        let e = new(
            &parsed(&[], &[("env", "prod"), ("message", "hi"), ("out", &bad)]),
            &mut rt,
        )
        .unwrap_err();
        assert_eq!(e.code, "INTERNAL_ERROR");
        assert_eq!(e.extra.get("conversation_id"), Some(&string("c1")));
        assert!(e.extra.contains_key("operation_id"), "{e:?}");
        assert!(
            e.message()
                .contains("purchasely support show c1 --env prod"),
            "{e:?}"
        );
    }
}
