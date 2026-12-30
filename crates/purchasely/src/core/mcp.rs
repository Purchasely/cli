//! A small client of the Backend's client MCP (`/mcp/client`): stateless JSON-RPC over HTTPS with the
//! browser login's access token. It sends `initialize`, then `tools/call`.
use super::{
    errors::{CliError, EXIT, exit_for},
    http::{self, Ctx, HttpRequest},
    json::{self, Value},
    oauth,
    runtime::Runtime,
};
use crate::{cli::Parsed, management::request::base_url};
use std::cell::{Cell, RefCell};

const PROTOCOL: &str = "2025-03-26";

pub fn url(env: &str) -> String {
    format!("{}/mcp/client", base_url(env))
}

pub fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

/// The `params` of a `tools/call`.
pub fn tool_params(tool: &str, arguments: Value) -> Value {
    Value::Object(vec![
        ("name".into(), Value::from(tool.to_owned())),
        ("arguments".into(), arguments),
    ])
}

/// What `--dry-run` prints for a tool call. The token is never read.
pub fn dry_run(env: &str, tool: &str, arguments: Value) -> Value {
    Value::Object(vec![
        ("method".into(), Value::from("POST".to_owned())),
        ("url".into(), Value::from(url(env))),
        (
            "headers".into(),
            Value::Object(vec![(
                "Authorization".into(),
                Value::from("Bearer <browser login>".to_owned()),
            )]),
        ),
        (
            "body".into(),
            request(2, "tools/call", tool_params(tool, arguments)),
        ),
    ])
}

/// A JSON-RPC request body.
pub fn request(id: u32, method: &str, params: Value) -> Value {
    Value::Object(vec![
        ("jsonrpc".into(), Value::from("2.0".to_owned())),
        ("id".into(), Value::Number(id as f64)),
        ("method".into(), Value::from(method.to_owned())),
        ("params".into(), params),
    ])
}

pub struct Client<'a> {
    /// A `RefCell`: a 401 may swap in the token that another process stored after its refresh.
    ctx: RefCell<Ctx<'a>>,
    /// The client of the login this command started with: a refresh keeps it, a new login changes it.
    client_id: String,
    url: String,
    id: Cell<u32>,
}

impl<'a> Client<'a> {
    /// Sends `initialize` with `token` of the login of `client_id`. `reason` and `rate` are the `--reason` and `--rate` of the command.
    pub fn connect(
        rt: &'a Runtime,
        env: &str,
        token: String,
        client_id: String,
        reason: Option<String>,
        rate: f64,
    ) -> Result<Self, CliError> {
        Self::connect_with(rt, env, token, client_id, reason, rate, false)
    }

    /// `connect` where an HTTP 429 is not waited for: the call fails at once with RATE_LIMITED and its `retry_after`.
    pub fn connect_failing_429(
        rt: &'a Runtime,
        env: &str,
        token: String,
        client_id: String,
        reason: Option<String>,
        rate: f64,
    ) -> Result<Self, CliError> {
        Self::connect_with(rt, env, token, client_id, reason, rate, true)
    }

    fn connect_with(
        rt: &'a Runtime,
        env: &str,
        token: String,
        client_id: String,
        reason: Option<String>,
        rate: f64,
        fail_on_429: bool,
    ) -> Result<Self, CliError> {
        let client = Self {
            ctx: RefCell::new(Ctx {
                d: &rt.d,
                env: env.into(),
                surface: "management".into(),
                key: Some(token),
                identity: rt.cfg.identity_email.clone(),
                reason,
                command: rt.command.clone(),
                rate,
                headers: vec![],
                read_only: rt.read_only(),
                timeout_ms: Some(60_000),
                deadline: None,
                fail_on_429,
            }),
            url: url(env),
            client_id,
            id: Cell::new(0),
        };
        let params = Value::Object(vec![
            ("protocolVersion".into(), Value::from(PROTOCOL.to_owned())),
            ("capabilities".into(), Value::Object(vec![])),
            (
                "clientInfo".into(),
                Value::Object(vec![
                    ("name".into(), Value::from(rt.d.name.clone())),
                    ("version".into(), Value::from(rt.d.version.clone())),
                ]),
            ),
        ]);
        client.rpc("initialize", params, false)?;
        Ok(client)
    }

