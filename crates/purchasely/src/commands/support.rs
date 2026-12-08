//! `support`, `support new`, `support show` and `support reply`: the support conversations of the account, as
//! on the client portal. Each command calls a client MCP tool of the Backend with the browser login; the
//! Backend talks to Support_App. Percy and the team answer in the conversation.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        demo,
        errors::{CliError, EXIT, usage},
        http::{read_only_error, uuid},
        json::{self, Value},
        mcp::{self, get},
        oauth,
        output::{self, EmitOptions, safe},
        runtime::{self, Runtime},
    },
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
fn text(v: &Value, key: &str) -> Option<String> {
    get(v, key).and_then(Value::as_str)
}

/// One tool call of a command: its arguments and whether it writes.
struct Call {
    tool: &'static str,
    args: Vec<(String, Value)>,
    write: bool,
}

/// What the tools answer, as the commands read it: the root key of the tool is dropped.
fn shape(answer: Value) -> Value {
    [
        "support_conversations",
        "support_conversation",
        "support_message",
    ]
    .iter()
    .find_map(|root| get(&answer, root).cloned())
    .unwrap_or(answer)
}

/// The errors that users know, from the codes of the tools. The code and the exit stay the tool's own,
/// except `CONFLICT`, which keeps its name here.
fn known(mut e: CliError) -> CliError {
    // The Backend adds the operation id hint to every UNAVAILABLE: a read has none, and a write gets
    // its own resume command from `after_post`.
    let detail = e
        .messages
        .join("; ")
        .replace(": retry with the same operation_id", "");
    let (code, message) = match e.code.as_str() {
        "NOT_FOUND" => ("NOT_FOUND", "No such conversation.".to_owned()),
        "CONFLICT" => (
            "OPERATION_CONFLICT",
            "This operation id was already used with another content. Use another --operation-id, or none.".to_owned(),
        ),
        "VALIDATION_FAILED" => (
            "VALIDATION_FAILED",
            format!("Support refused the content ({detail})."),
        ),
        "RATE_LIMITED" => (
            "RATE_LIMITED",
            format!(
                "Support limits the calls.{}",
                e.extra
                    .get("retry_after")
                    .and_then(|v| match v {
                        Value::Number(s) => Some(format!(" Try again in {s} seconds.")),
                        _ => None,
                    })
                    .unwrap_or_default()
            ),
        ),
        "UNAVAILABLE" => (
            "UNAVAILABLE",
            format!(
                "Support is not available now ({detail}). This is not a login problem: try again later."
            ),
        ),
        // A request that got no answer says so: it is not a login problem.
        "NETWORK_ERROR" => (
            "NETWORK_ERROR",
            format!(
                "A network problem: {} This is not a login problem. Check the connection, then try again.",
                e.message()
            ),
        ),
        // The gate is closed (switch off, or a login that is not an OAuth client login): the tool is hidden.
        "MCP_ERROR" if e.message().contains("Tool not found:") && e.message().contains("_support_") => (
            "SUPPORT_DISABLED",
            "Support from the CLI is not available for this account or environment. Use the support portal: https://support.purchasely.io".to_owned(),
        ),
        _ => return e,
    };
    if code == "SUPPORT_DISABLED" {
        e.exit = EXIT::FORBIDDEN;
    }
    e.code = code.into();
    e.messages = vec![message];
    e
}

fn send(client: &mcp::Client<'_>, call: &Call) -> Result<Value, CliError> {
    client
        .call(call.tool, Value::Object(call.args.clone()), call.write)
        .map(shape)
        .map_err(known)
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
    first: &Call,
    body: impl FnOnce(&Runtime, &mcp::Client<'_>, &str) -> Result<(), CliError>,
) -> Result<(), CliError> {
    let printed = std::cell::Cell::new(false);
    let result = run_call(p, rt, first, &printed, body);
    let env = rt.env(p.opt("env")).ok();
    if !printed.get()
        && let Some(env) = &env
    {
        crate::run::status_line(rt, env, "oauth", "login=unread");
    }
    // The login hint names the env of this command: a bare one would log into production.
    match (result, env) {
        (Err(mut e), Some(env)) if e.code == "UNAUTHORIZED" => {
            for m in &mut e.messages {
                if !m.contains("--env") {
                    *m = m.replace(
                        "auth login --browser`",
                        &format!("auth login --browser --env {env}`"),
                    );
                }
            }
            Err(e)
        }
        (result, _) => result,
    }
}

fn run_call(
    p: &Parsed,
    rt: &mut Runtime,
    first: &Call,
    printed: &std::cell::Cell<bool>,
    body: impl FnOnce(&Runtime, &mcp::Client<'_>, &str) -> Result<(), CliError>,
) -> Result<(), CliError> {
    let env = rt.env(p.opt("env"))?;
    let write = first.write;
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
                mcp::request(
                    2,
                    "tools/call",
                    mcp::tool_params(first.tool, Value::Object(first.args.clone())),
                ),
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
            return Err(e);
        }
    };
    let rate = rt.rate("management", p.opt("rate"), p.flag("i-asked-backend"))?;
    let client = mcp::Client::connect_failing_429(
        rt,
        &env,
        login.access_token,
        login.client_id,
        p.opt("reason").map(str::to_owned),
        rate,
    )
    .map_err(known)?;
    body(rt, &client, &env)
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
    let mut args = vec![("id".into(), string(id))];
    if let Some(after) = after {
        args.push(("after".into(), string(after)));
    }
    Call {
        tool: "get_support_conversation",
        args,
        write: false,
    }
}

