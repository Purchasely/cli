//! The browser login of the client MCP (`/oauth/client` of the Backend): the stored tokens and their refresh.
use super::{
    credentials::{Source, remove_credential, store_credential, stored_credential},
    deps::{Deps, Request},
    errors::{CliError, EXIT},
    json::{self, Value},
    runtime::Runtime,
    state::StateStore,
};
use crate::management::{
    exec::decode_component,
    request::{base_url, encode_component},
};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener},
    time::{Duration, Instant},
};

/// The keychain account is `<env>:oauth`.
pub const SURFACE: &str = "oauth";
/// A command refreshes the access token before its first MCP call when less than this is left.
const REFRESH_MARGIN_MS: i64 = 60 * 60 * 1000;
/// A refresh in another process: wait this long for its lock.
const LOCK_WAIT_MS: i64 = 30_000;

/// The one secret of the browser login. `expires_at` is the end of the access token, in ms.
#[derive(Clone, Debug, PartialEq)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub client_id: String,
    pub redirect_uri: String,
}

fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}
fn text(v: &Value, key: &str) -> Option<String> {
    get(v, key).and_then(Value::as_str)
}

impl Tokens {
    fn to_json(&self) -> String {
        let v = Value::Object(vec![
            (
                "access_token".into(),
                Value::from(self.access_token.clone()),
            ),
            (
                "refresh_token".into(),
                Value::from(self.refresh_token.clone()),
            ),
            ("expires_at".into(), Value::Number(self.expires_at as f64)),
            ("client_id".into(), Value::from(self.client_id.clone())),
            (
                "redirect_uri".into(),
                Value::from(self.redirect_uri.clone()),
            ),
        ]);
        json::stringify(&v, None).unwrap_or_default()
    }
    fn from_json(s: &str) -> Option<Self> {
        let v = json::parse(s).ok()?;
        Some(Self {
            access_token: text(&v, "access_token")?,
            refresh_token: text(&v, "refresh_token")?,
            expires_at: match get(&v, "expires_at")? {
                Value::Number(n) => *n as i64,
                _ => return None,
            },
            client_id: text(&v, "client_id")?,
            redirect_uri: text(&v, "redirect_uri")?,
        })
    }
}

pub fn load(d: &Deps, env: &str) -> Option<Tokens> {
    stored_credential(d, env, SURFACE).and_then(|c| Tokens::from_json(&c.key))
}
pub fn save(d: &Deps, env: &str, tokens: &Tokens) -> Result<Source, CliError> {
    store_credential(d, env, SURFACE, &tokens.to_json())
        .map_err(|m| CliError::new(EXIT::GENERIC, "CREDENTIAL_STORE_FAILED", vec![m]))
}
pub fn remove(d: &Deps, env: &str) -> Result<(), CliError> {
    remove_credential(d, env, SURFACE)
        .map_err(|m| CliError::new(EXIT::GENERIC, "CREDENTIAL_REMOVE_FAILED", vec![m]))
}

/// What `auth status` shows of the browser login: where it is stored and when its access token ends. No token.
pub fn status(d: &Deps, env: &str) -> Value {
    let Some(stored) = stored_credential(d, env, SURFACE) else {
        return Value::Null;
    };
    let expires_at = Tokens::from_json(&stored.key)
        .map(|t| Value::from(super::time::iso_datetime(t.expires_at)))
        .unwrap_or(Value::Null);
    Value::Object(vec![
        ("source".into(), Value::from(stored.source.to_owned())),
        ("expires_at".into(), expires_at),
    ])
}

pub fn login_hint(name: &str) -> String {
    format!("Run `{name} auth login --browser`.")
}
fn auth_error(message: String) -> CliError {
    CliError::new(EXIT::AUTH, "UNAUTHORIZED", vec![message])
}
pub fn not_logged_in(name: &str) -> CliError {
    auth_error(format!(
        "No browser login. The AI screen commands use the browser login, not the Management API key. {}",
        login_hint(name)
    ))
}

