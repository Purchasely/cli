//! Adds generated API operations to the runtime command tree.

use super::{
    exec, help, naming, request,
    spec::{self, Command as Generated, Param},
};
use crate::{
    cli::{Command, OptionDef, Parsed},
    core::{
        app,
        errors::CliError,
        json::Value,
        runtime::{Runtime, add_globals},
    },
};
use std::collections::BTreeMap;

pub fn register(program: &mut Command, runtime: &mut Runtime) {
    let (_, ops) = spec::embedded_spec();
    for generated in spec::derive_commands(&ops) {
        let op = generated.app_op.as_ref().or(generated.global_op.as_ref());
        if let Some(op) = op {
            runtime
                .search_index
                .push(crate::core::runtime::SearchEntry {
                    command: help::usage_string(&generated, &runtime.d.name),
                    resource: generated.resource.clone(),
                    action: generated.action.clone(),
                    summary: help::plain(&generated.summary),
                    description: op.description.clone(),
                    method: op.method.clone(),
                    path: op.path.clone(),
                    scope: op.scope.clone(),
                });
        }
        if runtime
            .taken
            .contains(&format!("{} {}", generated.resource, generated.action))
        {
            continue;
        }
        let name = runtime.d.name.clone();
        let group = crate::core::runtime::group(program, &generated.resource);
        add_leaf(group, &generated, &name);
        // The old resource of 0.4.0 scripts: it runs, and no help, reference, search or completion shows it.
        if let Some(alias) = &generated.legacy {
            let group = find_or_create_hidden_group(program, alias);
            add_leaf(group, &generated, &name);
        }
    }
}

fn find_or_create_hidden_group<'a>(program: &'a mut Command, name: &str) -> &'a mut Command {
    if let Some(index) = program.commands.iter().position(|c| c.name == name) {
        return &mut program.commands[index];
    }
    program.commands.push(
        Command::new(name)
            .description(format!("Management API: {name}"))
            .hide(),
    );
    program.commands.last_mut().expect("group was appended")
}

/// TS `leafOf`: the globals, the operation options, `--plan` for a write, the help text and the action.
fn add_leaf(group: &mut Command, generated: &Generated, name: &str) {
    let mut leaf = Command::new(&generated.action).description(help::plain(&generated.summary));
    add_globals(&mut leaf);
    add_operation_options(&mut leaf, generated);
    if ops(generated).any(|op| op.method != "GET") {
        leaf = leaf.option(OptionDef::value("--plan <file>", PLAN_HELP));
    }
    leaf = leaf.after_help(help::help_text(generated, name));
    let generated = generated.clone();
    leaf = leaf.action(move |p, rt| run_op(rt, &generated, p));
    group.commands.push(leaf);
}

pub const PLAN_HELP: &str =
    "record the write in this plan file, send nothing. A person reads it, then runs `apply <file>`";

fn ops(generated: &Generated) -> impl Iterator<Item = &spec::Op> {
    generated.app_op.iter().chain(generated.global_op.iter())
}

/// TS `addOperationOptions`: `--app`, the parameters, `--data` and `--confirm-token`.
pub fn add_operation_options(leaf: &mut Command, generated: &Generated) {
    let has_app = generated.app_op.is_some();
    let has_global = generated.global_op.is_some();
    let suffix = if has_app && !has_global {
        " (required)"
    } else if has_app {
        " (optional: omit for the saved or first app)"
    } else {
        ""
    };
    leaf.options.push(OptionDef::value(
        "--app <app_id>",
        format!("application public id{suffix}"),
    ));
    let in_op = |op: &Option<spec::Op>, name: &str| {
        op.as_ref()
            .is_some_and(|op| op.params.iter().any(|p| p.name == name))
    };
    for option in &generated.options {
        let param =
            find_param(generated, &option.name).expect("generated option has source parameter");
        let in_app = in_op(&generated.app_op, &option.name);
        let in_global = in_op(&generated.global_op, &option.name);
        let where_text = if has_app && has_global && !(in_app && in_global) {
            if in_app {
                ", only with --app"
            } else {
                ", only without --app"
            }
        } else {
            ""
        };
        let array = param.schema.kind.as_deref() == Some("array");
        let boolean = param.schema.kind.as_deref() == Some("boolean");
        let mut parts = Vec::new();
        if let Some(description) = param.description.as_deref().filter(|d| !d.is_empty()) {
            // TS `replace(/\s+/g, " ")`: each run of blanks becomes one space.
            let mut collapsed = String::new();
            for ch in description.chars() {
                if !ch.is_whitespace() {
                    collapsed.push(ch);
                } else if !collapsed.ends_with(' ') {
                    collapsed.push(' ');
                }
            }
            parts.push(help::plain(&collapsed));
        }
        parts.push(format!(
            "[{}{}{}]",
            help::type_label(&param.schema),
            if param.required { ", required" } else { "" },
            where_text
        ));
        if array {
            parts.push("comma separated or repeated".into());
        }
        let flags = if boolean {
            format!("--{}", option.flag)
        } else {
            format!(
                "--{} <{}>",
                option.flag,
                if array { "a,b" } else { "value" }
            )
        };
        let mut definition = if boolean {
            OptionDef::boolean(flags, parts.join(" "))
        } else {
            OptionDef::value(flags, parts.join(" "))
        };
        if array {
            definition = definition.repeat();
        }
        leaf.options.push(definition);
    }
    if ops(generated).any(|op| op.body.is_some()) {
        leaf.options.push(OptionDef::value(
            "--data <json>",
            "request body: JSON, @file.json or - for stdin",
        ));
    }
    if ops(generated).any(|op| op.confirm.is_some()) {
        leaf.options.push(OptionDef::value(
            "--confirm-token <token>",
            "token from a CONFIRMATION_REQUIRED response",
        ));
    }
}

