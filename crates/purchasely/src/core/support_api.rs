//! The HTTP shapes of `purchasely support`, in one place: the mint of the short-lived support token on the
//! API host, and the calls of the Support_App portal API with it. The token lives in memory, one command.
use super::{
    errors::{CliError, EXIT},
    http::{self, Ctx, HttpRequest, HttpResponse},
    json::{self, Value},
    oauth::{self, Tokens},
    runtime::Runtime,
};
use crate::management::request::base_url;
use std::cell::RefCell;

/// The Support_App host of an env.
pub fn support_url(env: &str) -> &'static str {
    match env {
        "staging" => "https://support-staging.purchasely.io",
        _ if cfg!(debug_assertions) && env == "local" => crate::management::request::local_url(
            std::env::var("PURCHASELY_LOCAL_SUPPORT_URL")
                .ok()
                .as_deref(),
            "http://localhost:3010",
        ),
        _ => "https://support.purchasely.io",
    }
}

/// `POST` on the API host: the OAuth login gives `{portal_token, expires_at}`, valid 15 minutes.
pub fn mint_url(env: &str) -> String {
    format!("{}/support/portal_token", base_url(env))
}

pub fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}
pub fn text(v: &Value, key: &str) -> Option<String> {
    get(v, key).and_then(Value::as_str)
}

/// One request to Support_App. `path` has the query; `template` is the path without ids, for the usage log.
pub struct Call {
    pub method: &'static str,
    pub path: String,
    pub template: &'static str,
    pub body: Option<Value>,
}

pub struct Api<'a> {
    /// The key of the context is the OAuth access token (the limiter state follows the login); the
    /// `Authorization` header is the support token of a Support_App call.
    ctx: RefCell<Ctx<'a>>,
    env: String,
    client_id: String,
    portal: RefCell<Option<String>>,
}

impl<'a> Api<'a> {
    pub fn new(
        rt: &'a Runtime,
        env: &str,
        login: Tokens,
        reason: Option<String>,
        rate: f64,
    ) -> Self {
        Self {
            ctx: RefCell::new(Ctx {
                d: &rt.d,
                env: env.into(),
                surface: "support".into(),
                key: Some(login.access_token),
                identity: rt.cfg.identity_email.clone(),
                reason,
                command: rt.command.clone(),
                rate,
                headers: vec![],
                read_only: rt.read_only(),
                timeout_ms: Some(60_000),
                deadline: None,
                fail_on_429: true,
            }),
            env: env.into(),
            client_id: login.client_id,
            portal: RefCell::new(None),
        }
    }

    /// No wait, retry or request goes past `at` (`host.now`): they fail with TIMEOUT.
    pub fn set_deadline(&self, at: i64) {
        self.ctx.borrow_mut().deadline = Some(at);
    }

    /// A request that got no answer says so: it is not a login problem.
    fn network(mut e: CliError) -> CliError {
        if e.code == "NETWORK_ERROR" {
            e.messages = vec![format!(
                "A network problem: {} This is not a login problem. Check the connection, then try again.",
                e.message()
            )];
        }
        e
    }

    fn fail(status: u16, exit: i32, code: &str, message: String) -> CliError {
        let mut e = CliError::new(exit, code, vec![message]);
        e.status = Some(status);
        e
    }

    /// The mint is authentication, not a write: it is a `POST` that read-only mode lets through.
    fn mint(&self) -> Result<String, CliError> {
        let request = HttpRequest {
            method: "POST".into(),
            url: mint_url(&self.env),
            path_template: "/support/portal_token".into(),
            body: None,
            write: Some(false),
            refuse_redirect: true,
            rate_limited: None,
        };
        self.ctx.borrow_mut().headers = vec![];
        let mut response = http::send(&self.ctx.borrow(), &request).map_err(Self::network)?;
        if response.status == 401 {
            // A refresh in another process revokes this token: retry once with the token it stored.
            let refreshed = {
                let ctx = self.ctx.borrow();
                oauth::load(ctx.d, &ctx.env)
                    .filter(|t| t.client_id == self.client_id)
                    .map(|t| t.access_token)
                    .filter(|t| ctx.key.as_deref() != Some(t.as_str()))
            };
            if let Some(token) = refreshed {
                self.ctx.borrow_mut().key = Some(token);
                response = http::send(&self.ctx.borrow(), &request).map_err(Self::network)?;
            }
        }
        let body = json::parse(&response.text).unwrap_or(Value::Null);
        match response.status {
            200..=299 => text(&body, "portal_token")
                .filter(|t| !t.is_empty())
                .ok_or_else(|| {
                    Self::fail(
                        response.status,
                        EXIT::GENERIC,
                        "BAD_RESPONSE",
                        "The support token answer has no portal_token.".into(),
                    )
                }),
            401 => Err(Self::fail(
                401,
                EXIT::AUTH,
                "UNAUTHORIZED",
                format!(
                    "The browser login is not valid any more. {}",
                    oauth::login_hint(&self.ctx.borrow().d.name)
                ),
            )),
            status => Err(self.refusal(status, &body, retry_after(&response))),
        }
    }

