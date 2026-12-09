//! `products show`: a product, its plans, and the price of each plan in one country.
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        errors::{CliError, EXIT, usage},
        json::Value,
        output::{self, EmitOptions},
        runtime::{self, Runtime},
    },
};
use std::collections::BTreeMap;

/// What one plan-pricings read answered.
pub enum Answer {
    /// The Backend builds the prices: retry in a few minutes.
    Pending,
    /// `stale`: the Backend serves rows older than its refresh time.
    Ready(bool, Vec<Value>),
}

pub(super) fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

/// Each store key of `stores`, with the `platform` value of the pricing rows.
const STORES: [(&str, &str); 5] = [
    ("app_store", "APPLE_APP_STORE"),
    ("play_store", "GOOGLE_PLAY_STORE"),
    ("stripe", "STRIPE"),
    ("amazon", "AMAZON_APP_STORE"),
    ("huawei", "HUAWEI_APP_GALLERY"),
];

fn sold(plan: &Value, key: &str) -> bool {
    match get(plan, "stores").and_then(|s| get(s, key)) {
        None | Some(Value::Null) => false,
        Some(Value::Array(items)) => !items.is_empty(),
        Some(_) => true,
    }
}

/// The `platform` value of each store that the plan is sold on, in a fixed order.
pub fn stores_of(plan: &Value) -> Vec<&'static str> {
    STORES
        .iter()
        .filter(|(key, _)| sold(plan, key))
        .map(|(_, platform)| *platform)
        .collect()
}

pub(super) fn text(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str)
}

/// Each plan, with `prices`: the rows of its vendor id (and Google base plan), `"unavailable"` or `"pending"`.
pub fn join(plans: &[Value], answers: &BTreeMap<&'static str, Answer>) -> Vec<Value> {
    plans
        .iter()
        .map(|plan| {
            let vendor = text(get(plan, "vendor_id"));
            let base = text(
                get(plan, "stores")
                    .and_then(|s| get(s, "play_store"))
                    .and_then(|d| get(d, "google_base_plan_id")),
            );
            let stores = stores_of(plan);
            let mut rows = Vec::new();
            let mut pending_stores = Vec::new();
            let mut stale = false;
            for platform in &stores {
                match answers.get(platform) {
                    Some(Answer::Pending) => {
                        pending_stores.push(Value::from((*platform).to_owned()))
                    }
                    Some(Answer::Ready(is_stale, all)) => {
                        stale |= *is_stale;
                        rows.extend(all.iter().filter(|r| {
                            text(get(r, "plan_vendor_id")) == vendor
                                && (*platform != "GOOGLE_PLAY_STORE"
                                    || base.is_none()
                                    || text(get(r, "google_base_plan_id")) == base)
                        }));
                    }
                    None => {}
                }
            }
            let all_pending = !pending_stores.is_empty() && pending_stores.len() == stores.len();
            let prices = if !rows.is_empty() {
                Value::Array(rows.into_iter().cloned().collect())
            } else if all_pending {
                Value::from("pending".to_owned())
            } else if stores.is_empty() {
                Value::Array(Vec::new())
            } else {
                Value::from("unavailable".to_owned())
            };
            let mut object = match plan {
                Value::Object(items) => items.clone(),
                _ => Vec::new(),
            };
            object.push(("prices".into(), prices));
            // Some prices are still being built: the list above is not complete.
            if !pending_stores.is_empty() && !all_pending {
                object.push(("pending_stores".into(), Value::Array(pending_stores)));
            }
            if stale {
                object.push(("stale".into(), Value::Bool(true)));
            }
            Value::Object(object)
        })
        .collect()
}

/// The columns of the `products show` table. The generic writer keeps only 6, which would drop `promo_offer`.
pub const TABLE_COLUMNS: [&str; 8] = [
    "plan",
    "store",
    "currency",
    "price",
    "intro_price",
    "intro_period",
    "promo_offer",
    "note",
];