fn find_param<'a>(command: &'a Generated, name: &str) -> Option<&'a Param> {
    ops(command)
        .flat_map(|op| op.params.iter())
        .find(|p| p.name == name)
}

/// TS `runOp`: the values of the options, the body, then one Management request.
fn run_op(rt: &mut Runtime, c: &Generated, p: &Parsed) -> Result<(), CliError> {
    let mut values = BTreeMap::new();
    let mut unresolved = false;
    if let Some(app) = p.opt("app") {
        values.insert("application_id".to_owned(), Value::from(app.to_owned()));
    } else if let Some(op) = &c.app_op {
        let env = rt.env(p.opt("env"))?;
        let mode = if op.method != "GET" {
            app::Mode::Write
        } else if p.flag("dry-run") {
            app::Mode::DryRun
        } else {
            app::Mode::Read
        };
        let found = app::resolve_app(&rt.d.env, &rt.cfg, None, &env, mode, || {
            crate::commands::apps::first_app(rt, p)
        })?;
        match found {
            Some(app) => {
                rt.d.host
                    .stderr(&format!("app={} source={}\n", app.id, app.source));
                values.insert("application_id".to_owned(), Value::from(app.id));
            }
            // A dry run names an app-only target `{application_id}`; a dual-form one shows the global request.
            None if mode == app::Mode::DryRun && c.global_op.is_none() => {
                unresolved = true;
                values.insert(
                    "application_id".to_owned(),
                    Value::from("{application_id}".to_owned()),
                );
            }
            None => {}
        }
    }
    for option in &c.options {
        // Only a flag given on the command line: the parser fills an absent boolean with false, commander does not.
        if let Some(raw) = p
            .options
            .get(&option.flag)
            .filter(|_| p.option_sources.contains_key(&option.flag))
        {
            let param = find_param(c, &option.name).expect("generated option has source parameter");
            values.insert(option.name.clone(), request::parse_value(param, raw)?);
        }
    }
    let data = match p.opt("data") {
        Some(raw) => Some(request::read_data(
            raw,
            &if raw == "-" {
                rt.d.host.read_stdin()
            } else {
                String::new()
            },
        )?),
        None => None,
    };
    let columns = values.get("fields").and_then(|v| match v {
        Value::Array(items) => Some(items.iter().filter_map(Value::as_str).collect()),
        _ => None,
    });
    let not_found = not_found(c, &values);
    let console = console_link(c, &values);
    let command = c.clone();
    let build = move |env: &str, token: Option<&str>| {
        let mut built = request::build_request(&command, &values, env, data.as_deref(), token)?;
        if unresolved {
            built.url = app::unresolved_target(&built.url);
        }
        Ok(built)
    };
    exec::execute(
        rt,
        p,
        build,
        &format!("{}-{}", c.resource, c.action),
        false,
        exec::Meta {
            columns,
            not_found,
            console,
        },
    )
}

/// The item of a show, create or update, when the app is known. A create takes its id from the response.
fn console_link(c: &Generated, values: &BTreeMap<String, Value>) -> Option<exec::ConsoleLink> {
    if !matches!(c.action.as_str(), "get" | "create" | "update") {
        return None;
    }
    let app = values.get("application_id").and_then(Value::as_str)?;
    let id = c
        .app_op
        .as_ref()?
        .params
        .iter()
        .rfind(|p| p.location == "path" && p.name != "application_id")
        .and_then(|p| values.get(&p.name))
        .and_then(Value::as_str)
        .filter(|_| c.action != "create");
    Some(exec::ConsoleLink {
        resource: c.resource.clone(),
        app,
        id,
    })
}