    /// The error of a status that no command handles itself, for the mint and for Support_App alike.
    fn refusal(&self, status: u16, body: &Value, retry_after: Option<u64>) -> CliError {
        let name = text(body, "error").unwrap_or_default();
        let detail = match get(body, "errors") {
            Some(Value::Array(items)) => items
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join("; "),
            _ => name.clone(),
        };
        let login = format!(
            "Run `{} auth login --browser --support`.",
            self.ctx.borrow().d.name
        );
        let (exit, code, message) = match (status, name.as_str()) {
            (403, "insufficient_scope") => (
                EXIT::FORBIDDEN,
                "INSUFFICIENT_SCOPE",
                format!(
                    "The browser login has no support consent. {login} Keep Support conversations checked."
                ),
            ),
            (403, "support_cli_disabled") => (
                EXIT::FORBIDDEN,
                "SUPPORT_DISABLED",
                "Support from the CLI is not enabled on this environment yet.".into(),
            ),
            (403, "forbidden_client") => (
                EXIT::FORBIDDEN,
                "FORBIDDEN_CLIENT",
                "This browser login cannot open support conversations.".into(),
            ),
            (403, _) => (
                EXIT::FORBIDDEN,
                "FORBIDDEN",
                format!("Support refused the request ({detail})."),
            ),
            (404, _) => (EXIT::NOT_FOUND, "NOT_FOUND", "No such conversation.".into()),
            (409, _) => (
                EXIT::GENERIC,
                "OPERATION_CONFLICT",
                "This operation id was already used with another content. Use another --operation-id, or none.".into(),
            ),
            (422, "invalid_after") => (
                EXIT::VALIDATION,
                "INVALID_AFTER",
                "Support does not know the message that the CLI reads after.".into(),
            ),
            (422, _) => (
                EXIT::VALIDATION,
                "VALIDATION_FAILED",
                format!("Support refused the content ({detail})."),
            ),
            (429, _) => {
                let wait = retry_after
                    .map(|s| format!(" Try again in {s} seconds."))
                    .unwrap_or_default();
                (
                    EXIT::RATE_LIMITED,
                    "RATE_LIMITED",
                    format!("Support limits the calls.{wait}"),
                )
            }
            (503, "dispatch_failed") => (
                EXIT::GENERIC,
                "DISPATCH_FAILED",
                "Support saved the request but could not start the answer.".into(),
            ),
            (500..=599, _) => (
                EXIT::GENERIC,
                "UNAVAILABLE",
                format!(
                    "Support is not available now ({detail}). This is not a login problem: try again later."
                ),
            ),
            _ => (
                EXIT::GENERIC,
                "HTTP_ERROR",
                format!("Support answered HTTP {status}."),
            ),
        };
        let mut e = Self::fail(status, exit, code, message);
        if let Some(s) = retry_after {
            e.extra
                .insert("retry_after".into(), Value::Number(s as f64));
        }
        e
    }

    /// Sends the call with the support token: it mints one when there is none, and mints again once when
    /// Support_App answers 401. The JSON of a 2xx answer.
    pub fn send(&self, call: &Call) -> Result<Value, CliError> {
        let request = HttpRequest {
            method: call.method.into(),
            url: format!("{}{}", support_url(&self.env), call.path),
            path_template: call.template.into(),
            body: call
                .body
                .as_ref()
                .map(|b| json::stringify(b, None).unwrap_or_default()),
            write: Some(call.method != "GET"),
            refuse_redirect: true,
            rate_limited: None,
        };
        let mut response: Option<HttpResponse> = None;
        for attempt in 0..2 {
            let cached = self.portal.borrow().clone();
            let token = match cached {
                Some(token) => token,
                None => {
                    let token = self.mint()?;
                    *self.portal.borrow_mut() = Some(token.clone());
                    token
                }
            };
            self.ctx.borrow_mut().headers = vec![
                ("Accept".into(), "application/json".into()),
                ("Authorization".into(), format!("Bearer {token}")),
            ];
            let got = http::send(&self.ctx.borrow(), &request).map_err(Self::network)?;
            let unknown = got.status == 401
                && text(&json::parse(&got.text).unwrap_or(Value::Null), "error").as_deref()
                    == Some("administrator_unknown");
            if unknown {
                return Err(Self::fail(
                    401,
                    EXIT::AUTH,
                    "ADMINISTRATOR_UNKNOWN",
                    "Your account is not yet known to Purchasely support; try again later.".into(),
                ));
            }
            if got.status == 401 && attempt == 0 {
                *self.portal.borrow_mut() = None;
                continue;
            }
            response = Some(got);
            break;
        }
        let response = response.expect("the loop ends with an answer");
        let body = json::parse(&response.text).unwrap_or(Value::Null);
        match response.status {
            200..=299 if body != Value::Null => Ok(body),
            200..=299 => Err(Self::fail(
                response.status,
                EXIT::GENERIC,
                "BAD_RESPONSE",
                "Support answered with no JSON.".into(),
            )),
            401 => Err(Self::fail(
                401,
                EXIT::AUTH,
                "UNAUTHORIZED",
                format!(
                    "Support refused a new support token. {}",
                    oauth::login_hint(&self.ctx.borrow().d.name)
                ),
            )),
            status => Err(self.refusal(status, &body, retry_after(&response))),
        }
    }
}

/// The `Retry-After` of an answer, in seconds.
fn retry_after(r: &HttpResponse) -> Option<u64> {
    r.headers
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("retry-after"))
        .and_then(|(_, v)| v.trim().parse().ok())
}
