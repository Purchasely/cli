//! `placements preview`: what the SDK would get for a placement, without the screen JSON.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        demo,
        errors::{CliError, EXIT, usage},
        http::{self, HttpRequest},
        json::{self, Value},
        output::{self, EmitOptions},
        runtime::{self, Runtime},
    },
    management::{
        exec::{self, Globals},
        request::encode_component,
    },
};
use sha1::{Digest, Sha1};
use std::collections::BTreeMap;

/// The SDK version that the preview claims. Unverified against the paywall host rules: raise it with the SDK.
const SDK_VERSION: &str = "6.2.0";

fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

fn paywall_host(env: &str) -> &'static str {
    if env == "staging" {
        "https://paywall-staging.purchasely.io"
    } else {
        "https://paywall.purchasely.io"
    }
}

pub(super) fn sha1_hex(text: &str) -> String {
    Sha1::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The same identity on each run, so the A/B bucket does not move between previews.
pub fn identity(app: &str) -> String {
    sha1_hex(&format!("purchasely-cli-preview:{app}"))[..32].to_owned()
}

/// The URL and the headers of the SDK call. The Management key is not among them.
pub fn sdk_request(
    env: &str,
    sdk_key: &str,
    platform: &str,
    package_id: &str,
    placement: &str,
    anonymous_id: &str,
) -> (String, Vec<(String, String)>) {
    let url = format!(
        "{}/app/{}/presentations/for_placement/{}",
        paywall_host(env),
        sha1_hex(sdk_key),
        encode_component(placement)
    );
    let package = if platform == "ios" {
        "X-IOS-APP-PACKAGE-ID"
    } else {
        "X-ANDROID-APP-PACKAGE-ID"
    };
    let header = |k: &str, v: &str| (k.to_owned(), v.to_owned());
    let headers = vec![
        header("X-API-KEY", sdk_key),
        header("X-API-VERSION", "4"),
        header("X-SDK-VERSION", SDK_VERSION),
        header(package, package_id),
        header("X-IS-NO-FALLBACK-SUPPORTED", "true"),
        header("X-DEVICE-ID", anonymous_id),
        header("X-USER-ANONYMOUS-ID", anonymous_id),
    ];
    (url, headers)
}

/// `{id, vendor_id}` of an item of the presentation, from the keys `<name>_id` and `<name>_vendor_id`.
fn item(presentation: &Value, name: &str) -> Value {
    let pick = |suffix: &str| {
        get(presentation, &format!("{name}{suffix}"))
            .cloned()
            .unwrap_or(Value::Null)
    };
    Value::Object(vec![
        ("id".into(), pick("_id")),
        ("vendor_id".into(), pick("_vendor_id")),
    ])
}

/// The allowlist of what a preview shows. Never the screen JSON.
pub fn summarize(body: &Value) -> Value {
    let presentation = get(body, "presentation").filter(|v| matches!(v, Value::Object(_)));
    let Some(presentation) = presentation else {
        return Value::Object(vec![("result".into(), Value::from("none".to_owned()))]);
    };
    // The SDK order: a client paywall, then a deactivated placement, then the fallback.
    let flag = |k: &str, v: bool| matches!(get(presentation, k), Some(Value::Bool(b)) if *b == v);
    let result = if flag("is_client", true) {
        "client"
    } else if flag("has_paywall", false) {
        "none"
    } else if flag("is_fallback", true) {
        "fallback"
    } else {
        "served"
    };
    Value::Object(vec![
        ("result".into(), Value::from(result.to_owned())),
        (
            "screen".into(),
            Value::Object(vec![
                (
                    "id".into(),
                    get(presentation, "id").cloned().unwrap_or(Value::Null),
                ),
                (
                    "vendor_id".into(),
                    get(presentation, "vendor_id")
                        .cloned()
                        .unwrap_or(Value::Null),
                ),
            ]),
        ),
        ("ab_test".into(), item(presentation, "ab_test")),
        (
            "ab_test_variant".into(),
            item(presentation, "ab_test_variant"),
        ),
        ("campaign".into(), item(presentation, "campaign")),
        ("audience".into(), item(presentation, "audience")),
    ])
}

fn not_found(what: &str) -> CliError {
    CliError::new(EXIT::NOT_FOUND, "NOT_FOUND", vec![what.into()])
}

fn preview(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let placement = p
        .arguments
        .first()
        .ok_or_else(|| usage("placements preview needs a placement vendor id."))?;
    let platform = p.opt("platform").unwrap_or("android");
    if platform != "android" && platform != "ios" {
        return Err(usage("--platform must be android or ios."));
    }
    if demo::enabled(&rt.d) {
        return Err(usage(
            "placements preview needs a real key: it is not available in demo mode.",
        ));
    }
    let env = rt.env(p.opt("env"))?;
    let app = super::dashboard::resolve(rt, p)?
        .ok_or_else(|| not_found("No application found for this key."))?;
    let anonymous_id = p
        .opt("user-anonymous-id")
        .map(str::to_owned)
        .unwrap_or_else(|| identity(&app));
    if p.flag("dry-run") {
        let (url, mut headers) = sdk_request(
            &env,
            "<sdk_api_key>",
            platform,
            "<package_id>",
            placement,
            &anonymous_id,
        );
        headers.iter_mut().for_each(|(k, v)| {
            if k == "X-API-KEY" {
                *v = "<redacted>".into();
            }
        });
        let value = Value::Object(vec![
            ("method".into(), Value::from("POST".to_owned())),
            ("url".into(), Value::from(url)),
            (
                "headers".into(),
                Value::Object(
                    headers
                        .into_iter()
                        .map(|(k, v)| (k, Value::from(v)))
                        .collect(),
                ),
            ),
        ]);
        return output::emit(&rt.d, &value, &EmitOptions::default());
    }
    let by_app = |pairs: Vec<(&str, Value)>| {
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .chain([("application_id".to_owned(), Value::from(app.clone()))])
            .collect::<BTreeMap<_, _>>()
    };
    let fields =
        |names: &[&str]| Value::Array(names.iter().map(|n| Value::from((*n).to_owned())).collect());
    let application = super::apps::read(
        rt,
        p,
        "applications",
        "get",
        by_app(vec![("fields", fields(&["sdk_api_key"]))]),
    )?;
    let sdk_key = get(&application, "mobile_application")
        .and_then(|a| get(a, "sdk_api_key"))
        .and_then(Value::as_str)
        .ok_or_else(|| not_found("The app has no SDK key."))?;
    let platforms = super::apps::read(
        rt,
        p,
        "platforms",
        "list",
        by_app(vec![("fields", fields(&["store", "app_package_id"]))]),
    )?;
    let store = if platform == "ios" {
        "APPLE_APP_STORE"
    } else {
        "GOOGLE_PLAY_STORE"
    };
    let package_id = match get(&platforms, "platforms") {
        Some(Value::Array(items)) => items
            .iter()
            .find(|i| get(i, "store").and_then(Value::as_str).as_deref() == Some(store))
            .and_then(|i| get(i, "app_package_id"))
            .and_then(Value::as_str),
        _ => None,
    }
    .ok_or_else(|| {
        not_found(&format!(
            "The app has no {platform} platform with a package id."
        ))
    })?;
    let (url, headers) = sdk_request(
        &env,
        &sdk_key,
        platform,
        &package_id,
        placement,
        &anonymous_id,
    );
    let mut ctx = exec::context(rt, &Globals::from(p))?;
    ctx.key = Some(sdk_key);
    ctx.surface = "paywall".into();
    ctx.headers = headers;
    let response = http::send(
        &ctx,
        &HttpRequest {
            method: "POST".into(),
            url,
            path_template: "/app/{sha1}/presentations/for_placement/{placement}".into(),
            body: Some("{}".into()),
            write: Some(false),
            refuse_redirect: true,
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
    let body = json::parse(&response.text).unwrap_or(Value::Null);
    let mut result = match summarize(&body) {
        Value::Object(items) => items,
        _ => Vec::new(),
    };
    result.push(("platform".into(), Value::from(platform.to_owned())));
    result.push((
        "identity".into(),
        Value::Object(vec![
            ("device_id".into(), Value::from(anonymous_id.clone())),
            ("user_anonymous_id".into(), Value::from(anonymous_id)),
        ]),
    ));
    output::emit(
        &rt.d,
        &Value::Object(result),
        &EmitOptions {
            table: output::wants_table(&rt.d, p.opt("output"), p.opt("out")),
            out: p.opt("out").map(str::to_owned),
            name: "placements-preview".into(),
            width: rt.d.columns.unwrap_or(120) as usize,
            ..EmitOptions::default()
        },
    )
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    rt.taken.insert("placements preview".into());
    let mut leaf = Command::new("preview")
        .description("What the SDK gets for a placement: served, fallback or none, with the A/B test and campaign")
        .argument(Argument::required("<placement>", "placement vendor id"));
    runtime::add_globals(&mut leaf);
    leaf.options.push(OptionDef::value(
        "--app <app_id>",
        "application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps use`, then the first app of the key",
    ));
    leaf.options
        .push(OptionDef::value("--platform <platform>", "android or ios").default("android"));
    leaf.options.push(OptionDef::value(
        "--user-anonymous-id <id>",
        "the anonymous user of the call. Default: one fixed id derived from the app id",
    ));
    leaf = leaf.after_help(
        "\nSends the call that the SDK sends, with the SDK key and the package id of the app, and a fixed test identity.\nThe screen JSON is never printed. result is served, fallback, client (the app draws its own paywall) or none. A/B tests bucket by identity: the\ndefault identity gives the same variant on each run, which may differ from a real user.\n\nExample:\n  purchasely placements preview onboarding --platform ios\n",
    );
    runtime::group(program, "placements")
        .commands
        .push(leaf.action(preview));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::testkit::{Answer, runtime_with};

    const CONFIG: &str = r#"{"default_app":{"prod":"app_1"}}"#;
    const APP: Answer = (
        "?fields[]=sdk_api_key",
        200,
        r#"{"mobile_application":{"sdk_api_key":"sdk_k"}}"#,
    );
    const PLATFORMS: Answer = (
        "/platforms",
        200,
        r#"{"platforms":[{"store":"APPLE_APP_STORE","app_package_id":"com.x.ios"},{"store":"GOOGLE_PLAY_STORE","app_package_id":"com.x"}]}"#,
    );
    fn parsed() -> Parsed {
        let mut p = Parsed::default();
        p.arguments.push("home".into());
        p
    }

    #[test]
    fn preview_sends_package_and_no_fallback_headers() {
        let (mut rt, _, reqs, _) = runtime_with(
            &[("PWD", "/nonexistent-purchasely-dir")],
            Some(CONFIG),
            vec![
                (
                    "for_placement",
                    200,
                    r#"{"presentation":{"id":"pres_1","vendor_id":"v1"}}"#,
                ),
                APP,
                PLATFORMS,
            ],
        );
        preview(&parsed(), &mut rt).unwrap();
        let reqs = reqs.borrow();
        let sent = reqs.last().unwrap();
        assert_eq!(sent.method, "POST");
        assert_eq!(
            sent.url,
            "https://paywall.purchasely.io/app/80cc15be8633e8b6c62685ca5f69c89d97295d50/presentations/for_placement/home"
        );
        let header = |name: &str| {
            sent.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str())
        };
        assert_eq!(header("X-ANDROID-APP-PACKAGE-ID"), Some("com.x"));
        assert_eq!(header("X-IS-NO-FALLBACK-SUPPORTED"), Some("true"));
        assert_eq!(header("X-API-KEY"), Some("sdk_k"));
        assert_eq!(header("X-IOS-APP-PACKAGE-ID"), None);
    }

    #[test]
    fn preview_reports_none_and_fallback() {
        let result = |body: &str| {
            let v = summarize(&json::parse(body).unwrap());
            get(&v, "result").and_then(Value::as_str).unwrap()
        };
        assert_eq!(result(r#"{}"#), "none");
        assert_eq!(result(r#"{"presentation":null}"#), "none");
        assert_eq!(result(r#"{"presentation":{"has_paywall":false}}"#), "none");
        assert_eq!(result(r#"{"presentation":{"is_client":true}}"#), "client");
        assert_eq!(
            result(r#"{"presentation":{"is_client":true,"has_paywall":false}}"#),
            "client"
        );
        assert_eq!(
            result(r#"{"presentation":{"id":"pres_f","is_fallback":true}}"#),
            "fallback"
        );
        assert_eq!(
            result(r#"{"presentation":{"id":"pres_s","has_paywall":true}}"#),
            "served"
        );
    }

    #[test]
    fn preview_refuses_redirect_and_sends_no_management_bearer() {
        let (mut rt, _, reqs, _) = runtime_with(
            &[("PWD", "/nonexistent-purchasely-dir")],
            Some(CONFIG),
            vec![("for_placement", 302, ""), APP, PLATFORMS],
        );
        let error = preview(&parsed(), &mut rt).unwrap_err();
        assert_eq!(error.exit, EXIT::REFUSED);
        let reqs = reqs.borrow();
        let sent = reqs.last().unwrap();
        assert!(sent.refuse_redirect);
        assert!(sent.headers.iter().all(|(k, v)| !k.eq_ignore_ascii_case("authorization") && !v.contains("Bearer key")));
    }

    #[test]
    fn preview_never_prints_root_component() {
        let (mut rt, _, _, out) = runtime_with(
            &[("PWD", "/nonexistent-purchasely-dir")],
            Some(CONFIG),
            vec![
                (
                    "for_placement",
                    200,
                    r#"{"presentation":{"id":"pres_1","vendor_id":"v1","root_component":{"secret":"tree"},"ab_test_vendor_id":"ab1"}}"#,
                ),
                APP,
                PLATFORMS,
            ],
        );
        preview(&parsed(), &mut rt).unwrap();
        let out = out.borrow().concat();
        assert!(out.contains("\"served\"") && out.contains("ab1"), "{out}");
        assert!(
            !out.contains("root_component") && !out.contains("tree"),
            "{out}"
        );
    }
}