/// The access token for the first MCP call of a command, refreshed under the lock of the env when it ends
/// within the hour. The Backend revokes the old access token on a refresh, and a refresh token spent twice
/// revokes the whole login: two processes must never refresh at once.
pub fn access_token(rt: &Runtime, env: &str) -> Result<String, CliError> {
    let d = &rt.d;
    let tokens = load(d, env).ok_or_else(|| not_logged_in(&d.name))?;
    if tokens.expires_at - d.host.wall_now() >= REFRESH_MARGIN_MS {
        return Ok(tokens.access_token);
    }
    let store = StateStore::new(d, format!("oauth-{env}"));
    store
        .with_lock_timeout(LOCK_WAIT_MS, || {
            // Read again under the lock: another process may have refreshed while this one waited.
            let tokens = load(d, env).ok_or_else(|| not_logged_in(&d.name))?;
            if tokens.expires_at - d.host.wall_now() >= REFRESH_MARGIN_MS {
                return Ok(tokens.access_token);
            }
            let fresh = token_request(
                d,
                &format!("{}/oauth/client/token", base_url(env)),
                &[
                    ("grant_type", "refresh_token"),
                    ("refresh_token", &tokens.refresh_token),
                    ("client_id", &tokens.client_id),
                ],
                &tokens.client_id,
                &tokens.redirect_uri,
            )?;
            save(d, env, &fresh)?;
            Ok(fresh.access_token)
        })
        .map_err(|m| {
            CliError::new(
                EXIT::GENERIC,
                "OAUTH_REFRESH_BUSY",
                vec![format!(
                    "Another {} process refreshes the browser login ({m}). Try again in a moment.",
                    d.name
                )],
            )
        })?
}

/// One form POST to the token endpoint, for a code or a refresh token.
fn token_request(
    d: &Deps,
    url: &str,
    form: &[(&str, &str)],
    client_id: &str,
    redirect_uri: &str,
) -> Result<Tokens, CliError> {
    let body = form
        .iter()
        .map(|(k, v)| format!("{k}={}", encode_component(v)))
        .collect::<Vec<_>>()
        .join("&");
    let response = d
        .host
        .fetch(Request {
            method: "POST".into(),
            url: url.into(),
            headers: vec![
                (
                    "Content-Type".into(),
                    "application/x-www-form-urlencoded".into(),
                ),
                ("Accept".into(), "application/json".into()),
            ],
            body: Some(body.into_bytes()),
            timeout_ms: 30_000,
            refuse_redirect: true,
        })
        .map_err(|_| {
            CliError::new(
                EXIT::GENERIC,
                "NETWORK_ERROR",
                vec!["The token request failed before a response.".into()],
            )
        })?;
    let v = json::parse(&String::from_utf8_lossy(&response.body)).unwrap_or(Value::Null);
    if response.status == 400 && text(&v, "error").as_deref() == Some("invalid_grant") {
        return Err(auth_error(format!(
            "The browser login expired or was revoked. {}",
            login_hint(&d.name)
        )));
    }
    let parsed = (response.status == 200)
        .then(|| {
            Some(Tokens {
                access_token: text(&v, "access_token")?,
                refresh_token: text(&v, "refresh_token")?,
                expires_at: d.host.wall_now()
                    + match get(&v, "expires_in")? {
                        Value::Number(n) => (*n as i64) * 1000,
                        _ => return None,
                    },
                client_id: client_id.into(),
                redirect_uri: redirect_uri.into(),
            })
        })
        .flatten();
    parsed.ok_or_else(|| {
        let mut e = CliError::new(
            EXIT::GENERIC,
            "OAUTH_ERROR",
            vec![format!(
                "The token endpoint answered HTTP {} without tokens.",
                response.status
            )],
        );
        e.status = Some(response.status);
        e
    })
}

/// How long the loopback waits for the browser.
const LOGIN_WAIT: Duration = Duration::from_secs(5 * 60);

