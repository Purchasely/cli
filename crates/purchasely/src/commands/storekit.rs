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
    management::exec::{self, Globals},
};
use std::collections::BTreeMap;

const APPLE: &str = "APPLE_APP_STORE";
/// The recurring periods that an Xcode subscription can hold.
const PERIODS: [&str; 6] = ["P1W", "P1M", "P2M", "P3M", "P6M", "P1Y"];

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

/// Only what a person needs to retry: no notes, no other plan field.
fn project(plan: &Value, status: &str) -> Value {
    let field = |k: &str| get(plan, k).cloned().unwrap_or(Value::Null);
    let sku = get(plan, "stores")
        .and_then(|st| get(st, "app_store"))
        .and_then(|a| get(a, "store_product_id"))
        .cloned()
        .unwrap_or(Value::Null);
    Value::Object(vec![
        ("id".into(), field("id")),
        ("prices".into(), s(status)),
        ("sku".into(), sku),
        ("vendor_id".into(), field("vendor_id")),
    ])
}

fn partial(message: String, plans: Vec<Value>) -> CliError {
    let mut e = CliError::new(EXIT::PARTIAL, "PARTIAL", vec![message]);
    e.extra.insert("plans".into(), Value::Array(plans));
    e
}

fn number(v: Option<&Value>) -> Option<f64> {
    match v {
        Some(Value::Number(n)) => Some(*n),
        _ => None,
    }
}

/// An introductory or promotional offer. Its amount and period are in `intro_price` and `intro_period`.
/// `None` when the row has no amount or no period.
fn offer(row: &Value, label: &str, warnings: &mut Vec<String>) -> Option<Vec<(String, Value)>> {
    let amount = number(get(row, "intro_price"))?;
    let period = get(row, "intro_period").filter(|p| p.as_str().is_some())?;
    let mut fields = vec![("subscriptionPeriod".to_owned(), period.clone())];
    if amount == 0.0 {
        fields.push(("paymentMode".into(), s("free")));
    } else {
        // The Management API gives no payment mode and no cycle count for a paid offer.
        warnings.push(format!(
            "{label}: payment mode unknown, written as payUpFront"
        ));
        fields.push(("paymentMode".into(), s("payUpFront")));
        fields.push(("displayPrice".into(), s(&amount.to_string())));
    }
    Some(fields)
}

/// An item, the Purchasely level of its plan, and the vendor id of the plan.
type Recurring = (Vec<(String, Value)>, Option<f64>, String);

fn with_type(mut item: Vec<(String, Value)>, t: &str) -> Vec<(String, Value)> {
    item.push(("type".into(), s(t)));
    item
}

