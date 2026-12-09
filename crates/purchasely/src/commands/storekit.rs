//! `storekit generate`: an Xcode `.storekit` file from the App Store plans and prices of an app.
use super::{
    placements::sha1_hex,
    products::{self, Answer, get, text},
};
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

const APPLE: &str = "APPLE_APP_STORE";

/// The file, and what the file leaves out.
pub struct Built {
    pub file: Value,
    pub skipped: Vec<String>,
    pub warnings: Vec<String>,
}

fn s(v: &str) -> Value {
    Value::from(v.to_owned())
}

/// The same IDs for the same input, in the style of Xcode (8 hex digits).
fn id(seed: &str) -> Value {
    s(&sha1_hex(seed)[..8].to_uppercase())
}

fn price(v: Option<&Value>) -> Value {
    match v {
        Some(Value::Number(n)) => s(&n.to_string()),
        _ => Value::Null,
    }
}

fn is_zero(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Number(n)) if *n == 0.0)
}

fn partial(message: String, plans: &[(String, Vec<Value>)]) -> CliError {
    let mut e = CliError::new(EXIT::PARTIAL, "PARTIAL", vec![message]);
    let all = plans.iter().flat_map(|(_, p)| p.iter().cloned()).collect();
    e.extra.insert("plans".into(), Value::Array(all));
    e
}

fn mode(price: Option<&Value>) -> Value {
    s(if is_zero(price) { "free" } else { "payUpFront" })
}

/// The `settings` of the Xcode fixture (`TestConfiguration.storekit`), with neutral values.
fn settings(storefront: &str) -> Value {
    let error = |name: &str| {
        Value::Object(vec![
            ("current".into(), Value::Null),
            ("enabled".into(), Value::Bool(false)),
            ("name".into(), s(name)),
        ])
    };
    let names = [
        "Load Products",
        "Purchase",
        "Verification",
        "App Store Sync",
        "Subscription Status",
        "App Transaction",
        "Manage Subscriptions Sheet",
        "Refund Request Sheet",
        "Offer Code Redeem Sheet",
    ];
    Value::Object(vec![
        ("_askToBuyEnabled".into(), Value::Bool(true)),
        ("_failTransactionsEnabled".into(), Value::Bool(false)),
        // shortcut: the locale does not follow the storefront, add a map if users need it.
        ("_locale".into(), s("en_US")),
        (
            "_storeKitErrors".into(),
            Value::Array(names.iter().map(|n| error(n)).collect()),
        ),
        ("_storefront".into(), s(storefront)),
    ])
}

