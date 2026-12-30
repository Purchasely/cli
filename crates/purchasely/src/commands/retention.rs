//! `retention-messages`, `retention-images` and `retention-rules`: Apple Retention Messaging, with the
//! retention tools of the Backend's client MCP and the browser login. `copy` creates in Apple's PRODUCTION
//! what was made in Apple's SANDBOX. `--env` names the Purchasely server, never Apple's environment.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        app, demo,
        errors::{CliError, EXIT, usage},
        http::read_only_error,
        json::{self, Value},
        mcp::{self, get},
        oauth,
        output::{self, EmitOptions},
        runtime::{self, Runtime},
    },
    management::{
        exec::allowlist,
        request::{base_url, encode_component},
    },
};

const SANDBOX: &str = "SANDBOX";
const PRODUCTION: &str = "PRODUCTION";

type Args = Vec<(String, Value)>;

fn string(s: &str) -> Value {
    Value::from(s.to_owned())
}
fn text(v: &Value, key: &str) -> Option<String> {
    get(v, key).and_then(Value::as_str)
}
/// The `id` of a nested record: the audience, the message, the offer or the plan of a rule.
fn ref_id(v: &Value, key: &str) -> Option<String> {
    get(v, key).and_then(|r| text(r, "id"))
}
fn label(v: &Value) -> String {
    text(v, "vendor_id")
        .or_else(|| text(v, "id"))
        .unwrap_or_default()
}

/// What a copy does: the rows that PRODUCTION already has, then one tool call per missing row.
#[derive(Default)]
struct Plan {
    warnings: Vec<String>,
    exists: Vec<Value>,
    creates: Vec<(Value, Args)>,
}

/// One row of the answer of a copy.
fn row(result: &str, source: &Value, target: Option<&Value>) -> Value {
    let from = target.unwrap_or(source);
    let mut row = vec![
        (
            "id".into(),
            target
                .and_then(|t| get(t, "id"))
                .cloned()
                .unwrap_or(Value::Null),
        ),
        ("result".into(), string(result)),
        (
            "source_id".into(),
            get(source, "id").cloned().unwrap_or(Value::Null),
        ),
    ];
    for key in ["vendor_id", "name", "priority", "active"] {
        if let Some(v) = get(from, key) {
            row.push((key.into(), v.clone()));
        }
    }
    Value::Object(row)
}

fn refused(problems: Vec<String>) -> CliError {
    let mut messages = problems;
    messages.push("Nothing was created.".into());
    CliError::new(EXIT::VALIDATION, "VALIDATION_FAILED", messages)
}

/// The PRODUCTION image with the name and the size of the SANDBOX image `identifier`.
fn production_image(identifier: &str, images: &[Value]) -> Result<String, String> {
    let source = images
        .iter()
        .find(|i| text(i, "image_identifier").as_deref() == Some(identifier))
        .ok_or_else(|| format!("its image {identifier} is not in the image list"))?;
    let (name, size) = (text(source, "name"), text(source, "image_size"));
    let shown = format!(
        "\"{}\" ({})",
        name.as_deref().unwrap_or("?"),
        size.as_deref().unwrap_or("?")
    );
    let named = |environment: &str| -> Vec<&Value> {
        images
            .iter()
            .filter(|i| {
                text(i, "environment").as_deref() == Some(environment)
                    && text(i, "name") == name
                    && text(i, "image_size") == size
            })
            .collect()
    };
    // Names are not unique: two SANDBOX images with one name cannot be told apart in PRODUCTION.
    let twins = named(SANDBOX).len();
    if twins > 1 {
        return Err(format!(
            "SANDBOX has {twins} images {shown}, so its PRODUCTION image is not certain. Create this message in the Console"
        ));
    }
    let same = named(PRODUCTION);
    let usable: Vec<&&Value> = same
        .iter()
        .filter(|i| text(i, "approval_status").as_deref() != Some("REJECTED"))
        .collect();
    match usable.as_slice() {
        [one] => text(one, "image_identifier")
            .ok_or_else(|| format!("its image {shown} has no identifier")),
        [] if same.is_empty() => Err(format!(
            "PRODUCTION has no image {shown}. Upload it for PRODUCTION in the Console, with the same name"
        )),
        [] => Err(format!(
            "Apple rejected the image {shown} in PRODUCTION. Upload another one in the Console, with the same name"
        )),
        _ => Err(format!(
            "PRODUCTION has {} images {shown}. Keep one of them in the Console",
            usable.len()
        )),
    }
}