pub fn base64url(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - chunk.len()));
        for i in 0..=chunk.len() {
            out.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
        }
    }
    out
}
/// 32 random bytes in base64url: a `state` or a PKCE verifier (43 characters).
pub fn random_token() -> String {
    let mut b = [0u8; 32];
    let _ = getrandom::fill(&mut b);
    base64url(&b)
}
/// The S256 PKCE challenge of a verifier.
pub fn challenge(verifier: &str) -> String {
    base64url(&Sha256::digest(verifier.as_bytes()))
}

fn login_error(message: impl Into<String>) -> CliError {
    CliError::new(EXIT::AUTH, "LOGIN_FAILED", vec![message.into()])
}

/// The listener of the redirect: 127.0.0.1 only, a port of the system.
pub fn bind_loopback() -> Result<TcpListener, CliError> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .map_err(|e| login_error(format!("Cannot listen on 127.0.0.1: {e}.")))
}

/// The code of the redirect query, after the checks of `state`, `iss` (when the server sends it) and `error`.
pub fn parse_callback(query: &str, state: &str, issuer: &str) -> Result<String, CliError> {
    let param = |name: &str| {
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .find(|(k, _)| *k == name)
            .and_then(|(_, v)| decode_component(&v.replace('+', " ")))
    };
    if param("state").as_deref() != Some(state) {
        return Err(login_error(
            "The redirect does not carry the state of this login. Nothing was stored.",
        ));
    }
    if let Some(iss) = param("iss")
        && iss != issuer
    {
        return Err(login_error(format!(
            "The redirect comes from the issuer {iss}, not {issuer}. Nothing was stored."
        )));
    }
    if let Some(error) = param("error") {
        let description = param("error_description").unwrap_or_default();
        let message = format!("The login was refused: {error} {description}");
        return Err(login_error(message.trim_end()));
    }
    param("code").ok_or_else(|| login_error("The redirect carries no code."))
}

const PAGE: &str = "<!doctype html><meta charset=utf-8><title>Purchasely CLI</title><p>The Purchasely CLI received the answer of the login. You can close this tab and go back to the terminal.</p>";

