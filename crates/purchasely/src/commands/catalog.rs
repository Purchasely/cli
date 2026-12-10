//! `catalog plan`: read a catalog file, compare it with the products and plans of an app, and record the
//! missing products, plans and store distributions in a plan file. Nothing is sent: a person reads the plan,
//! then runs `apply`. Writes go to Purchasely only, never to a store.
//!
//! The file comes from `catalog pull`, which the person completes: `level`, `product_type` and the other
//! fields that a store does not hold. One run plans one phase. Products come first, then plans, then
//! distributions, because each phase needs the public id of the one before. Run plan and apply again until
//! both counts are 0.
use super::{
    apps,
    products::{get, text},
};
use crate::{
    cli::{Argument, Command, OptionDef, Parsed},
    core::{
        app,
        errors::{CliError, EXIT, usage},
        json::{self, Value},
        output::{self, EmitOptions},
        runtime::{self, Runtime},
    },
    management::{
        exec,
        request::{self, base_url, encode_component},
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const SUBSCRIPTIONS: [&str; 2] = ["RENEWING_SUBSCRIPTION", "NON_RENEWING_SUBSCRIPTION"];
const TYPES: [&str; 4] = [
    "CONSUMABLE",
    "NON_CONSUMABLE",
    "NON_RENEWING_SUBSCRIPTION",
    "RENEWING_SUBSCRIPTION",
];
const RENEWING: &str = "RENEWING_SUBSCRIPTION";

fn s(v: &str) -> Value {
    Value::from(v.to_owned())
}
fn object(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}
/// The Backend deletes every character of a vendor ID outside this alphabet before it stores the ID.
fn stored_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}
fn stored(id: &str) -> String {
    id.chars().filter(|c| stored_char(*c)).collect()
}
fn copy(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or(Value::Null)
}

// ---- the catalog file, from the catalog reads ----

fn row(
    sku: &str,
    name: &str,
    vendor: &str,
    product_type: Value,
    period: Value,
    level: Value,
    compat: Value,
) -> Vec<(String, Value)> {
    [
        ("store_product_id", s(sku)),
        ("vendor_id", s(&stored(vendor))),
        ("name", s(name)),
        ("product_type", product_type),
        ("period_type", period),
        ("level", level),
        ("commitment_billing_type", Value::Null),
        ("google_base_plan_backwards_compatible", compat),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v))
    .collect()
}
fn product(vendor: &str, name: &str, plans: Vec<Value>) -> Value {
    object(vec![
        ("vendor_id", s(&stored(vendor))),
        ("name", s(name)),
        ("plans", Value::Array(plans)),
    ])
}
fn file(store: &str, products: Vec<Value>) -> Value {
    object(vec![
        ("version", Value::Number(1.0)),
        ("store", s(store)),
        ("products", Value::Array(products)),
    ])
}

/// The catalog file of an App Store app, from the records of the three catalog reads. One product per
/// subscription group (its vendor ID is the reference name of the group) and one per in-app purchase.
/// `level` is the suggested Purchasely level of a subscription, else null.
pub fn apple_catalog(groups: &[Value], subscriptions: &[Value], in_app: &[Value]) -> Value {
    let mut by_group: Vec<(String, String, Vec<Value>)> = groups
        .iter()
        .filter_map(|g| {
            let id = text(get(g, "apple_id"))?;
            Some((id.clone(), text(get(g, "name")).unwrap_or(id), vec![]))
        })
        .collect();
    for sub in subscriptions {
        let group = text(get(sub, "subscription_group_id")).unwrap_or_default();
        let at = by_group
            .iter()
            .position(|g| g.0 == group)
            .unwrap_or_else(|| {
                by_group.push((group.clone(), group.clone(), vec![]));
                by_group.len() - 1
            });
        let sku = text(get(sub, "store_product_id")).unwrap_or_default();
        let name = text(get(sub, "name")).unwrap_or_else(|| sku.clone());
        by_group[at].2.push(Value::Object(row(
            &sku,
            &name,
            &sku,
            copy(get(sub, "product_type")),
            copy(get(sub, "period_type")),
            copy(get(sub, "suggested_purchasely_level")),
            Value::Null,
        )));
    }
    let mut products: Vec<Value> = by_group
        .into_iter()
        .map(|(_, name, plans)| product(&name, &name, plans))
        .collect();
    for purchase in in_app {
        let sku = text(get(purchase, "store_product_id")).unwrap_or_default();
        let name = text(get(purchase, "name")).unwrap_or_else(|| sku.clone());
        let plan = row(
            &sku,
            &name,
            &sku,
            copy(get(purchase, "product_type")),
            Value::Null,
            Value::Null,
            Value::Null,
        );
        products.push(product(&sku, &name, vec![Value::Object(plan)]));
    }
    file("app_store", products)
}

/// The first listing title, else the product id.
fn listing_title(record: &Value, id: &str) -> String {
    match get(record, "listings") {
        Some(Value::Array(l)) => l.iter().find_map(|l| text(get(l, "title"))),
        _ => None,
    }
    .unwrap_or_else(|| id.to_owned())
}

/// The catalog file of a Play app, from the records of the two catalog reads. One product per subscription
/// with one plan per base plan (SKU `productId:basePlanId`), and one product per one-time product (bare
/// SKU). The levels and the one-time types stay null: the person chooses. A prepaid or installments base plan
/// gets no type and a note. The flag of a renewing base plan is the observed `legacyCompatible`, else null.
pub fn google_catalog(subscriptions: &[Value], one_time: &[Value]) -> Value {
    let mut products = Vec::new();
    for sub in subscriptions {
        let id = text(get(sub, "product_id")).unwrap_or_default();
        let plans = match get(sub, "base_plans") {
            Some(Value::Array(plans)) => plans.as_slice(),
            _ => &[],
        };
        let plans = plans
            .iter()
            .map(|bp| {
                let base = text(get(bp, "base_plan_id")).unwrap_or_default();
                let sku = format!("{id}:{base}");
                let vendor = format!("{id}_{base}");
                let name = format!("{} {base}", listing_title(sub, &id));
                match get(bp, "auto_renewing") {
                    Some(auto @ Value::Object(_)) => Value::Object(row(
                        &sku,
                        &name,
                        &vendor,
                        s(RENEWING),
                        copy(get(auto, "billingPeriodDuration")),
                        Value::Null,
                        copy(get(auto, "legacyCompatible")),
                    )),
                    _ => {
                        let kind = ["prepaid", "installments"]
                            .into_iter()
                            .find(|k| get(bp, k).is_some())
                            .unwrap_or("non auto-renewing");
                        let mut plan = row(
                            &sku,
                            &name,
                            &vendor,
                            Value::Null,
                            Value::Null,
                            Value::Null,
                            Value::Null,
                        );
                        plan.push((
                            "note".into(),
                            s(&format!("{kind} base plan: choose the product type")),
                        ));
                        Value::Object(plan)
                    }
                }
            })
            .collect();
        products.push(product(&id, &listing_title(sub, &id), plans));
    }
    for item in one_time {
        let id = text(get(item, "productId")).unwrap_or_default();
        let name = listing_title(item, &id);
        let plan = row(
            &id,
            &name,
            &id,
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
        );
        products.push(product(&id, &name, vec![Value::Object(plan)]));
    }
    file("play_store", products)
}

