//! `status`: what stops an app from selling, one row per check of the setup status read.
use super::products::text;
use crate::{
    cli::{Command, OptionDef, Parsed},
    core::{
        errors::{CliError, EXIT, usage},
        json::Value,
        output::{self, EmitOptions},
        runtime::{self, Runtime},
    },
};
use std::collections::BTreeMap;

const COLUMNS: [&str; 4] = ["check", "status", "message", "link"];

fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    super::products::get(v, key)
}

/// The checks of a `setup_status` body, in the order of the Backend.
fn checks(body: &Value) -> &[Value] {
    match get(body, "setup_status").and_then(|s| get(s, "checks")) {
        Some(Value::Array(items)) => items,
        _ => &[],
    }
}

/// The Console page of the section of a check, when the CLI knows the section.
fn link(env: &str, app: &str, check: &Value) -> Option<String> {
    let section = text(get(check, "console_section"))?;
    let id = text(get(check, "console_id"));
    super::open::page_url(super::open::host(env), app, &section, id.as_deref()).ok()
}

/// One row per check. `link` is the Console page of its section, or null when the CLI does not know the section.
fn table_rows(env: &str, app: &str, body: &Value) -> Value {
    let cell = |v: &Value, key: &str| get(v, key).cloned().unwrap_or(Value::Null);
    let rows = checks(body)
        .iter()
        .map(|check| {
            let link = link(env, app, check).map_or(Value::Null, Value::from);
            Value::Object(vec![
                ("check".into(), cell(check, "id")),
                ("status".into(), cell(check, "status")),
                ("message".into(), cell(check, "message")),
                ("link".into(), link),
            ])
        })
        .collect();
    Value::Object(vec![("checks".into(), Value::Array(rows))])
}

/// Print the body, then exit 9 `SETUP_INCOMPLETE` when a check is `missing`.
fn report(
    rt: &Runtime,
    env: &str,
    app: &str,
    table: bool,
    out: Option<String>,
    body: &Value,
) -> Result<(), CliError> {
    if !matches!(
        get(body, "setup_status").and_then(|s| get(s, "checks")),
        Some(Value::Array(_))
    ) {
        return Err(CliError::new(
            EXIT::GENERIC,
            "MALFORMED_RESPONSE",
            vec!["The response has no setup_status.checks list.".into()],
        ));
    }
    let value = if table {
        table_rows(env, app, body)
    } else {
        body.clone()
    };
    output::emit(
        &rt.d,
        &value,
        &EmitOptions {
            table,
            out,
            env: env.to_owned(),
            name: "status".into(),
            columns: table.then(|| COLUMNS.map(String::from).to_vec()),
            width: rt.d.columns.unwrap_or(120) as usize,
            ..EmitOptions::default()
        },
    )?;
    if table {
        // The table cuts a long cell to the width: the whole link goes below it, like `Console:` elsewhere.
        for check in checks(body) {
            if text(get(check, "status")).as_deref() != Some("ok")
                && let Some(url) = link(env, app, check)
            {
                rt.d.host.stdout(&format!("Console: {url}\n"));
            }
        }
    }
    let missing: Vec<_> = checks(body)
        .iter()
        .filter(|c| text(get(c, "status")).as_deref() == Some("missing"))
        .filter_map(|c| text(get(c, "id")))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(CliError::new(
        EXIT::PARTIAL,
        "SETUP_INCOMPLETE",
        vec![format!("Missing: {}.", missing.join(", "))],
    ))
}