/// Answers each request of the browser and returns the query of the first `GET /callback`. Other requests
/// (a favicon, a preconnect) get a 404.
pub fn wait_callback(listener: &TcpListener, timeout: Duration) -> Result<String, CliError> {
    let deadline = Instant::now() + timeout;
    listener
        .set_nonblocking(true)
        .map_err(|e| login_error(e.to_string()))?;
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = Vec::new();
                let mut chunk = [0u8; 2048];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16_384 {
                    match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                let head = String::from_utf8_lossy(&buf);
                let target = head
                    .lines()
                    .next()
                    .and_then(|l| l.strip_prefix("GET "))
                    .and_then(|l| l.split(' ').next())
                    .unwrap_or("");
                let query = target
                    .strip_prefix("/callback?")
                    .or((target == "/callback").then_some(""));
                let (status, body) = match query {
                    Some(_) => ("200 OK", PAGE),
                    None => ("404 Not Found", "Not found"),
                };
                let _ = stream.write_all(
                    format!(
                        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .as_bytes(),
                );
                if let Some(query) = query {
                    return Ok(query.to_owned());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return Err(login_error(
                        "No answer from the browser within 5 minutes. Nothing was stored.",
                    ));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(login_error(e.to_string())),
        }
    }
}

fn fetch_json(
    d: &Deps,
    method: &str,
    url: &str,
    body: Option<Value>,
) -> Result<(u16, Value), CliError> {
    let mut headers = vec![("Accept".into(), "application/json".into())];
    if body.is_some() {
        headers.push(("Content-Type".into(), "application/json".into()));
    }
    let response = d
        .host
        .fetch(Request {
            method: method.into(),
            url: url.into(),
            headers,
            body: body.map(|b| json::stringify(&b, None).unwrap_or_default().into_bytes()),
            timeout_ms: 30_000,
            refuse_redirect: true,
        })
        .map_err(|_| {
            CliError::new(
                EXIT::GENERIC,
                "NETWORK_ERROR",
                vec![format!("The request to {url} failed before a response.")],
            )
        })?;
    Ok((
        response.status,
        json::parse(&String::from_utf8_lossy(&response.body)).unwrap_or(Value::Null),
    ))
}

/// `auth login --browser`: discovery, registration of the loopback redirect, PKCE, then the code exchange.
pub fn login(rt: &Runtime, env: &str) -> Result<(Tokens, Source), CliError> {
    login_with(rt, env, bind_loopback()?)
}

/// `login` with a listener already bound: the redirect URI must name its port before the registration.
pub fn login_with(
    rt: &Runtime,
    env: &str,
    listener: TcpListener,
) -> Result<(Tokens, Source), CliError> {
    let d = &rt.d;
    let base = base_url(env);
    let (status, meta) = fetch_json(
        d,
        "GET",
        &format!("{base}/.well-known/oauth-authorization-server/oauth/client"),
        None,
    )?;
    let endpoint = |key: &str| {
        text(&meta, key).filter(|_| status == 200).ok_or_else(|| {
            login_error(format!(
                "The authorization server metadata of {base} has no {key} (HTTP {status})."
            ))
        })
    };
    let (issuer, authorize, token, register) = (
        endpoint("issuer")?,
        endpoint("authorization_endpoint")?,
        endpoint("token_endpoint")?,
        endpoint("registration_endpoint")?,
    );
    let port = listener
        .local_addr()
        .map_err(|e| login_error(e.to_string()))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");
    let strings =
        |items: &[&str]| Value::Array(items.iter().map(|s| Value::from((*s).to_owned())).collect());
    let (status, client) = fetch_json(
        d,
        "POST",
        &register,
        Some(Value::Object(vec![
            ("client_name".into(), Value::from(format!("{} CLI", d.name))),
            ("redirect_uris".into(), strings(&[&redirect_uri])),
            (
                "grant_types".into(),
                strings(&["authorization_code", "refresh_token"]),
            ),
            ("response_types".into(), strings(&["code"])),
            (
                "token_endpoint_auth_method".into(),
                Value::from("none".to_owned()),
            ),
        ])),
    )?;
    let client_id = text(&client, "client_id")
        .filter(|_| (200..300).contains(&status))
        .ok_or_else(|| login_error(format!("The client registration failed (HTTP {status}).")))?;
    let state = random_token();
    let verifier = random_token();
    let url = format!(
        "{authorize}?response_type=code&client_id={}&redirect_uri={}&state={state}&code_challenge={}&code_challenge_method=S256",
        encode_component(&client_id),
        encode_component(&redirect_uri),
        challenge(&verifier)
    );
    d.host.stderr(&format!(
        "Open this address in a browser to log in (the CLI waits 5 minutes):\n{url}\n"
    ));
    let program = if d.platform == "darwin" {
        "open"
    } else {
        "xdg-open"
    };
    // The address is printed above: a browser that does not open is not an error.
    let _ = d.host.exec(
        program,
        std::slice::from_ref(&url),
        super::deps::ExecOpts {
            timeout_ms: 10_000,
            ..Default::default()
        },
    );
    let query = wait_callback(&listener, LOGIN_WAIT)?;
    drop(listener);
    let code = parse_callback(&query, &state, &issuer)?;
    let tokens = token_request(
        d,
        &token,
        &[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", &redirect_uri),
            ("client_id", &client_id),
            ("code_verifier", &verifier),
        ],
        &client_id,
        &redirect_uri,
    )?;
    let source = save(d, env, &tokens)?;
    Ok((tokens, source))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::testkit::runtime_with;

    const NOW: i64 = 1_000_000;
    fn tokens(expires_at: i64) -> Tokens {
        Tokens {
            access_token: "at_old".into(),
            refresh_token: "rt_old".into(),
            expires_at,
            client_id: "cid".into(),
            redirect_uri: "http://127.0.0.1:5555/callback".into(),
        }
    }

    #[test]
    fn without_login_asks_for_the_browser_login() {
        let (rt, urls, _, _) = runtime_with(&[], None, vec![]);
        let e = access_token(&rt, "prod").unwrap_err();
        assert_eq!(e.exit, EXIT::AUTH);
        assert!(e.message().contains("auth login --browser"), "{e:?}");
        assert!(urls.borrow().is_empty());
    }

    #[test]
    fn a_token_with_more_than_an_hour_left_is_used_as_is() {
        let (rt, urls, _, _) = runtime_with(&[], None, vec![]);
        save(&rt.d, "prod", &tokens(NOW + 2 * 3_600_000)).unwrap();
        assert_eq!(access_token(&rt, "prod").unwrap(), "at_old");
        assert!(urls.borrow().is_empty());
    }

    #[test]
    fn a_token_near_its_end_is_refreshed_and_stored() {
        let (rt, urls, reqs, _) = runtime_with(
            &[],
            None,
            vec![(
                "/oauth/client/token",
                200,
                r#"{"access_token":"at_new","refresh_token":"rt_new","token_type":"Bearer","expires_in":43200}"#,
            )],
        );
        save(&rt.d, "staging", &tokens(NOW + 30 * 60_000)).unwrap();
        assert_eq!(access_token(&rt, "staging").unwrap(), "at_new");
        assert_eq!(
            *urls.borrow(),
            vec!["https://api-staging.purchasely.io/oauth/client/token".to_owned()]
        );
        let body = String::from_utf8(reqs.borrow()[0].body.clone().unwrap()).unwrap();
        assert_eq!(
            body,
            "grant_type=refresh_token&refresh_token=rt_old&client_id=cid"
        );
        let stored = load(&rt.d, "staging").unwrap();
        assert_eq!(
            (stored.access_token.as_str(), stored.refresh_token.as_str()),
            ("at_new", "rt_new")
        );
        assert_eq!(stored.expires_at, NOW + 43_200_000);
        assert_eq!(stored.redirect_uri, "http://127.0.0.1:5555/callback");
    }

    #[test]
    fn invalid_grant_tells_to_log_in_again() {
        let (rt, _, _, _) = runtime_with(
            &[],
            None,
            vec![(
                "/oauth/client/token",
                400,
                r#"{"error":"invalid_grant","error_description":"Invalid or expired refresh token"}"#,
            )],
        );
        save(&rt.d, "prod", &tokens(NOW - 1)).unwrap();
        let e = access_token(&rt, "prod").unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::AUTH, "UNAUTHORIZED"));
        assert!(e.message().contains("auth login --browser"), "{e:?}");
        assert!(!e.message().contains("rt_old"));
    }

    #[test]
    fn no_refresh_while_another_process_holds_the_lock() {
        let (rt, urls, _, _) = runtime_with(&[], None, vec![]);
        save(&rt.d, "prod", &tokens(NOW + 60_000)).unwrap();
        std::fs::create_dir_all(&rt.d.state_dir).unwrap();
        // An empty, fresh lock file is a live lock: only a dead pid or an old file is stale.
        std::fs::write(rt.d.state_dir.join("oauth-prod.lock"), "").unwrap();
        let e = access_token(&rt, "prod").unwrap_err();
        assert_eq!(e.code, "OAUTH_REFRESH_BUSY");
        assert!(urls.borrow().is_empty(), "{:?}", urls.borrow());
    }

    #[test]
    fn pkce_challenge_is_s256_in_base64url() {
        // Reference: Python `urlsafe_b64encode(sha256(verifier).digest()).rstrip(b"=")`.
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gWFrp6Ozo"),
            "GLanJTFZpkGxAKezYlm__VqZ8adxv2ddNfeB1lgAwpY"
        );
        assert_eq!(base64url(b"ab"), "YWI");
        let (a, b) = (random_token(), random_token());
        assert_eq!(a.len(), 43);
        assert!(
            a.bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        );
        assert_ne!(a, b);
    }

    #[test]
    fn the_callback_needs_the_state_of_the_login() {
        let iss = "https://api.purchasely.io/oauth/client";
        let e = parse_callback("code=c1&state=forged", "s1", iss).unwrap_err();
        assert_eq!(e.code, "LOGIN_FAILED");
        assert!(e.message().contains("state"));
        assert!(parse_callback("code=c1", "s1", iss).is_err());
        assert_eq!(
            parse_callback("code=c%2F1&state=s1", "s1", iss).unwrap(),
            "c/1"
        );
    }

    #[test]
    fn the_callback_checks_iss_when_the_server_sends_it() {
        let iss = "https://api.purchasely.io/oauth/client";
        let ok = format!("code=c1&state=s1&iss={}", encode_component(iss));
        assert_eq!(parse_callback(&ok, "s1", iss).unwrap(), "c1");
        let e =
            parse_callback("code=c1&state=s1&iss=https%3A%2F%2Fevil.test", "s1", iss).unwrap_err();
        assert!(e.message().contains("evil.test"), "{e:?}");
        let refused = parse_callback(
            "error=access_denied&error_description=No+consent&state=s1",
            "s1",
            iss,
        )
        .unwrap_err();
        assert!(
            refused.message().contains("access_denied No consent"),
            "{refused:?}"
        );
    }

    #[test]
    fn the_loopback_binds_127_0_0_1_only() {
        let listener = bind_loopback().unwrap();
        let addr = listener.local_addr().unwrap();
        assert_eq!(addr.ip(), std::net::IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_ne!(addr.port(), 0);
    }

    fn browser(port: u16, target: &'static str) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || {
            let mut s = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            write!(s, "GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
            let mut answer = String::new();
            let _ = s.read_to_string(&mut answer);
            answer
        })
    }

    #[test]
    fn the_loopback_answers_only_get_callback() {
        let listener = bind_loopback().unwrap();
        let port = listener.local_addr().unwrap().port();
        // A browser asks for the favicon first, then follows the redirect.
        let tab = std::thread::spawn(move || {
            let favicon = browser(port, "/favicon.ico").join().unwrap();
            (
                favicon,
                browser(port, "/callback?code=c1&state=s1").join().unwrap(),
            )
        });
        let query = wait_callback(&listener, Duration::from_secs(5));
        assert_eq!(query.unwrap(), "code=c1&state=s1");
        let (favicon, callback) = tab.join().unwrap();
        assert!(favicon.starts_with("HTTP/1.1 404"), "{favicon}");
        assert!(callback.starts_with("HTTP/1.1 200"), "{callback}");
    }

    #[test]
    fn a_forged_redirect_stores_nothing_and_spends_no_code() {
        let (rt, urls, reqs, _) = runtime_with(
            &[],
            None,
            vec![
                (
                    "/.well-known/oauth-authorization-server/oauth/client",
                    200,
                    r#"{"issuer":"https://api.purchasely.io/oauth/client","authorization_endpoint":"https://api.purchasely.io/oauth/client/authorize","token_endpoint":"https://api.purchasely.io/oauth/client/token","registration_endpoint":"https://api.purchasely.io/oauth/client/register"}"#,
                ),
                (
                    "/oauth/client/register",
                    201,
                    r#"{"client_id":"cid_signed"}"#,
                ),
            ],
        );
        let listener = bind_loopback().unwrap();
        let port = listener.local_addr().unwrap().port();
        let attacker = browser(port, "/callback?code=stolen&state=forged");
        let e = login_with(&rt, "prod", listener).unwrap_err();
        attacker.join().unwrap();
        assert_eq!(e.code, "LOGIN_FAILED");
        assert!(
            urls.borrow().iter().all(|u| !u.ends_with("/token")),
            "{:?}",
            urls.borrow()
        );
        assert!(load(&rt.d, "prod").is_none());
        let register = String::from_utf8(reqs.borrow()[1].body.clone().unwrap()).unwrap();
        assert!(
            register.contains(&format!(
                r#""redirect_uris":["http://127.0.0.1:{port}/callback"]"#
            )),
            "{register}"
        );
    }
}