/// `products`: the name of each product, with its plans after `products::join` (App Store answers only).
/// A pending or unavailable App Store price is exit 9: the file would be wrong.
pub fn build_file(
    products: &[(String, Vec<Value>)],
    country: &str,
    storefront: &str,
) -> Result<Built, CliError> {
    let (mut pending, mut unavailable) = (Vec::new(), Vec::new());
    let (mut skipped, mut warnings) = (Vec::new(), Vec::new());
    let (mut groups, mut singles, mut non_renewing) = (Vec::new(), Vec::new(), Vec::new());
    let mut seed = format!("{country}:{storefront}");
    for (product, plans) in products {
        let mut subscriptions = Vec::new();
        let group_id = id(&format!("group:{product}"));
        for plan in plans {
            let vendor = text(get(plan, "vendor_id")).unwrap_or_default();
            let Some(sku) = get(plan, "stores")
                .and_then(|st| get(st, "app_store"))
                .and_then(|a| get(a, "store_product_id"))
                .and_then(Value::as_str)
            else {
                continue;
            };
            let apple_pending = matches!(get(plan, "pending_stores"), Some(Value::Array(l)) if l.iter().any(|x| x.as_str().as_deref() == Some(APPLE)));
            let prices = get(plan, "prices");
            if apple_pending || prices.and_then(Value::as_str).as_deref() == Some("pending") {
                pending.push(vendor);
                continue;
            }
            let rows: Vec<&Value> = match prices {
                Some(Value::Array(rows)) => rows
                    .iter()
                    .filter(|r| {
                        text(get(r, "platform")).as_deref() == Some(APPLE)
                            && text(get(r, "country")).is_none_or(|c| c == country)
                    })
                    .collect(),
                Some(Value::String(_)) => {
                    unavailable.push(vendor);
                    continue;
                }
                _ => Vec::new(),
            };
            let offer_of = |r: &&Value| text(get(r, "promo_offer_vendor_id"));
            let Some(base) = rows.iter().find(|r| offer_of(r).is_none()) else {
                skipped.push(vendor);
                continue;
            };
            seed.push_str(&sku);
            let name = text(get(plan, "name")).unwrap_or_else(|| vendor.clone());
            let kind = text(get(plan, "product_type")).unwrap_or_default();
            let mut item = vec![
                ("displayPrice".to_owned(), price(get(base, "price"))),
                ("familyShareable".into(), Value::Bool(false)),
                ("internalID".into(), id(&format!("plan:{sku}"))),
                (
                    "localizations".into(),
                    Value::Array(vec![Value::Object(vec![
                        ("description".into(), s("")),
                        ("displayName".into(), s(&name)),
                        ("locale".into(), s("en_US")),
                    ])]),
                ),
                ("productID".into(), s(&sku)),
                ("referenceName".into(), s(&name)),
            ];
            let with_type = |mut item: Vec<(String, Value)>, t: &str| {
                item.push(("type".into(), s(t)));
                item.sort_by(|a, b| a.0.cmp(&b.0));
                Value::Object(item)
            };
            match kind.as_str() {
                "RENEWING_SUBSCRIPTION" => {
                    let period = text(get(plan, "period_type")).unwrap_or_default();
                    let mut ad_hoc = Vec::new();
                    if let Some(Value::Array(offers)) = get(plan, "promo_offers") {
                        for offer in offers {
                            let Some(offer_id) = text(get(offer, "appstore_offer_id")) else {
                                continue;
                            };
                            let vendor_of_offer = text(get(offer, "vendor_id"));
                            let row = rows
                                .iter()
                                .find(|r| offer_of(r).is_some() && offer_of(r) == vendor_of_offer);
                            let Some(row) = row else {
                                warnings.push(format!(
                                    "plan {vendor}: promotional offer {offer_id} has no App Store price in {country} and is left out"
                                ));
                                continue;
                            };
                            ad_hoc.push(Value::Object(vec![
                                ("displayPrice".into(), price(get(row, "price"))),
                                ("internalID".into(), id(&format!("offer:{sku}:{offer_id}"))),
                                ("offerID".into(), s(&offer_id)),
                                ("paymentMode".into(), mode(get(row, "price"))),
                                ("referenceName".into(), s(&offer_id)),
                                (
                                    "subscriptionPeriod".into(),
                                    get(row, "intro_period")
                                        .cloned()
                                        .unwrap_or_else(|| s(&period)),
                                ),
                            ]));
                        }
                    }
                    item.push(("adHocOffers".into(), Value::Array(ad_hoc)));
                    item.push(("codeOffers".into(), Value::Array(Vec::new())));
                    item.push(("winbackOffers".into(), Value::Array(Vec::new())));
                    item.push((
                        "groupNumber".into(),
                        get(plan, "level").cloned().unwrap_or(Value::Number(1.0)),
                    ));
                    item.push(("recurringSubscriptionPeriod".into(), s(&period)));
                    item.push(("subscriptionGroupID".into(), group_id.clone()));
                    if let Some(intro) = get(base, "intro_price").filter(|v| **v != Value::Null) {
                        let mut offer = vec![
                            ("internalID".into(), id(&format!("intro:{sku}"))),
                            ("paymentMode".into(), mode(Some(intro))),
                            (
                                "subscriptionPeriod".into(),
                                get(base, "intro_period").cloned().unwrap_or(Value::Null),
                            ),
                        ];
                        // Xcode writes no price for a free intro.
                        if !is_zero(Some(intro)) {
                            offer.push(("displayPrice".into(), price(Some(intro))));
                        }
                        item.push(("introductoryOffer".into(), Value::Object(offer)));
                    }
                    subscriptions.push(with_type(item, "RecurringSubscription"));
                }
                // shortcut: the NonRenewingSubscription type is not in the Xcode fixture (its list is empty), so it is unverified.
                "NON_RENEWING_SUBSCRIPTION" => {
                    non_renewing.push(with_type(item, "NonRenewingSubscription"))
                }
                "CONSUMABLE" => singles.push(with_type(item, "Consumable")),
                "NON_CONSUMABLE" => singles.push(with_type(item, "NonConsumable")),
                other => skipped.push(format!("{vendor} ({other})")),
            }
        }
        if !subscriptions.is_empty() {
            groups.push(Value::Object(vec![
                ("id".into(), group_id),
                ("localizations".into(), Value::Array(Vec::new())),
                ("name".into(), s(product)),
                ("subscriptions".into(), Value::Array(subscriptions)),
            ]));
        }
    }
    if !pending.is_empty() {
        return Err(partial(
            format!(
                "The App Store prices of these plans are still pending: {}. Retry in a few minutes.",
                pending.join(", ")
            ),
            products,
        ));
    }
    if !unavailable.is_empty() {
        return Err(partial(
            format!(
                "The App Store has no price in {country} for these plans: {}.",
                unavailable.join(", ")
            ),
            products,
        ));
    }
    // shortcut: no alpha-2 to alpha-3 map, add one if users mix them up.
    let file = Value::Object(vec![
        ("identifier".into(), id(&seed)),
        (
            "nonRenewingSubscriptions".into(),
            Value::Array(non_renewing),
        ),
        ("products".into(), Value::Array(singles)),
        ("settings".into(), settings(storefront)),
        ("subscriptionGroups".into(), Value::Array(groups)),
        (
            "version".into(),
            Value::Object(vec![
                ("major".into(), Value::Number(4.0)),
                ("minor".into(), Value::Number(0.0)),
            ]),
        ),
    ]);
    Ok(Built {
        file,
        skipped,
        warnings,
    })
}