fn object(mut fields: Vec<(String, Value)>) -> Value {
    fields.sort_by(|a, b| a.0.cmp(&b.0));
    Value::Object(fields)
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
        ("_askToBuyEnabled".into(), Value::Bool(false)),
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

/// `products`: the id and the name of each product, with its plans after `products::join` (App Store answers only).
/// A pending or unavailable App Store price is exit 9: the file would be wrong.
pub fn build_file(
    products: &[(String, String, Vec<Value>)],
    country: &str,
    storefront: &str,
) -> Result<Built, CliError> {
    let (mut pending, mut unavailable, mut affected) = (Vec::new(), Vec::new(), Vec::new());
    let (mut skipped, mut warnings, mut stale) = (Vec::new(), Vec::new(), Vec::new());
    let (mut groups, mut singles, mut non_renewing) = (Vec::new(), Vec::new(), Vec::new());
    let mut seed = format!("{country}:{storefront}");
    for (product_id, product, plans) in products {
        // Each recurring item with the level of its plan, until the group ranks are known.
        let mut recurring: Vec<Recurring> = Vec::new();
        let group_id = id(&format!("group:{product_id}"));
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
                affected.push(project(plan, "pending"));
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
                    affected.push(project(plan, "unavailable"));
                    unavailable.push(vendor);
                    continue;
                }
                _ => Vec::new(),
            };
            // No App Store row in this country: the file would lack the product.
            if rows.is_empty() {
                affected.push(project(plan, "unavailable"));
                unavailable.push(vendor);
                continue;
            }
            let offer_of = |r: &&Value| text(get(r, "promo_offer_vendor_id"));
            // A plan with only promotional rows is left out.
            let Some(base) = rows.iter().find(|r| offer_of(r).is_none()) else {
                skipped.push(vendor);
                continue;
            };
            // An introductory-only plan has no renewal amount: the file would hold a null price.
            if number(get(base, "price")).is_none() {
                affected.push(project(plan, "unavailable"));
                unavailable.push(vendor);
                continue;
            }
            if get(plan, "stale") == Some(&Value::Bool(true)) {
                stale.push(vendor.clone());
            }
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
            match kind.as_str() {
                "RENEWING_SUBSCRIPTION" => {
                    let period = text(get(plan, "period_type")).unwrap_or_default();
                    let billing = text(get(plan, "commitment_billing_type")).unwrap_or_default();
                    if !matches!(billing.as_str(), "" | "up_front")
                        || !PERIODS.contains(&period.as_str())
                    {
                        warnings.push(format!(
                            "plan {vendor}: billing \"{billing}\" with period \"{period}\" is not a plain recurring term and is left out"
                        ));
                        skipped.push(vendor);
                        continue;
                    }
                    let mut ad_hoc = Vec::new();
                    if let Some(Value::Array(offers)) = get(plan, "promo_offers") {
                        for promo in offers {
                            let Some(offer_id) = text(get(promo, "appstore_offer_id")) else {
                                continue;
                            };
                            let vendor_of_offer = text(get(promo, "vendor_id"));
                            let row = rows
                                .iter()
                                .find(|r| offer_of(r).is_some() && offer_of(r) == vendor_of_offer);
                            let label = format!("plan {vendor}: promotional offer {offer_id}");
                            let Some(mut fields) =
                                row.and_then(|r| offer(r, &label, &mut warnings))
                            else {
                                warnings.push(format!(
                                    "{label} has no amount or period in {country} and is left out"
                                ));
                                continue;
                            };
                            fields.push((
                                "internalID".into(),
                                id(&format!("offer:{sku}:{offer_id}")),
                            ));
                            fields.push(("offerID".into(), s(&offer_id)));
                            fields.push(("referenceName".into(), s(&offer_id)));
                            ad_hoc.push(object(fields));
                        }
                    }
                    item.push(("adHocOffers".into(), Value::Array(ad_hoc)));
                    item.push(("codeOffers".into(), Value::Array(Vec::new())));
                    item.push(("winbackOffers".into(), Value::Array(Vec::new())));
                    item.push(("recurringSubscriptionPeriod".into(), s(&period)));
                    item.push(("subscriptionGroupID".into(), group_id.clone()));
                    if get(base, "intro_price").is_some_and(|v| *v != Value::Null) {
                        let label = format!("plan {vendor}: introductory offer");
                        match offer(base, &label, &mut warnings) {
                            Some(mut fields) => {
                                fields.push(("internalID".into(), id(&format!("intro:{sku}"))));
                                item.push(("introductoryOffer".into(), object(fields)));
                            }
                            None => warnings.push(format!("{label} has no period and is left out")),
                        }
                    }
                    recurring.push((item, number(get(plan, "level")), vendor));
                }
                // shortcut: the NonRenewingSubscription type is not in the Xcode fixture (its list is empty), so it is unverified.
                "NON_RENEWING_SUBSCRIPTION" => {
                    non_renewing.push(object(with_type(item, "NonRenewingSubscription")))
                }
                "CONSUMABLE" => singles.push(object(with_type(item, "Consumable"))),
                "NON_CONSUMABLE" => singles.push(object(with_type(item, "NonConsumable"))),
                other => skipped.push(format!("{vendor} ({other})")),
            }
        }
        // Apple gives its highest service level rank 1. Purchasely gives its lowest level 1.
        let mut known: Vec<f64> = recurring
            .iter()
            .filter_map(|r| r.1.filter(|l| *l >= 0.0))
            .collect();
        known.sort_by(|a, b| b.total_cmp(a));
        known.dedup();
        let mut subscriptions = Vec::new();
        for (mut item, level, vendor) in recurring {
            let rank = level
                .and_then(|l| known.iter().position(|k| *k == l))
                .unwrap_or_else(|| {
                    warnings.push(format!(
                        "plan {vendor}: the level is missing or negative, so it ranks last in its group"
                    ));
                    known.len()
                });
            item.push(("groupNumber".into(), Value::Number((rank + 1) as f64)));
            subscriptions.push(object(with_type(item, "RecurringSubscription")));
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
            affected,
        ));
    }
    if !unavailable.is_empty() {
        return Err(partial(
            format!(
                "The App Store has no price in {country} for these plans: {}.",
                unavailable.join(", ")
            ),
            affected,
        ));
    }
    if !stale.is_empty() {
        warnings.push(format!(
            "the prices of these plans may be stale (the Backend is refreshing them, run the command again later): {}",
            stale.join(", ")
        ));
    }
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

