//! `apps use`: the default app of an env. And the first app of a key, for a read with no app.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        config,
        errors::{CliError, EXIT, usage},
        http::HttpRequest,
        json::Value,
        output::{self, EmitOptions},
        runtime::{self, Runtime},
    },
    management::{
        exec::{self, Globals},
        request, spec,
    },
};
use std::collections::BTreeMap;

fn applications(action: &str) -> Result<spec::Command, CliError> {
    spec::derive_commands(&spec::embedded_spec().1)
        .into_iter()
        .find(|c| c.resource == "applications" && c.action == action)
        .ok_or_else(|| {
            usage(format!(
                "applications {action} is missing from the API spec"
            ))
        })
}

/// One read of the applications of the key. `Some(body)` when the answer is a success.
fn read(
    rt: &Runtime,
    p: &Parsed,
    action: &str,
    values: BTreeMap<String, Value>,
) -> Result<Value, CliError> {
    let ctx = exec::context(rt, &Globals::from(p))?;
    let built = request::build_request(&applications(action)?, &values, &ctx.env, None, None)?;
    let response = exec::read_request(
        rt,
        &ctx,
        &HttpRequest {
            method: "GET".into(),
            url: built.url,
            path_template: built.op.path,
            body: None,
            write: Some(false),
            refuse_redirect: false,
            rate_limited: None,
        },
    )?;
    if !(200..300).contains(&response.status) {
        return Err(exec::response_error(
            response.status,
            &response.headers,
            &response.text,
        ));
    }
    Ok(crate::core::json::parse(&response.text).unwrap_or(Value::Null))
}

/// The first app of the key (level 5 of the app order). `None` when the key has no app.
pub fn first_app(rt: &Runtime, p: &Parsed) -> Result<Option<String>, CliError> {
    let values = BTreeMap::from([
        (
            "fields".into(),
            Value::Array(vec![Value::from("id".to_owned())]),
        ),
        ("per_page".into(), Value::Number(1.0)),
    ]);
    let body = read(rt, p, "list", values)?;
    Ok(match &body {
        Value::Object(items) => items
            .iter()
            .find(|(k, _)| k == "mobile_applications")
            .and_then(|(_, v)| match v {
                Value::Array(apps) => apps.first(),
                _ => None,
            })
            .and_then(|app| crate::core::app::member(app, "id")),
        _ => None,
    })
}

fn use_app(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let env = rt.env(p.opt("env"))?;
    let saved = if p.flag("clear") {
        None
    } else {
        let id = p
            .arguments
            .first()
            .ok_or_else(|| usage("apps use needs an app id, or --clear."))?;
        // One read proves that the key sees the app before it is saved.
        read(
            rt,
            p,
            "get",
            BTreeMap::from([("application_id".into(), Value::from(id.clone()))]),
        )?;
        Some(id.as_str())
    };
    config::set_default_app(&rt.d.config_dir, &env, saved).map_err(|e| {
        CliError::new(
            EXIT::GENERIC,
            "INTERNAL_ERROR",
            vec![format!("config.json: {e}")],
        )
    })?;
    let value = Value::Object(vec![
        ("env".into(), Value::from(env)),
        (
            "default_app".into(),
            saved.map_or(Value::Null, |id| Value::from(id.to_owned())),
        ),
    ]);
    output::emit(&rt.d, &value, &EmitOptions::default())
}

pub fn register(program: &mut Command, _rt: &mut Runtime) {
    let mut leaf = Command::new("use")
        .description("Save the default app of an env, used by every read without --app")
        .argument(Argument::optional("[app_id]", "application public id"))
        .option(OptionDef::boolean(
            "--clear",
            "remove the saved default app of this env",
        ));
    runtime::add_globals(&mut leaf);
    leaf = leaf.after_help(
        "\nOrder of the app of a command: --app, PURCHASELY_APP, .purchasely.json ({\"app\": \"app_xxx\"}, in the current\nor a parent folder), this saved default, then, for a read only, the first app of the key.\nA write never uses the first app.\n\nExample:\n  purchasely apps use app_xxx --env prod\n",
    );
    runtime::group(program, "applications")
        .commands
        .push(leaf.action(use_app));
}
