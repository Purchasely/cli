//! `open`: the page of a Console section for the app, printed or opened in the browser.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        deps::{ExecError, ExecOpts, ExecResult},
        errors::{CliError, EXIT, usage},
        runtime::{self, Runtime},
    },
    management::request::encode_component,
};

/// Sections with a page, then the sections whose page has a detail route for one id.
const SECTIONS: [&str; 25] = [
    "ab-tests",
    "ai-library",
    "audiences",
    "audit-trails",
    "campaigns",
    "chat",
    "custom-events",
    "dashboards",
    "events",
    "experiments",
    "external-integrations",
    "flows",
    "issues",
    "one-time-purchases",
    "placements",
    "products-plans",
    "quizzes",
    "retention-messages",
    "screens",
    "segments",
    "settings",
    "subscriptions",
    "user-attributes",
    "users",
    "webhooks",
];
const WITH_ID: [&str; 16] = [
    "ab-tests",
    "audiences",
    "audit-trails",
    "campaigns",
    "custom-events",
    "events",
    "experiments",
    "external-integrations",
    "one-time-purchases",
    "placements",
    "products-plans",
    "quizzes",
    "segments",
    "subscriptions",
    "user-attributes",
    "users",
];

/// The address of a section for an app. `host` has no trailing slash.
pub fn page_url(
    host: &str,
    app: &str,
    section: &str,
    id: Option<&str>,
) -> Result<String, CliError> {
    let route = match section {
        "products" => "products-plans",
        "dashboard" => "dashboards/overview",
        "pulse" => "chat",
        other if SECTIONS.contains(&other) => other,
        other => {
            return Err(usage(format!(
                "Unknown section \"{other}\". Sections: {}.",
                SECTIONS.join(", ")
            )));
        }
    };
    let mut url = format!("{host}/{}/{route}", encode_component(app));
    if let Some(id) = id {
        if !WITH_ID.contains(&route) {
            return Err(usage(format!(
                "The section {section} has no page for one id."
            )));
        }
        url.push_str(&format!("/{}", encode_component(id)));
    }
    Ok(url)
}

fn host(env: &str) -> &'static str {
    if env == "staging" {
        "https://console-staging.purchasely.io"
    } else {
        "https://console.purchasely.io"
    }
}

fn open(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let section = p
        .arguments
        .first()
        .ok_or_else(|| usage("open needs a section, for example: open products."))?;
    let env = rt.env(p.opt("env"))?;
    let app = super::dashboard::resolve(rt, p)?.ok_or_else(|| {
        CliError::new(
            EXIT::NOT_FOUND,
            "NOT_FOUND",
            vec!["No application found for this key.".into()],
        )
    })?;
    let url = page_url(
        host(&env),
        &app,
        section,
        p.arguments.get(1).map(String::as_str),
    )?;
    // A dry run opens nothing: it shows the address, like --print.
    if p.flag("print") || p.flag("dry-run") {
        rt.d.host.stdout(&format!("{url}\n"));
        return Ok(());
    }
    let program = if rt.d.platform == "darwin" {
        "open"
    } else {
        "xdg-open"
    };
    let result = rt.d.host.exec(
        program,
        &[url],
        ExecOpts {
            timeout_ms: 10_000,
            ..ExecOpts::default()
        },
    );
    opened(program, result)
}