fn malformed(what: &str) -> CliError {
    CliError::new(
        EXIT::GENERIC,
        "BAD_RESPONSE",
        vec![format!("The {what} answer has no list: no file written.")],
    )
}

fn generate(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    if p.flag("dry-run") {
        return Err(usage(
            "storekit generate sends several reads: use --dry-run on products list and plans list instead.",
        ));
    }
    let country = p.opt("country").unwrap_or("US").to_uppercase();
    // shortcut: no alpha-2 to alpha-3 map, so only the US storefront is derived. Add the map if users ask.
    let storefront = match p.opt("storefront") {
        Some(v) if v.len() == 3 && v.bytes().all(|b| b.is_ascii_uppercase()) => v.to_owned(),
        Some(v) => {
            return Err(usage(format!(
                "--storefront must be 3 upper-case letters (for example USA, FRA), got \"{v}\"."
            )));
        }
        None if country == "US" => "USA".to_owned(),
        None => {
            return Err(usage(format!(
                "--storefront is required with --country {country} (for example FRA)."
            )));
        }
    };
    let (env, key) = {
        let ctx = exec::context(rt, &Globals::from(p))?;
        (ctx.env, ctx.key)
    };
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
        let Some(Value::Array(items)) = get(&body, "products") else {
            return Err(malformed("products list"));
        };
        listed.extend(items.iter().cloned());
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
        let Some(Value::Array(plans)) = get(&plans, "plans").cloned() else {
            return Err(malformed("plans list"));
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
        let name = text(get(product, "name")).unwrap_or_else(|| pid.clone());
        let joined = products::join(&plans, &BTreeMap::from([(APPLE, answer)]));
        all.push((pid, name, joined));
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
            env,
            key,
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
            "alpha-3 storefront of the file, 3 upper-case letters (for example USA, FRA). Optional with --country US, required otherwise",
        ),
    );
    for option in &mut leaf.options {
        if option.flags.starts_with("--output") {
            option.description = "not used: the file is always JSON".into();
        } else if option.flags.starts_with("--dry-run") {
            option.description = "not supported: the command only reads, use --dry-run on products list and plans list".into();
        }
    }
    leaf = leaf.after_help(
        "\nReads products list, plans list, then the App Store prices of each product. Writes nothing to the account.\nThe file goes to the path of --out, or to stdout (--out - forces stdout, whatever the size).\nWithout --out, a file over 200 KiB goes to the cache and stdout shows its path.\nExit 9: an App Store price is pending, or a plan has no App Store price or no renewal amount in the\ncountry, so the file would be wrong. The file is not written. A plan that has only promotional prices,\na plan that is not a plain recurring term, and a plan of another type are listed in skipped on stderr.\nThe warnings on stderr list the stale prices and the offers that are left out.\nA paid introductory or promotional offer is written as payUpFront: the API gives no payment mode.\nA free offer is written as free. Code offers and win-back offers are not written.\nA subscription is written only with an upfront or empty commitment billing and a period of P1W, P1M,\nP2M, P3M, P6M or P1Y. Group levels are ranked from 1 (the highest Purchasely level).\nEvery product is written with familyShareable false and an en_US localization. Ask to Buy is off.\n\nExample:\n  purchasely storekit generate --app app_xxx --country US --out Products.storekit\n",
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
    fn joined(plans: Vec<Value>, answer: Answer) -> Vec<(String, String, Vec<Value>)> {
        let answers = BTreeMap::from([("APPLE_APP_STORE", answer)]);
        vec![(
            "prd_plus".to_owned(),
            "Plus".to_owned(),
            join(&plans, &answers),
        )]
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
                v(
                    r#"{"plan_vendor_id":"monthly","platform":"APPLE_APP_STORE","country":"US","price":null,"intro_price":1.99,"intro_period":"P1M","promo_offer_vendor_id":"welcome"}"#,
                ),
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
        // Purchasely level 2 is the higher one, so Apple ranks it 1.
        assert_eq!(get(monthly, "groupNumber"), &Value::Number(1.0));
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
    fn pending_apple_price_of_a_mixed_store_plan_says_retry() {
        let plans = vec![v(
            r#"{"id":"pln_1","vendor_id":"coins","name":"coins","product_type":"CONSUMABLE","level":0,"promo_offers":[],"internal_notes":"secret","stores":{"app_store":{"store_product_id":"com.x.coins"},"play_store":{"google_base_plan_id":null}}}"#,
        )];
        let answers = BTreeMap::from([("APPLE_APP_STORE", Answer::Pending)]);
        let products = vec![(
            "prd_plus".to_owned(),
            "Plus".to_owned(),
            join(&plans, &answers),
        )];
        let e = exit_of(build_file(&products, "US", "USA"));
        assert_eq!(e.exit, EXIT::PARTIAL);
        let message = e.messages.join(" ");
        assert!(
            message.contains("pending") && message.contains("coins"),
            "{message}"
        );
        assert!(!message.contains("has no price"), "{message}");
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
        let products = vec![(
            "prd_plus".to_owned(),
            "Plus".to_owned(),
            join(&plans, &answers),
        )];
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
    fn no_row_for_the_country_exits_9_and_is_not_skipped() {
        let products = joined(
            vec![plan("coins", "CONSUMABLE", "", 0, "com.x.coins", "[]")],
            ready(vec![apple("coins", 0.99, None, None)]),
        );
        let e = exit_of(build_file(&products, "FR", "FRA"));
        assert_eq!(e.exit, EXIT::PARTIAL);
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
            ready(vec![v(
                r#"{"plan_vendor_id":"coins","platform":"APPLE_APP_STORE","country":"FR","currency":"EUR","price":0.99,"intro_price":null,"intro_period":null,"promo_offer_vendor_id":null}"#,
            )]),
        );
        let built = build_file(&products, "FR", "FRA").unwrap();
        let settings = get(&built.file, "settings");
        assert_eq!(get(settings, "_askToBuyEnabled"), &Value::Bool(false));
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

    fn coin_plan(vendor: &str, sku: &str) -> String {
        format!(
            r#"{{"id":"pln_{vendor}","vendor_id":"{vendor}","name":"{vendor}","product_type":"CONSUMABLE","level":0,"promo_offers":[],"stores":{{"app_store":{{"store_product_id":"{sku}"}}}}}}"#
        )
    }
    fn coin_row(vendor: &str) -> String {
        format!(
            r#"{{"plan_vendor_id":"{vendor}","platform":"APPLE_APP_STORE","country":"US","price":0.99}}"#
        )
    }
    fn parsed(options: &[(&str, &str)]) -> Parsed {
        Parsed {
            options: options
                .iter()
                .map(|(k, val)| ((*k).to_owned(), vec![(*val).to_owned()]))
                .collect(),
            ..Parsed::default()
        }
    }
    fn leak(text: String) -> &'static str {
        Box::leak(text.into_boxed_str())
    }
    const CONFIG: Option<&str> = Some(r#"{"default_app":{"prod":"app_1"}}"#);
    const PWD: (&str, &str) = ("PWD", "/nonexistent-purchasely-dir");

    #[test]
    fn products_list_follows_the_pages() {
        use crate::core::app::testkit::runtime_with;
        let plans_a = leak(format!(
            r#"{{"plans":[{}]}}"#,
            coin_plan("coins_a", "com.x.a")
        ));
        let plans_b = leak(format!(
            r#"{{"plans":[{}]}}"#,
            coin_plan("coins_b", "com.x.b")
        ));
        let rows = leak(format!(
            r#"{{"status":"ready","pricings":[{},{}]}}"#,
            coin_row("coins_a"),
            coin_row("coins_b")
        ));
        let (mut rt, urls, _, out) = runtime_with(
            &[PWD],
            CONFIG,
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
                ("plan_pricings", 200, rows),
                ("product_id=prd_b", 200, plans_b),
                ("product_id=prd_a", 200, plans_a),
            ],
        );
        generate(&Parsed::default(), &mut rt).unwrap();
        let out = out.borrow().concat();
        assert!(out.contains("com.x.a") && out.contains("com.x.b"), "{out}");
        let urls = urls.borrow();
        let plan_reads = urls.iter().filter(|u| u.contains("/plans?")).count();
        assert_eq!(plan_reads, 2, "one plans read per product: {urls:?}");
    }

    #[test]
    fn promo_amount_comes_from_intro_price() {
        let promos = r#"[{"vendor_id":"free","appstore_offer_id":"freeOffer"},{"vendor_id":"paid","appstore_offer_id":"paidOffer"},{"vendor_id":"none","appstore_offer_id":"noneOffer"}]"#;
        let promo = |amount: Option<(f64, &str)>, offer: &str| {
            let (price, period) = amount
                .map_or(("null".to_owned(), "null".to_owned()), |(p, d)| {
                    (p.to_string(), format!("\"{d}\""))
                });
            v(&format!(
                r#"{{"plan_vendor_id":"monthly","platform":"APPLE_APP_STORE","country":"US","currency":"USD","price":null,"intro_price":{price},"intro_period":{period},"promo_offer_vendor_id":"{offer}"}}"#
            ))
        };
        let products = joined(
            vec![plan(
                "monthly",
                "RENEWING_SUBSCRIPTION",
                "P1M",
                1,
                "com.x.monthly",
                promos,
            )],
            ready(vec![
                apple("monthly", 9.99, None, None),
                promo(Some((0.0, "P1W")), "free"),
                promo(Some((1.99, "P1M")), "paid"),
                promo(None, "none"),
            ]),
        );
        let built = build_file(&products, "US", "USA").unwrap();
        let groups = list(get(&built.file, "subscriptionGroups"));
        let monthly = &list(get(&groups[0], "subscriptions"))[0];
        let offers = list(get(monthly, "adHocOffers"));
        assert_eq!(offers.len(), 2, "{offers:?}");
        assert_eq!(s(get(&offers[0], "paymentMode")), "free");
        assert_eq!(s(get(&offers[0], "subscriptionPeriod")), "P1W");
        assert!(
            matches!(&offers[0], Value::Object(o) if !o.iter().any(|(k, _)| k == "displayPrice"))
        );
        assert_eq!(s(get(&offers[1], "paymentMode")), "payUpFront");
        assert_eq!(s(get(&offers[1], "displayPrice")), "1.99");
        assert_eq!(s(get(&offers[1], "subscriptionPeriod")), "P1M");
        assert!(
            built.warnings.iter().any(|w| w.contains("noneOffer")),
            "{:?}",
            built.warnings
        );
    }

    #[test]
    fn a_paid_offer_warns_that_its_payment_mode_is_unknown() {
        let promos = r#"[{"vendor_id":"paid","appstore_offer_id":"paidOffer"}]"#;
        let paid_promo = v(
            r#"{"plan_vendor_id":"monthly","platform":"APPLE_APP_STORE","country":"US","price":null,"intro_price":1.99,"intro_period":"P1M","promo_offer_vendor_id":"paid"}"#,
        );
        let make = |intro: f64, promo: Option<Value>| {
            let mut rows = vec![apple("monthly", 9.99, Some((intro, "P3M")), None)];
            rows.extend(promo);
            let products = joined(
                vec![plan(
                    "monthly",
                    "RENEWING_SUBSCRIPTION",
                    "P1M",
                    1,
                    "com.x.monthly",
                    promos,
                )],
                ready(rows),
            );
            build_file(&products, "US", "USA").unwrap().warnings
        };
        let unknown = |w: &Vec<String>| {
            w.iter()
                .filter(|x| x.contains("payment mode unknown, written as payUpFront"))
                .count()
        };
        assert_eq!(unknown(&make(0.99, Some(paid_promo))), 2);
        assert_eq!(unknown(&make(0.0, None)), 0, "a free offer has no doubt");
    }

    #[test]
    fn a_base_row_without_an_amount_exits_9() {
        let intro_only = v(
            r#"{"plan_vendor_id":"monthly","platform":"APPLE_APP_STORE","country":"US","price":null,"intro_price":0.99,"intro_period":"P1M","promo_offer_vendor_id":null}"#,
        );
        let products = joined(
            vec![plan(
                "monthly",
                "RENEWING_SUBSCRIPTION",
                "P1M",
                1,
                "com.x.monthly",
                "[]",
            )],
            ready(vec![intro_only]),
        );
        let e = exit_of(build_file(&products, "US", "USA"));
        assert_eq!(e.exit, EXIT::PARTIAL);
    }

    fn set(plan: Value, key: &str, json: &str) -> Value {
        let Value::Object(mut items) = plan else {
            panic!("object")
        };
        items.retain(|(k, _)| k != key);
        items.push((key.to_owned(), v(json)));
        Value::Object(items)
    }
    fn number_of(file: &Value, sku: &str) -> Value {
        let groups = list(get(file, "subscriptionGroups"));
        let subs = list(get(&groups[0], "subscriptions"));
        let sub = subs
            .iter()
            .find(|x| s(get(x, "productID")) == sku)
            .expect(sku);
        get(sub, "groupNumber").clone()
    }

    #[test]
    fn group_numbers_rank_the_levels_from_the_top() {
        let sub = |vendor: &str, level: &str| {
            set(
                plan(
                    vendor,
                    "RENEWING_SUBSCRIPTION",
                    "P1M",
                    1,
                    &format!("com.x.{vendor}"),
                    "[]",
                ),
                "level",
                level,
            )
        };
        let vendors = ["basic", "pro", "max", "tie", "none", "bad"];
        let levels = ["1", "2", "3", "2", "null", "-1"];
        let plans: Vec<Value> = vendors.iter().zip(levels).map(|(n, l)| sub(n, l)).collect();
        let rows = vendors.iter().map(|n| apple(n, 9.99, None, None)).collect();
        let built = build_file(&joined(plans, ready(rows)), "US", "USA").unwrap();
        let n = |vendor: &str| number_of(&built.file, &format!("com.x.{vendor}"));
        assert_eq!(n("max"), Value::Number(1.0), "the top level is rank 1");
        assert_eq!(n("pro"), Value::Number(2.0));
        assert_eq!(n("tie"), Value::Number(2.0), "equal levels share a rank");
        assert_eq!(n("basic"), Value::Number(3.0));
        assert_eq!(n("none"), Value::Number(4.0));
        assert_eq!(n("bad"), Value::Number(4.0));
        let unknown = built
            .warnings
            .iter()
            .filter(|w| w.contains("level"))
            .count();
        assert_eq!(unknown, 2, "{:?}", built.warnings);
    }

    #[test]
    fn the_group_id_follows_the_product_id_not_the_name() {
        let one = |id: &str, name: &str, sku: &str| {
            let plans = vec![plan("m", "RENEWING_SUBSCRIPTION", "P1M", 1, sku, "[]")];
            let answers =
                BTreeMap::from([("APPLE_APP_STORE", ready(vec![apple("m", 1.0, None, None)]))]);
            (id.to_owned(), name.to_owned(), join(&plans, &answers))
        };
        let group_ids = |products: Vec<(String, String, Vec<Value>)>| {
            let built = build_file(&products, "US", "USA").unwrap();
            list(get(&built.file, "subscriptionGroups"))
                .iter()
                .map(|g| (s(get(g, "id")), s(get(g, "name"))))
                .collect::<Vec<_>>()
        };
        let two = group_ids(vec![
            one("prd_a", "Premium", "com.x.a"),
            one("prd_b", "Premium", "com.x.b"),
        ]);
        assert_eq!(two.len(), 2);
        assert_ne!(two[0].0, two[1].0, "same name, two products");
        let before = group_ids(vec![one("prd_a", "Premium", "com.x.a")]);
        let after = group_ids(vec![one("prd_a", "Pro", "com.x.a")]);
        assert_eq!(before[0].0, after[0].0, "a rename keeps the id");
        assert_eq!(after[0].1, "Pro");
    }

    #[test]
    fn a_plan_with_a_billing_or_period_the_file_cannot_hold_is_skipped() {
        let sub = |vendor: &str, period: &str| {
            plan(
                vendor,
                "RENEWING_SUBSCRIPTION",
                period,
                1,
                &format!("com.x.{vendor}"),
                "[]",
            )
        };
        let plans = vec![
            sub("ok", "P1M"),
            sub("weekly", "P1W"),
            set(
                sub("upfront", "P1Y"),
                "commitment_billing_type",
                r#""up_front""#,
            ),
            set(
                sub("monthlybill", "P1Y"),
                "commitment_billing_type",
                r#""monthly""#,
            ),
            sub("normal", "normal"),
            sub("blank", ""),
        ];
        let rows = ["ok", "weekly", "upfront", "monthlybill", "normal", "blank"]
            .iter()
            .map(|n| apple(n, 9.99, None, None))
            .collect();
        let built = build_file(&joined(plans, ready(rows)), "US", "USA").unwrap();
        let groups = list(get(&built.file, "subscriptionGroups"));
        let skus: Vec<_> = list(get(&groups[0], "subscriptions"))
            .iter()
            .map(|x| s(get(x, "productID")))
            .collect();
        assert_eq!(skus, vec!["com.x.ok", "com.x.weekly", "com.x.upfront"]);
        assert_eq!(built.skipped, vec!["monthlybill", "normal", "blank"]);
        for vendor in ["monthlybill", "normal", "blank"] {
            assert!(
                built.warnings.iter().any(|w| w.contains(vendor)),
                "{vendor}: {:?}",
                built.warnings
            );
        }
    }

    #[test]
    fn stale_prices_warn_with_the_plan_ids() {
        let products = joined(
            vec![plan("coins", "CONSUMABLE", "", 0, "com.x.coins", "[]")],
            Answer::Ready(true, vec![apple("coins", 0.99, None, None)]),
        );
        let built = build_file(&products, "US", "USA").unwrap();
        assert_eq!(
            list(get(&built.file, "products")).len(),
            1,
            "the file is still written"
        );
        let stale: Vec<_> = built
            .warnings
            .iter()
            .filter(|w| w.contains("stale"))
            .collect();
        assert_eq!(stale.len(), 1, "{:?}", built.warnings);
        assert!(stale[0].contains("coins"));
    }

    #[test]
    fn the_partial_error_holds_no_plan_notes() {
        let plans = vec![
            v(
                r#"{"id":"pln_1","vendor_id":"coins","name":"coins","product_type":"CONSUMABLE","level":0,"promo_offers":[],"internal_notes":"private note","stores":{"app_store":{"store_product_id":"com.x.coins"}}}"#,
            ),
            v(
                r#"{"id":"pln_2","vendor_id":"gems","name":"gems","product_type":"CONSUMABLE","level":0,"promo_offers":[],"internal_notes":"other note","stores":{"app_store":{"store_product_id":"com.x.gems"}}}"#,
            ),
        ];
        let answers = BTreeMap::from([(
            "APPLE_APP_STORE",
            ready(vec![apple("gems", 1.0, None, None)]),
        )]);
        let products = vec![(
            "prd_plus".to_owned(),
            "Plus".to_owned(),
            join(&plans, &answers),
        )];
        let e = exit_of(build_file(&products, "US", "USA"));
        assert_eq!(e.exit, EXIT::PARTIAL);
        let listed = list(e.extra.get("plans").expect("plans"));
        assert_eq!(listed.len(), 1, "only the affected plan");
        let Value::Object(fields) = &listed[0] else {
            panic!("object")
        };
        let mut keys: Vec<_> = fields.iter().map(|(k, _)| k.as_str()).collect();
        keys.sort();
        assert_eq!(keys, vec!["id", "prices", "sku", "vendor_id"]);
        let text = json::stringify(&Value::Array(listed.clone()), None).unwrap();
        assert!(!text.contains("note"), "{text}");
    }

    #[test]
    fn a_storefront_is_derived_only_for_the_us() {
        use crate::core::app::testkit::runtime_with;
        let run = |options: &[(&str, &str)], body: &'static str| {
            let (mut rt, urls, _, out) =
                runtime_with(&[PWD], CONFIG, vec![("/products?", 200, body)]);
            let r = generate(&parsed(options), &mut rt);
            let (urls, out) = (urls.borrow().len(), out.borrow().concat());
            (r, urls, out)
        };
        for options in [
            vec![("country", "FR")],
            vec![("country", "FR"), ("storefront", "FR")],
            vec![("country", "FR"), ("storefront", "fra")],
            vec![("country", "US"), ("storefront", "USAA")],
        ] {
            let (r, urls, _) = run(&options, r#"{"products":[]}"#);
            assert_eq!(r.unwrap_err().exit, EXIT::USAGE, "{options:?}");
            assert_eq!(urls, 0, "usage error before any fetch: {options:?}");
        }
        let (r, _, out) = run(
            &[("country", "FR"), ("storefront", "FRA")],
            r#"{"products":[]}"#,
        );
        r.unwrap();
        assert!(out.contains("\"_storefront\": \"FRA\""), "{out}");
        let (r, _, out) = run(&[], r#"{"products":[]}"#);
        r.unwrap();
        assert!(out.contains("\"_storefront\": \"USA\""), "{out}");
    }

    #[test]
    fn a_malformed_envelope_fails_before_the_file_is_written() {
        use crate::core::app::testkit::runtime_with;
        let file = std::env::temp_dir().join(format!("storekit-envelope-{}", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let out = file.to_str().unwrap();
        let cases: [(&str, &str); 3] = [
            ("{}", ""),
            (r#"{"products":null}"#, ""),
            (
                r#"{"products":[{"id":"prd_a","name":"A"}]}"#,
                r#"{"error":"x"}"#,
            ),
        ];
        for (products, plans) in cases {
            let (mut rt, _, _, _) = runtime_with(
                &[PWD],
                CONFIG,
                vec![("/products?", 200, products), ("/plans?", 200, plans)],
            );
            let r = generate(&parsed(&[("out", out)]), &mut rt);
            assert!(r.is_err(), "{products} {plans}");
            assert!(!file.exists(), "no file for {products} {plans}");
        }
        let (mut rt, _, _, _) = runtime_with(
            &[PWD],
            CONFIG,
            vec![("/products?", 200, r#"{"products":[]}"#)],
        );
        generate(&parsed(&[("out", out)]), &mut rt).unwrap();
        assert!(file.exists(), "a genuine empty array stays valid");
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn a_large_file_goes_to_the_cache_of_the_env_and_the_key() {
        use crate::core::app::testkit::runtime_with;
        let count = 700;
        let plans: Vec<String> = (0..count)
            .map(|i| coin_plan(&format!("c{i}"), &format!("com.x.c{i}")))
            .collect();
        let rows: Vec<String> = (0..count).map(|i| coin_row(&format!("c{i}"))).collect();
        let plans = leak(format!(r#"{{"plans":[{}]}}"#, plans.join(",")));
        let rows = leak(format!(
            r#"{{"status":"ready","pricings":[{}]}}"#,
            rows.join(",")
        ));
        let (mut rt, _, _, out) = runtime_with(
            &[PWD],
            CONFIG,
            vec![
                (
                    "/products?",
                    200,
                    r#"{"products":[{"id":"prd_a","name":"A"}]}"#,
                ),
                ("plan_pricings", 200, rows),
                ("/plans?", 200, plans),
            ],
        );
        generate(&Parsed::default(), &mut rt).unwrap();
        let out = out.borrow().concat();
        // On Windows the JSON path holds escaped backslashes: `\\prod\\`.
        assert!(
            (out.contains("/prod/") || out.contains(r"\\prod\\")) && !out.contains("anonymous"),
            "{out}"
        );
    }

    #[test]
    fn the_demo_gives_a_usable_file() {
        use crate::core::app::testkit::runtime_with;
        let (mut rt, _, _, out) = runtime_with(&[PWD, ("PURCHASELY_DEMO", "1")], None, vec![]);
        generate(&Parsed::default(), &mut rt).unwrap();
        let out = out.borrow().concat();
        assert!(out.contains("com.example.meditation.demo.monthly"), "{out}");
        assert!(
            out.contains("\"recurringSubscriptionPeriod\": \"P1Y\""),
            "{out}"
        );
    }
}