// ---- catalog plan ----

struct FilePlan {
    sku: String,
    vendor_id: String,
    name: String,
    product_type: String,
    period_type: Option<String>,
    level: i64,
    commitment: Option<String>,
    compat: Option<bool>,
}
struct FileProduct {
    vendor_id: String,
    name: String,
    plans: Vec<FilePlan>,
}
struct Catalog {
    store: String,
    products: Vec<FileProduct>,
}

fn need(problems: &mut Vec<String>, label: &str, key: &str, v: Option<String>) -> String {
    let v = v.filter(|v| !v.is_empty());
    if v.is_none() {
        problems.push(format!("{label}: {key} is required."));
    }
    v.unwrap_or_default()
}

/// The catalog file, checked by product type before anything is read from the Backend.
fn read_catalog(value: &Value) -> Result<Catalog, CliError> {
    let mut problems = Vec::new();
    if !matches!(get(value, "version"), Some(Value::Number(n)) if *n == 1.0) {
        problems.push("The catalog file needs \"version\": 1.".to_owned());
    }
    let store = text(get(value, "store")).unwrap_or_default();
    if !matches!(store.as_str(), "app_store" | "play_store") {
        problems.push("The catalog file needs \"store\": app_store or play_store.".to_owned());
    }
    let mut products = Vec::new();
    match get(value, "products") {
        Some(Value::Array(list)) => {
            for (i, item) in list.iter().enumerate() {
                products.push(read_product(&mut problems, &store, i, item));
            }
        }
        _ => problems.push("The catalog file needs a \"products\" array.".to_owned()),
    }
    for p in &products {
        for id in std::iter::once(&p.vendor_id).chain(p.plans.iter().map(|plan| &plan.vendor_id)) {
            if !id.chars().all(stored_char) {
                problems.push(format!(
                    "vendor_id \"{id}\" has a character outside 0-9, A-Z, a-z, _ and -: the Backend would delete it."
                ));
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut again = |kind: &str, v: &str| {
        if !v.is_empty() && !seen.insert(format!("{kind} {v}")) {
            problems.push(format!(
                "{kind} \"{v}\" appears more than once in the file."
            ));
        }
    };
    for p in &products {
        again("product vendor_id", &p.vendor_id);
        for plan in &p.plans {
            again("plan vendor_id", &plan.vendor_id);
            again("store_product_id", &plan.sku);
        }
    }
    if problems.is_empty() {
        Ok(Catalog { store, products })
    } else {
        Err(CliError::new(EXIT::USAGE, "USAGE", problems))
    }
}

fn read_product(problems: &mut Vec<String>, store: &str, i: usize, item: &Value) -> FileProduct {
    let mut label = format!("products[{i}]");
    let vendor_id = need(problems, &label, "vendor_id", text(get(item, "vendor_id")));
    if !vendor_id.is_empty() {
        label = format!("product {vendor_id}");
    }
    let name = need(problems, &label, "name", text(get(item, "name")));
    let mut plans = Vec::new();
    match get(item, "plans") {
        Some(Value::Array(list)) => {
            for (j, plan) in list.iter().enumerate() {
                plans.push(read_plan(
                    problems,
                    store,
                    &format!("{label} plans[{j}]"),
                    plan,
                ));
            }
        }
        _ => problems.push(format!("{label}: plans is required.")),
    }
    FileProduct {
        vendor_id,
        name,
        plans,
    }
}

fn read_plan(problems: &mut Vec<String>, store: &str, at: &str, item: &Value) -> FilePlan {
    let vendor_id = need(problems, at, "vendor_id", text(get(item, "vendor_id")));
    let label = if vendor_id.is_empty() {
        at.to_owned()
    } else {
        format!("plan {vendor_id}")
    };
    let sku = need(
        problems,
        &label,
        "store_product_id",
        text(get(item, "store_product_id")),
    );
    let name = need(problems, &label, "name", text(get(item, "name")));
    let product_type = text(get(item, "product_type")).unwrap_or_default();
    let known = TYPES.contains(&product_type.as_str());
    if !known {
        problems.push(format!(
            "{label}: product_type is required, one of {}.",
            TYPES.join(", ")
        ));
    }
    let level = match get(item, "level") {
        Some(Value::Number(n)) if n.fract() == 0.0 => *n as i64,
        _ => {
            problems.push(format!("{label}: level is required, an integer."));
            0
        }
    };
    let period_type = text(get(item, "period_type")).filter(|v| !v.is_empty());
    let commitment = text(get(item, "commitment_billing_type")).filter(|v| !v.is_empty());
    let compat = match get(item, "google_base_plan_backwards_compatible") {
        Some(Value::Bool(b)) => Some(*b),
        _ => None,
    };
    if known {
        let subscription = SUBSCRIPTIONS.contains(&product_type.as_str());
        if subscription && period_type.is_none() {
            problems.push(format!(
                "{label}: period_type is required for a subscription."
            ));
        }
        if !subscription && period_type.is_some() {
            problems.push(format!(
                "{label}: period_type must be absent for a one-time plan."
            ));
        }
        let renewing = product_type == RENEWING;
        if renewing && period_type.as_deref() == Some("P1Y") && commitment.is_none() {
            problems.push(format!(
                "{label}: commitment_billing_type is required for a yearly renewing plan."
            ));
        }
        if renewing && store == "play_store" && compat.is_none() {
            problems.push(format!(
                "{label}: google_base_plan_backwards_compatible is required for a renewing Play plan."
            ));
        }
    }
    FilePlan {
        sku,
        vendor_id,
        name,
        product_type,
        period_type,
        level,
        commitment,
        compat,
    }
}

struct LiveProduct {
    id: String,
    vendor_id: String,
}
struct LivePlan {
    id: String,
    vendor_id: String,
    product_id: String,
    /// What the plans read returns; None when it returns nothing.
    product_type: Option<String>,
    period_type: Option<String>,
    /// The plan has a distribution for the store of the file.
    has_distribution: bool,
    /// Its SKU as the file writes it.
    sku: Option<String>,
}

/// The distribution of a plan for one store, with the SKU as the file writes it: App Store as it is; Play
/// `{store_product_id before ":"}:{google_base_plan_id}` for a subscription, the bare SKU for a one-time product.
fn live_distribution(plan: &Value, store: &str) -> (bool, Option<String>) {
    let Some(d) = get(plan, "stores")
        .and_then(|st| get(st, store))
        .filter(|d| matches!(d, Value::Object(_)))
    else {
        return (false, None);
    };
    let sku = text(get(d, "store_product_id")).filter(|v| !v.is_empty());
    let base = text(get(d, "google_base_plan_id")).filter(|v| !v.is_empty());
    let sku = match (store, sku, base) {
        ("play_store", Some(sku), Some(base)) => Some(format!(
            "{}:{base}",
            sku.split(':').next().unwrap_or_default()
        )),
        (_, sku, _) => sku,
    };
    (true, sku)
}

fn malformed(what: &str) -> CliError {
    CliError::new(
        EXIT::GENERIC,
        "MALFORMED_RESPONSE",
        vec![format!(
            "The {what} answer is not a list. The CLI wrote no plan."
        )],
    )
}

/// Every product of the app, then the plans of each product.
fn load(
    rt: &Runtime,
    p: &Parsed,
    app: &str,
    store: &str,
) -> Result<(Vec<LiveProduct>, Vec<LivePlan>), CliError> {
    let values = |pairs: Vec<(&str, Value)>| {
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect::<BTreeMap<_, _>>()
    };
    let mut products = Vec::new();
    for page in 1.. {
        let body = apps::read(
            rt,
            p,
            "products",
            "list",
            values(vec![
                ("application_id", s(app)),
                ("page", Value::Number(page as f64)),
            ]),
        )?;
        let Some(Value::Array(list)) = get(&body, "products") else {
            return Err(malformed("products list"));
        };
        for item in list {
            if let (Some(id), Some(vendor_id)) =
                (text(get(item, "id")), text(get(item, "vendor_id")))
            {
                products.push(LiveProduct { id, vendor_id });
            }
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
    let mut plans = Vec::new();
    for product in &products {
        let body = apps::read(
            rt,
            p,
            "plans",
            "list",
            values(vec![
                ("application_id", s(app)),
                ("product_id", s(&product.id)),
            ]),
        )?;
        let Some(Value::Array(list)) = get(&body, "plans") else {
            return Err(malformed("plans list"));
        };
        for item in list {
            let (has_distribution, sku) = live_distribution(item, store);
            plans.push(LivePlan {
                id: text(get(item, "id")).unwrap_or_default(),
                vendor_id: text(get(item, "vendor_id")).unwrap_or_default(),
                product_id: product.id.clone(),
                product_type: text(get(item, "product_type")),
                period_type: text(get(item, "period_type")),
                has_distribution,
                sku,
            });
        }
    }
    Ok((products, plans))
}

/// A write that the plan records. A plan and a distribution name the public id of their parent.
enum Step<'a> {
    Product(&'a FileProduct),
    Plan(String, &'a FilePlan),
    Distribution(String, &'a FilePlan),
}

/// What the file adds, in phases. `blocked` counts the plans and distributions that wait for a parent that
/// does not exist yet. Every conflict is returned, and no step: a file that clashes with the app plans nothing.
fn diff<'a>(
    catalog: &'a Catalog,
    products: &[LiveProduct],
    plans: &[LivePlan],
) -> Result<(Vec<Step<'a>>, usize), Vec<String>> {
    let store = &catalog.store;
    let (mut new_products, mut new_plans, mut new_distributions) = (vec![], vec![], vec![]);
    let (mut blocked, mut conflicts) = (0, vec![]);
    for fp in &catalog.products {
        let live = products.iter().find(|l| l.vendor_id == fp.vendor_id);
        for plan in &fp.plans {
            let under_file_product = |e: &LivePlan| live.is_some_and(|l| l.id == e.product_id);
            if let Some(e) = plans.iter().find(|e| e.sku.as_deref() == Some(&plan.sku)) {
                if e.vendor_id != plan.vendor_id || !under_file_product(e) {
                    conflicts.push(format!(
                        "SKU {} is on the live plan {} ({}). The file puts it on plan {} of product {}.",
                        plan.sku, e.vendor_id, e.id, plan.vendor_id, fp.vendor_id
                    ));
                }
            } else if let Some(e) = plans.iter().find(|e| e.vendor_id == plan.vendor_id) {
                if !under_file_product(e) {
                    conflicts.push(format!(
                        "Plan {} exists as {} under another product. The file puts it under {}.",
                        plan.vendor_id, e.id, fp.vendor_id
                    ));
                } else if let Some((field, live, file)) = [
                    ("product_type", &e.product_type, Some(&plan.product_type)),
                    ("period_type", &e.period_type, plan.period_type.as_ref()),
                ]
                .into_iter()
                .find(|(_, live, file)| live.is_some() && live.as_ref() != *file)
                {
                    conflicts.push(format!(
                        "Plan {} ({}) has {field} {} on the live app. The file has {}.",
                        plan.vendor_id,
                        e.id,
                        live.as_deref().unwrap_or_default(),
                        file.map_or("(empty)", String::as_str)
                    ));
                } else if e.has_distribution {
                    conflicts.push(format!(
                        "Plan {} ({}) has the {store} SKU {}. The file has {}.",
                        plan.vendor_id,
                        e.id,
                        e.sku.as_deref().unwrap_or("(empty)"),
                        plan.sku
                    ));
                } else {
                    new_distributions.push(Step::Distribution(e.id.clone(), plan));
                }
            } else if let Some(l) = live {
                new_plans.push(Step::Plan(l.id.clone(), plan));
                blocked += 1;
            } else {
                blocked += 2;
            }
        }
        if live.is_none() {
            new_products.push(Step::Product(fp));
        }
    }
    if conflicts.is_empty() {
        new_products.extend(new_plans);
        new_products.extend(new_distributions);
        Ok((new_products, blocked))
    } else {
        Err(conflicts)
    }
}

fn plan_body(plan: &FilePlan, product_id: &str) -> Value {
    let mut body = vec![
        ("product_id", s(product_id)),
        ("name", s(&plan.name)),
        ("vendor_id", s(&plan.vendor_id)),
        ("product_type", s(&plan.product_type)),
        ("level", Value::Number(plan.level as f64)),
    ];
    if let Some(period) = &plan.period_type {
        body.push(("period_type", s(period)));
    }
    if let Some(commitment) = &plan.commitment {
        body.push(("commitment_billing_type", s(commitment)));
    }
    object(body)
}

fn distribution_body(store: &str, plan: &FilePlan) -> Value {
    let mut body = vec![
        ("store", s(store)),
        ("store_product_id", s(&plan.sku)),
        // Refuses a collision: the plan is planned only when it has no distribution for this store.
        ("only_if_new", Value::Bool(true)),
    ];
    if let (true, Some(compat)) = (
        store == "play_store" && plan.product_type == RENEWING,
        plan.compat,
    ) {
        body.push(("google_base_plan_backwards_compatible", Value::Bool(compat)));
    }
    object(body)
}

/// Every record of a catalog read: follows `meta.next_cursor` while `meta.has_more`.
fn read_all(
    rt: &Runtime,
    p: &Parsed,
    app: &str,
    resource: &str,
    action: &str,
    root: &str,
) -> Result<Vec<Value>, CliError> {
    let mut records = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let mut values = BTreeMap::from([
            ("application_id".to_owned(), s(app)),
            ("limit".to_owned(), Value::Number(200.0)),
        ]);
        if let Some(c) = &cursor {
            values.insert("cursor".into(), s(c));
        }
        let body = apps::read(rt, p, resource, action, values)?;
        let Some(Value::Array(list)) = get(&body, root) else {
            return Err(malformed(&format!("{resource} {action}")));
        };
        records.extend(list.iter().cloned());
        let meta = get(&body, "meta");
        let more = matches!(
            meta.and_then(|m| get(m, "has_more")),
            Some(Value::Bool(true))
        );
        cursor = meta.and_then(|m| text(get(m, "next_cursor")));
        if !more || cursor.is_none() {
            return Ok(records);
        }
    }
}

fn pull(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    if p.flag("dry-run") {
        return Err(usage(
            "catalog pull sends several reads and sends no write: drop --dry-run.",
        ));
    }
    let store = p.opt("store").unwrap_or_default();
    let env = rt.env(p.opt("env"))?;
    let resolved = app::saved_app(&rt.d.env, &rt.cfg, p.opt("app"), &env)
        .ok_or_else(|| usage("--app is required for catalog pull."))?;
    let app = resolved.id;
    let file = match store {
        "app_store" => apple_catalog(
            &read_all(
                rt,
                p,
                &app,
                "apple-catalog",
                "subscription-groups",
                "subscription_groups",
            )?,
            &read_all(
                rt,
                p,
                &app,
                "apple-catalog",
                "subscriptions",
                "subscriptions",
            )?,
            &read_all(
                rt,
                p,
                &app,
                "apple-catalog",
                "in-app-purchases",
                "in_app_purchases",
            )?,
        ),
        "play_store" => google_catalog(
            &read_all(
                rt,
                p,
                &app,
                "google-catalog",
                "subscriptions",
                "subscriptions",
            )?,
            &read_all(
                rt,
                p,
                &app,
                "google-catalog",
                "one-time-products",
                "one_time_products",
            )?,
        ),
        _ => return Err(usage("--store must be app_store or play_store.")),
    };
    let key = exec::context(rt, &exec::Globals::from(p))?.key;
    output::emit(
        &rt.d,
        &file,
        &EmitOptions {
            out: p.opt("out").map(str::to_owned),
            env,
            key,
            name: "catalog".into(),
            ..EmitOptions::default()
        },
    )
}

fn plan(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    if p.flag("dry-run") {
        return Err(usage(
            "catalog plan sends several reads and writes only the plan file: use --plan <file>, not --dry-run.",
        ));
    }
    let path = p
        .arguments
        .first()
        .ok_or_else(|| usage("missing catalog file"))?;
    let plan_file = p
        .opt("plan")
        .ok_or_else(|| usage("--plan <file> is required: the plan file to write."))?;
    if p.opt("env").is_none() {
        return Err(CliError::new(
            EXIT::REFUSED,
            "REFUSED",
            vec!["A write needs --env prod or --env staging. Add it, also with --dry-run.".into()],
        ));
    }
    let env = rt.env(p.opt("env"))?;
    // A write never uses the first app of the key: the app must be named.
    let resolved = app::saved_app(&rt.d.env, &rt.cfg, p.opt("app"), &env)
        .ok_or_else(|| usage("--app is required for catalog plan."))?;
    if resolved.source != "flag" {
        rt.d.host
            .stderr(&format!("app={} source={}\n", resolved.id, resolved.source));
    }
    let app = resolved.id;
    exec::allowlist(
        rt,
        &env,
        &format!(
            "{}/management/v1/applications/{}/products",
            base_url(&env),
            encode_component(&app)
        ),
    )?;
    let text = fs::read_to_string(path)
        .map_err(|_| usage(format!("Cannot read the catalog file {path}.")))?;
    let value = json::parse(&text).map_err(|_| usage(format!("{path} is not valid JSON.")))?;
    let catalog = read_catalog(&value)?;
    let (products, plans) = load(rt, p, &app, &catalog.store)?;
    let (steps, blocked) = diff(&catalog, &products, &plans)
        .map_err(|conflicts| CliError::new(EXIT::USAGE, "USAGE", conflicts))?;

    let command = |resource: &str, action: &str| {
        apps::generated(resource, action).map(|c| (format!("{resource}-{action}"), c))
    };
    let (create_product, create_plan, create_distribution) = (
        command("products", "create")?,
        command("plans", "create")?,
        command("distributions", "create")?,
    );
    let mut entries = Vec::new();
    for step in &steps {
        let ((name, cmd), mut ids, body) = match step {
            Step::Product(fp) => (
                &create_product,
                vec![],
                object(vec![("name", s(&fp.name)), ("vendor_id", s(&fp.vendor_id))]),
            ),
            Step::Plan(product_id, fp) => (&create_plan, vec![], plan_body(fp, product_id)),
            Step::Distribution(plan_id, fp) => (
                &create_distribution,
                vec![("plan_id".to_owned(), s(plan_id))],
                distribution_body(&catalog.store, fp),
            ),
        };
        ids.push(("application_id".to_owned(), s(&app)));
        let built = request::build_request(
            cmd,
            &ids.into_iter().collect(),
            &env,
            Some(&json::stringify(&body, None).unwrap_or_default()),
            None,
        )?;
        entries.push(exec::plan_entry(name, &env, &built));
    }
    let pending = entries.len();
    exec::write_plan(
        Path::new(plan_file),
        &object(vec![
            ("version", Value::Number(1.0)),
            ("requests", Value::Array(entries)),
        ]),
    )?;
    output::emit(
        &rt.d,
        &object(vec![
            ("pending", Value::Number(pending as f64)),
            ("blocked_by_parents", Value::Number(blocked as f64)),
        ]),
        &EmitOptions {
            out: p.opt("out").map(str::to_owned),
            env,
            name: "catalog".into(),
            ..EmitOptions::default()
        },
    )
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    rt.taken.insert("catalog plan".into());
    rt.taken.insert("catalog pull".into());
    let mut pull_command =
        Command::new("pull").description("Read the store catalog of an app into a catalog file");
    runtime::add_globals(&mut pull_command);
    pull_command.options.extend([
        OptionDef::value("--store <store>", "app_store or play_store"),
        OptionDef::value(
            "--app <app_id>",
            "application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps use`",
        ),
    ]);
    pull_command = pull_command
        .after_help(format!(
            "\nReads the catalog that the store holds, through the Management API (it follows the cursor). Needs the\nstore credentials in Purchasely. Write the file with --out, complete it (level, product_type and the other\nfields that a store does not hold), then run `catalog plan`.\nExample:\n  {} catalog pull --store app_store --app app_xxx --out catalog.json",
            rt.d.name
        ))
        .action(pull);
    runtime::group(program, "catalog")
        .commands
        .push(pull_command);
    let mut c = Command::new("plan")
        .description("Plan the products, plans and distributions that a catalog file adds")
        .argument(Argument::required("<catalog>", "catalog file"));
    runtime::add_globals(&mut c);
    c.options.extend([
        OptionDef::value(
            "--app <app_id>",
            "application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps use`",
        ),
        OptionDef::value(
            "--plan <file>",
            "the plan file to write. It is replaced at each run. A person reads it, then runs `apply <file>`",
        ),
    ]);
    c = c.after_help(format!(
        "\nThe CLI sends nothing. It reads the products and plans of the app, then writes the plan file.\nOne run plans one phase: the products, then the plans, then the distributions. Apply the plan, then run again,\nuntil the output says {{\"pending\":0,\"blocked_by_parents\":0}}. Applying a plan asks you to confirm it.\nThe file needs, for each plan: level, product_type, period_type (a subscription only), commitment_billing_type\n(a yearly renewing plan) and google_base_plan_backwards_compatible (a renewing Play plan).\nA conflict with the app (a SKU or a vendor ID in use elsewhere) exits 2 and writes nothing.\nWrites go to Purchasely only, never to a store. A write needs --env prod or --env staging. --app is required.\n\nExample:\n  {} catalog plan catalog.json --app app_xxx --env staging --plan plan.json",
        rt.d.name
    ));
    c = c.action(plan);
    runtime::group(program, "catalog").commands.push(c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        commands::products::{get, text},
        core::{
            app::testkit::{Answer, Requests, runtime_with},
            json,
        },
    };
    use std::{fs, path::PathBuf};

    fn v(source: &str) -> Value {
        json::parse(source).unwrap()
    }
    fn items<'a>(value: &'a Value, key: &str) -> &'a Vec<Value> {
        match get(value, key) {
            Some(Value::Array(a)) => a,
            other => panic!("{key} is not an array: {other:?}"),
        }
    }
    fn field(value: &Value, key: &str) -> Option<String> {
        text(get(value, key))
    }
    fn is_null(value: &Value, key: &str) -> bool {
        matches!(get(value, key), Some(Value::Null))
    }

    // ---- the catalog file, from the catalog reads ----

    #[test]
    fn google_subscription_sku_is_normalized() {
        let file = google_catalog(
            &[v(
                r#"{"product_id":"premium","listings":[{"languageCode":"en-US","title":"Premium"}],
                "base_plans":[{"base_plan_id":"monthly","store_product_id":"premium:monthly","state":"ACTIVE",
                "auto_renewing":{"billingPeriodDuration":"P1M","legacyCompatible":true}}]}"#,
            )],
            &[],
        );
        assert_eq!(field(&file, "store").as_deref(), Some("play_store"));
        let product = &items(&file, "products")[0];
        assert_eq!(field(product, "vendor_id").as_deref(), Some("premium"));
        assert_eq!(field(product, "name").as_deref(), Some("Premium"));
        let plan = &items(product, "plans")[0];
        assert_eq!(
            field(plan, "store_product_id").as_deref(),
            Some("premium:monthly")
        );
        assert_eq!(field(plan, "vendor_id").as_deref(), Some("premium_monthly"));
        assert_eq!(
            field(plan, "product_type").as_deref(),
            Some("RENEWING_SUBSCRIPTION")
        );
        assert_eq!(field(plan, "period_type").as_deref(), Some("P1M"));
        assert!(is_null(plan, "level"));
        assert_eq!(
            get(plan, "google_base_plan_backwards_compatible"),
            Some(&Value::Bool(true))
        );
    }

    #[test]
    fn google_one_time_product_uses_the_bare_sku() {
        let file = google_catalog(
            &[],
            &[v(
                r#"{"productId":"coins","listings":[{"languageCode":"en-US","title":"Coins"}],
                "purchaseOptions":[{"purchaseOptionId":"buy"}]}"#,
            )],
        );
        let product = &items(&file, "products")[0];
        assert_eq!(field(product, "vendor_id").as_deref(), Some("coins"));
        let plan = &items(product, "plans")[0];
        assert_eq!(field(plan, "store_product_id").as_deref(), Some("coins"));
        assert!(is_null(plan, "product_type"), "the person chooses the type");
        assert!(is_null(plan, "period_type"));
        assert!(is_null(plan, "google_base_plan_backwards_compatible"));
    }

    #[test]
    fn two_base_plans_under_one_subscription() {
        let file = google_catalog(
            &[v(r#"{"product_id":"premium","base_plans":[
                {"base_plan_id":"monthly","auto_renewing":{"billingPeriodDuration":"P1M"}},
                {"base_plan_id":"yearly","auto_renewing":{"billingPeriodDuration":"P1Y","legacyCompatible":false}},
                {"base_plan_id":"prepaid","prepaid":{"billingPeriodDuration":"P3M"}}]}"#)],
            &[],
        );
        let products = items(&file, "products");
        assert_eq!(products.len(), 1, "one product per subscription");
        let plans = items(&products[0], "plans");
        let ids: Vec<_> = plans.iter().map(|p| field(p, "vendor_id")).collect();
        assert_eq!(
            ids,
            [
                Some("premium_monthly".into()),
                Some("premium_yearly".into()),
                Some("premium_prepaid".into())
            ]
        );
        assert!(
            is_null(&plans[0], "google_base_plan_backwards_compatible"),
            "unobserved flag is null"
        );
        assert_eq!(
            get(&plans[1], "google_base_plan_backwards_compatible"),
            Some(&Value::Bool(false))
        );
        assert!(is_null(&plans[2], "product_type"));
        assert!(field(&plans[2], "note").is_some());
        assert_eq!(
            field(&products[0], "name").as_deref(),
            Some("premium"),
            "no listing: the product id"
        );
    }

    #[test]
    fn apple_groups_and_in_app_purchases_map_to_products() {
        let file = apple_catalog(
            &[v(r#"{"apple_id":"7","name":"Premium Group"}"#)],
            &[v(
                r#"{"apple_id":"11","name":"Monthly","store_product_id":"com.x.monthly",
                "product_type":"RENEWING_SUBSCRIPTION","subscription_group_id":"7",
                "suggested_purchasely_level":-1,"period_type":"P1M"}"#,
            )],
            &[v(
                r#"{"apple_id":"21","name":"Coins","store_product_id":"com.x.coins","product_type":"CONSUMABLE"}"#,
            )],
        );
        assert_eq!(field(&file, "store").as_deref(), Some("app_store"));
        let products = items(&file, "products");
        assert_eq!(products.len(), 2);
        assert_eq!(
            field(&products[0], "vendor_id").as_deref(),
            Some("PremiumGroup")
        );
        let sub = &items(&products[0], "plans")[0];
        assert_eq!(
            get(sub, "level"),
            Some(&Value::Number(-1.0)),
            "from suggested_purchasely_level"
        );
        assert_eq!(field(sub, "period_type").as_deref(), Some("P1M"));
        let coins = &items(&products[1], "plans")[0];
        assert_eq!(
            field(coins, "store_product_id").as_deref(),
            Some("com.x.coins")
        );
        assert_eq!(field(coins, "product_type").as_deref(), Some("CONSUMABLE"));
        assert!(is_null(coins, "level") && is_null(coins, "period_type"));
    }

    // ---- catalog plan ----

    const APP: &str = "https://api-staging.purchasely.io/management/v1/applications/app_1";
    const NO_PRODUCTS: Answer = (
        "/products?",
        200,
        r#"{"products":[],"meta":{"has_more":false}}"#,
    );
    const PRODUCT: Answer = (
        "/products?",
        200,
        r#"{"products":[{"id":"prd_1","name":"Premium","vendor_id":"premium"}],"meta":{"has_more":false}}"#,
    );
    const MONTHLY: &str = r#"{"store_product_id":"com.x.monthly","vendor_id":"premium_monthly","name":"Monthly","product_type":"RENEWING_SUBSCRIPTION","period_type":"P1M","level":1}"#;
    const YEARLY: &str = r#"{"store_product_id":"com.x.yearly","vendor_id":"premium_yearly","name":"Yearly","product_type":"RENEWING_SUBSCRIPTION","period_type":"P1Y","level":2,"commitment_billing_type":"up_front"}"#;

    fn apple_file() -> String {
        format!(
            r#"{{"version":1,"store":"app_store","products":[{{"vendor_id":"premium","name":"Premium","plans":[{MONTHLY},{YEARLY}]}}]}}"#
        )
    }
    /// The plans read of `prd_1`.
    fn live_plans(plans: &str) -> Answer {
        let body: &'static str = Box::leak(format!(r#"{{"plans":[{plans}]}}"#).into_boxed_str());
        ("product_id=prd_1", 200, body)
    }
    fn live_plan(id: &str, vendor: &str, sku: Option<&str>) -> String {
        let stores = match sku {
            Some(sku) => format!(r#"{{"app_store":{{"store_product_id":"{sku}"}}}}"#),
            None => "{}".into(),
        };
        format!(r#"{{"id":"{id}","vendor_id":"{vendor}","stores":{stores}}}"#)
    }

    struct Planned {
        result: Result<(), CliError>,
        reqs: Requests,
        out: String,
        file: PathBuf,
    }
    impl Planned {
        fn requests(&self) -> Vec<Value> {
            let plan = json::parse(&fs::read_to_string(&self.file).unwrap()).unwrap();
            items(&plan, "requests").clone()
        }
        fn counts(&self) -> (String, String) {
            let out = v(&self.out);
            let n = |k: &str| match get(&out, k) {
                Some(Value::Number(n)) => n.to_string(),
                other => panic!("{k}: {other:?} in {}", self.out),
            };
            (n("pending"), n("blocked_by_parents"))
        }
        fn exit(&self) -> (i32, Vec<String>) {
            let e = self.result.as_ref().unwrap_err();
            (e.exit, e.messages.clone())
        }
    }
    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("catalog-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }
    /// Run `catalog plan` on `catalog` with the live state in `answers`. `old` is a plan file that exists.
    fn run_plan(name: &str, catalog: &str, answers: Vec<Answer>, old: Option<&str>) -> Planned {
        let dir = dir(name);
        let (catalog_file, plan_file) = (dir.join("catalog.json"), dir.join("plan.json"));
        fs::write(&catalog_file, catalog).unwrap();
        if let Some(old) = old {
            fs::write(&plan_file, old).unwrap();
        }
        let (mut rt, _, reqs, out) = runtime_with(&[], None, answers);
        let mut root = Command::new("purchasely");
        register(&mut root, &mut rt);
        let argv: Vec<String> = [
            "catalog",
            "plan",
            catalog_file.to_str().unwrap(),
            "--app",
            "app_1",
            "--env",
            "staging",
            "--plan",
            plan_file.to_str().unwrap(),
        ]
        .map(str::to_owned)
        .to_vec();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let leaf = root.find(&p.command).unwrap();
        let result = (leaf.action.as_ref().unwrap().0)(&p, &mut rt);
        let out = out.borrow().join("");
        Planned {
            result,
            reqs,
            out,
            file: plan_file,
        }
    }
    fn command_of(entry: &Value) -> String {
        field(entry, "command").unwrap()
    }
    fn body_of(entry: &Value) -> Value {
        v(&field(entry, "body").unwrap())
    }

    #[test]
    fn products_come_first_and_block_their_plans() {
        let run = run_plan("phases-a", &apple_file(), vec![NO_PRODUCTS], None);
        run.result.as_ref().unwrap();
        let entries = run.requests();
        assert_eq!(entries.len(), 1);
        assert_eq!(command_of(&entries[0]), "products-create");
        assert_eq!(field(&entries[0], "url"), Some(format!("{APP}/products")));
        assert_eq!(
            body_of(&entries[0]),
            v(r#"{"name":"Premium","vendor_id":"premium"}"#)
        );
        assert_eq!(run.counts(), ("1".into(), "4".into()));
        assert!(run.reqs.borrow().iter().all(|r| r.method == "GET"));
    }

    #[test]
    fn plans_come_second_with_a_confirmation_and_no_distribution_yet() {
        let run = run_plan(
            "phases-b",
            &apple_file(),
            vec![PRODUCT, live_plans("")],
            None,
        );
        run.result.as_ref().unwrap();
        let entries = run.requests();
        let commands: Vec<_> = entries.iter().map(command_of).collect();
        assert_eq!(commands, ["plans-create", "plans-create"]);
        assert_eq!(field(&entries[0], "confirm").as_deref(), Some("body"));
        assert_eq!(
            body_of(&entries[1]),
            v(
                r#"{"product_id":"prd_1","name":"Yearly","vendor_id":"premium_yearly","product_type":"RENEWING_SUBSCRIPTION","level":2,"period_type":"P1Y","commitment_billing_type":"up_front"}"#
            )
        );
        assert_eq!(run.counts(), ("2".into(), "2".into()));
    }

    #[test]
    fn distributions_come_last_and_never_replace() {
        let plans = format!(
            "{},{}",
            live_plan("pln_1", "premium_monthly", None),
            live_plan("pln_2", "premium_yearly", None)
        );
        let run = run_plan(
            "phases-c",
            &apple_file(),
            vec![PRODUCT, live_plans(&plans)],
            None,
        );
        run.result.as_ref().unwrap();
        let entries = run.requests();
        assert_eq!(entries.len(), 2);
        assert_eq!(command_of(&entries[0]), "distributions-create");
        assert_eq!(
            field(&entries[0], "url"),
            Some(format!("{APP}/plans/pln_1/distributions"))
        );
        assert_eq!(
            body_of(&entries[0]),
            v(r#"{"store":"app_store","store_product_id":"com.x.monthly","only_if_new":true}"#)
        );
        assert_eq!(run.counts(), ("2".into(), "0".into()));
    }

    #[test]
    fn live_plan_of_another_period_is_a_conflict() {
        // A live monthly plan without a distribution must not take the SKU of the yearly file plan.
        let live = r#"{"id":"pln_2","vendor_id":"premium_yearly","product_type":"RENEWING_SUBSCRIPTION","period_type":"P1M","stores":{}}"#;
        let run = run_plan(
            "conflict-period",
            &apple_file(),
            vec![PRODUCT, live_plans(live)],
            None,
        );
        let (exit, messages) = run.exit();
        assert_eq!(exit, 2);
        let m = &messages[0];
        assert!(
            m.contains("premium_yearly")
                && m.contains("period_type")
                && m.contains("P1M")
                && m.contains("P1Y"),
            "{m}"
        );
        assert!(!run.file.exists());
    }

    #[test]
    fn mismatched_distribution_is_a_conflict() {
        // Both conflicts are reported together, and nothing is written.
        let plans = format!(
            "{},{}",
            live_plan("pln_1", "premium_monthly", Some("com.x.other")),
            live_plan("pln_2", "premium_yearly", Some("com.x.other2"))
        );
        let run = run_plan(
            "conflict-dist",
            &apple_file(),
            vec![PRODUCT, live_plans(&plans)],
            None,
        );
        let (exit, messages) = run.exit();
        assert_eq!(exit, 2);
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(messages[0].contains("premium_monthly") && messages[0].contains("com.x.other"));
        assert!(!run.file.exists());
    }

    #[test]
    fn vendor_id_with_another_parent_is_a_conflict() {
        let live = (
            "/products?",
            200,
            r#"{"products":[{"id":"prd_1","name":"Premium","vendor_id":"premium"},{"id":"prd_9","name":"Other","vendor_id":"other"}],"meta":{"has_more":false}}"#,
        );
        let run = run_plan(
            "conflict-parent",
            &apple_file(),
            vec![
                live,
                (
                    "product_id=prd_9",
                    200,
                    r#"{"plans":[{"id":"pln_9","vendor_id":"premium_monthly","stores":{}}]}"#,
                ),
                live_plans(""),
            ],
            None,
        );
        let (exit, messages) = run.exit();
        assert_eq!(exit, 2);
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("premium_monthly") && messages[0].contains("pln_9"));
        assert!(!run.file.exists());
    }

    #[test]
    fn sku_found_under_another_vendor_id_is_a_conflict() {
        let plans = live_plan("pln_1", "renamed", Some("com.x.monthly"));
        let run = run_plan(
            "conflict-sku",
            &apple_file(),
            vec![PRODUCT, live_plans(&plans)],
            None,
        );
        let (exit, messages) = run.exit();
        assert_eq!(exit, 2);
        assert!(messages[0].contains("com.x.monthly") && messages[0].contains("renamed"));
        assert!(!run.file.exists());
    }

    #[test]
    fn fields_are_validated_by_product_type() {
        let file = r#"{"version":1,"store":"play_store","products":[{"vendor_id":"p","name":"P","plans":[
            {"store_product_id":"p:a","vendor_id":"no_level","name":"A","product_type":"RENEWING_SUBSCRIPTION","period_type":"P1M","google_base_plan_backwards_compatible":true},
            {"store_product_id":"p:b","vendor_id":"no_type","name":"B","period_type":"P1M","level":1},
            {"store_product_id":"p:c","vendor_id":"no_period","name":"C","product_type":"NON_RENEWING_SUBSCRIPTION","level":1},
            {"store_product_id":"coins","vendor_id":"period_on_coins","name":"D","product_type":"CONSUMABLE","period_type":"P1M","level":1},
            {"store_product_id":"p:e","vendor_id":"no_commitment","name":"E","product_type":"RENEWING_SUBSCRIPTION","period_type":"P1Y","level":1,"google_base_plan_backwards_compatible":true},
            {"store_product_id":"p:f","vendor_id":"no_flag","name":"F","product_type":"RENEWING_SUBSCRIPTION","period_type":"P1M","level":1}]}]}"#;
        let run = run_plan("fields", file, vec![], None);
        let (exit, messages) = run.exit();
        assert_eq!(exit, 2);
        let all = messages.join("\n");
        for (id, what) in [
            ("no_level", "level"),
            ("no_type", "product_type"),
            ("no_period", "period_type"),
            ("period_on_coins", "period_type"),
            ("no_commitment", "commitment_billing_type"),
            ("no_flag", "google_base_plan_backwards_compatible"),
        ] {
            assert!(
                messages.iter().any(|m| m.contains(id) && m.contains(what)),
                "{id} {what}: {all}"
            );
        }
        assert_eq!(messages.len(), 6, "{all}");
        assert!(
            run.reqs.borrow().is_empty(),
            "nothing is read before the file is valid"
        );
        assert!(!run.file.exists());
    }

    #[test]
    fn one_time_plan_without_period_is_valid() {
        let file = r#"{"version":1,"store":"play_store","products":[{"vendor_id":"coins","name":"Coins","plans":[
            {"store_product_id":"coins","vendor_id":"coins","name":"Coins","product_type":"CONSUMABLE","level":1}]}]}"#;
        let run = run_plan("one-time", file, vec![NO_PRODUCTS], None);
        run.result.as_ref().unwrap();
        assert_eq!(run.counts(), ("1".into(), "2".into()));
    }

    #[test]
    fn duplicate_sku_or_vendor_id_in_the_file_writes_no_plan() {
        for (name, edit, dup) in [
            (
                "dup-sku",
                ("com.x.yearly", "com.x.monthly"),
                "com.x.monthly",
            ),
            (
                "dup-plan",
                ("premium_yearly", "premium_monthly"),
                "premium_monthly",
            ),
        ] {
            let file = apple_file().replacen(edit.0, edit.1, 2);
            let run = run_plan(name, &file, vec![NO_PRODUCTS], Some("OLD"));
            let (exit, messages) = run.exit();
            assert_eq!(exit, 2, "{name}");
            assert!(
                messages.iter().any(|m| m.contains(dup)),
                "{name}: {messages:?}"
            );
            assert_eq!(fs::read_to_string(&run.file).unwrap(), "OLD", "{name}");
        }
        let twice = r#"{"version":1,"store":"app_store","products":[{"vendor_id":"dup_product","name":"A","plans":[]},{"vendor_id":"dup_product","name":"B","plans":[]}]}"#;
        let run = run_plan("dup-product", twice, vec![NO_PRODUCTS], None);
        let (exit, messages) = run.exit();
        assert_eq!(exit, 2);
        assert!(
            messages.iter().any(|m| m.contains("dup_product")),
            "{messages:?}"
        );
        assert!(!run.file.exists());
    }

    #[test]
    fn plan_twice_writes_the_same_fresh_file() {
        let stale = r#"{"version":1,"requests":[{"command":"stale"}]}"#;
        let first = run_plan("twice-a", &apple_file(), vec![NO_PRODUCTS], Some(stale));
        first.result.as_ref().unwrap();
        let second = run_plan(
            "twice-b",
            &apple_file(),
            vec![NO_PRODUCTS],
            Some(&fs::read_to_string(&first.file).unwrap()),
        );
        second.result.as_ref().unwrap();
        assert_eq!(
            fs::read_to_string(&first.file).unwrap(),
            fs::read_to_string(&second.file).unwrap()
        );
        assert_eq!(first.requests().len(), 1, "no stale entry, no append");
    }

    #[test]
    fn replan_after_partial_apply_has_no_duplicate() {
        // The product, the first plan and its distribution exist: only the second plan is left.
        let plans = live_plan("pln_1", "premium_monthly", Some("com.x.monthly"));
        let run = run_plan(
            "partial",
            &apple_file(),
            vec![PRODUCT, live_plans(&plans)],
            None,
        );
        run.result.as_ref().unwrap();
        let entries = run.requests();
        assert_eq!(entries.len(), 1);
        assert_eq!(command_of(&entries[0]), "plans-create");
        assert_eq!(body_of(&entries[0]).get_str("vendor_id"), "premium_yearly");
        assert_eq!(run.counts(), ("1".into(), "1".into()));
    }

    #[test]
    fn converges_to_zero_diff() {
        let plans = format!(
            "{},{}",
            live_plan("pln_1", "premium_monthly", Some("com.x.monthly")),
            live_plan("pln_2", "premium_yearly", Some("com.x.yearly"))
        );
        let run = run_plan(
            "done",
            &apple_file(),
            vec![PRODUCT, live_plans(&plans)],
            Some("OLD"),
        );
        run.result.as_ref().unwrap();
        assert!(run.requests().is_empty());
        assert_eq!(run.counts(), ("0".into(), "0".into()));
    }

    #[test]
    fn play_subscription_matches_by_the_normalized_sku() {
        let file = r#"{"version":1,"store":"play_store","products":[{"vendor_id":"premium","name":"Premium","plans":[
            {"store_product_id":"premium:monthly","vendor_id":"premium_monthly","name":"M","product_type":"RENEWING_SUBSCRIPTION","period_type":"P1M","level":1,"google_base_plan_backwards_compatible":true}]}]}"#;
        // The Backend can hold the SKU as `premium` with the base plan apart.
        let plan = r#"{"id":"pln_1","vendor_id":"premium_monthly","stores":{"play_store":{"store_product_id":"premium","google_base_plan_id":"monthly"}}}"#;
        let run = run_plan("play-match", file, vec![PRODUCT, live_plans(plan)], None);
        run.result.as_ref().unwrap();
        assert_eq!(run.counts(), ("0".into(), "0".into()));
    }

    #[test]
    fn plan_file_passes_apply_validate() {
        let run = run_plan("apply", &apple_file(), vec![NO_PRODUCTS], None);
        run.result.as_ref().unwrap();
        let (mut rt, _, reqs, out) = runtime_with(&[], None, vec![]);
        let mut root = Command::new("purchasely");
        crate::commands::apply::register(&mut root, &mut rt);
        let argv: Vec<String> = ["apply", run.file.to_str().unwrap(), "--dry-run"]
            .map(str::to_owned)
            .to_vec();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let leaf = root.find(&p.command).unwrap();
        (leaf.action.as_ref().unwrap().0)(&p, &mut rt).unwrap();
        assert!(reqs.borrow().is_empty(), "a dry run sends nothing");
        assert!(out.borrow().join("").contains("products"));
    }

    #[test]
    fn plan_refuses_dry_run() {
        let dir = dir("dry-run");
        let file = dir.join("catalog.json");
        fs::write(&file, apple_file()).unwrap();
        let (mut rt, _, reqs, _) = runtime_with(&[], None, vec![NO_PRODUCTS]);
        let mut root = Command::new("purchasely");
        register(&mut root, &mut rt);
        let argv: Vec<String> = [
            "catalog",
            "plan",
            file.to_str().unwrap(),
            "--app",
            "app_1",
            "--env",
            "staging",
            "--plan",
            dir.join("plan.json").to_str().unwrap(),
            "--dry-run",
        ]
        .map(str::to_owned)
        .to_vec();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let leaf = root.find(&p.command).unwrap();
        let e = (leaf.action.as_ref().unwrap().0)(&p, &mut rt).unwrap_err();
        assert_eq!(e.exit, 2);
        assert!(reqs.borrow().is_empty() && !dir.join("plan.json").exists());
    }

    #[test]
    fn pull_follows_the_cursor() {
        let dir = dir("pull");
        let out = dir.join("catalog.json");
        let (mut rt, _, reqs, _) = runtime_with(
            &[],
            None,
            vec![
                (
                    "cursor=c1",
                    200,
                    r#"{"subscriptions":[{"name":"Yearly","store_product_id":"com.x.yearly","product_type":"RENEWING_SUBSCRIPTION","subscription_group_id":"7","suggested_purchasely_level":-1,"period_type":"P1Y"}],"meta":{"has_more":false}}"#,
                ),
                (
                    "apple_catalog/subscriptions",
                    200,
                    r#"{"subscriptions":[{"name":"Monthly","store_product_id":"com.x.monthly","product_type":"RENEWING_SUBSCRIPTION","subscription_group_id":"7","suggested_purchasely_level":-2,"period_type":"P1M"}],"meta":{"has_more":true,"next_cursor":"c1"}}"#,
                ),
                (
                    "subscription_groups",
                    200,
                    r#"{"subscription_groups":[{"apple_id":"7","name":"Premium"}],"meta":{"has_more":false}}"#,
                ),
                (
                    "in_app_purchases",
                    200,
                    r#"{"in_app_purchases":[],"meta":{"has_more":false}}"#,
                ),
            ],
        );
        let mut root = Command::new("purchasely");
        register(&mut root, &mut rt);
        let argv: Vec<String> = [
            "catalog",
            "pull",
            "--store",
            "app_store",
            "--app",
            "app_1",
            "--out",
            out.to_str().unwrap(),
        ]
        .map(str::to_owned)
        .to_vec();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let leaf = root.find(&p.command).unwrap();
        (leaf.action.as_ref().unwrap().0)(&p, &mut rt).unwrap();
        let file = v(&fs::read_to_string(&out).unwrap());
        let plans = items(&items(&file, "products")[0], "plans");
        assert_eq!(plans.len(), 2, "both pages are in the file");
        assert!(reqs.borrow().iter().all(|r| r.method == "GET"));
    }

    const GROUPED: &str = r#"[{"apple_id":"7","name":"Premium Group"}]"#;
    const MONTHLY_SUB: &str = r#"[{"name":"Monthly","store_product_id":"com.x.monthly","product_type":"RENEWING_SUBSCRIPTION","subscription_group_id":"7","suggested_purchasely_level":1,"period_type":"P1M"}]"#;

    #[test]
    fn pull_writes_the_vendor_ids_that_the_backend_stores() {
        let file = apple_catalog(
            items(&v(&format!("{{\"g\":{GROUPED}}}")), "g"),
            items(&v(&format!("{{\"s\":{MONTHLY_SUB}}}")), "s"),
            &[],
        );
        let product = &items(&file, "products")[0];
        assert_eq!(field(product, "vendor_id").as_deref(), Some("PremiumGroup"));
        let plan = &items(product, "plans")[0];
        assert_eq!(field(plan, "vendor_id").as_deref(), Some("comxmonthly"));
        assert_eq!(
            field(plan, "store_product_id").as_deref(),
            Some("com.x.monthly")
        );
    }

    #[test]
    fn pulled_file_plans_to_zero_against_the_stored_ids() {
        let file = apple_catalog(
            items(&v(&format!("{{\"g\":{GROUPED}}}")), "g"),
            items(&v(&format!("{{\"s\":{MONTHLY_SUB}}}")), "s"),
            &[],
        );
        let text = json::stringify(&file, None).unwrap();
        let product: Answer = (
            "/products?",
            200,
            r#"{"products":[{"id":"prd_1","name":"Premium Group","vendor_id":"PremiumGroup"}],"meta":{"has_more":false}}"#,
        );
        let stored = live_plan("pln_1", "comxmonthly", Some("com.x.monthly"));
        let run = run_plan("pulled", &text, vec![product, live_plans(&stored)], None);
        run.result.as_ref().unwrap();
        assert!(run.requests().is_empty());
        assert_eq!(run.counts(), ("0".into(), "0".into()));
    }

    #[test]
    fn vendor_id_outside_the_stored_alphabet_is_refused() {
        let file = r#"{"version":1,"store":"app_store","products":[{"vendor_id":"premium.group","name":"P","plans":[]}]}"#;
        let run = run_plan("bad-vendor", file, vec![NO_PRODUCTS], None);
        let (exit, messages) = run.exit();
        assert_eq!(exit, 2);
        assert!(
            messages.iter().any(|m| m.contains("premium.group")),
            "{messages:?}"
        );
    }

    #[test]
    fn pull_refuses_dry_run() {
        let (mut rt, _, reqs, _) = runtime_with(&[], None, vec![]);
        let mut root = Command::new("purchasely");
        register(&mut root, &mut rt);
        let argv: Vec<String> = [
            "catalog",
            "pull",
            "--store",
            "app_store",
            "--app",
            "app_1",
            "--dry-run",
        ]
        .map(str::to_owned)
        .to_vec();
        let p = crate::cli::parse(&root, &argv).unwrap();
        let leaf = root.find(&p.command).unwrap();
        let e = (leaf.action.as_ref().unwrap().0)(&p, &mut rt).unwrap_err();
        assert_eq!(e.exit, 2);
        assert!(reqs.borrow().is_empty());
    }

    trait GetStr {
        fn get_str(&self, key: &str) -> String;
    }
    impl GetStr for Value {
        fn get_str(&self, key: &str) -> String {
            field(self, key).unwrap()
        }
    }
}