/// The table of `products show`: one row per plan price, so the plans are not cut by the generic writer.
/// A plan without a price row gets one row with `"pending"`, `"unavailable"` or null as its price.
/// `note` tells that the prices of some stores are still pending, or that the rows are stale.
pub fn table_rows(plans: &[Value]) -> Value {
    let cell = |v: &Value, key: &str| get(v, key).cloned().unwrap_or(Value::Null);
    let mut rows = Vec::new();
    for plan in plans {
        let name = cell(plan, "vendor_id");
        let mut notes = Vec::new();
        if let Some(Value::Array(stores)) = get(plan, "pending_stores") {
            let stores: Vec<_> = stores.iter().filter_map(|s| text(Some(s))).collect();
            notes.push(format!("pending: {}", stores.join(", ")));
        }
        if matches!(get(plan, "stale"), Some(Value::Bool(true))) {
            notes.push("stale".to_owned());
        }
        let note = if notes.is_empty() {
            Value::Null
        } else {
            Value::from(notes.join("; "))
        };
        let line = |price: &Value, status: Option<Value>| {
            Value::Object(vec![
                ("plan".into(), name.clone()),
                ("store".into(), cell(price, "platform")),
                ("currency".into(), cell(price, "currency")),
                (
                    "price".into(),
                    status.unwrap_or_else(|| cell(price, "price")),
                ),
                ("intro_price".into(), cell(price, "intro_price")),
                ("intro_period".into(), cell(price, "intro_period")),
                ("promo_offer".into(), cell(price, "promo_offer_vendor_id")),
                ("note".into(), note.clone()),
            ])
        };
        match get(plan, "prices") {
            Some(Value::Array(prices)) if !prices.is_empty() => {
                rows.extend(prices.iter().map(|price| line(price, None)))
            }
            Some(status @ Value::String(_)) => rows.push(line(&Value::Null, Some(status.clone()))),
            _ => rows.push(line(&Value::Null, Some(Value::Null))),
        }
    }
    Value::Object(vec![("prices".into(), Value::Array(rows))])
}