fn generate(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    if p.flag("dry-run") {
        return Err(usage(
            "storekit generate sends several reads: use --dry-run on products list and plans list instead.",
        ));
    }
    let country = p.opt("country").unwrap_or("US").to_uppercase();
    let storefront = p.opt("storefront").unwrap_or("USA").to_uppercase();
    let app = super::dashboard::resolve(rt, p)?.ok_or_else(|| {
        CliError::new(
            EXIT::NOT_FOUND,
            "NOT_FOUND",
            vec!["No application found for this key.".into()],
        )
    })?;
    let object = |pairs: Vec<(&str, &str)>| {
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_owned(), s(v)))
            .collect::<BTreeMap<_, _>>()
    };
    let mut listed = Vec::new();
    for page in 1.. {
        let mut values = object(vec![("application_id", &app)]);
        values.insert("page".into(), Value::Number(page as f64));
        let body = super::apps::read(rt, p, "products", "list", values)?;
        if let Some(Value::Array(items)) = get(&body, "products") {
            listed.extend(items.iter().cloned());
        }
        // The Backend sends `meta` with `total_pages`, or with `has_more` when it skips the count.
        let meta = get(&body, "meta");
        let more = match (
            meta.and_then(|m| get(m, "has_more")),
            meta.and_then(|m| get(m, "total_pages")),
        ) {
            (Some(Value::Bool(more)), _) => *more,
            (_, Some(Value::Number(total))) => (page as f64) < *total,
            _ => false,
        };
        if !more {
            break;
        }
    }
    let mut all = Vec::new();
    for product in &listed {
        let Some(pid) = text(get(product, "id")) else {
            continue;
        };
        let plans = super::apps::read(
            rt,
            p,
            "plans",
            "list",
            object(vec![("application_id", &app), ("product_id", &pid)]),
        )?;
        let plans = match get(&plans, "plans") {
            Some(Value::Array(items)) => items.clone(),
            _ => Vec::new(),
        };
        if !plans
            .iter()
            .any(|plan| products::stores_of(plan).contains(&APPLE))
        {
            continue;
        }
        let body = super::apps::read(
            rt,
            p,
            "plans",
            "plan-pricings",
            object(vec![
                ("application_id", &app),
                ("country", &country),
                ("platform", APPLE),
                ("product_id", &pid),
            ]),
        )?;
        let stale = matches!(get(&body, "stale"), Some(Value::Bool(true)));
        let answer = if text(get(&body, "status")).as_deref() == Some("pending") {
            Answer::Pending
        } else {
            match get(&body, "pricings") {
                Some(Value::Array(rows)) => Answer::Ready(stale, rows.clone()),
                _ => Answer::Ready(stale, Vec::new()),
            }
        };
        let name = text(get(product, "name")).unwrap_or(pid);
        let joined = products::join(&plans, &BTreeMap::from([(APPLE, answer)]));
        all.push((name, joined));
    }
    let built = build_file(&all, &country, &storefront)?;
    if !built.skipped.is_empty() || !built.warnings.is_empty() {
        let list = |l: &[String]| Value::Array(l.iter().map(|x| s(x)).collect());
        let note = Value::Object(vec![
            ("skipped".into(), list(&built.skipped)),
            ("warnings".into(), list(&built.warnings)),
        ]);
        rt.d.host.stderr(&format!(
            "{}\n",
            crate::core::json::stringify(&note, None).unwrap_or_default()
        ));
    }
    output::emit(
        &rt.d,
        &built.file,
        &EmitOptions {
            out: p.opt("out").map(str::to_owned),
            name: "storekit".into(),
            ..EmitOptions::default()
        },
    )
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    rt.taken.insert("storekit generate".into());
    let mut leaf = Command::new("generate")
        .description("An Xcode .storekit file from the App Store plans and prices of an app");
    runtime::add_globals(&mut leaf);
    leaf.options.push(OptionDef::value(
        "--app <app_id>",
        "application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps use`, then the first app of the key",
    ));
    leaf.options.push(
        OptionDef::value("--country <code>", "ISO 3166 country code of the prices").default("US"),
    );
    leaf.options.push(
        OptionDef::value(
            "--storefront <code>",
            "alpha-3 storefront of the file (for example USA, FRA)",
        )
        .default("USA"),
    );
    leaf = leaf.after_help(
        "\nReads products list, plans list, then the App Store prices of each product. Writes nothing to the account.\nThe file goes to stdout, or to the path of --out. Plans with no App Store price are listed in the skipped\nnote on stderr. Exit 9: an App Store price is pending or missing, so the file would be wrong.\nCode offers and win-back offers are not written.\n\nExample:\n  purchasely storekit generate --app app_xxx --country US --out Products.storekit\n",
    );
    runtime::group(program, "storekit")
        .commands
        .push(leaf.action(generate));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::products::{Answer, join};
    use crate::core::json;
    use std::collections::BTreeMap;

    fn v(text: &str) -> Value {
        json::parse(text).unwrap()
    }
    fn get<'a>(v: &'a Value, key: &str) -> &'a Value {
        match v {
            Value::Object(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
        .unwrap_or_else(|| panic!("missing {key}"))
    }
    fn list(v: &Value) -> &Vec<Value> {
        match v {
            Value::Array(items) => items,
            _ => panic!("array"),
        }
    }
    fn s(v: &Value) -> String {
        v.as_str().expect("string")
    }
    fn plan(vendor: &str, kind: &str, period: &str, level: u32, sku: &str, promos: &str) -> Value {
        v(&format!(
            r#"{{"vendor_id":"{vendor}","name":"{vendor}","product_type":"{kind}","period_type":"{period}","level":{level},"promo_offers":{promos},"stores":{{"app_store":{{"store_product_id":"{sku}"}},"play_store":null}}}}"#
        ))
    }
    fn apple(vendor: &str, price: f64, intro: Option<(f64, &str)>, offer: Option<&str>) -> Value {
        let intro = intro.map_or(
            r#""intro_price":null,"intro_period":null"#.to_owned(),
            |(p, d)| format!(r#""intro_price":{p},"intro_period":"{d}""#),
        );
        let offer = offer.map_or("null".to_owned(), |o| format!("\"{o}\""));
        v(&format!(
            r#"{{"plan_vendor_id":"{vendor}","platform":"APPLE_APP_STORE","country":"US","currency":"USD","price":{price},{intro},"promo_offer_vendor_id":{offer}}}"#
        ))
    }
    fn joined(plans: Vec<Value>, answer: Answer) -> Vec<(String, Vec<Value>)> {
        let answers = BTreeMap::from([("APPLE_APP_STORE", answer)]);
        vec![("Plus".to_owned(), join(&plans, &answers))]
    }
    fn ready(rows: Vec<Value>) -> Answer {
        Answer::Ready(false, rows)
    }
    fn exit_of(r: Result<Built, CliError>) -> CliError {
        match r {
            Err(e) => e,
            Ok(_) => panic!("expected an error"),
        }
    }

    #[test]
    fn groups_intro_and_adhoc_offers() {
        let promos = r#"[{"vendor_id":"welcome","appstore_offer_id":"promoOfferTest"}]"#;
        let products = joined(
            vec![
                plan(
                    "monthly",
                    "RENEWING_SUBSCRIPTION",
                    "P1M",
                    2,
                    "com.x.monthly",
                    promos,
                ),
                plan(
                    "yearly",
                    "RENEWING_SUBSCRIPTION",
                    "P1Y",
                    1,
                    "com.x.yearly",
                    "[]",
                ),
            ],
            ready(vec![
                apple("monthly", 9.99, Some((0.99, "P3M")), None),
                apple("monthly", 1.99, None, Some("welcome")),
                apple("yearly", 23.9, Some((0.0, "P2W")), None),
            ]),
        );
        let built = build_file(&products, "US", "USA").unwrap();
        let groups = list(get(&built.file, "subscriptionGroups"));
        assert_eq!(groups.len(), 1, "one group per product");
        let subs = list(get(&groups[0], "subscriptions"));
        assert_eq!(subs.len(), 2);
        let monthly = &subs[0];
        assert_eq!(s(get(monthly, "productID")), "com.x.monthly");
        assert_eq!(s(get(monthly, "type")), "RecurringSubscription");
        assert_eq!(s(get(monthly, "recurringSubscriptionPeriod")), "P1M");
        assert_eq!(get(monthly, "groupNumber"), &Value::Number(2.0));
        let intro = get(monthly, "introductoryOffer");
        assert_eq!(s(get(intro, "paymentMode")), "payUpFront");
        assert_eq!(s(get(intro, "subscriptionPeriod")), "P3M");
        let adhoc = list(get(monthly, "adHocOffers"));
        assert_eq!(adhoc.len(), 1);
        assert_eq!(s(get(&adhoc[0], "offerID")), "promoOfferTest");
        assert_eq!(
            get(&adhoc[0], "displayPrice"),
            &Value::from("1.99".to_owned())
        );
        assert_eq!(list(get(monthly, "codeOffers")).len(), 0);
        assert_eq!(list(get(monthly, "winbackOffers")).len(), 0);
        let yearly = &subs[1];
        let free = get(yearly, "introductoryOffer");
        assert_eq!(s(get(free, "paymentMode")), "free");
        assert!(
            matches!(free, Value::Object(o) if !o.iter().any(|(k, _)| k == "displayPrice")),
            "Xcode omits the price of a free intro"
        );
        assert_eq!(get(&built.file, "version"), &v(r#"{"major":4,"minor":0}"#));
        assert_eq!(s(get(get(&built.file, "settings"), "_storefront")), "USA");
    }

    #[test]
    fn consumable_and_non_renewing_sections() {
        let products = joined(
            vec![
                plan("coins", "CONSUMABLE", "", 0, "com.x.coins", "[]"),
                plan("lifetime", "NON_CONSUMABLE", "", 0, "com.x.lifetime", "[]"),
                plan(
                    "pass",
                    "NON_RENEWING_SUBSCRIPTION",
                    "P1M",
                    0,
                    "com.x.pass",
                    "[]",
                ),
            ],
            ready(vec![
                apple("coins", 0.99, None, None),
                apple("lifetime", 99.99, None, None),
                apple("pass", 4.99, None, None),
            ]),
        );
        let built = build_file(&products, "US", "USA").unwrap();
        let items = list(get(&built.file, "products"));
        let kinds: Vec<_> = items.iter().map(|i| s(get(i, "type"))).collect();
        assert_eq!(kinds, vec!["Consumable", "NonConsumable"]);
        let non_renewing = list(get(&built.file, "nonRenewingSubscriptions"));
        assert_eq!(non_renewing.len(), 1);
        assert_eq!(s(get(&non_renewing[0], "type")), "NonRenewingSubscription");
        assert_eq!(s(get(&non_renewing[0], "productID")), "com.x.pass");
        assert_eq!(list(get(&built.file, "subscriptionGroups")).len(), 0);
    }

    #[test]
    fn google_rows_are_ignored() {
        let products = joined(
            vec![plan("coins", "CONSUMABLE", "", 0, "com.x.coins", "[]")],
            ready(vec![
                v(
                    r#"{"plan_vendor_id":"coins","platform":"GOOGLE_PLAY_STORE","country":"US","price":1.5}"#,
                ),
                v(
                    r#"{"plan_vendor_id":"other","platform":"APPLE_APP_STORE","country":"FR","price":2.5}"#,
                ),
                apple("coins", 0.99, None, None),
            ]),
        );
        let built = build_file(&products, "US", "USA").unwrap();
        let items = list(get(&built.file, "products"));
        assert_eq!(items.len(), 1);
        assert_eq!(
            get(&items[0], "displayPrice"),
            &Value::from("0.99".to_owned())
        );
        assert!(built.skipped.is_empty());
    }

    #[test]
    fn apple_app_store_pending_exits_9() {
        let products = joined(
            vec![plan("coins", "CONSUMABLE", "", 0, "com.x.coins", "[]")],
            Answer::Pending,
        );
        let e = exit_of(build_file(&products, "US", "USA"));
        assert_eq!(e.exit, EXIT::PARTIAL);
    }

    #[test]
    fn google_pending_alone_does_not_exit() {
        let plans = vec![v(
            r#"{"vendor_id":"coins","name":"coins","product_type":"CONSUMABLE","level":0,"promo_offers":[],"stores":{"app_store":{"store_product_id":"com.x.coins"},"play_store":{"google_base_plan_id":null}}}"#,
        )];
        let answers = BTreeMap::from([
            (
                "APPLE_APP_STORE",
                ready(vec![apple("coins", 0.99, None, None)]),
            ),
            ("GOOGLE_PLAY_STORE", Answer::Pending),
        ]);
        let products = vec![("Plus".to_owned(), join(&plans, &answers))];
        let built = build_file(&products, "US", "USA").unwrap();
        assert_eq!(list(get(&built.file, "products")).len(), 1);
    }

    #[test]
    fn unavailable_exits_9() {
        let products = joined(
            vec![plan("coins", "CONSUMABLE", "", 0, "com.x.coins", "[]")],
            ready(vec![]),
        );
        let e = exit_of(build_file(&products, "US", "USA"));
        assert_eq!(e.exit, EXIT::PARTIAL);
        assert!(e.extra.contains_key("plans"), "the plans stay in the error");
    }

    #[test]
    fn promo_without_price_is_skipped_with_a_warning() {
        let promos = r#"[{"vendor_id":"welcome","appstore_offer_id":"promoOfferTest"}]"#;
        let products = joined(
            vec![
                plan(
                    "monthly",
                    "RENEWING_SUBSCRIPTION",
                    "P1M",
                    1,
                    "com.x.monthly",
                    promos,
                ),
                plan("nosku", "CONSUMABLE", "", 0, "com.x.nosku", "[]"),
            ],
            ready(vec![
                apple("monthly", 9.99, None, None),
                apple("nosku", 1.0, None, Some("only-a-promo")),
            ]),
        );
        let built = build_file(&products, "US", "USA").unwrap();
        let groups = list(get(&built.file, "subscriptionGroups"));
        let monthly = &list(get(&groups[0], "subscriptions"))[0];
        assert_eq!(list(get(monthly, "adHocOffers")).len(), 0);
        assert!(
            built.warnings.iter().any(|w| w.contains("promoOfferTest")),
            "{:?}",
            built.warnings
        );
        assert_eq!(
            built.skipped,
            vec!["nosku".to_owned()],
            "a plan with no base row is left out"
        );
    }

    #[test]
    fn same_input_gives_the_same_file() {
        let make = || {
            joined(
                vec![plan(
                    "monthly",
                    "RENEWING_SUBSCRIPTION",
                    "P1M",
                    1,
                    "com.x.monthly",
                    "[]",
                )],
                ready(vec![apple("monthly", 9.99, None, None)]),
            )
        };
        let a = build_file(&make(), "US", "USA").unwrap().file;
        let b = build_file(&make(), "US", "USA").unwrap().file;
        assert_eq!(
            json::stringify(&a, None).unwrap(),
            json::stringify(&b, None).unwrap()
        );
    }

    #[test]
    fn settings_follow_the_xcode_fixture() {
        let products = joined(
            vec![plan("coins", "CONSUMABLE", "", 0, "com.x.coins", "[]")],
            ready(vec![apple("coins", 0.99, None, None)]),
        );
        let built = build_file(&products, "FR", "FRA").unwrap();
        let settings = get(&built.file, "settings");
        assert_eq!(get(settings, "_askToBuyEnabled"), &Value::Bool(true));
        assert_eq!(
            get(settings, "_failTransactionsEnabled"),
            &Value::Bool(false)
        );
        assert_eq!(s(get(settings, "_locale")), "en_US");
        assert_eq!(s(get(settings, "_storefront")), "FRA");
        let errors = list(get(settings, "_storeKitErrors"));
        assert_eq!(errors.len(), 9);
        assert_eq!(s(get(&errors[0], "name")), "Load Products");
        assert_eq!(get(&errors[0], "enabled"), &Value::Bool(false));
    }

    #[test]
    fn products_list_follows_the_pages() {
        use crate::core::app::testkit::runtime_with;
        let plans = r#"{"plans":[{"vendor_id":"coins","name":"coins","product_type":"CONSUMABLE","level":0,"promo_offers":[],"stores":{"app_store":{"store_product_id":"com.x.coins"}}}]}"#;
        let (mut rt, urls, _, out) = runtime_with(
            &[("PWD", "/nonexistent-purchasely-dir")],
            Some(r#"{"default_app":{"prod":"app_1"}}"#),
            vec![
                (
                    "page=2",
                    200,
                    r#"{"products":[{"id":"prd_b","name":"Beta"}],"meta":{"current_page":2,"total_pages":2,"total_count":2}}"#,
                ),
                (
                    "/products?",
                    200,
                    r#"{"products":[{"id":"prd_a","name":"Alpha"}],"meta":{"current_page":1,"total_pages":2,"total_count":2}}"#,
                ),
                ("/plans?", 200, plans),
                (
                    "plan_pricings",
                    200,
                    r#"{"status":"ready","pricings":[{"plan_vendor_id":"coins","platform":"APPLE_APP_STORE","country":"US","price":0.99}]}"#,
                ),
            ],
        );
        generate(&Parsed::default(), &mut rt).unwrap();
        let out = out.borrow().concat();
        assert!(out.contains("com.x.coins"), "{out}");
        let urls = urls.borrow();
        let plan_reads = urls.iter().filter(|u| u.contains("/plans?")).count();
        assert_eq!(plan_reads, 2, "one plans read per product: {urls:?}");
        assert!(
            urls.iter().any(|u| u.contains("product_id=prd_b")),
            "{urls:?}"
        );
    }
}