/// `content` with each SANDBOX `imageIdentifier` replaced by its PRODUCTION one, at any depth.
fn map_images(content: &Value, images: &[Value], problems: &mut Vec<String>) -> Value {
    match content {
        Value::Object(items) => Value::Object(
            items
                .iter()
                .map(|(k, v)| {
                    let id = (k == "imageIdentifier").then(|| v.as_str()).flatten();
                    let v = match id.map(|id| production_image(&id, images)) {
                        Some(Ok(id)) => Value::from(id),
                        Some(Err(problem)) => {
                            if !problems.contains(&problem) {
                                problems.push(problem);
                            }
                            v.clone()
                        }
                        None => map_images(v, images, problems),
                    };
                    (k.clone(), v)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|v| map_images(v, images, problems))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The SANDBOX records that `refs` name, by id or by vendor id, each one once.
fn sources<'a>(
    refs: &[String],
    records: &'a [Value],
    what: &str,
    problems: &mut Vec<String>,
) -> Vec<&'a Value> {
    let mut found: Vec<&Value> = vec![];
    for r in refs {
        let named = |v: &&Value| {
            text(v, "id").as_deref() == Some(r) || text(v, "vendor_id").as_deref() == Some(r)
        };
        let source = records
            .iter()
            .filter(|v| text(v, "environment").as_deref() == Some(SANDBOX))
            .find(named);
        match source {
            Some(v) if found.contains(&v) => {}
            Some(v) => found.push(v),
            None => problems.push(format!("{r}: no such {what} in SANDBOX.")),
        }
    }
    found
}

/// The languages of a message that Apple did not reject.
fn locales(message: &Value) -> Vec<String> {
    match get(message, "localizations") {
        Some(Value::Array(items)) => items
            .iter()
            .filter(|l| text(l, "approval_status").as_deref() != Some("REJECTED"))
            .filter_map(|l| text(l, "user_locale"))
            .collect(),
        _ => vec![],
    }
}

/// The products whose default message is this one.
fn products(message: &Value) -> Vec<Value> {
    match get(message, "default_for_product_ids") {
        Some(Value::Array(items)) => items.clone(),
        _ => vec![],
    }
}

fn plan_messages(
    refs: &[String],
    messages: &[Value],
    images: &[Value],
    with_defaults: bool,
) -> Result<Plan, CliError> {
    let mut problems = vec![];
    let mut plan = Plan::default();
    for source in sources(refs, messages, "message", &mut problems) {
        let vendor_id = text(source, "vendor_id");
        if let Some(existing) = messages.iter().find(|m| {
            text(m, "environment").as_deref() == Some(PRODUCTION)
                && text(m, "vendor_id") == vendor_id
        }) {
            let absent: Vec<String> = locales(source)
                .into_iter()
                .filter(|l| !locales(existing).contains(l))
                .collect();
            if !absent.is_empty() {
                plan.warnings.push(format!(
                    "{}: PRODUCTION already has this message, without {} (never added, or rejected by Apple). The copy does not add a language: use the Console.",
                    label(source),
                    absent.join(", ")
                ));
            }
            if with_defaults
                && products(source)
                    .iter()
                    .any(|p| !products(existing).contains(p))
            {
                plan.warnings.push(format!(
                    "{}: PRODUCTION already has this message, and it is not the default of the same products. Set it in the Console.",
                    label(source)
                ));
            }
            plan.exists.push(row("exists", source, Some(existing)));
            continue;
        }
        let mut missing = vec![];
        let localizations = match get(source, "localizations") {
            Some(Value::Array(items)) => items
                .iter()
                .map(|l| {
                    let mut entry = vec![(
                        "user_locale".to_owned(),
                        get(l, "user_locale").cloned().unwrap_or(Value::Null),
                    )];
                    if let Some(Value::Object(content)) =
                        get(l, "content").map(|c| map_images(c, images, &mut missing))
                    {
                        entry.extend(content);
                    }
                    Value::Object(entry)
                })
                .collect(),
            _ => vec![],
        };
        problems.extend(missing.iter().map(|m| format!("{}: {m}.", label(source))));
        let mut args = vec![
            (
                "name".into(),
                get(source, "name").cloned().unwrap_or(Value::Null),
            ),
            (
                "vendor_id".into(),
                vendor_id.map_or(Value::Null, Value::from),
            ),
            ("environment".into(), string(PRODUCTION)),
            ("localizations".into(), Value::Array(localizations)),
        ];
        let defaults = products(source);
        if with_defaults && !defaults.is_empty() {
            // The new message waits for its review, and a product has one default: the move leaves it without any.
            for held in messages.iter().filter(|m| {
                text(m, "environment").as_deref() == Some(PRODUCTION)
                    && products(m).iter().any(|p| defaults.contains(p))
            }) {
                problems.push(format!(
                    "{}: {} is already the default PRODUCTION message of the same product, and the copy would remove it before Apple approves the new one. Copy without --with-defaults and change the default in the Console after the approval.",
                    label(source),
                    label(held)
                ));
            }
            // Apple refuses a default message whose image is in review, and nothing sets it again later.
            let used = json::stringify(&args[3].1, None).unwrap_or_default();
            for image in images.iter().filter(|i| {
                text(i, "environment").as_deref() == Some(PRODUCTION)
                    && text(i, "approval_status").as_deref() != Some("APPROVED")
                    && text(i, "image_identifier").is_some_and(|id| used.contains(&id))
            }) {
                problems.push(format!(
                    "{}: Apple has not approved its image \"{}\" yet, and a default message needs approved images. Wait for the approval (retention-images list), or copy without --with-defaults and set the default in the Console after the approval.",
                    label(source),
                    text(image, "name").unwrap_or_default()
                ));
            }
            args.push(("default_for_product_ids".into(), Value::Array(defaults)));
        }
        plan.creates.push((source.clone(), args));
    }
    if problems.is_empty() {
        Ok(plan)
    } else {
        Err(refused(problems))
    }
}

fn plan_rules(refs: &[String], rules: &[Value], messages: &[Value]) -> Result<Plan, CliError> {
    let mut problems = vec![];
    let mut plan = Plan::default();
    let found = sources(refs, rules, "rule", &mut problems);
    // A new rule goes after the last one of PRODUCTION: the order of the list keeps the order of SANDBOX.
    for source in rules.iter().filter(|r| found.contains(r)) {
        let id = label(source);
        if get(source, "ab_test") == Some(&Value::Bool(true)) {
            problems.push(format!(
                "{id}: this rule runs an A/B test. Create it in the Console."
            ));
            continue;
        }
        let message = ref_id(source, "message");
        let vendor_id = messages
            .iter()
            .find(|m| text(m, "id") == message)
            .and_then(|m| text(m, "vendor_id"))
            .unwrap_or_default();
        let Some(target) = messages
            .iter()
            .find(|m| {
                text(m, "environment").as_deref() == Some(PRODUCTION)
                    && text(m, "vendor_id").as_deref() == Some(vendor_id.as_str())
            })
            .and_then(|m| text(m, "id"))
        else {
            problems.push(format!(
                "{id}: its message {vendor_id} is not in PRODUCTION. Copy it first: retention-messages copy {vendor_id}"
            ));
            continue;
        };
        let same = |r: &&Value| {
            text(r, "environment").as_deref() == Some(PRODUCTION)
                && ref_id(r, "message").as_deref() == Some(target.as_str())
                && text(r, "response_type") == text(source, "response_type")
                && ["audience", "promo_offer", "plan"]
                    .iter()
                    .all(|key| ref_id(r, key) == ref_id(source, key))
        };
        if let Some(existing) = rules.iter().find(same) {
            if !plan.creates.is_empty() {
                let first: Vec<String> = plan.creates.iter().map(|(s, _)| label(s)).collect();
                plan.warnings.push(format!(
                    "{id} is already in PRODUCTION, so {} go after it, not before it as in SANDBOX. The first rule that matches wins: set the order in the Console.",
                    first.join(", ")
                ));
            }
            if ["active", "only_if_cheaper"]
                .iter()
                .any(|key| get(existing, key) != get(source, key))
            {
                plan.warnings.push(format!(
                    "{id}: PRODUCTION already has this rule, with another value of active or only_if_cheaper. The copy does not change it: use the Console."
                ));
            }
            plan.exists.push(row("exists", source, Some(existing)));
            continue;
        }
        let mut args = vec![("message_id".to_owned(), Value::from(target))];
        for (key, argument) in [
            ("audience", "audience_id"),
            ("promo_offer", "promo_offer_id"),
            ("plan", "plan_id"),
        ] {
            if let Some(id) = ref_id(source, key) {
                args.push((argument.into(), Value::from(id)));
            }
        }
        args.push(("environment".into(), string(PRODUCTION)));
        for key in ["response_type", "active", "only_if_cheaper"] {
            if let Some(v) = get(source, key) {
                args.push((key.into(), v.clone()));
            }
        }
        plan.creates.push((source.clone(), args));
    }
    if problems.is_empty() {
        Ok(plan)
    } else {
        Err(refused(problems))
    }
}

/// The app of a command. The browser login has no first app.
fn resolve_app(p: &Parsed, rt: &Runtime, env: &str) -> Result<String, CliError> {
    let resolved = app::saved_app(&rt.d.env, &rt.cfg, p.opt("app"), env).ok_or_else(|| {
        usage(format!(
            "--app is required for {}: the browser login does not read the first app of a key.",
            p.command.join(" ")
        ))
    })?;
    if resolved.source != "flag" {
        rt.d.host
            .stderr(&format!("app={} source={}\n", resolved.id, resolved.source));
    }
    Ok(resolved.id)
}

/// The app of a write, after the `--env` and the allowlist checks.
fn write_app(p: &Parsed, rt: &Runtime, env: &str) -> Result<String, CliError> {
    if p.opt("env").is_none() {
        return Err(CliError::new(
            EXIT::REFUSED,
            "REFUSED",
            vec!["A write needs --env prod or --env staging. Add it, also with --dry-run.".into()],
        ));
    }
    let app = resolve_app(p, rt, env)?;
    // The allowlist reads the app in a Management URL path.
    allowlist(
        rt,
        env,
        &format!(
            "{}/management/v1/applications/{}",
            base_url(env),
            encode_component(&app)
        ),
    )?;
    Ok(app)
}

/// `--environment`, as Apple spells it.
fn environment(p: &Parsed) -> Result<Option<String>, CliError> {
    let Some(raw) = p.opt("environment") else {
        return Ok(None);
    };
    let environment = raw.to_uppercase();
    if environment != SANDBOX && environment != PRODUCTION {
        return Err(usage(format!(
            "--environment takes sandbox or production (Apple's environment), got \"{raw}\"."
        )));
    }
    Ok(Some(environment))
}

/// The warnings of an answer, on stderr.
fn warn(rt: &Runtime, label: &str, answer: &Value) {
    if let Some(Value::Array(warnings)) = get(answer, "meta").and_then(|m| get(m, "warnings")) {
        for w in warnings.iter().filter_map(Value::as_str) {
            rt.d.host.stderr(&format!(
                "warning: {}: {}\n",
                output::safe(label, false),
                output::safe(&w, false)
            ));
        }
    }
}

/// Runs `body`, and prints the status line once: `login=unread` when the command ended before its login.
fn with_status(
    p: &Parsed,
    rt: &mut Runtime,
    body: impl FnOnce(&Runtime, &str, &dyn Fn(&Runtime, &str)) -> Result<(), CliError>,
) -> Result<(), CliError> {
    let env = rt.env(p.opt("env"))?;
    let printed = std::cell::Cell::new(false);
    let banner = |rt: &Runtime, login: &str| {
        crate::run::status_line(rt, &env, "oauth", &format!("login={login}"));
        printed.set(true);
    };
    let result = body(rt, &env, &banner);
    if !printed.get() {
        banner(rt, "unread");
    }
    result.map_err(|e| oauth::name_env(e, &env))
}

fn emit(
    p: &Parsed,
    rt: &Runtime,
    env: &str,
    value: &Value,
    columns: Option<Vec<String>>,
) -> Result<(), CliError> {
    output::emit(
        &rt.d,
        value,
        &EmitOptions {
            table: output::wants_table(&rt.d, p.opt("output"), p.opt("out")),
            out: p.opt("out").map(str::to_owned),
            env: env.into(),
            name: p.command.join("-"),
            columns,
            width: rt.d.columns.unwrap_or(120) as usize,
            ..EmitOptions::default()
        },
    )
}

fn no_sample_data(rt: &Runtime) -> CliError {
    CliError::new(
        EXIT::NOT_FOUND,
        "NOT_FOUND",
        vec![format!(
            "Demo mode (PURCHASELY_DEMO=1) has no sample retention data. Run `{} demo` for the commands to try.",
            rt.d.name
        )],
    )
}

fn list(p: &Parsed, rt: &mut Runtime, tool: &'static str) -> Result<(), CliError> {
    with_status(p, rt, |rt, env, banner| {
        let app = resolve_app(p, rt, env)?;
        let mut args = vec![("application_id".to_owned(), Value::from(app))];
        if let Some(environment) = environment(p)? {
            args.push(("environment".into(), Value::from(environment)));
        }
        let fields: Option<Vec<String>> = p.opt("fields").map(|f| {
            f.split(',')
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect()
        });
        if let Some(fields) = &fields {
            args.push((
                "fields".into(),
                Value::Array(fields.iter().cloned().map(Value::from).collect()),
            ));
        }
        let args = Value::Object(args);
        if p.flag("dry-run") {
            return print(rt, &mcp::dry_run(env, tool, args));
        }
        if demo::enabled(&rt.d) {
            return Err(no_sample_data(rt));
        }
        let client = mcp::Client::connect_browser(rt, p, env, banner)?;
        let answer = client.call(tool, args, false)?;
        emit(p, rt, env, &answer, fields)
    })
}

fn print(rt: &Runtime, value: &Value) -> Result<(), CliError> {
    rt.d.host.stdout(&format!(
        "{}\n",
        json::stringify_pretty(value).unwrap_or_default()
    ));
    Ok(())
}

/// Every record of a list tool, both environments.
fn read(
    client: &mcp::Client<'_>,
    app: &str,
    tool: &str,
    root: &str,
    all_fields: bool,
) -> Result<Vec<Value>, CliError> {
    let mut args = vec![("application_id".to_owned(), string(app))];
    if all_fields {
        args.push(("fields".into(), Value::Array(vec![string("*")])));
    }
    match get(&client.call(tool, Value::Object(args), false)?, root) {
        Some(Value::Array(items)) => Ok(items.clone()),
        _ => Err(CliError::new(
            EXIT::GENERIC,
            "MALFORMED_RESPONSE",
            vec![format!("The answer of {tool} has no {root} list.")],
        )),
    }
}

/// Reads both environments, plans the copy, then creates what PRODUCTION misses, one call at a time.
/// Unlike the other commands, `--dry-run` reads (the plan needs both environments): it creates nothing.
fn copy(
    p: &Parsed,
    rt: &mut Runtime,
    tool: &'static str,
    root: &'static str,
    plan: impl FnOnce(&mcp::Client<'_>, &str) -> Result<Plan, CliError>,
) -> Result<(), CliError> {
    with_status(p, rt, |rt, env, banner| {
        let app = write_app(p, rt, env)?;
        let dry_run = p.flag("dry-run");
        if demo::enabled(&rt.d) {
            return Err(if dry_run {
                no_sample_data(rt)
            } else {
                demo::write_error()
            });
        }
        if !dry_run && rt.read_only() {
            return Err(read_only_error(&rt.d));
        }
        let client = mcp::Client::connect_browser(rt, p, env, banner)?;
        let Plan {
            warnings,
            exists: mut rows,
            creates,
        } = plan(&client, &app)?;
        for w in &warnings {
            rt.d.host
                .stderr(&format!("warning: {}\n", output::safe(w, false)));
        }
        let arguments = |args: Args| {
            let mut all = vec![("application_id".to_owned(), string(&app))];
            all.extend(args);
            Value::Object(all)
        };
        if dry_run {
            let requests = creates
                .into_iter()
                .map(|(_, args)| mcp::dry_run(env, tool, arguments(args)))
                .collect();
            return print(
                rt,
                &Value::Object(vec![
                    ("requests".into(), Value::Array(requests)),
                    (root.into(), Value::Array(rows)),
                ]),
            );
        }
        let (total, mut done) = (creates.len(), 0);
        for (source, args) in creates {
            let answer = client.call(tool, arguments(args), true).map_err(|mut e| {
                if done > 0 {
                    e.exit = EXIT::PARTIAL;
                    e.extra.insert(root.into(), Value::Array(rows.clone()));
                }
                e.messages.insert(
                    0,
                    format!(
                        "{} failed. {done} created before it, {} left with it. Then run the same command again: it skips what PRODUCTION already has.",
                        label(&source),
                        total - done
                    ),
                );
                e
            })?;
            warn(rt, &label(&source), &answer);
            // The key of the created record is the singular of the list.
            let created = get(&answer, root.trim_end_matches('s'));
            rows.push(row("created", &source, created));
            done += 1;
        }
        emit(
            p,
            rt,
            env,
            &Value::Object(vec![(root.into(), Value::Array(rows))]),
            None,
        )
    })
}

fn copy_messages(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    copy(
        p,
        rt,
        "create_retention_message",
        "retention_messages",
        |client, app| {
            let messages = read(
                client,
                app,
                "list_retention_messages",
                "retention_messages",
                true,
            )?;
            let images = read(
                client,
                app,
                "list_retention_images",
                "retention_images",
                false,
            )?;
            plan_messages(&p.arguments, &messages, &images, p.flag("with-defaults"))
        },
    )
}

fn copy_rules(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    copy(
        p,
        rt,
        "create_retention_targeting_rule",
        "retention_targeting_rules",
        |client, app| {
            let rules = read(
                client,
                app,
                "list_retention_targeting_rules",
                "retention_targeting_rules",
                false,
            )?;
            let messages = read(
                client,
                app,
                "list_retention_messages",
                "retention_messages",
                false,
            )?;
            plan_rules(&p.arguments, &rules, &messages)
        },
    )
}

/// One write tool. `shown` is what a dry run prints in place of the arguments; `ask` is what a person confirms.
fn write_call(
    p: &Parsed,
    rt: &mut Runtime,
    tool: &'static str,
    args: Args,
    shown: Option<Args>,
    ask: Option<&str>,
) -> Result<(), CliError> {
    with_status(p, rt, |rt, env, banner| {
        let app = write_app(p, rt, env)?;
        let arguments = |args: Args| {
            let mut all = vec![("application_id".to_owned(), string(&app))];
            all.extend(args);
            Value::Object(all)
        };
        if p.flag("dry-run") {
            return print(
                rt,
                &mcp::dry_run(env, tool, arguments(shown.unwrap_or(args))),
            );
        }
        if demo::enabled(&rt.d) {
            return Err(demo::write_error());
        }
        if rt.read_only() {
            return Err(read_only_error(&rt.d));
        }
        if let Some(ask) = ask
            && !p.flag("yes")
        {
            let approved = rt.d.is_tty && {
                let answer = rt.d.host.prompt(&format!("{ask} [y/N] "), false);
                matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
            };
            if !approved {
                return Err(CliError::new(
                    EXIT::CONFIRMATION,
                    "CONFIRMATION_REQUIRED",
                    vec![format!("{ask} Add --yes to confirm. Nothing was sent.")],
                ));
            }
        }
        let client = mcp::Client::connect_browser(rt, p, env, banner)?;
        let answer = client.call(tool, arguments(args), true)?;
        warn(rt, p.opt("name").unwrap_or(""), &answer);
        emit(p, rt, env, &answer, None)
    })
}

fn delete_message(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let id = p.arguments.first().map(String::as_str).unwrap_or_default();
    // A vendor id names one message in SANDBOX and another one in PRODUCTION.
    if !id.starts_with("rtm_") {
        return Err(usage(format!(
            "retention-messages delete takes a message id (rtm_...), got \"{id}\". Read it with retention-messages list."
        )));
    }
    write_call(
        p,
        rt,
        "delete_retention_message",
        vec![("id".into(), string(id))],
        None,
        Some(&format!(
            "Delete the message {id} at Apple, with all its languages? This cannot be undone."
        )),
    )
}

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The limit of the Backend.
const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

fn upload_image(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let file = p.arguments.first().map(String::as_str).unwrap_or_default();
    let environment = environment(p)?.ok_or_else(|| {
        usage("retention-images upload needs --environment sandbox or --environment production.")
    })?;
    let size = p.opt("size").unwrap_or_default().to_uppercase();
    if size != "BULLET_POINT" && size != "FULL_SIZE" {
        return Err(usage(
            "retention-images upload needs --size bullet_point (an icon) or --size full_size (a banner).",
        ));
    }
    let bytes = std::fs::read(file).map_err(|e| usage(format!("Cannot read {file}: {e}.")))?;
    if !bytes.starts_with(PNG) {
        return Err(usage(format!("{file} is not a PNG.")));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(usage(format!("{file} is larger than 10 MB.")));
    }
    let name = match p.opt("name") {
        Some(name) => name.to_owned(),
        None => std::path::Path::new(file)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
    };
    let args = |data: String| -> Args {
        vec![
            ("name".into(), string(&name)),
            ("environment".into(), string(&environment)),
            ("image_size".into(), string(&size)),
            ("data".into(), Value::from(data)),
        ]
    };
    write_call(
        p,
        rt,
        "upload_retention_image",
        args(base64(&bytes)),
        Some(args(format!("<base64 of {} bytes>", bytes.len()))),
        None,
    )
}

/// Standard base64 with its padding, from the base64url of the login.
fn base64(bytes: &[u8]) -> String {
    let mut out = oauth::base64url(bytes).replace('-', "+").replace('_', "/");
    while !out.len().is_multiple_of(4) {
        out.push('=');
    }
    out
}

const AFTER_LOGIN: &str = "\nNeeds the browser login (`purchasely auth login --browser`), not the Management API key.\nThe app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.\n--env is the Purchasely server. SANDBOX and PRODUCTION are the environments of Apple: both are on --env prod.\n";

fn leaf(name: &str, description: &str) -> Command {
    let mut command = Command::new(name).description(description);
    runtime::add_globals(&mut command);
    command.options.push(OptionDef::value(
        "--app <app_id>",
        "application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps use`",
    ));
    command
}

fn list_leaf(resource: &str, description: &str, tool: &'static str) -> Command {
    let mut command = leaf("list", description);
    command.options.extend([
        OptionDef::value(
            "--environment <environment>",
            "sandbox or production: the environment of Apple (default: both)",
        ),
        OptionDef::value(
            "--fields <a,b>",
            "the fields to print, or * for all of them",
        ),
    ]);
    command
        .after_help(format!(
            "{AFTER_LOGIN}\nExample:\n  purchasely {resource} list --app app_xxx --environment sandbox\n"
        ))
        .action(move |p, rt| list(p, rt, tool))
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    for name in [
        "retention-messages list",
        "retention-messages copy",
        "retention-messages delete",
        "retention-images list",
        "retention-images upload",
        "retention-rules list",
        "retention-rules copy",
    ] {
        rt.taken.insert(name.into());
        rt.oauth_commands.insert(name.into());
    }
    let mut messages_copy = leaf(
        "copy",
        "Copy Apple retention messages from SANDBOX to PRODUCTION",
    )
    .argument(Argument::required(
        "<messages...>",
        "ids or vendor ids of SANDBOX messages",
    ));
    messages_copy.options.push(OptionDef::boolean(
        "--with-defaults",
        "also make each copy the default message of the same products, while they have none. Needs images that Apple approved",
    ));
    messages_copy = messages_copy
        .after_help(format!("{AFTER_LOGIN}\nThe copy has the same name, vendor id, languages and texts. Each image becomes the PRODUCTION image with the\nsame name and size: upload that one first in the Console. Its review at Apple can still be open.\nEach language goes to Apple review at once, and Apple never lets a message change. Run --dry-run first: it\nreads the messages, prints the requests and creates nothing. A message whose vendor id is already in\nPRODUCTION is skipped, so the same command can run again after an error.\nA write: it needs --env prod or --env staging.\n\nExample:\n  purchasely retention-messages copy yearly_offer monthly_offer --app app_xxx --env prod --dry-run\n"))
        .action(copy_messages);
    let rules_copy = leaf(
        "copy",
        "Copy retention targeting rules from SANDBOX to PRODUCTION",
    )
    .argument(Argument::required(
        "<rules...>",
        "ids of SANDBOX rules (retention-rules list)",
    ))
    .after_help(format!("{AFTER_LOGIN}\nThe copy keeps the audience, the offer or the plan, and the active state. Its message is the PRODUCTION\nmessage with the same vendor id: run retention-messages copy first. Copies go after the rules that\nPRODUCTION already has, in their SANDBOX order. An active rule starts to answer Apple when its message is\napproved. A rule that PRODUCTION already has is skipped. --dry-run reads the rules and prints the\nrequests, and creates nothing. A write: it needs --env prod or --env staging.\n\nExample:\n  purchasely retention-rules copy rtrule_xxx rtrule_yyy --app app_xxx --env prod --dry-run\n"))
    .action(copy_rules);
    let messages_delete = leaf(
        "delete",
        "Delete an Apple retention message, in Purchasely and at Apple",
    )
    .argument(Argument::required(
        "<message>",
        "id of the message (rtm_...), from retention-messages list",
    ))
    .after_help(format!("{AFTER_LOGIN}\nDeletes every language of the message. This cannot be undone. A message that a targeting rule uses is\nrefused: delete the rule first in the Console. If Apple refuses one language, run the same command again to\nfinish. A write: it needs --env prod or --env staging, and a confirmation or --yes.\n\nExample:\n  purchasely retention-messages delete rtm_xxx --app app_xxx --env prod\n"))
    .action(delete_message);
    let mut images_upload = leaf("upload", "Upload an image for Apple retention messages")
        .argument(Argument::required("<file>", "a PNG, 10 MB at most"));
    images_upload.options.extend([
        OptionDef::value(
            "--environment <environment>",
            "sandbox or production: the environment of Apple (required)",
        ),
        OptionDef::value(
            "--size <size>",
            "bullet_point (an icon) or full_size (a banner) (required)",
        ),
        OptionDef::value(
            "--name <name>",
            "the name of the image (default: the file name without .png)",
        ),
    ]);
    images_upload = images_upload
        .after_help(format!("{AFTER_LOGIN}\nbullet_point: 1024 x 1024 px, no transparency. full_size: 3840 px wide, 160 to 2160 px high.\nAn image for production goes to Apple review at once. retention-messages copy finds the PRODUCTION image by\nits name and size: give it the name of the SANDBOX image.\nA write: it needs --env prod or --env staging.\n\nExample:\n  purchasely retention-images upload videos.png --environment production --size bullet_point --app app_xxx --env prod\n"))
        .action(upload_image);
    for (name, description, commands) in [
        (
            "retention-messages",
            "Apple Retention Messaging: the messages",
            vec![
                list_leaf(
                    "retention-messages",
                    "List the Apple retention messages",
                    "list_retention_messages",
                ),
                messages_copy,
                messages_delete,
            ],
        ),
        (
            "retention-images",
            "Apple Retention Messaging: the images",
            vec![
                list_leaf(
                    "retention-images",
                    "List the Apple retention images and their review status",
                    "list_retention_images",
                ),
                images_upload,
            ],
        ),
        (
            "retention-rules",
            "Apple Retention Messaging: the targeting rules",
            vec![
                list_leaf(
                    "retention-rules",
                    "List the retention targeting rules",
                    "list_retention_targeting_rules",
                ),
                rules_copy,
            ],
        ),
    ] {
        let mut group = Command::new(name).description(description);
        group.commands.extend(commands);
        program.commands.push(group);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{
        app::testkit::{Answer, Log, Requests, runtime_with, take_stderr},
        oauth::{Tokens, save},
    };

    const INIT: Answer = (
        "\"initialize\"",
        200,
        r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-03-26","capabilities":{}}}"#,
    );
    // The shapes of the real answers, shortened.
    const MESSAGES: &str = r#"{"retention_messages":[
      {"id":"rtm_p1","name":"Old","vendor_id":"already","environment":"PRODUCTION","default_for_product_ids":[],"localizations":[]},
      {"id":"rtm_s0","name":"Old","vendor_id":"already","environment":"SANDBOX","default_for_product_ids":[],"localizations":[]},
      {"id":"rtm_s1","name":"Yearly","vendor_id":"yearly","environment":"SANDBOX","default_for_product_ids":["sku.year"],"has_image":true,"locales":["en","fr"],"localizations":[
        {"id":"rtml_1","user_locale":"en","approval_status":"APPROVED","message_identifier":"m-1","environment":"SANDBOX","content":{"header":"Stay","body":"You lose:","headerPosition":"ABOVE_BODY","bulletPoints":[{"text":"Videos","altText":"Videos","imageIdentifier":"img-s1"},{"text":"Races","altText":"Races","imageIdentifier":"img-s2"}]}},
        {"id":"rtml_2","user_locale":"fr","approval_status":"APPROVED","message_identifier":"m-2","environment":"SANDBOX","content":{"header":"Restez","body":"Vous perdez :","image":{"imageIdentifier":"img-s1","altText":"Icône"}}}]},
      {"id":"rtm_s2","name":"Monthly","vendor_id":"monthly","environment":"SANDBOX","default_for_product_ids":[],"localizations":[
        {"id":"rtml_3","user_locale":"en","approval_status":"APPROVED","content":{"header":"Stay","body":"Please"}}]}]}"#;
    const IMAGES: &str = r#"{"retention_images":[
      {"id":"i1","name":"videos","image_identifier":"img-p1","image_size":"BULLET_POINT","environment":"PRODUCTION","approval_status":"PENDING"},
      {"id":"i2","name":"races","image_identifier":"img-p2","image_size":"BULLET_POINT","environment":"PRODUCTION","approval_status":"APPROVED"},
      {"id":"i3","name":"videos","image_identifier":"img-p3","image_size":"FULL_SIZE","environment":"PRODUCTION","approval_status":"APPROVED"},
      {"id":"i4","name":"videos","image_identifier":"img-s1","image_size":"BULLET_POINT","environment":"SANDBOX","approval_status":"APPROVED"},
      {"id":"i5","name":"races","image_identifier":"img-s2","image_size":"BULLET_POINT","environment":"SANDBOX","approval_status":"APPROVED"}]}"#;
    const RULES: &str = r#"{"retention_targeting_rules":[
      {"id":"rtrule_p1","priority":1,"active":true,"ab_test":false,"response_type":"PROMOTIONAL_OFFER","environment":"PRODUCTION","audience":{"id":"aud_1","name":"A"},"message":{"id":"rtm_p1","name":"Old"},"promo_offer":{"id":"promo_1","name":"P"},"plan":null,"only_if_cheaper":false},
      {"id":"rtrule_s1","priority":1,"active":true,"ab_test":false,"response_type":"PROMOTIONAL_OFFER","environment":"SANDBOX","audience":{"id":"aud_1","name":"A"},"message":{"id":"rtm_s0","name":"Old"},"promo_offer":{"id":"promo_1","name":"P"},"plan":null,"only_if_cheaper":false},
      {"id":"rtrule_s2","priority":2,"active":true,"ab_test":false,"response_type":"PROMOTIONAL_OFFER","environment":"SANDBOX","audience":{"id":"aud_2","name":"B"},"message":{"id":"rtm_s0","name":"Old"},"promo_offer":{"id":"promo_1","name":"P"},"plan":null,"only_if_cheaper":false},
      {"id":"rtrule_s3","priority":3,"active":false,"ab_test":false,"response_type":"ALTERNATE_PLAN","environment":"SANDBOX","audience":{"id":"aud_1","name":"A"},"message":{"id":"rtm_s0","name":"Old"},"promo_offer":null,"plan":{"id":"plan_1","name":"M"},"only_if_cheaper":true},
      {"id":"rtrule_s4","priority":4,"active":true,"ab_test":true,"response_type":"MESSAGE","environment":"SANDBOX","audience":{"id":"aud_1","name":"A"},"message":{"id":"rtm_s0","name":"Old"},"promo_offer":null,"plan":null,"only_if_cheaper":false},
      {"id":"rtrule_s5","priority":5,"active":true,"ab_test":false,"response_type":"MESSAGE","environment":"SANDBOX","audience":{"id":"aud_1","name":"A"},"message":{"id":"rtm_s2","name":"Monthly"},"promo_offer":null,"plan":null,"only_if_cheaper":false}]}"#;

    /// The MCP answer of a tool: its JSON as the text of the first content part.
    fn tool(part: &'static str, body: &str) -> Answer {
        let failed = body.contains("\"ok\":false");
        let text = json::stringify(&Value::from(body.to_owned()), None).unwrap();
        let answer = format!(
            r#"{{"jsonrpc":"2.0","id":2,"result":{{"content":[{{"type":"text","text":{text}}}],"isError":{failed}}}}}"#
        );
        (part, 200, Box::leak(answer.into_boxed_str()))
    }
    fn reads() -> Vec<Answer> {
        vec![
            INIT,
            tool("list_retention_messages", MESSAGES),
            tool("list_retention_images", IMAGES),
            tool("list_retention_targeting_rules", RULES),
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
    fn exec_with(
        env: &[(&str, &str)],
        config: Option<&str>,
        argv: &str,
        answers: Vec<Answer>,
    ) -> (Result<(), CliError>, Requests, Log) {
        take_stderr();
        let (mut rt, _, reqs, out) = runtime_with(env, config, answers);
        login(&rt);
        let mut root = Command::new("purchasely");
        register(&mut root, &mut rt);
        let argv: Vec<String> = argv.split(' ').map(str::to_owned).collect();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let leaf = root.find(&p.command).unwrap();
        let result = (leaf.action.as_ref().unwrap().0)(&p, &mut rt);
        (result, reqs, out)
    }
    fn exec(argv: &str, answers: Vec<Answer>) -> (Result<(), CliError>, Requests, Log) {
        exec_with(&[], None, argv, answers)
    }
    /// The `name` and the `arguments` of each `tools/call` sent.
    fn calls(reqs: &Requests) -> Vec<(String, String)> {
        reqs.borrow()
            .iter()
            .filter_map(|r| {
                let body = String::from_utf8(r.body.clone().unwrap()).unwrap();
                let body = json::parse(&body).unwrap();
                let params = get(&body, "params").unwrap();
                Some((
                    text(params, "name")?,
                    json::stringify(get(params, "arguments")?, None).unwrap(),
                ))
            })
            .collect()
    }
    fn creates(reqs: &Requests) -> Vec<String> {
        calls(reqs)
            .into_iter()
            .filter(|(name, _)| name.starts_with("create_"))
            .map(|(_, args)| args)
            .collect()
    }

    const YEARLY: &str = r#"{"application_id":"app_1","name":"Yearly","vendor_id":"yearly","environment":"PRODUCTION","localizations":[{"user_locale":"en","header":"Stay","body":"You lose:","headerPosition":"ABOVE_BODY","bulletPoints":[{"text":"Videos","altText":"Videos","imageIdentifier":"img-p1"},{"text":"Races","altText":"Races","imageIdentifier":"img-p2"}]},{"user_locale":"fr","header":"Restez","body":"Vous perdez :","image":{"imageIdentifier":"img-p1","altText":"Icône"}}]}"#;

    #[test]
    fn list_sends_the_environment_and_the_fields() {
        let (result, reqs, out) = exec(
            "retention-messages list --app app_1 --environment sandbox --fields id,vendor_id",
            reads(),
        );
        result.unwrap();
        assert_eq!(
            calls(&reqs),
            vec![(
                "list_retention_messages".to_owned(),
                r#"{"application_id":"app_1","environment":"SANDBOX","fields":["id","vendor_id"]}"#
                    .to_owned()
            )]
        );
        assert!(out.borrow().concat().contains("\"vendor_id\": \"yearly\""));
        assert!(take_stderr().concat().contains("login=browser"));
    }

    #[test]
    fn each_list_reads_its_own_tool() {
        for (argv, name) in [
            ("retention-images list --app app_1", "list_retention_images"),
            (
                "retention-rules list --app app_1",
                "list_retention_targeting_rules",
            ),
        ] {
            let (result, reqs, _) = exec(argv, reads());
            result.unwrap();
            assert_eq!(
                calls(&reqs),
                vec![(name.to_owned(), r#"{"application_id":"app_1"}"#.to_owned())]
            );
        }
    }

    #[test]
    fn list_refuses_another_environment_and_dry_run_sends_nothing() {
        let (result, reqs, _) = exec(
            "retention-images list --app app_1 --environment prod",
            reads(),
        );
        assert_eq!(result.unwrap_err().exit, EXIT::USAGE);
        assert!(reqs.borrow().is_empty());
        let (result, reqs, out) = exec("retention-images list --app app_1 --dry-run", reads());
        result.unwrap();
        assert!(reqs.borrow().is_empty());
        assert!(out.borrow().concat().contains("list_retention_images"));
    }

    #[test]
    fn message_copy_maps_each_image_to_production() {
        let mut answers = reads();
        answers.push(tool(
            "create_retention_message",
            r#"{"retention_message":{"id":"rtm_new","name":"Yearly","vendor_id":"yearly","environment":"PRODUCTION"},"meta":{"warnings":["Apple upload may not have completed"]}}"#,
        ));
        let (result, reqs, out) = exec(
            "retention-messages copy yearly rtm_s1 already --app app_1 --env prod",
            answers,
        );
        result.unwrap();
        // Named twice (vendor id and id), created once. No default without --with-defaults.
        assert_eq!(creates(&reqs), vec![YEARLY.to_owned()]);
        let out = json::parse(&out.borrow().concat()).unwrap();
        assert_eq!(
            json::stringify(&out, None).unwrap(),
            r#"{"retention_messages":[{"id":"rtm_p1","result":"exists","source_id":"rtm_s0","vendor_id":"already","name":"Old"},{"id":"rtm_new","result":"created","source_id":"rtm_s1","vendor_id":"yearly","name":"Yearly"}]}"#
        );
        assert!(
            take_stderr()
                .concat()
                .contains("warning: yearly: Apple upload may not have completed")
        );
    }

    #[test]
    fn message_copy_takes_the_default_products_only_when_asked() {
        let mut answers = with_images("PENDING", "APPROVED");
        answers.push(tool(
            "create_retention_message",
            r#"{"retention_message":{"id":"rtm_new"}}"#,
        ));
        let (result, reqs, _) = exec(
            "retention-messages copy yearly monthly --with-defaults --app app_1 --env prod",
            answers,
        );
        result.unwrap();
        let creates = creates(&reqs);
        assert!(creates[0].ends_with(r#""default_for_product_ids":["sku.year"]}"#));
        assert!(!creates[1].contains("default_for_product_ids"));
    }

    #[test]
    fn a_default_message_waits_for_the_approval_of_its_images() {
        // "videos" is PENDING in PRODUCTION, "races" is APPROVED.
        let argv = "retention-messages copy yearly --with-defaults --app app_1 --env prod";
        let (result, reqs, _) = exec(argv, reads());
        let error = result.unwrap_err();
        assert_eq!(error.exit, EXIT::VALIDATION);
        assert!(error.messages[0].contains("\"videos\""), "{error:?}");
        assert_eq!(error.messages.len(), 2, "{error:?}");
        assert!(creates(&reqs).is_empty());
    }

    #[test]
    fn copy_dry_run_prints_the_requests_and_creates_nothing() {
        // Read-only mode refuses a write, not a dry run.
        let (result, reqs, out) = exec_with(
            &[("PURCHASELY_READ_ONLY", "1")],
            None,
            "retention-messages copy yearly --app app_1 --env prod --dry-run",
            reads(),
        );
        result.unwrap();
        assert!(creates(&reqs).is_empty());
        let out = json::parse(&out.borrow().concat()).unwrap();
        let Some(Value::Array(requests)) = get(&out, "requests") else {
            panic!("{out:?}")
        };
        let params = get(get(&requests[0], "body").unwrap(), "params").unwrap();
        assert_eq!(
            json::stringify(get(params, "arguments").unwrap(), None).unwrap(),
            YEARLY
        );
    }

    fn with_images(from: &str, to: &str) -> Vec<Answer> {
        assert!(IMAGES.contains(from));
        vec![
            INIT,
            tool("list_retention_messages", MESSAGES),
            tool("list_retention_images", &IMAGES.replace(from, to)),
        ]
    }

    #[test]
    fn message_copy_stops_before_any_write_when_an_image_does_not_match() {
        let production = r#""image_identifier":"img-p1","image_size":"BULLET_POINT","environment":"PRODUCTION","approval_status":"PENDING""#;
        for (from, to, message) in [
            (
                r#""name":"videos","image_identifier":"img-p1""#,
                r#""name":"other","image_identifier":"img-p1""#,
                "PRODUCTION has no image \"videos\" (BULLET_POINT)",
            ),
            (
                production,
                &production.replace("PENDING", "REJECTED"),
                "Apple rejected the image \"videos\" (BULLET_POINT)",
            ),
            (
                r#""image_identifier":"img-p3","image_size":"FULL_SIZE""#,
                r#""image_identifier":"img-p3","image_size":"BULLET_POINT""#,
                "PRODUCTION has 2 images \"videos\" (BULLET_POINT)",
            ),
            (
                r#""image_identifier":"img-s1""#,
                r#""image_identifier":"img-gone""#,
                "its image img-s1 is not in the image list",
            ),
        ] {
            // "monthly" alone could be copied: nothing is created while another one has a problem.
            let (result, reqs, _) = exec(
                "retention-messages copy monthly yearly --app app_1 --env prod",
                with_images(from, to),
            );
            let e = result.unwrap_err();
            assert_eq!(e.exit, EXIT::VALIDATION);
            assert_eq!(e.messages.len(), 2, "one line per image: {e:?}");
            assert!(
                e.messages[0].starts_with(&format!("yearly: {message}")),
                "{e:?}"
            );
            assert!(creates(&reqs).is_empty());
        }
    }

    #[test]
    fn copy_names_each_unknown_message_and_never_takes_a_production_one() {
        let (result, reqs, _) = exec(
            "retention-messages copy nope rtm_p1 --app app_1 --env prod",
            reads(),
        );
        let e = result.unwrap_err();
        assert_eq!(
            e.messages,
            vec![
                "nope: no such message in SANDBOX.",
                "rtm_p1: no such message in SANDBOX.",
                "Nothing was created."
            ]
        );
        assert!(creates(&reqs).is_empty());
    }

    #[test]
    fn a_failure_after_a_first_copy_is_partial_and_names_what_was_created() {
        let mut answers = reads();
        answers.push(tool(
            r#""vendor_id":"monthly""#,
            r#"{"ok":false,"error":{"code":"VALIDATION_FAILED","messages":["Apple rejected the request: 429"]}}"#,
        ));
        answers.push(tool(
            "create_retention_message",
            r#"{"retention_message":{"id":"rtm_new","vendor_id":"yearly","name":"Yearly"}}"#,
        ));
        let (result, _, _) = exec(
            "retention-messages copy yearly monthly --app app_1 --env prod",
            answers,
        );
        let e = result.unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::PARTIAL, "VALIDATION_FAILED")
        );
        assert!(
            e.messages[0].starts_with("monthly failed. 1 created before it, 1 left with it."),
            "{e:?}"
        );
        assert!(e.to_json().contains("rtm_new"), "{}", e.to_json());
    }

    #[test]
    fn rule_copy_uses_the_production_message_and_keeps_the_order() {
        let mut answers = reads();
        answers.push(tool(
            "create_retention_targeting_rule",
            r#"{"retention_targeting_rule":{"id":"rtrule_new","priority":2,"active":true}}"#,
        ));
        let (result, reqs, out) = exec(
            "retention-rules copy rtrule_s3 rtrule_s2 rtrule_s1 --app app_1 --env prod",
            answers,
        );
        result.unwrap();
        assert_eq!(
            creates(&reqs),
            vec![
                r#"{"application_id":"app_1","message_id":"rtm_p1","audience_id":"aud_2","promo_offer_id":"promo_1","environment":"PRODUCTION","response_type":"PROMOTIONAL_OFFER","active":true,"only_if_cheaper":false}"#,
                r#"{"application_id":"app_1","message_id":"rtm_p1","audience_id":"aud_1","plan_id":"plan_1","environment":"PRODUCTION","response_type":"ALTERNATE_PLAN","active":false,"only_if_cheaper":true}"#,
            ]
        );
        let out = out.borrow().concat();
        assert!(
            out.contains("\"exists\"") && out.contains("rtrule_new"),
            "{out}"
        );
    }

    #[test]
    fn rule_copy_needs_its_message_in_production_and_no_ab_test() {
        let (result, reqs, _) = exec(
            "retention-rules copy rtrule_s2 rtrule_s4 rtrule_s5 --app app_1 --env prod",
            reads(),
        );
        assert_eq!(
            result.unwrap_err().messages,
            vec![
                "rtrule_s4: this rule runs an A/B test. Create it in the Console.",
                "rtrule_s5: its message monthly is not in PRODUCTION. Copy it first: retention-messages copy monthly",
                "Nothing was created."
            ]
        );
        assert!(creates(&reqs).is_empty());
    }

    #[test]
    fn a_copy_is_refused_before_any_request() {
        let copy = "retention-messages copy yearly --app app_1";
        for (env, config, argv, exit) in [
            (None, None, copy.to_owned(), EXIT::REFUSED),
            (None, None, format!("{copy} --dry-run"), EXIT::REFUSED),
            (
                Some(("PURCHASELY_READ_ONLY", "1")),
                None,
                format!("{copy} --env prod"),
                EXIT::REFUSED,
            ),
            (
                Some(("PURCHASELY_DEMO", "1")),
                None,
                format!("{copy} --env prod"),
                EXIT::REFUSED,
            ),
            (
                None,
                Some(r#"{"write_allowlist":{"prod":["app_other"]}}"#),
                format!("{copy} --env prod --dry-run"),
                EXIT::REFUSED,
            ),
            (
                Some(("PWD", "/nonexistent-purchasely-dir")),
                None,
                "retention-messages copy yearly --env prod".to_owned(),
                EXIT::USAGE,
            ),
        ] {
            let env: Vec<(&str, &str)> = env.into_iter().collect();
            let (result, reqs, _) = exec_with(&env, config, &argv, reads());
            assert_eq!(result.unwrap_err().exit, exit, "{argv}");
            assert!(reqs.borrow().is_empty(), "{argv}");
            assert!(take_stderr().concat().contains("login=unread"), "{argv}");
        }
    }

    #[test]
    fn without_a_browser_login_the_error_names_the_command() {
        let (mut rt, urls, _, _) = runtime_with(&[], None, reads());
        let mut root = Command::new("purchasely");
        register(&mut root, &mut rt);
        let argv: Vec<String> = "retention-rules list --app app_1"
            .split(' ')
            .map(str::to_owned)
            .collect();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let e =
            (root.find(&p.command).unwrap().action.as_ref().unwrap().0)(&p, &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::AUTH);
        assert!(e.message().contains("auth login --browser"), "{e:?}");
        assert!(urls.borrow().is_empty());
    }

    /// The reads with one text of the fixtures replaced.
    fn reads_with(from: &str, to: &str) -> Vec<Answer> {
        assert!([MESSAGES, IMAGES, RULES].iter().any(|f| f.contains(from)));
        vec![
            INIT,
            tool("list_retention_messages", &MESSAGES.replacen(from, to, 1)),
            tool("list_retention_images", &IMAGES.replacen(from, to, 1)),
            tool(
                "list_retention_targeting_rules",
                &RULES.replacen(from, to, 1),
            ),
        ]
    }

    #[test]
    fn two_sandbox_images_with_one_name_stop_the_copy() {
        let answers = reads_with(
            r#""name":"races","image_identifier":"img-s2""#,
            r#""name":"videos","image_identifier":"img-s2""#,
        );
        let (result, reqs, _) = exec(
            "retention-messages copy yearly --app app_1 --env prod",
            answers,
        );
        let error = result.unwrap_err();
        assert!(
            error.messages[0].contains("SANDBOX has 2 images \"videos\""),
            "{error:?}"
        );
        assert!(creates(&reqs).is_empty());
    }

    #[test]
    fn a_copy_never_takes_the_default_of_a_live_message() {
        let mut answers = reads_with(
            r#""environment":"PRODUCTION","default_for_product_ids":[]"#,
            r#""environment":"PRODUCTION","default_for_product_ids":["sku.year"]"#,
        );
        answers[2] = tool(
            "list_retention_images",
            &IMAGES.replace("PENDING", "APPROVED"),
        );
        let argv = "retention-messages copy yearly --with-defaults --app app_1 --env prod";
        let (result, reqs, _) = exec(argv, answers);
        let error = result.unwrap_err();
        assert_eq!(error.exit, EXIT::VALIDATION);
        assert!(error.messages[0].contains("already"), "{error:?}");
        assert!(creates(&reqs).is_empty());
    }

    #[test]
    fn an_existing_message_warns_about_what_it_misses() {
        let answers = reads_with(
            r#""environment":"SANDBOX","default_for_product_ids":[],"localizations":[]"#,
            r#""environment":"SANDBOX","default_for_product_ids":["sku.old"],"localizations":[{"user_locale":"fr","approval_status":"APPROVED"}]"#,
        );
        let (result, _, _) = exec(
            "retention-messages copy already --with-defaults --app app_1 --env prod",
            answers,
        );
        result.unwrap();
        let err = take_stderr().concat();
        assert!(err.contains("without fr"), "{err}");
        assert!(err.contains("not the default"), "{err}");
    }

    #[test]
    fn an_existing_rule_warns_when_the_order_or_the_state_differs() {
        // PRODUCTION has the second rule only, paused.
        let answers = reads_with(
            r#""active":true,"ab_test":false,"response_type":"PROMOTIONAL_OFFER","environment":"PRODUCTION","audience":{"id":"aud_1""#,
            r#""active":false,"ab_test":false,"response_type":"PROMOTIONAL_OFFER","environment":"PRODUCTION","audience":{"id":"aud_2""#,
        );
        let (result, _, _) = exec(
            "retention-rules copy rtrule_s2 rtrule_s1 --app app_1 --env prod --dry-run",
            answers,
        );
        result.unwrap();
        let err = take_stderr().concat();
        assert!(err.contains("rtrule_s1 go after it"), "{err}");
        assert!(err.contains("another value of active"), "{err}");
    }

    const DELETED: &str = r#"{"retention_message":{"id":"rtm_s1","deleted":true}}"#;

    #[test]
    fn delete_sends_nothing_without_a_confirmation() {
        let argv = "retention-messages delete rtm_s1 --app app_1 --env prod";
        let answers = || vec![INIT, tool("delete_retention_message", DELETED)];
        let (result, reqs, _) = exec(argv, answers());
        let error = result.unwrap_err();
        assert_eq!(error.exit, EXIT::CONFIRMATION);
        assert!(error.messages[0].contains("rtm_s1"), "{error:?}");
        assert!(reqs.borrow().is_empty());

        let (result, reqs, _) = exec(&format!("{argv} --yes"), answers());
        result.unwrap();
        assert_eq!(
            calls(&reqs),
            vec![(
                "delete_retention_message".to_owned(),
                r#"{"application_id":"app_1","id":"rtm_s1"}"#.to_owned()
            )]
        );
    }

    #[test]
    fn delete_refuses_a_vendor_id_and_a_missing_env() {
        for argv in [
            "retention-messages delete yearly --app app_1 --env prod --yes",
            "retention-messages delete rtm_s1 --app app_1 --yes",
        ] {
            let (result, reqs, _) = exec(argv, reads());
            assert!(result.is_err(), "{argv}");
            assert!(reqs.borrow().is_empty(), "{argv}");
        }
    }

    #[test]
    fn base64_is_the_standard_one_with_its_padding() {
        for (bytes, expected) in [
            (&b"M"[..], "TQ=="),
            (b"Ma", "TWE="),
            (b"Man", "TWFu"),
            (b"\xfb\xff\xfe", "+//+"),
        ] {
            assert_eq!(base64(bytes), expected);
        }
    }

    #[test]
    fn upload_sends_the_png_and_never_prints_it() {
        let dir = std::env::temp_dir().join(format!("retention-upload-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("videos.png");
        std::fs::write(&file, PNG).unwrap();
        let argv = format!(
            "retention-images upload {} --environment production --size bullet_point --app app_1 --env prod",
            file.display()
        );
        let answers = || {
            vec![
                INIT,
                tool(
                    "upload_retention_image",
                    r#"{"retention_image":{"id":"rtimg_1","name":"videos","approval_status":"PENDING"}}"#,
                ),
            ]
        };
        let (result, reqs, _) = exec(&argv, answers());
        result.unwrap();
        assert_eq!(
            calls(&reqs),
            vec![(
                "upload_retention_image".to_owned(),
                r#"{"application_id":"app_1","name":"videos","environment":"PRODUCTION","image_size":"BULLET_POINT","data":"iVBORw0KGgo="}"#.to_owned()
            )]
        );
        let (result, reqs, out) = exec(&format!("{argv} --dry-run"), answers());
        result.unwrap();
        assert!(reqs.borrow().is_empty());
        let out = out.borrow().concat();
        assert!(
            out.contains("<base64 of 8 bytes>") && !out.contains("iVBOR"),
            "{out}"
        );

        std::fs::write(&file, b"GIF89a").unwrap();
        let (result, reqs, _) = exec(&argv, answers());
        assert_eq!(result.unwrap_err().exit, EXIT::USAGE);
        assert!(reqs.borrow().is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