    /// `connect` with the stored browser login and the `--reason` and `--rate` of the command. `banner` gets the
    /// `login=` value of the status line once the login was read, also when there is none.
    pub fn connect_browser(
        rt: &'a Runtime,
        p: &Parsed,
        env: &str,
        banner: impl Fn(&Runtime, &str),
    ) -> Result<Self, CliError> {
        let login = oauth::access_token(rt, env);
        banner(
            rt,
            match &login {
                Ok(_) => "browser",
                Err(e) if e.code == "UNAUTHORIZED" => "-",
                Err(_) => "unreadable",
            },
        );
        let login = login?;
        let rate = rt.rate("management", p.opt("rate"), p.flag("i-asked-backend"))?;
        Self::connect(
            rt,
            env,
            login.access_token,
            login.client_id,
            p.opt("reason").map(str::to_owned),
            rate,
        )
    }

    /// No wait, retry or request of the next calls goes past `at` (`host.now`): they fail with TIMEOUT.
    pub fn set_deadline(&self, at: i64) {
        self.ctx.borrow_mut().deadline = Some(at);
    }

    fn rpc(&self, method: &str, params: Value, write: bool) -> Result<Value, CliError> {
        let id = self.id.get() + 1;
        self.id.set(id);
        let body = request(id, method, params);
        let request = HttpRequest {
            method: "POST".into(),
            url: self.url.clone(),
            path_template: "/mcp/client".into(),
            body: Some(json::stringify(&body, None).unwrap_or_default()),
            write: Some(write),
            refuse_redirect: true,
            rate_limited: None,
        };
        let mut response = http::send(&self.ctx.borrow(), &request)?;
        // A refresh in another process revokes this token: retry once with the token it stored.
        if response.status == 401 {
            let refreshed = {
                let ctx = self.ctx.borrow();
                // Only a rotation of the same login: a write must not run as another administrator.
                oauth::load(ctx.d, &ctx.env)
                    .filter(|t| t.client_id == self.client_id)
                    .map(|t| t.access_token)
                    .filter(|t| ctx.key.as_deref() != Some(t.as_str()))
            };
            if let Some(token) = refreshed {
                self.ctx.borrow_mut().key = Some(token);
                response = http::send(&self.ctx.borrow(), &request)?;
            }
        }
        let fail = |exit, code: &str, message: String| {
            let mut e = CliError::new(exit, code, vec![message]);
            e.status = Some(response.status);
            e
        };
        match response.status {
            401 => {
                return Err(fail(
                    EXIT::AUTH,
                    "UNAUTHORIZED",
                    format!(
                        "The browser login is not valid any more. {}",
                        oauth::login_hint(&self.ctx.borrow().d.name)
                    ),
                ));
            }
            429 => {
                let mut e = fail(
                    EXIT::RATE_LIMITED,
                    "RATE_LIMITED",
                    "The MCP endpoint limits the calls. Wait, then try again.".into(),
                );
                if self.ctx.borrow().fail_on_429
                    && let Some(s) = response
                        .headers
                        .iter()
                        .find(|(n, _)| n.eq_ignore_ascii_case("retry-after"))
                        .and_then(|(_, v)| v.trim().parse::<u64>().ok())
                {
                    e.extra
                        .insert("retry_after".into(), Value::Number(s as f64));
                }
                return Err(e);
            }
            200..=299 => {}
            status => {
                return Err(fail(
                    exit_for(None, status),
                    "HTTP_ERROR",
                    format!("The MCP endpoint answered HTTP {status} to {method}."),
                ));
            }
        }
        let answer = json::parse(&response.text).unwrap_or(Value::Null);
        if let Some(error) = get(&answer, "error") {
            let message = get(error, "message")
                .and_then(Value::as_str)
                .unwrap_or_else(|| "no message".into());
            // The detail of a JSON-RPC error (`Tool not found: x`) is in `data`.
            let message = match get(error, "data").and_then(Value::as_str) {
                Some(data) => format!("{message}: {data}"),
                None => message,
            };
            return Err(fail(
                EXIT::GENERIC,
                "MCP_ERROR",
                format!("The MCP endpoint refused {method}: {message}"),
            ));
        }
        Ok(get(&answer, "result").cloned().unwrap_or(Value::Null))
    }