fn show(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let id = p
        .arguments
        .first()
        .ok_or_else(|| usage("products show needs a product id."))?;
    if p.flag("dry-run") {
        return Err(usage(
            "products show sends several reads: use --dry-run on products get and plans list instead.",
        ));
    }
    let country = p.opt("country").unwrap_or("US").to_uppercase();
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
            .map(|(k, v)| (k.to_owned(), Value::from(v.to_owned())))
            .collect::<BTreeMap<_, _>>()
    };
    let product = super::apps::read(
        rt,
        p,
        "products",
        "get",
        object(vec![("application_id", &app), ("id", id)]),
    )?;
    let plans = super::apps::read(
        rt,
        p,
        "plans",
        "list",
        object(vec![("application_id", &app), ("product_id", id)]),
    )?;
    let plans = match get(&plans, "plans") {
        Some(Value::Array(items)) => items.clone(),
        _ => Vec::new(),
    };
    let mut answers = BTreeMap::new();
    for platform in STORES.iter().map(|(_, platform)| *platform) {
        if !plans.iter().any(|plan| stores_of(plan).contains(&platform)) {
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
                ("platform", platform),
                ("product_id", id),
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
        answers.insert(platform, answer);
    }
    let plans = join(&plans, &answers);
    let table = output::wants_table(&rt.d, p.opt("output"), p.opt("out"));
    let value = if table {
        table_rows(&plans)
    } else {
        Value::Object(vec![
            (
                "product".into(),
                get(&product, "product").cloned().unwrap_or(Value::Null),
            ),
            ("country".into(), Value::from(country)),
            ("plans".into(), Value::Array(plans)),
        ])
    };
    output::emit(
        &rt.d,
        &value,
        &EmitOptions {
            table,
            out: p.opt("out").map(str::to_owned),
            name: "products-show".into(),
            columns: table.then(|| TABLE_COLUMNS.map(String::from).to_vec()),
            width: rt.d.columns.unwrap_or(120) as usize,
            ..EmitOptions::default()
        },
    )
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    rt.taken.insert("products show".into());
    let mut leaf = Command::new("show")
        .description("A product with its plans and their prices in one country")
        .argument(Argument::required("<id>", "product public id"));
    runtime::add_globals(&mut leaf);
    leaf.options.push(OptionDef::value(
        "--app <app_id>",
        "application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps use`, then the first app of the key",
    ));
    leaf.options.push(
        OptionDef::value("--country <code>", "ISO 3166 country code of the prices").default("US"),
    );
    leaf = leaf.after_help(
        "\nSends products get, plans list, then one plan_pricings read per store of the plans.\nEach plan has prices: a list of rows, \"unavailable\" (the store has no price in this country), or\n\"pending\" (the Backend builds the prices: retry in a few minutes). stores is the raw value of plans list.\n\nExample:\n  purchasely products show prod_xxx --country FR\n",
    );
    runtime::group(program, "products")
        .commands
        .push(leaf.action(show));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{app::testkit::runtime_with, json};

    fn v(text: &str) -> Value {
        json::parse(text).unwrap()
    }
    fn row(vendor: &str, platform: &str, base: Option<&str>, offer: Option<&str>) -> Value {
        v(&format!(
            r#"{{"plan_vendor_id":"{vendor}","platform":"{platform}","google_base_plan_id":{},"promo_offer_vendor_id":{},"price":4.99}}"#,
            base.map_or("null".into(), |b| format!("\"{b}\"")),
            offer.map_or("null".into(), |b| format!("\"{b}\""))
        ))
    }
    fn prices(plan: &Value) -> &Value {
        get(plan, "prices").expect("prices")
    }

    #[test]
    fn show_joins_prices_by_vendor_and_base_plan() {
        let plans = vec![
            v(
                r#"{"vendor_id":"monthly","stores":{"play_store":{"google_base_plan_id":"m-base"},"app_store":{"store_product_id":"x"},"stripe":[]}}"#,
            ),
            v(
                r#"{"vendor_id":"yearly","stores":{"play_store":{"google_base_plan_id":"y-base"},"app_store":null}}"#,
            ),
        ];
        let answers = BTreeMap::from([
            (
                "GOOGLE_PLAY_STORE",
                Answer::Ready(
                    false,
                    vec![
                        row("monthly", "GOOGLE_PLAY_STORE", Some("m-base"), None),
                        row(
                            "monthly",
                            "GOOGLE_PLAY_STORE",
                            Some("m-base"),
                            Some("welcome"),
                        ),
                        row("monthly", "GOOGLE_PLAY_STORE", Some("other-base"), None),
                        row("yearly", "GOOGLE_PLAY_STORE", Some("y-base"), None),
                    ],
                ),
            ),
            (
                "APPLE_APP_STORE",
                Answer::Ready(false, vec![row("monthly", "APPLE_APP_STORE", None, None)]),
            ),
        ]);
        let joined = join(&plans, &answers);
        let Value::Array(monthly) = prices(&joined[0]) else {
            panic!("monthly prices are a list")
        };
        assert_eq!(
            monthly.len(),
            3,
            "2 Play rows of m-base (one offer) + 1 App Store row"
        );
        assert!(monthly.iter().any(|r| {
            get(r, "promo_offer_vendor_id")
                .and_then(Value::as_str)
                .as_deref()
                == Some("welcome")
        }));
        assert!(!monthly.iter().any(|r| {
            get(r, "google_base_plan_id")
                .and_then(Value::as_str)
                .as_deref()
                == Some("other-base")
        }));
        let Value::Array(yearly) = prices(&joined[1]) else {
            panic!("yearly prices are a list")
        };
        assert_eq!(yearly.len(), 1);
    }

    #[test]
    fn show_marks_prices_unavailable() {
        let plans = vec![v(
            r#"{"vendor_id":"monthly","stores":{"app_store":{"store_product_id":"x"}}}"#,
        )];
        let answers = BTreeMap::from([("APPLE_APP_STORE", Answer::Ready(false, vec![]))]);
        let joined = join(&plans, &answers);
        assert_eq!(prices(&joined[0]).as_str().as_deref(), Some("unavailable"));
    }

    #[test]
    fn show_keeps_rows_and_lists_pending_stores() {
        let plans = vec![
            v(
                r#"{"vendor_id":"monthly","stores":{"app_store":{"store_product_id":"x"},"play_store":{"google_base_plan_id":null}}}"#,
            ),
            v(r#"{"vendor_id":"lonely","stores":{"play_store":{"google_base_plan_id":null}}}"#),
        ];
        let answers = BTreeMap::from([
            (
                "APPLE_APP_STORE",
                Answer::Ready(true, vec![row("monthly", "APPLE_APP_STORE", None, None)]),
            ),
            ("GOOGLE_PLAY_STORE", Answer::Pending),
        ]);
        let joined = join(&plans, &answers);
        let Value::Array(rows) = prices(&joined[0]) else {
            panic!("the App Store rows stay")
        };
        assert_eq!(rows.len(), 1);
        let pending = get(&joined[0], "pending_stores").expect("pending_stores");
        assert_eq!(
            json::stringify(pending, None).unwrap(),
            r#"["GOOGLE_PLAY_STORE"]"#
        );
        assert!(matches!(get(&joined[0], "stale"), Some(Value::Bool(true))));
        assert_eq!(prices(&joined[1]).as_str().as_deref(), Some("pending"));
        assert!(get(&joined[1], "stale").is_none());
    }

    #[test]
    fn show_marks_prices_pending() {
        let plans = vec![v(
            r#"{"vendor_id":"monthly","stores":{"app_store":{"store_product_id":"x"}}}"#,
        )];
        let answers = BTreeMap::from([("APPLE_APP_STORE", Answer::Pending)]);
        let joined = join(&plans, &answers);
        assert_eq!(prices(&joined[0]).as_str().as_deref(), Some("pending"));
    }

    #[test]
    fn show_queries_stripe_for_a_stripe_only_plan() {
        let (mut rt, urls, _, out) = runtime_with(
            &[("PWD", "/nonexistent-purchasely-dir")],
            Some(r#"{"default_app":{"prod":"app_1"}}"#),
            vec![
                (
                    "plan_pricings",
                    200,
                    r#"{"status":"ready","stale":false,"pricings":[{"plan_vendor_id":"web","platform":"STRIPE","country":"US","currency":"USD","price":9.99}]}"#,
                ),
                (
                    "/plans?",
                    200,
                    r#"{"plans":[{"vendor_id":"web","stores":{"app_store":null,"play_store":null,"stripe":[{"stripe_price_id":"price_1"}]}}]}"#,
                ),
                (
                    "/products/",
                    200,
                    r#"{"product":{"id":"prod_1","name":"Pro"}}"#,
                ),
            ],
        );
        let mut p = Parsed::default();
        p.arguments.push("prod_1".into());
        show(&p, &mut rt).unwrap();
        let urls = urls.borrow();
        let pricing: Vec<_> = urls
            .iter()
            .filter(|u| u.contains("plan_pricings"))
            .collect();
        assert_eq!(pricing.len(), 1, "{urls:?}");
        assert!(
            pricing[0].contains("platform=STRIPE") && pricing[0].contains("country=US"),
            "{urls:?}"
        );
        assert!(pricing[0].contains("product_id=prod_1"), "{urls:?}");
        let out = out.borrow().concat();
        assert!(out.contains("\"price\": 9.99"), "{out}");
    }

    #[test]
    fn show_table_keeps_the_offer_and_the_stale_note() {
        let (mut rt, _, _, out) = runtime_with(
            &[("PWD", "/nonexistent-purchasely-dir")],
            Some(r#"{"default_app":{"prod":"app_1"}}"#),
            vec![
                (
                    "plan_pricings",
                    200,
                    r#"{"status":"ready","stale":true,"pricings":[{"plan_vendor_id":"web","platform":"STRIPE","country":"US","currency":"USD","price":9.99,"promo_offer_vendor_id":"welcome"}]}"#,
                ),
                (
                    "/plans?",
                    200,
                    r#"{"plans":[{"vendor_id":"web","stores":{"app_store":null,"play_store":null,"stripe":[{"stripe_price_id":"price_1"}]}}]}"#,
                ),
                (
                    "/products/",
                    200,
                    r#"{"product":{"id":"prod_1","name":"Pro"}}"#,
                ),
            ],
        );
        let mut p = Parsed::default();
        p.arguments.push("prod_1".into());
        p.options.insert("output".into(), vec!["table".into()]);
        show(&p, &mut rt).unwrap();
        let out = out.borrow().concat();
        assert!(out.contains("welcome") && out.contains("stale"), "{out}");
    }

    #[test]
    fn table_has_one_row_per_plan_price() {
        let plans = vec![
            v(
                r#"{"vendor_id":"monthly","prices":[{"platform":"APPLE_APP_STORE","currency":"USD","price":4.99},{"platform":"GOOGLE_PLAY_STORE","currency":"USD","price":5.49}]}"#,
            ),
            v(r#"{"vendor_id":"yearly","prices":"pending"}"#),
            v(r#"{"vendor_id":"web","prices":[]}"#),
        ];
        let Value::Object(root) = table_rows(&plans) else {
            panic!("object")
        };
        let Some((_, Value::Array(rows))) = root.first() else {
            panic!("rows")
        };
        let plan_price: Vec<_> = rows
            .iter()
            .map(|r| {
                (
                    text(get(r, "plan")),
                    json::stringify(get(r, "price").unwrap(), None).unwrap(),
                )
            })
            .collect();
        assert_eq!(
            plan_price,
            vec![
                (Some("monthly".into()), "4.99".into()),
                (Some("monthly".into()), "5.49".into()),
                (Some("yearly".into()), "\"pending\"".into()),
                (Some("web".into()), "null".into()),
            ]
        );
        let grid = output::to_table_value(&table_rows(&plans), None, 120).unwrap();
        assert!(
            grid.contains("GOOGLE_PLAY_STORE") && grid.contains("yearly"),
            "{grid}"
        );
    }
}
