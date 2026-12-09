//! `screens restore`: write an earlier version of a screen as its draft. The CLI asks for the four
//! metadata fields only, so the screen JSON stays out of the answer. There are two modes:
//! - no `--version`: POST `restore_previous`. The server picks the most recent published version that
//!   differs from the live one.
//! - `--version <id>`: POST `screen_versions/{id}/restore`. The caller names the version. The server looks
//!   it up among all versions of that screen, drafts included.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        app,
        errors::{CliError, usage},
        runtime::{self, Runtime},
    },
    management::{
        exec,
        request::{Built, base_url, encode_component},
        spec::Op,
    },
};

const SCOPE: &str = "experiences.screens:restore";

pub fn register(program: &mut Command, rt: &mut Runtime) {
    rt.taken.insert("screens restore".into());
    rt.search_index.push(runtime::SearchEntry {
        command: format!("{} screens restore pres_xxx --app app_xxx --env staging --dry-run", rt.d.name),
        resource: "screens".into(),
        action: "restore".into(),
        summary: "Restore the previous screen version as its draft, without a version ID (the previous published version)".into(),
        description: "Restore a previous version of a screen. The result is a draft: the published screen does not change".into(),
        method: "POST".into(),
        path: "/management/v1/applications/{application_id}/screens/{screen_id}/screen_versions/restore_previous".into(),
        scope: SCOPE.into(),
    });
    let mut c = Command::new("restore")
        .description("Restore an earlier version of a screen as its draft")
        .argument(Argument::required("<screen_id>", "screen public id"));
    runtime::add_globals(&mut c);
    c.options.extend([
        OptionDef::value(
            "--app <app_id>",
            "application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps use`",
        ),
        OptionDef::value(
            "--version <id>",
            "screen version public id. Without it: the most recent published version that differs from the live one",
        ),
        OptionDef::value(
            "--plan <file>",
            "record the write in this plan file, send nothing. A person reads it, then runs `apply <file>`",
        ),
    ]);
    c = c.after_help(format!(
        "\nThe result is a draft: the published screen does not change. Run `screens publish` to publish the draft.\nRequired scope: experiences.screens:restore.\nA write needs --env prod or --env staging, also with --dry-run. --app is required.\n\nExample:\n  {} screens restore pres_xxx --app app_xxx --env staging --dry-run",
        rt.d.name
    ));
    c = c.action(restore);
    runtime::group(program, "screens").commands.push(c);
}

/// The server sends only these fields, so an edit-scoped key never gets the screen JSON.
const PROJECTION: &str = "fields[]=id&fields[]=name&fields[]=vendor_id&fields[]=status";