/// An exec that fails, ends with a code other than 0 or times out did not open the page.
fn opened(program: &str, result: Result<ExecResult, ExecError>) -> Result<(), CliError> {
    match result {
        Ok(r) if r.code == 0 && !r.timed_out => Ok(()),
        Ok(r) => Err(CliError::new(
            EXIT::GENERIC,
            "OPEN_FAILED",
            vec![format!(
                "{program} did not open the page ({}). Use --print and open the address yourself.",
                if r.timed_out {
                    "timeout".to_owned()
                } else {
                    format!("exit {}", r.code)
                }
            )],
        )),
        Err(_) => Err(usage(format!(
            "{program} is not available. Use --print and open the address yourself."
        ))),
    }
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    let mut c = Command::new("open")
        .description("Open a Console page of an app in the browser")
        .argument(Argument::required(
            "<section>",
            "products, placements, dashboard, pulse, ...",
        ))
        .argument(Argument::optional(
            "[id]",
            "the id of one item, for a section with a detail page",
        ));
    runtime::add_globals(&mut c);
    c.options.push(OptionDef::value(
        "--app <app_id>",
        "application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps use`, then the first app of the key",
    ));
    c.options.push(OptionDef::boolean(
        "--print",
        "print the address, open nothing",
    ));
    c = c.after_help(format!(
        "\nSections: {}.\nAliases: products (products-plans), dashboard (dashboards/overview), pulse (chat).\n`open products prod_xxx` opens the page of one product.\n\nExample:\n  {} open placements --print\n",
        SECTIONS.join(", "),
        rt.d.name
    ));
    program.commands.push(c.action(open));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_url_uses_products_plans_route() {
        let url = page_url(
            "https://console.purchasely.io",
            "app_1",
            "products",
            Some("prod_1"),
        );
        assert_eq!(
            url.unwrap(),
            "https://console.purchasely.io/app_1/products-plans/prod_1"
        );
        assert_eq!(
            page_url("https://h", "app_1", "dashboard", None).unwrap(),
            "https://h/app_1/dashboards/overview"
        );
        assert_eq!(
            page_url("https://h", "app_1", "pulse", None).unwrap(),
            "https://h/app_1/chat"
        );
    }

    #[test]
    fn sections_match_the_console_routes() {
        assert_eq!(
            page_url("https://h", "app_1", "events", Some("evt_1")).unwrap(),
            "https://h/app_1/events/evt_1"
        );
        assert_eq!(
            page_url("https://h", "app_1", "ai-insight", None)
                .unwrap_err()
                .exit,
            EXIT::USAGE
        );
    }

    #[test]
    fn id_is_one_encoded_segment() {
        let url = page_url("https://h", "app_1", "placements", Some("a/b c?d"));
        assert_eq!(url.unwrap(), "https://h/app_1/placements/a%2Fb%20c%3Fd");
        let refused = page_url("https://h", "app_1", "chat", Some("x"));
        assert_eq!(refused.unwrap_err().exit, EXIT::USAGE);
        assert_eq!(
            page_url("https://h", "app_1", "nope", None)
                .unwrap_err()
                .exit,
            EXIT::USAGE
        );
    }

    #[test]
    fn dry_run_prints_the_address_and_opens_nothing() {
        let (mut rt, _, out) = crate::core::app::testkit::runtime(&[], None);
        let mut p = Parsed {
            arguments: vec!["placements".into()],
            ..Default::default()
        };
        p.options.insert("app".into(), vec!["app_1".into()]);
        p.options.insert("dry-run".into(), vec!["true".into()]);
        open(&p, &mut rt).unwrap();
        assert_eq!(
            out.borrow().join(""),
            "https://console.purchasely.io/app_1/placements\n"
        );
    }

    #[test]
    fn a_failed_open_is_an_error() {
        let ok = ExecResult::default();
        assert!(opened("open", Ok(ok.clone())).is_ok());
        let failed = ExecResult {
            code: 1,
            ..ok.clone()
        };
        let err = opened("xdg-open", Ok(failed)).unwrap_err();
        assert_eq!(err.exit, EXIT::GENERIC);
        assert!(err.messages[0].contains("exit 1"), "{:?}", err.messages);
        let timed_out = ExecResult {
            timed_out: true,
            ..ok
        };
        assert!(opened("open", Ok(timed_out)).unwrap_err().messages[0].contains("timeout"));
        assert_eq!(
            opened("open", Err(ExecError::default())).unwrap_err().exit,
            EXIT::USAGE
        );
    }
}