/// `placement "plc_1" not found in app app_1`, from the path ids of the request. None when the app is the only one.
fn not_found(c: &Generated, values: &BTreeMap<String, Value>) -> Option<String> {
    let app = values.get("application_id").and_then(Value::as_str);
    let op = if app.is_some() {
        &c.app_op
    } else {
        &c.global_op
    };
    let id = op
        .as_ref()?
        .params
        .iter()
        .rfind(|p| p.location == "path" && p.name != "application_id")?;
    let value = match values.get(&id.name) {
        Some(Value::String(s)) => String::from_utf16_lossy(s),
        Some(v) => crate::core::json::stringify(v, None).unwrap_or_default(),
        None => "undefined".into(),
    };
    Some(format!(
        "{} \"{value}\" not found{}",
        naming::singular(&c.resource),
        app.map(|a| format!(" in app {a}")).unwrap_or_default()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::testkit::runtime;

    fn command(resource: &str, action: &str) -> Generated {
        spec::derive_commands(&spec::embedded_spec().1)
            .into_iter()
            .find(|c| c.resource == resource && c.action == action)
            .unwrap()
    }
    fn parsed(flags: &[(&str, &str)]) -> Parsed {
        let mut p = Parsed::default();
        for (k, v) in flags {
            p.options.insert((*k).into(), vec![(*v).into()]);
        }
        p
    }

    use crate::core::app::testkit::runtime_with;

    /// The lines on stdout after a run of `resource action` with these flags and one fake answer.
    fn run_with_answer(
        resource: &str,
        action: &str,
        flags: &[(&str, &str)],
        answer: crate::core::app::testkit::Answer,
    ) -> String {
        let (mut rt, _, _, out) = runtime_with(
            &[("PWD", "/nonexistent-purchasely-dir")],
            None,
            vec![answer],
        );
        let mut p = parsed(flags);
        for (k, _) in flags {
            p.option_sources.insert((*k).into(), "cli");
        }
        run_op(&mut rt, &command(resource, action), &p).unwrap();
        out.borrow().concat()
    }

    #[test]
    fn show_prints_the_console_page_of_the_item() {
        let out = run_with_answer(
            "placements",
            "get",
            &[("app", "app_1"), ("id", "plc_1"), ("output", "table")],
            ("/placements/plc_1", 200, r#"{"id":"plc_1","name":"Home"}"#),
        );
        assert!(
            out.ends_with("Console: https://console.purchasely.io/app_1/placements/plc_1\n"),
            "{out}"
        );
    }

    #[test]
    fn create_prints_the_page_of_the_new_item_and_update_the_page_of_the_item() {
        let out = run_with_answer(
            "placements",
            "create",
            &[
                ("app", "app_1"),
                ("env", "staging"),
                ("output", "table"),
                ("data", r#"{"name":"Home"}"#),
            ],
            // The API wraps a created item.
            (
                "/placements",
                201,
                r#"{"placement":{"id":"plc_new","name":"Home"}}"#,
            ),
        );
        assert!(
            out.ends_with(
                "Console: https://console-staging.purchasely.io/app_1/placements/plc_new\n"
            ),
            "{out}"
        );
        let out = run_with_answer(
            "flows",
            "update",
            &[
                ("app", "app_1"),
                ("env", "prod"),
                ("id", "flow_1"),
                ("output", "table"),
                ("data", r#"{"name":"Home"}"#),
            ],
            ("/flows/flow_1", 200, r#"{"id":"flow_1","name":"Home"}"#),
        );
        // flows has a section page, and no page for one id.
        assert!(
            out.ends_with("Console: https://console.purchasely.io/app_1/flows\n"),
            "{out}"
        );
    }

    #[test]
    fn the_public_id_of_the_response_wins_over_an_alias_in_the_path() {
        let out = run_with_answer(
            "products",
            "update",
            &[
                ("app", "app_1"),
                ("env", "prod"),
                ("id", "premium"),
                ("output", "table"),
                ("data", r#"{"name":"Premium"}"#),
            ],
            (
                "/products/premium",
                200,
                r#"{"product":{"id":"prod_1","name":"Premium"},"meta":{}}"#,
            ),
        );
        assert!(
            out.ends_with("Console: https://console.purchasely.io/app_1/products-plans/prod_1\n"),
            "{out}"
        );
    }

    #[test]
    fn a_dry_run_or_a_plan_prints_no_line() {
        let plan =
            std::env::temp_dir().join(format!("console-link-plan-{}.json", std::process::id()));
        let plan = plan.to_string_lossy().into_owned();
        for extra in [("dry-run", "true"), ("plan", plan.as_str())] {
            let (mut rt, urls, _, out) =
                runtime_with(&[("PWD", "/nonexistent-purchasely-dir")], None, vec![]);
            let flags = [
                ("app", "app_1"),
                ("env", "prod"),
                ("output", "table"),
                extra,
                ("data", r#"{"name":"Home"}"#),
            ];
            let mut p = parsed(&flags);
            for (k, _) in flags {
                p.option_sources.insert(k.into(), "cli");
            }
            run_op(&mut rt, &command("placements", "create"), &p).unwrap();
            assert!(urls.borrow().is_empty(), "{extra:?}");
            let out = out.borrow().concat();
            assert!(!out.contains("Console:"), "{extra:?}: {out}");
        }
        let _ = std::fs::remove_file(&plan);
    }

    #[test]
    fn a_resource_with_no_console_section_prints_no_line() {
        let out = run_with_answer(
            "fonts",
            "get",
            &[("app", "app_1"), ("id", "font_1"), ("output", "table")],
            ("/fonts/font_1", 200, r#"{"id":"font_1","name":"Mono"}"#),
        );
        assert!(!out.contains("Console:"), "{out}");
    }

    #[test]
    fn json_output_has_no_console_line() {
        let out = run_with_answer(
            "placements",
            "get",
            &[("app", "app_1"), ("id", "plc_1"), ("output", "json")],
            ("/placements/plc_1", 200, r#"{"id":"plc_1","name":"Home"}"#),
        );
        assert!(!out.contains("Console:"), "{out}");
        assert_eq!(out, "{\n  \"id\": \"plc_1\",\n  \"name\": \"Home\"\n}\n");
    }

    #[test]
    fn no_known_app_gives_no_link() {
        // No generated show, create or update has a form without an app: a missing app stops earlier.
        let c = command("placements", "get");
        let mut values = BTreeMap::new();
        values.insert("id".to_owned(), Value::from("plc_1".to_owned()));
        assert!(console_link(&c, &values).is_none());
        values.insert("application_id".to_owned(), Value::from("app_1".to_owned()));
        assert_eq!(
            console_link(&c, &values).unwrap().id.as_deref(),
            Some("plc_1")
        );
    }

    #[test]
    fn dual_form_read_without_default_uses_first_app() {
        let (mut rt, urls, _) = runtime(&[("PWD", "/nonexistent-purchasely-dir")], None);
        run_op(&mut rt, &command("placements", "list"), &parsed(&[])).unwrap();
        let urls = urls.borrow();
        assert_eq!(urls.len(), 2, "{urls:?}");
        assert!(urls[0].contains("/applications?"), "{urls:?}");
        assert!(
            urls[1].contains("/applications/app_first/placements"),
            "{urls:?}"
        );
    }

    #[test]
    fn dual_form_dry_run_sends_no_request() {
        let (mut rt, urls, out) = runtime(&[("PWD", "/nonexistent-purchasely-dir")], None);
        run_op(
            &mut rt,
            &command("placements", "list"),
            &parsed(&[("dry-run", "true")]),
        )
        .unwrap();
        assert!(urls.borrow().is_empty());
        let out = out.borrow().concat();
        assert!(out.contains("/management/v1/placements"), "{out}");
        assert!(!out.contains("/applications/"), "{out}");
        let (mut rt, urls, out) = runtime(&[("PWD", "/nonexistent-purchasely-dir")], None);
        run_op(
            &mut rt,
            &command("applications", "get"),
            &parsed(&[("dry-run", "true")]),
        )
        .unwrap();
        assert!(urls.borrow().is_empty());
        assert!(
            out.borrow()
                .concat()
                .contains("/applications/{application_id}")
        );
    }

    #[test]
    fn saved_default_scopes_dual_form_command() {
        let (mut rt, urls, _) = runtime(
            &[("PWD", "/nonexistent-purchasely-dir")],
            Some(r#"{"default_app":{"prod":"app_saved"}}"#),
        );
        run_op(&mut rt, &command("placements", "list"), &parsed(&[])).unwrap();
        let urls = urls.borrow();
        assert_eq!(urls.len(), 1, "{urls:?}");
        assert!(
            urls[0].contains("/applications/app_saved/placements"),
            "{urls:?}"
        );
    }
}