    /// Calls a tool and returns the JSON of its text answer. A tool error keeps the Backend's code and messages.
    pub fn call(&self, tool: &str, arguments: Value, write: bool) -> Result<Value, CliError> {
        let result = self.rpc("tools/call", tool_params(tool, arguments), write)?;
        let text = match get(&result, "content") {
            Some(Value::Array(parts)) => parts
                .iter()
                .find(|p| get(p, "type").and_then(Value::as_str).as_deref() == Some("text"))
                .and_then(|p| get(p, "text"))
                .and_then(Value::as_str),
            _ => None,
        };
        let data = text.as_deref().and_then(|t| json::parse(t).ok());
        let is_error = matches!(get(&result, "isError"), Some(Value::Bool(true)));
        let failed = data
            .as_ref()
            .and_then(|d| get(d, "ok"))
            .is_some_and(|ok| *ok == Value::Bool(false));
        match data {
            Some(data) if !is_error && !failed => Ok(data),
            data => {
                let error = data.as_ref().and_then(|d| get(d, "error"));
                let code = error
                    .and_then(|e| get(e, "code"))
                    .and_then(Value::as_str)
                    .unwrap_or_else(|| "TOOL_ERROR".into());
                let messages = match error.and_then(|e| get(e, "messages")) {
                    Some(Value::Array(m)) => m.iter().filter_map(Value::as_str).collect(),
                    _ => vec![text.unwrap_or_else(|| format!("{tool} gave an empty answer."))],
                };
                let mut e = CliError::new(exit_for(Some(&code), 200), code, messages);
                if let Some(retry) = error.and_then(|e| get(e, "retry_after")) {
                    e.extra.insert("retry_after".into(), retry.clone());
                }
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::testkit::{Answer, runtime_with};

    const INIT: Answer = (
        "\"initialize\"",
        200,
        r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-03-26","capabilities":{}}}"#,
    );
    fn args() -> Value {
        Value::Object(vec![
            ("application_id".into(), Value::from("app_1".to_owned())),
            ("id".into(), Value::from("run_1".to_owned())),
        ])
    }

    #[test]
    fn calls_a_tool_after_initialize_with_the_bearer_token() {
        let (rt, urls, reqs, _) = runtime_with(
            &[],
            None,
            vec![
                INIT,
                (
                    "get_screen_generation",
                    200,
                    r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"{\"screen_generation\":{\"id\":\"run_1\",\"status\":\"running\"}}"}],"isError":false}}"#,
                ),
            ],
        );
        let client =
            Client::connect(&rt, "prod", "at_secret".into(), "cid".into(), None, 1.0).unwrap();
        let got = client.call("get_screen_generation", args(), false).unwrap();
        assert_eq!(
            json::stringify(&got, None).unwrap(),
            r#"{"screen_generation":{"id":"run_1","status":"running"}}"#
        );
        let reqs = reqs.borrow();
        assert_eq!(reqs.len(), 2);
        for r in reqs.iter() {
            assert_eq!(r.method, "POST");
            assert!(r.refuse_redirect);
            assert!(
                r.headers
                    .iter()
                    .any(|(k, v)| k == "Authorization" && v == "Bearer at_secret")
            );
        }
        let body = |i: usize| String::from_utf8(reqs[i].body.clone().unwrap()).unwrap();
        assert!(body(0).contains(r#""method":"initialize""#), "{}", body(0));
        assert_eq!(
            body(1),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_screen_generation","arguments":{"application_id":"app_1","id":"run_1"}}}"#
        );
        for u in urls.borrow().iter() {
            assert_eq!(u, "https://api.purchasely.io/mcp/client");
        }
    }

    #[test]
    fn a_tool_error_keeps_the_backend_code_and_message() {
        let (rt, _, _, _) = runtime_with(
            &[],
            None,
            vec![
                INIT,
                (
                    "tools/call",
                    200,
                    r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"{\"ok\":false,\"error\":{\"code\":\"NOT_FOUND\",\"messages\":[\"resource not found\"]}}"}],"isError":true}}"#,
                ),
            ],
        );
        let client = Client::connect(&rt, "prod", "at".into(), "cid".into(), None, 1.0).unwrap();
        let e = client
            .call("get_screen_generation", args(), false)
            .unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str(), e.message().as_str()),
            (EXIT::NOT_FOUND, "NOT_FOUND", "resource not found")
        );
    }

    #[test]
    fn a_rate_limited_tool_exits_7() {
        let (rt, _, _, _) = runtime_with(
            &[],
            None,
            vec![
                INIT,
                (
                    "tools/call",
                    200,
                    r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"{\"ok\":false,\"error\":{\"code\":\"RATE_LIMITED\",\"messages\":[\"slow down\"],\"retry_after\":12}}"}],"isError":true}}"#,
                ),
            ],
        );
        let client = Client::connect(&rt, "prod", "at".into(), "cid".into(), None, 1.0).unwrap();
        let e = client.call("generate_screen", args(), true).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::RATE_LIMITED, "RATE_LIMITED")
        );
        assert_eq!(e.extra.get("retry_after"), Some(&Value::Number(12.0)));
    }

    #[test]
    fn http_401_gives_the_relogin_hint() {
        let (rt, _, _, _) = runtime_with(
            &[],
            None,
            vec![("/mcp/client", 401, r#"{"error":"Unauthorized"}"#)],
        );
        let e = Client::connect(&rt, "prod", "at_secret".into(), "cid".into(), None, 1.0)
            .err()
            .unwrap();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::AUTH, "UNAUTHORIZED"));
        assert!(e.message().contains("auth login --browser"), "{e:?}");
        assert!(!e.to_json().contains("at_secret"));
    }

    fn bearer(r: &crate::core::deps::Request) -> String {
        r.headers
            .iter()
            .find(|(k, _)| k == "Authorization")
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }

    fn stored(rt: &Runtime, access: &str) {
        oauth::save(
            &rt.d,
            "prod",
            &oauth::Tokens {
                access_token: access.into(),
                refresh_token: "rt".into(),
                expires_at: 0,
                client_id: "cid".into(),
                redirect_uri: "http://127.0.0.1:5555/callback".into(),
            },
        )
        .unwrap();
    }

    #[test]
    fn a_401_retries_once_with_the_token_another_process_refreshed() {
        let (rt, _, reqs, _) = runtime_with(&[], None, vec![("/mcp/client", 401, "{}")]);
        stored(&rt, "at_new");
        let e = Client::connect(&rt, "prod", "at_old".into(), "cid".into(), None, 1.0)
            .err()
            .unwrap();
        let reqs = reqs.borrow();
        assert_eq!(reqs.len(), 2, "one retry, not more");
        assert_eq!(bearer(&reqs[0]), "Bearer at_old");
        assert_eq!(bearer(&reqs[1]), "Bearer at_new");
        assert_eq!(e.exit, EXIT::AUTH);
    }

    #[test]
    fn a_401_is_not_retried_with_the_token_of_another_login() {
        let (rt, _, reqs, _) = runtime_with(&[], None, vec![("/mcp/client", 401, "{}")]);
        // Another administrator logged in meanwhile: a new login has a new client_id.
        oauth::save(
            &rt.d,
            "prod",
            &oauth::Tokens {
                access_token: "at_someone_else".into(),
                refresh_token: "rt".into(),
                expires_at: 0,
                client_id: "cid_new_login".into(),
                redirect_uri: "http://127.0.0.1:5555/callback".into(),
            },
        )
        .unwrap();
        let e = Client::connect(&rt, "prod", "at_old".into(), "cid".into(), None, 1.0)
            .err()
            .unwrap();
        assert_eq!(reqs.borrow().len(), 1, "no retry as another login");
        assert!(e.message().contains("auth login --browser"), "{e:?}");
    }

    #[test]
    fn a_401_with_the_same_stored_token_is_not_retried() {
        let (rt, _, reqs, _) = runtime_with(&[], None, vec![("/mcp/client", 401, "{}")]);
        stored(&rt, "at_same");
        let e = Client::connect(&rt, "prod", "at_same".into(), "cid".into(), None, 1.0)
            .err()
            .unwrap();
        assert_eq!(reqs.borrow().len(), 1);
        assert!(e.message().contains("auth login --browser"), "{e:?}");
    }

    #[test]
    fn http_429_exits_7() {
        let (rt, _, _, _) = runtime_with(&[], None, vec![("/mcp/client", 429, "{}")]);
        let e = Client::connect(&rt, "prod", "at".into(), "cid".into(), None, 1.0)
            .err()
            .unwrap();
        assert_eq!(e.exit, EXIT::RATE_LIMITED);
    }

    #[test]
    fn a_json_rpc_error_is_reported() {
        let (rt, _, _, _) = runtime_with(
            &[],
            None,
            vec![(
                "/mcp/client",
                200,
                r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32603,"message":"Internal error"}}"#,
            )],
        );
        let e = Client::connect(&rt, "prod", "at".into(), "cid".into(), None, 1.0)
            .err()
            .unwrap();
        assert_eq!(e.code, "MCP_ERROR");
        assert!(e.message().contains("Internal error"));
    }
}