/// What a wait ends with: the new messages, why it stopped, and the conversation of the last read.
type Waited = (Vec<Value>, &'static str, Option<Value>, Option<String>);

/// Reads the conversation after `after` and follows `has_more` to the end. A page whose anchor does not
/// move stops the loop: the server must never keep the CLI there.
fn thread(api: &mcp::Client<'_>, id: &str, after: Option<&str>) -> Result<Value, CliError> {
    let mut after = after.map(str::to_owned);
    let mut all = send(api, &show_call(id, after.as_deref()))?;
    while matches!(get(&all, "has_more"), Some(Value::Bool(true))) {
        let next = anchor_of(&all);
        if next.is_none() || next == after {
            break;
        }
        after = next;
        let mut page = send(api, &show_call(id, after.as_deref()))?;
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
    const CLEAN: [&str; 8] = [
        "SUPPORT_DISABLED",
        "VALIDATION_FAILED",
        "OPERATION_CONFLICT",
        "UNAUTHORIZED",
        "FORBIDDEN",
        "NOT_FOUND",
        "RATE_LIMITED",
        "REFUSED",
    ];
    if !(saved || !CLEAN.contains(&e.code.as_str())) {
        return e;
    }
    let known = if saved {
        "Support saved the request."
    } else {
        "Support may or may not have saved the request."
    };
    let mut messages = e.messages.clone();
    messages.push(format!(
        "{known} Run `{}` again with the same message and options to finish it.",
        resume_command(rt, resume, env, op)
    ));
    e.messages = messages;
    e.extra.insert("operation_id".into(), string(op));
    e
}

/// Sends a write. A failure that follows the POST names the command that resumes with the same operation id.
fn send_with(
    rt: &Runtime,
    env: &str,
    op: &str,
    resume: &str,
    mut send: impl FnMut() -> Result<Value, CliError>,
) -> Result<Value, CliError> {
    send().map_err(|e| after_post(rt, e, env, op, resume, false))
}

fn send_write(
    rt: &Runtime,
    api: &mcp::Client<'_>,
    env: &str,
    call: &Call,
    op: &str,
    resume: &str,
) -> Result<Value, CliError> {
    send_with(rt, env, op, resume, || send(api, call))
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
    api: &mcp::Client<'_>,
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
    let mut args = vec![];
    for flag in ["status", "limit", "cursor"] {
        if let Some(v) = p.opt(flag) {
            let value = if flag == "limit" {
                match v.parse::<u32>() {
                    Ok(n) if n >= 1 => Value::Number(f64::from(n)),
                    _ => return Err(usage("--limit is a number above 0.")),
                }
            } else {
                string(v)
            };
            args.push((flag.to_owned(), value));
        }
    }
    let call = Call {
        tool: "list_support_conversations",
        args,
        write: false,
    };
    run(p, rt, &call, |rt, api, env| {
        let answer = send(api, &call)?;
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
    api: &mcp::Client<'_>,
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
        tool: "create_support_conversation",
        args: fields,
        write: true,
    };
    run(p, rt, &call, |rt, api, env| {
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
        tool: "add_support_message",
        args: vec![
            ("conversation_id".into(), string(&id)),
            ("operation_id".into(), string(&op)),
            ("content".into(), Value::from(content)),
        ],
        write: true,
    };
    run(p, rt, &call, |rt, api, env| {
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
    run(p, rt, &call, |rt, api, env| {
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

const AFTER_LOGIN: &str = "\nNeeds the browser login: `purchasely auth login --browser`, with no separate consent. Each command calls a support tool of the Purchasely MCP with that login. It reads and writes only your own tickets, as the support portal does.\n";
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

    // The MCP endpoint is one URL: an answer matches the tool name in the request body.
    const INIT: Answer = (
        "\"initialize\"",
        200,
        r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-03-26","capabilities":{}}}"#,
    );
    const LIST: Answer = (
        "list_support_conversations",
        200,
        r#"{"conversations":[{"id":"c1","title":"Bad\u001b]0;pwned\u0007 title","status":"waiting_for_us","last_activity_at":"2026-12-01T10:00:00Z","unread_count":0,"mobile_application_name":"App"}],"next_cursor":"cur1"}"#,
    );
    const CREATED: Answer = (
        "create_support_conversation",
        200,
        r#"{"conversation":{"id":"c1","title":"t","status":"collecting","state":"open","percy_pending":true},"message":{"id":"m1","role":"you","author_name":"Me","content":"hi","created_at":"2026-12-01T10:00:00Z"},"anchor":"m1"}"#,
    );
    const SHOW: &str = "get_support_conversation";
    const TICKETS: &str = "create_support_conversation";
    const REPLIES: &str = "add_support_message";

    /// The MCP answer of a tool: its JSON as the text of the first content part.
    fn wrapped(body: &str) -> &'static str {
        let failed = body.contains("\"ok\":false");
        let text = json::stringify(&Value::from(body.to_owned()), None).unwrap();
        leak(format!(
            r#"{{"jsonrpc":"2.0","id":2,"result":{{"content":[{{"type":"text","text":{text}}}],"isError":{failed}}}}}"#
        ))
    }
    /// A tool error as the Backend sends it.
    fn fail(code: &str, messages: &[&str], retry_after: Option<u64>) -> &'static str {
        let messages = json::stringify(
            &Value::Array(
                messages
                    .iter()
                    .map(|m| Value::from((*m).to_owned()))
                    .collect(),
            ),
            None,
        )
        .unwrap();
        let retry = retry_after
            .map(|s| format!(r#","retry_after":{s}"#))
            .unwrap_or_default();
        leak(format!(
            r#"{{"ok":false,"error":{{"code":"{code}","messages":{messages}{retry}}}}}"#
        ))
    }
    /// A tool answer in its MCP envelope; a transport answer (the initialize, a status outside 2xx) as it is.
    fn mcp((part, status, body): Answer) -> Answer {
        if part == INIT.0 || !(200..300).contains(&status) || body.contains("\"jsonrpc\"") {
            (part, status, body)
        } else {
            (part, 200, wrapped(body))
        }
    }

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
        let (rt, _, reqs, out) = runtime_seq(&[], answers.into_iter().map(mcp).collect());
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
    /// The arguments of every `tools/call` of `tool`, in order.
    fn calls(reqs: &Requests, tool: &str) -> Vec<Value> {
        reqs.borrow()
            .iter()
            .map(body_of)
            .filter_map(|b| get(&b, "params").cloned())
            .filter(|p| text(p, "name").as_deref() == Some(tool))
            .filter_map(|p| get(&p, "arguments").cloned())
            .collect()
    }
    /// The `after` of every read of the conversation.
    fn afters(reqs: &Requests) -> Vec<Option<String>> {
        calls(reqs, SHOW).iter().map(|a| text(a, "after")).collect()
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

    #[test]
    fn dry_run_prints_the_tool_call_with_a_placeholder_and_sends_nothing() {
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
        assert_eq!(
            text(&v, "url").as_deref(),
            Some("https://api-staging.purchasely.io/mcp/client")
        );
        assert_eq!(
            text(get(&v, "headers").unwrap(), "Authorization").as_deref(),
            Some("Bearer <browser login>")
        );
        let params = get(get(&v, "body").unwrap(), "params").unwrap();
        assert_eq!(text(params, "name").as_deref(), Some(TICKETS));
        let args = get(params, "arguments").unwrap();
        assert_eq!(
            text(args, "operation_id").as_deref(),
            Some("<operation id>")
        );
        assert_eq!(text(args, "mobile_application").as_deref(), Some("app_1"));
        assert_eq!(
            text(get(args, "context").unwrap(), "screen_id").as_deref(),
            Some("pres_1")
        );
        assert!(!out.borrow().concat().contains("at_secret"));
    }

    #[test]
    fn a_write_needs_env_and_is_refused_in_read_only_and_demo_before_any_request() {
        let (mut rt, reqs, _) = session(vec![INIT, CREATED]);
        let e = new(&parsed(&[], &[("message", "hi")]), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::REFUSED, "REFUSED"));
        assert!(e.message().contains("--env"), "{e:?}");
        let opts = [("env", "prod"), ("message", "hi")];
        for (var, value) in [("PURCHASELY_READ_ONLY", "1"), ("PURCHASELY_DEMO", "1")] {
            let (mut rt, reqs2, _) = {
                let (rt, _, reqs, out) =
                    runtime_seq(&[(var, value)], vec![mcp(INIT), mcp(CREATED)]);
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
    fn list_calls_the_tool_with_the_bearer_token_and_refuses_redirects() {
        let (mut rt, reqs, out) = session(vec![INIT, LIST]);
        list(
            &parsed(&[], &[("status", "escalated"), ("limit", "5")]),
            &mut rt,
        )
        .unwrap();
        {
            let reqs = reqs.borrow();
            assert_eq!(reqs.len(), 2);
            for r in reqs.iter() {
                assert_eq!(r.method, "POST");
                assert_eq!(r.url, "https://api.purchasely.io/mcp/client");
                assert_eq!(
                    header(r, "authorization").as_deref(),
                    Some("Bearer at_secret")
                );
                assert!(r.refuse_redirect);
            }
        }
        let args = &calls(&reqs, "list_support_conversations")[0];
        assert_eq!(text(args, "status").as_deref(), Some("escalated"));
        assert_eq!(get(args, "limit"), Some(&Value::Number(5.0)));
        // JSON is raw: the control characters stay in the data, escaped by JSON itself.
        let v = json::parse(&out.borrow().concat()).unwrap();
        assert_eq!(
            text(get(&v, "meta").unwrap(), "next_cursor").as_deref(),
            Some("cur1")
        );
        assert!(out.borrow().concat().contains("\\u001b"));
    }

    #[test]
    fn the_answer_may_come_under_the_root_key_of_the_tool() {
        let rooted = leak(format!(r#"{{"support_conversations":{}}}"#, LIST.2));
        let (mut rt, _, out) = session(vec![INIT, (LIST.0, 200, rooted)]);
        list(&parsed(&[], &[]), &mut rt).unwrap();
        let v = json::parse(&out.borrow().concat()).unwrap();
        assert!(matches!(get(&v, "conversations"), Some(Value::Array(a)) if a.len() == 1));
        // A reply keeps its conversation_id and its conversation, under support_message.
        let sent = leak(
            r#"{"support_message":{"conversation_id":"c1","message":{"id":"m1"},"anchor":"m1","conversation":{"status":"collecting","percy_pending":true}}}"#
                .into(),
        );
        let (mut rt, _, out) = session(vec![INIT, (REPLIES, 200, sent)]);
        reply(
            &parsed(
                &["c1"],
                &[("env", "prod"), ("message", "hi"), ("output", "json")],
            ),
            &mut rt,
        )
        .unwrap();
        let v = json::parse(&out.borrow().concat()).unwrap();
        assert_eq!(text(&v, "conversation_id").as_deref(), Some("c1"));
        assert_eq!(
            text(get(&v, "conversation").unwrap(), "status").as_deref(),
            Some("collecting")
        );
    }

    #[test]
    fn a_closed_gate_points_to_the_portal() {
        let gone = |tool: &str| {
            leak(format!(
                r#"{{"jsonrpc":"2.0","id":2,"error":{{"code":-32602,"message":"Invalid params","data":"Tool not found: {tool}"}}}}"#
            ))
        };
        let (mut rt, _, _) = session(vec![
            INIT,
            (LIST.0, 200, gone("list_support_conversations")),
        ]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::FORBIDDEN, "SUPPORT_DISABLED")
        );
        assert!(
            e.message().contains("not available for this account"),
            "{e:?}"
        );
        assert!(e.message().contains("support portal"), "{e:?}");
        // A hidden tool saved nothing: a write has nothing to resume.
        let (mut rt, _, _) = session(vec![
            INIT,
            (TICKETS, 200, gone("create_support_conversation")),
        ]);
        let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
        assert_eq!(e.code, "SUPPORT_DISABLED");
        assert!(!e.message().contains("operation-id"), "{e:?}");
        assert!(!e.extra.contains_key("operation_id"), "{e:?}");
        // Another missing tool is not a support gate.
        let (mut rt, _, _) = session(vec![INIT, (LIST.0, 200, gone("other_tool"))]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert_eq!(e.code, "MCP_ERROR");
    }

    #[test]
    fn read_only_mode_lets_a_list_through() {
        let (rt, _, _, out) =
            runtime_seq(&[("PURCHASELY_READ_ONLY", "1")], vec![mcp(INIT), mcp(LIST)]);
        login(&rt);
        let mut rt = rt;
        list(&parsed(&[], &[]), &mut rt).unwrap();
        assert!(out.borrow().concat().contains("conversations"));
    }

    #[test]
    fn a_table_makes_the_server_text_terminal_safe() {
        let (mut rt, _, out) = session(vec![INIT, LIST]);
        list(&parsed(&[], &[("output", "table")]), &mut rt).unwrap();
        let table = out.borrow().concat();
        assert!(
            table.contains("Bad\u{fffd}]0;pwned\u{fffd} title"),
            "{table:?}"
        );
        assert!(!table.contains('\u{1b}') && !table.contains('\u{7}'));
    }

    #[test]
    fn an_unavailable_backend_is_not_a_login_problem() {
        let down = fail("UNAVAILABLE", &["Support did not answer. Retry."], None);
        let (mut rt, _, _) = session(vec![INIT, (SHOW, 200, down)]);
        let e = show(&parsed(&["c1"], &[]), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::GENERIC, "UNAVAILABLE"));
        assert!(e.message().contains("not a login problem"), "{e:?}");
        assert!(e.message().contains("Support did not answer"), "{e:?}");
        assert!(!e.message().contains("auth login"), "{e:?}");
    }

    #[test]
    fn an_unavailable_read_does_not_name_an_operation_id() {
        let down = fail(
            "UNAVAILABLE",
            &["support is unavailable: retry with the same operation_id"],
            None,
        );
        let (mut rt, _, _) = session(vec![INIT, (LIST.0, 200, down)]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert_eq!(e.code, "UNAVAILABLE");
        assert!(e.message().contains("support is unavailable"), "{e:?}");
        assert!(!e.message().contains("operation_id"), "{e:?}");
        // A write keeps its resume command, with its own operation id.
        let (mut rt, reqs, _) = session(vec![INIT, (TICKETS, 200, down)]);
        let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
        let op = text(calls(&reqs, TICKETS).last().unwrap(), "operation_id").unwrap();
        resume_of(&e, &op);
    }

    #[test]
    fn a_new_ticket_sends_a_generated_operation_id() {
        let (mut rt, reqs, _) = session(vec![INIT, CREATED]);
        new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap();
        let args = &calls(&reqs, TICKETS)[0];
        assert_eq!(text(args, "operation_id").unwrap().len(), 36);
        assert_eq!(text(args, "title").as_deref(), Some("hi"));
        assert_eq!(text(args, "content").as_deref(), Some("hi"));
    }

    #[test]
    fn a_401_stops_with_the_login_hint_after_one_call() {
        let (mut rt, reqs, _) = session(vec![INIT, (SHOW, 401, r#"{}"#)]);
        let e = show(&parsed(&["c1"], &[]), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::AUTH, "UNAUTHORIZED"));
        assert!(e.message().contains("auth login --browser"), "{e:?}");
        assert_eq!(reqs.borrow().len(), 2);
    }

    #[test]
    fn a_redirect_is_refused_on_the_initialize_and_on_the_call() {
        let (mut rt, _, _) = session(vec![("\"initialize\"", 302, "")]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::REFUSED);
        let (mut rt, _, _) = session(vec![INIT, (SHOW, 307, "")]);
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
        let (mut rt, _, out) = session(vec![INIT, (SHOW, 200, leak(thread.clone()))]);
        rt.command = Some("support show".into());
        show(&parsed(&["c1"], &[("output", "table")]), &mut rt).unwrap();
        let human = out.borrow().concat();
        assert!(human.contains("Try\u{fffd}[2J this\u{fffd}"), "{human:?}");
        assert!(!human.contains('\u{1b}') && !human.contains('\u{202e}'));
        let (mut rt, _, out) = session(vec![INIT, (SHOW, 200, leak(thread))]);
        show(&parsed(&["c1"], &[("output", "json")]), &mut rt).unwrap();
        assert!(out.borrow().concat().contains('\u{202e}'));
    }

    #[test]
    fn an_error_text_of_the_server_stays_raw_in_the_error_and_escaped_in_its_json() {
        let bad = fail("VALIDATION_FAILED", &["bad \u{1b}]0;x\u{7}"], None);
        let (mut rt, _, _) = session(vec![INIT, (TICKETS, 200, bad)]);
        let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
        assert!(e.message().contains('\u{1b}'), "{e:?}");
        assert!(!e.to_json().contains('\u{1b}'), "{}", e.to_json());
    }

    fn waiting(answers: Vec<Answer>) -> (Runtime, Requests, crate::core::app::testkit::Log) {
        let mut all = vec![INIT, CREATED];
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
        assert_eq!(afters(&reqs), [Some("m1".into()), Some("m1".into())]);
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
            REPLIES,
            200,
            r#"{"support_message":{"conversation_id":"c1","message":{"id":"m1","role":"you","author_name":"Me","content":"Thanks, test done","created_at":"2026-12-01T10:00:00Z"},"anchor":"m1","conversation":{"status":"collecting","percy_pending":true}}}"#,
        );
        let (mut rt, reqs, out) = session(vec![INIT, sent]);
        let opts = [("env", "prod"), ("message", "x"), ("output", "table")];
        reply(&parsed(&["c1"], &opts), &mut rt).unwrap();
        let args = &calls(&reqs, REPLIES)[0];
        assert_eq!(text(args, "conversation_id").as_deref(), Some("c1"));
        assert!(get(args, "id").is_none());
        assert_eq!(text(args, "content").as_deref(), Some("x"));
        assert_eq!(text(args, "operation_id").unwrap().len(), 36);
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
        let (mut rt, _, out) = session(vec![INIT, sent]);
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
        assert_eq!(afters(&reqs), [Some("m1".into()), Some("m2".into())]);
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
        let polls = afters(&reqs).len();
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
        let (mut rt, reqs, out) = session(vec![INIT, (SHOW, 200, thread), (SHOW, 200, later)]);
        show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap();
        assert_eq!(afters(&reqs).last(), Some(&Some("m5".into())));
        let v = json::parse(&out.borrow().concat()).unwrap();
        let Some(Value::Array(new)) = get(&v, "new_messages") else {
            panic!()
        };
        assert_eq!(text(&new[0], "id").as_deref(), Some("m6"));
    }

    #[test]
    fn a_bad_id_or_context_is_a_usage_error_before_any_request() {
        let (mut rt, reqs, _) = session(vec![INIT]);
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

    fn page(messages: &str, anchor: &str, more: bool) -> &'static str {
        leak(conv("waiting_for_client", messages, anchor).replacen(
            "\"anchor\"",
            &format!("\"has_more\":{more},\"anchor\""),
            1,
        ))
    }
    #[test]
    fn an_operation_id_resumes_a_write_and_must_be_a_uuid() {
        let op = "3f1c2a9e-0000-4000-8000-000000000000";
        let (mut rt, reqs, _) = session(vec![INIT, CREATED]);
        new(
            &parsed(
                &[],
                &[("env", "prod"), ("message", "hi"), ("operation-id", op)],
            ),
            &mut rt,
        )
        .unwrap();
        assert_eq!(
            text(&calls(&reqs, TICKETS)[0], "operation_id").as_deref(),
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
        let (mut rt, reqs, out) = session(vec![INIT, (SHOW, 200, one), (SHOW, 200, two)]);
        show(&parsed(&["c1"], &[]), &mut rt).unwrap();
        assert_eq!(afters(&reqs), [None, Some("m1".into())]);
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
        let (mut rt, reqs, _) = session(vec![INIT, (SHOW, 200, stuck)]);
        show(&parsed(&["c1"], &[]), &mut rt).unwrap();
        assert_eq!(afters(&reqs).len(), 2);
    }

    #[test]
    fn wait_drains_the_pages_of_a_poll() {
        let start = page(&msg("m1", "you", "a"), "m1", false);
        let p1 = page(&msg("m2", "you", "b"), "m2", true);
        let p2 = page(&msg("m3", "percy", "c"), "m3", false);
        let (mut rt, reqs, out) = session(vec![
            INIT,
            (SHOW, 200, start),
            (SHOW, 200, p1),
            (SHOW, 200, p2),
        ]);
        show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap();
        assert_eq!(&afters(&reqs)[1..], [Some("m1".into()), Some("m2".into())]);
        let v = json::parse(&out.borrow().concat()).unwrap();
        let Some(Value::Array(new)) = get(&v, "new_messages") else {
            panic!()
        };
        assert_eq!(new.len(), 2);
    }

    fn failure(tool: &'static str, body: &'static str) -> CliError {
        let (mut rt, _, _) = session(vec![INIT, (tool, 200, body)]);
        if tool == TICKETS {
            new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err()
        } else {
            show(&parsed(&["c1"], &[]), &mut rt).unwrap_err()
        }
    }

    #[test]
    fn each_tool_error_has_its_code_and_message() {
        let e = failure(TICKETS, fail("CONFLICT", &["same id, other payload"], None));
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::GENERIC, "OPERATION_CONFLICT")
        );
        assert!(e.message().contains("--operation-id"), "{e:?}");
        let e = failure(
            TICKETS,
            fail(
                "VALIDATION_FAILED",
                &["Title is too long", "Unknown app"],
                None,
            ),
        );
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::VALIDATION, "VALIDATION_FAILED")
        );
        assert!(
            e.message().contains("Title is too long; Unknown app"),
            "{e:?}"
        );
        let e = failure(SHOW, fail("NOT_FOUND", &["x"], None));
        assert_eq!((e.exit, e.code.as_str()), (EXIT::NOT_FOUND, "NOT_FOUND"));
        assert_eq!(e.message(), "No such conversation.");
        let e = failure(
            SHOW,
            fail(
                "UNAVAILABLE",
                &["Your account is not synced to support yet."],
                None,
            ),
        );
        assert_eq!(e.code, "UNAVAILABLE");
        assert!(e.message().contains("not synced to support yet"), "{e:?}");
        assert!(!e.message().contains("auth login"), "{e:?}");
        let e = failure(SHOW, fail("FORBIDDEN", &["no"], None));
        assert_eq!((e.exit, e.code.as_str()), (EXIT::FORBIDDEN, "FORBIDDEN"));
    }

    #[test]
    fn a_rate_limit_fails_at_once_and_keeps_its_retry_after() {
        let limited = fail("RATE_LIMITED", &["Too many"], Some(3600));
        let (mut rt, reqs, _) = session(vec![INIT, (SHOW, 200, limited)]);
        let start = rt.d.host.now();
        let e = show(&parsed(&["c1"], &[]), &mut rt).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::RATE_LIMITED, "RATE_LIMITED")
        );
        assert!(e.message().contains("3600"), "{e:?}");
        assert_eq!(e.extra.get("retry_after"), Some(&Value::Number(3600.0)));
        assert_eq!(reqs.borrow().len(), 2, "no retry");
        assert!(rt.d.host.now() - start < 60_000);
    }

    #[test]
    fn an_http_429_during_a_wait_exits_at_once_with_its_retry_after() {
        let quiet = leak(conv("collecting", &msg("m1", "you", "hi"), "m1"));
        let (rt, _, reqs, _) = runtime_seq_retry_after(
            &[],
            vec![
                INIT,
                mcp((SHOW, 200, quiet)),
                (SHOW, 429, r#"{"error":"rate_limited"}"#),
            ],
            "3600",
        );
        login(&rt);
        let mut rt = rt;
        let start = rt.d.host.now();
        let e = show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::RATE_LIMITED, "RATE_LIMITED")
        );
        assert_eq!(e.extra.get("retry_after"), Some(&Value::Number(3600.0)));
        assert!(e.message().contains("3600"), "{e:?}");
        // The initialize, the first read, one poll: no retry, no pause past the poll.
        assert_eq!(reqs.borrow().len(), 3);
        assert!(rt.d.host.now() - start < 60_000);
    }

    #[test]
    fn an_unreachable_backend_is_a_network_problem_not_a_login_problem() {
        let (mut rt, _, _) = session(vec![("\"initialize\"", 0, "")]);
        let e = list(&parsed(&[], &[]), &mut rt).unwrap_err();
        assert_eq!(e.code, "NETWORK_ERROR");
        assert!(e.message().contains("network problem"), "{e:?}");
        assert!(!e.message().contains("auth login"), "{e:?}");
    }

    #[test]
    fn a_missing_login_names_the_browser_login_command() {
        let (rt, _, _, _) = runtime_seq(&[], vec![]);
        let mut rt = rt;
        let e = list(&parsed(&[], &[("env", "staging")]), &mut rt).unwrap_err();
        assert!(
            e.message().contains("auth login --browser --env staging"),
            "{e:?}"
        );
        let (mut rt, _, _) = session(vec![("\"initialize\"", 401, "")]);
        let e = list(&parsed(&[], &[("env", "prod")]), &mut rt).unwrap_err();
        assert!(
            e.message().contains("auth login --browser --env prod"),
            "{e:?}"
        );
    }

    #[test]
    fn the_audience_goes_in_the_context() {
        let (mut rt, reqs, _) = session(vec![INIT, CREATED]);
        new(
            &parsed(
                &[],
                &[("env", "prod"), ("message", "hi"), ("audience", "aud_1")],
            ),
            &mut rt,
        )
        .unwrap();
        let args = &calls(&reqs, TICKETS)[0];
        assert_eq!(
            text(get(args, "context").unwrap(), "audience_id").as_deref(),
            Some("aud_1")
        );
    }

    #[test]
    fn a_created_id_with_controls_is_refused_before_it_is_printed_or_used() {
        let (mut rt, reqs, _) = session(vec![
            INIT,
            (
                TICKETS,
                200,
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
        assert!(afters(&reqs).is_empty());
    }

    fn resume_of(e: &CliError, op: &str) {
        assert!(
            e.message().contains(&format!("--operation-id {op}")),
            "{e:?}"
        );
        assert_eq!(e.extra.get("operation_id"), Some(&string(op)));
    }

    #[test]
    fn an_ambiguous_first_failure_returns_the_operation_id_too() {
        for (status, body) in [
            (0, ""),
            (200, fail("UNAVAILABLE", &["Support did not answer."], None)),
        ] {
            let (mut rt, reqs, _) = session(vec![INIT, (TICKETS, status, body)]);
            let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
            let op = text(calls(&reqs, TICKETS).last().unwrap(), "operation_id").unwrap();
            resume_of(&e, &op);
        }
        // A clean refusal has nothing to resume.
        let bad = fail("VALIDATION_FAILED", &["bad"], None);
        let (mut rt, _, _) = session(vec![INIT, (TICKETS, 200, bad)]);
        let e = new(&parsed(&[], &[("env", "prod"), ("message", "hi")]), &mut rt).unwrap_err();
        assert!(!e.extra.contains_key("operation_id"), "{e:?}");
    }

    #[test]
    fn a_poll_error_after_a_created_ticket_keeps_its_code_and_names_the_ticket() {
        for (status, body, code) in [
            (
                200,
                fail("RATE_LIMITED", &["Too many"], None),
                "RATE_LIMITED",
            ),
            (
                200,
                fail("UNAVAILABLE", &["Support did not answer."], None),
                "UNAVAILABLE",
            ),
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
        let (mut rt, reqs, out) = session(vec![INIT, (SHOW, 200, thread)]);
        let start = rt.d.host.now();
        show(
            &parsed(&["c1"], &[("wait", "true"), ("after", "m5")]),
            &mut rt,
        )
        .unwrap();
        assert_eq!(afters(&reqs), [Some("m5".into())]);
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
        let (mut rt, _, out) = session(vec![INIT, (SHOW, 200, first), (SHOW, 200, later)]);
        show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap();
        shape_is(&json::parse(&out.borrow().concat()).unwrap());
    }

    #[test]
    fn show_wait_stops_at_once_on_an_initial_error_status() {
        let failed = leak(conv("error", &msg("m1", "you", "hi"), "m1"));
        let (mut rt, reqs, out) = session(vec![INIT, (SHOW, 200, failed)]);
        let start = rt.d.host.now();
        let e = show(&parsed(&["c1"], &[("wait", "true")]), &mut rt).unwrap_err();
        assert_eq!(e.code, "CONVERSATION_ERROR");
        assert_eq!(afters(&reqs).len(), 1);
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
        let (mut rt, reqs, _) = session(vec![INIT, (TICKETS, 200, created)]);
        let e = new(&parsed(&[], &wait_opts()), &mut rt).unwrap_err();
        assert_eq!(e.code, "CONVERSATION_ERROR");
        assert!(afters(&reqs).is_empty());
    }

    #[test]
    fn a_terminal_list_prints_the_next_page_command_and_json_keeps_its_shape() {
        let page = leak(LIST.2.replace("cur1", "cur\\u001b[2J'1"));
        let (mut rt, _, out) = session(vec![INIT, (LIST.0, 200, page)]);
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
        let (mut rt, _, out) = session(vec![INIT, LIST]);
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
        let (mut rt, _, _) = session(vec![INIT, (SHOW, 200, bad)]);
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
        let (mut rt, _, out) = session(vec![INIT, (SHOW, 200, both)]);
        show(
            &parsed(&["c1"], &[("wait", "true"), ("after", "m5")]),
            &mut rt,
        )
        .unwrap();
        let first = json::parse(&out.borrow().concat()).unwrap();

        let one = leak(conv("waiting_for_client", &msg("m6", "you", "a"), "m6"));
        let two = leak(conv("waiting_for_client", &msg("m7", "percy", "b"), "m7"));
        let (mut rt, _, out) = session(vec![INIT, (SHOW, 200, one), (SHOW, 200, two)]);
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
        let (mut rt, _, _) = session(vec![INIT, CREATED]);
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
