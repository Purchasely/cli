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

pub(crate) fn generated(resource: &str, action: &str) -> Result<spec::Command, CliError> {
    spec::derive_commands(&spec::embedded_spec().1)
        .into_iter()
        .find(|c| c.resource == resource && c.action == action)
        .ok_or_else(|| usage(format!("{resource} {action} is missing from the API spec")))
}

/// One Management read: the body of a 2xx answer, the error of any other.
pub(crate) fn read(
    rt: &Runtime,
    p: &Parsed,
    resource: &str,
    action: &str,
    values: BTreeMap<String, Value>,
) -> Result<Value, CliError> {
    let ctx = exec::context(rt, &Globals::from(p))?;
    let built =
        request::build_request(&generated(resource, action)?, &values, &ctx.env, None, None)?;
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
    let body = read(rt, p, "applications", "list", values)?;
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
    let dry_run = p.flag("dry-run");
    let saved = if p.flag("clear") {
        None
    } else {
        let id = p
            .arguments
            .first()
            .ok_or_else(|| usage("apps use needs an app id, or --clear."))?;
        // One read proves that the key sees the app before it is saved. A dry run sends nothing.
        if !dry_run {
            read(
                rt,
                p,
                "applications",
                "get",
                BTreeMap::from([("application_id".into(), Value::from(id.clone()))]),
            )?;
        }
        Some(id.as_str())
    };
    if !dry_run {
        config::set_default_app(&rt.d.config_dir, &env, saved).map_err(|e| {
            CliError::new(
                EXIT::GENERIC,
                "INTERNAL_ERROR",
                vec![format!("config.json: {e}")],
            )
        })?;
    }
    let mut fields = vec![
        ("env".into(), Value::from(env.clone())),
        (
            "default_app".into(),
            saved.map_or(Value::Null, |id| Value::from(id.to_owned())),
        ),
    ];
    if dry_run {
        fields.push(("dry_run".into(), Value::Bool(true)));
    }
    output::emit(
        &rt.d,
        &Value::Object(fields),
        &EmitOptions {
            table: output::wants_table(&rt.d, p.opt("output"), p.opt("out")),
            out: p.opt("out").map(str::to_owned),
            env,
            name: "apps".into(),
            width: rt.d.columns.unwrap_or(120) as usize,
            ..EmitOptions::default()
        },
    )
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

#[cfg(test)]
mod tests {
    use crate::core::app::testkit::runtime;

    fn parsed(arguments: &[&str], options: &[(&str, &str)]) -> crate::cli::Parsed {
        let mut p = crate::cli::Parsed {
            arguments: arguments.iter().map(|a| (*a).to_owned()).collect(),
            ..Default::default()
        };
        for (k, v) in options {
            p.options.insert((*k).into(), vec![(*v).into()]);
        }
        p
    }

    #[test]
    fn use_dry_run_sends_nothing_and_keeps_the_saved_app() {
        let saved = r#"{"default_app":{"prod":"app_saved"}}"#;
        for p in [
            parsed(&["app_1"], &[("dry-run", "true")]),
            parsed(&[], &[("clear", "true"), ("dry-run", "true")]),
        ] {
            let (mut rt, urls, _) = runtime(&[], Some(saved));
            super::use_app(&p, &mut rt).unwrap();
            assert!(urls.borrow().is_empty());
            let config = std::fs::read_to_string(rt.d.config_dir.join("config.json")).unwrap();
            assert!(config.contains("app_saved"), "{config}");
        }
    }

    #[test]
    fn use_writes_to_out() {
        let (mut rt, _, out) = runtime(&[], Some(r#"{"default_app":{"prod":"app_saved"}}"#));
        let file = rt.d.config_dir.join("result.json");
        let p = parsed(&[], &[("clear", "true"), ("out", file.to_str().unwrap())]);
        super::use_app(&p, &mut rt).unwrap();
        assert!(
            std::fs::read_to_string(&file)
                .unwrap()
                .contains("default_app")
        );
        assert!(out.borrow().iter().all(|s| !s.contains("default_app")));
    }

    #[cfg(unix)]
    #[test]
    fn apps_use_keeps_a_symlinked_config() {
        let (mut rt, _, _) = crate::core::app::testkit::runtime(&[], Some("{}"));
        let target = rt.d.config_dir.join("dotfiles-config.json");
        let link = crate::core::config::config_path(&rt.d.config_dir);
        std::fs::rename(&link, &target).unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let mut p = crate::cli::Parsed::default();
        p.arguments.push("app_linked".into());
        p.options.insert("env".into(), vec!["prod".into()]);
        super::use_app(&p, &mut rt).unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            std::fs::read_to_string(&target)
                .unwrap()
                .contains("app_linked")
        );
    }

    #[cfg(unix)]
    #[test]
    fn apps_use_leaves_the_mode_of_the_target_dir() {
        use std::os::unix::fs::PermissionsExt;
        let (mut rt, _, _) = crate::core::app::testkit::runtime(&[], Some("{}"));
        let shared = rt.d.config_dir.join("shared");
        std::fs::create_dir_all(&shared).unwrap();
        std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o755)).unwrap();
        let target = shared.join("config.json");
        let link = crate::core::config::config_path(&rt.d.config_dir);
        std::fs::rename(&link, &target).unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let mut p = crate::cli::Parsed::default();
        p.arguments.push("app_shared".into());
        p.options.insert("env".into(), vec!["prod".into()]);
        super::use_app(&p, &mut rt).unwrap();
        let mode = std::fs::metadata(&shared).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            std::fs::read_to_string(&target)
                .unwrap()
                .contains("app_shared")
        );
    }
}