fn restore(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let screen = p
        .arguments
        .first()
        .ok_or_else(|| usage("missing screen id"))?;
    let env = rt.env(p.opt("env"))?;
    // A write never uses the first app of the key: the app must be named.
    let resolved = app::saved_app(&rt.d.env, &rt.cfg, p.opt("app"), &env)
        .ok_or_else(|| usage("--app is required for screens restore."))?;
    if resolved.source != "flag" {
        rt.d.host
            .stderr(&format!("app={} source={}\n", resolved.id, resolved.source));
    }
    let (template, tail) = match p.opt("version") {
        Some(id) => (
            "/management/v1/applications/{application_id}/screens/{screen_id}/screen_versions/{id}/restore",
            format!("{}/restore", encode_component(id)),
        ),
        None => (
            "/management/v1/applications/{application_id}/screens/{screen_id}/screen_versions/restore_previous",
            "restore_previous".to_owned(),
        ),
    };
    let url = format!(
        "applications/{}/screens/{}/screen_versions/{tail}?{PROJECTION}",
        encode_component(&resolved.id),
        encode_component(screen)
    );
    let op = Op {
        method: "POST".into(),
        path: template.into(),
        tag: String::new(),
        summary: String::new(),
        description: String::new(),
        scope: SCOPE.into(),
        params: vec![],
        body: None,
        confirm: None,
        app: true,
    };
    let build = move |env: &str, _: Option<&str>| {
        Ok(Built {
            op: op.clone(),
            url: format!("{}/management/v1/{url}", base_url(env)),
            body: None,
        })
    };
    exec::execute(
        rt,
        p,
        build,
        "screens-restore",
        false,
        exec::Meta::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::app::testkit::{Answer, Log, Requests, runtime_with},
        management::request::base_url,
    };

    const PROJECTION: &str = "fields[]=id&fields[]=name&fields[]=vendor_id&fields[]=status";
    const DRAFT: Answer = (
        "/restore",
        200,
        r#"{"screen":{"id":"pres_1","name":"Home","vendor_id":"home","status":"draft"}}"#,
    );

    fn run_restore(args: &[&str], answers: Vec<Answer>) -> (Result<(), CliError>, Requests, Log) {
        let (mut rt, _, reqs, out) = runtime_with(&[], None, answers);
        let mut root = Command::new("purchasely");
        register(&mut root, &mut rt);
        let argv: Vec<String> = ["screens", "restore"]
            .into_iter()
            .chain(args.iter().copied())
            .map(str::to_owned)
            .collect();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let leaf = root.find(&p.command).unwrap();
        let result = (leaf.action.as_ref().unwrap().0)(&p, &mut rt);
        (result, reqs, out)
    }

    fn screen_versions(tail: &str) -> String {
        format!(
            "{}/management/v1/applications/app_1/screens/pres_1/screen_versions/{tail}?{PROJECTION}",
            base_url("staging")
        )
    }

    #[test]
    fn search_entry_carries_the_post_and_the_scope() {
        let (mut rt, ..) = runtime_with(&[], None, vec![]);
        register(&mut Command::new("purchasely"), &mut rt);
        let e = &rt.search_index[0];
        assert_eq!(
            (e.method.as_str(), e.scope.as_str()),
            ("POST", "experiences.screens:restore")
        );
        assert!(e.path.ends_with("/screen_versions/restore_previous"));
    }

    #[test]
    fn no_version_posts_restore_previous_with_the_projection() {
        let (result, reqs, _) = run_restore(
            &["pres_1", "--app", "app_1", "--env", "staging"],
            vec![DRAFT],
        );
        result.unwrap();
        let reqs = reqs.borrow();
        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].method, "POST");
        assert_eq!(reqs[0].url, screen_versions("restore_previous"));
    }

    #[test]
    fn version_posts_the_screen_scoped_restore_with_the_projection() {
        let (result, reqs, _) = run_restore(
            &[
                "pres_1",
                "--app",
                "app_1",
                "--env",
                "staging",
                "--version",
                "psv_9",
            ],
            vec![DRAFT],
        );
        result.unwrap();
        let reqs = reqs.borrow();
        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].method, "POST");
        assert_eq!(reqs[0].url, screen_versions("psv_9/restore"));
    }

    /// The fake answers like an edit-scoped key that sent no projection: it adds the screen JSON.
    #[test]
    fn emitted_json_has_no_screen_json() {
        let (result, reqs, out) = run_restore(
            &["pres_1", "--app", "app_1", "--env", "staging"],
            vec![
                (
                    "fields[]=status",
                    200,
                    r#"{"screen":{"id":"pres_1","status":"draft"}}"#,
                ),
                (
                    "/restore_previous",
                    200,
                    r#"{"screen":{"id":"pres_1","content":{"a":1},"draft_content":{"a":2}}}"#,
                ),
            ],
        );
        result.unwrap();
        assert!(reqs.borrow()[0].url.ends_with(PROJECTION));
        let printed = out.borrow().join("");
        assert!(!printed.contains("content"), "{printed}");
    }

    #[test]
    fn server_error_code_passes_through() {
        let (result, _, _) = run_restore(
            &["pres_1", "--app", "app_1", "--env", "staging"],
            vec![(
                "/restore_previous",
                422,
                r#"{"error":{"code":"NO_PREVIOUS_VERSION","messages":["No earlier version differs from the live one."]}}"#,
            )],
        );
        let e = result.unwrap_err();
        assert_eq!(e.code, "NO_PREVIOUS_VERSION");
        assert_eq!(
            e.messages,
            vec!["No earlier version differs from the live one."]
        );
    }

    #[test]
    fn dry_run_sends_nothing() {
        let (result, reqs, out) = run_restore(
            &["pres_1", "--app", "app_1", "--env", "staging", "--dry-run"],
            vec![DRAFT],
        );
        result.unwrap();
        assert!(reqs.borrow().is_empty());
        let printed = out.borrow().join("");
        assert!(
            printed.contains(&screen_versions("restore_previous")),
            "{printed}"
        );
    }
}