fn status(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    if p.flag("dry-run") {
        return Err(usage("status sends one read: it has no --dry-run."));
    }
    let app = super::dashboard::resolve(rt, p)?.ok_or_else(|| {
        CliError::new(
            EXIT::NOT_FOUND,
            "NOT_FOUND",
            vec!["No application found for this key.".into()],
        )
    })?;
    let env = rt.env(p.opt("env"))?;
    let body = super::apps::read(
        rt,
        p,
        "applications",
        "setup-status",
        BTreeMap::from([("application_id".into(), Value::from(app.clone()))]),
    )?;
    let table = output::wants_table(&rt.d, p.opt("output"), p.opt("out"));
    report(
        rt,
        &env,
        &app,
        table,
        p.opt("out").map(str::to_owned),
        &body,
    )
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    rt.taken.insert("status".into());
    let mut command = Command::new("status")
        .description("What stops an app from selling: one row per setup check");
    runtime::add_globals(&mut command);
    command.options.push(OptionDef::value(
        "--app <app_id>",
        "application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps use`, then the first app of the key",
    ));
    command = command.after_help(
        "\nIt sends one read request. Each check is ok, warning or missing. Prices and store keys that are only\nincomplete are warnings.\nExit 0: no check is missing (warnings exit 0). Exit 9 with SETUP_INCOMPLETE: a check is missing, after the\noutput. Any other error code: the check did not run.\n--output json prints the body of the API as it is.\n\nExample:\n  purchasely status --app app_xxx --output table\n",
    );
    program.commands.push(command.action(status));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{app::testkit::runtime_with, json};

    const MISSING: &str = r#"{"setup_status":{"application_id":"app_1","ready":false,"checks":[{"id":"platforms","status":"ok","message":"iOS.","console_section":"settings","console_id":null},{"id":"products","status":"missing","message":"No product.","console_section":"products-plans","console_id":null}]}}"#;
    const WARNING: &str = r#"{"setup_status":{"application_id":"app_1","ready":true,"checks":[{"id":"prices","status":"warning","message":"Prices not loaded.","console_section":"products-plans","console_id":null}]}}"#;

    fn run(body: &str, table: bool) -> (Result<(), CliError>, Vec<String>) {
        let (rt, _, _, out) = runtime_with(&[("PWD", "/nonexistent-purchasely-dir")], None, vec![]);
        let result = report(
            &rt,
            "prod",
            "app_1",
            table,
            None,
            &json::parse(body).unwrap(),
        );
        let printed = out.borrow().clone();
        (result, printed)
    }

    #[test]
    fn exits_9_when_a_check_is_missing() {
        let (result, printed) = run(MISSING, true);
        let e = result.expect_err("a missing check fails");
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::PARTIAL, "SETUP_INCOMPLETE")
        );
        assert!(
            printed.concat().contains("No product."),
            "the table is printed first"
        );
    }

    #[test]
    fn exits_0_with_warnings_only() {
        let (result, printed) = run(WARNING, true);
        assert!(result.is_ok());
        assert!(printed.concat().contains("Prices not loaded."));
    }

    #[test]
    fn link_is_empty_for_an_unknown_section() {
        let body = json::parse(
            r#"{"setup_status":{"checks":[{"id":"a","status":"ok","message":"m","console_section":"settings","console_id":null},{"id":"b","status":"ok","message":"m","console_section":"nope","console_id":null},{"id":"c","status":"ok","message":"m","console_section":"settings","console_id":"x"}]}}"#,
        )
        .unwrap();
        let Value::Object(root) = table_rows("prod", "app_1", &body) else {
            panic!("rows are wrapped in an object")
        };
        let Some((_, Value::Array(rows))) = root.first() else {
            panic!("rows are a list")
        };
        let link = |i: usize| get(&rows[i], "link").cloned();
        assert_eq!(
            link(0),
            Some(Value::from(
                "https://console.purchasely.io/app_1/settings".to_owned()
            ))
        );
        assert_eq!(link(1), Some(Value::Null), "unknown section");
        assert_eq!(link(2), Some(Value::Null), "an id on a section without one");
    }

    #[test]
    fn a_body_without_checks_is_a_malformed_response() {
        let (result, printed) = run(r#"{"setup_status":{"ready":true}}"#, true);
        let e = result.expect_err("no checks array fails");
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::GENERIC, "MALFORMED_RESPONSE")
        );
        assert!(printed.is_empty(), "nothing is printed");
    }

    #[test]
    fn json_is_the_raw_body() {
        let (result, printed) = run(MISSING, false);
        assert_eq!(result.expect_err("still exit 9").exit, EXIT::PARTIAL);
        let printed = json::parse(&printed.concat()).unwrap();
        assert_eq!(printed, json::parse(MISSING).unwrap());
    }

    #[test]
    fn dry_run_is_refused_and_sends_nothing() {
        let (mut rt, _, reqs, _) = runtime_with(&[], None, vec![]);
        let mut root = Command::new("purchasely");
        register(&mut root, &mut rt);
        let argv: Vec<String> = ["status", "--app", "app_1", "--dry-run"]
            .map(str::to_owned)
            .to_vec();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let leaf = root.find(&p.command).unwrap();
        let e = (leaf.action.as_ref().unwrap().0)(&p, &mut rt).unwrap_err();
        assert_eq!(e.exit, 2);
        assert!(reqs.borrow().is_empty());
    }

    #[test]
    fn the_full_link_of_a_missing_check_is_printed_at_width_80() {
        let (mut rt, _, _, out) =
            runtime_with(&[("PWD", "/nonexistent-purchasely-dir")], None, vec![]);
        rt.d.columns = Some(80);
        let _ = report(
            &rt,
            "prod",
            "app_1",
            true,
            None,
            &json::parse(MISSING).unwrap(),
        );
        assert!(
            out.borrow()
                .concat()
                .contains("https://console.purchasely.io/app_1/products-plans"),
        );
    }
}
