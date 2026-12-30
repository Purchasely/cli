//! The browser login of the client MCP (`/oauth/client` of the Backend): the stored tokens and their refresh.
use super::{
    credentials::{Source, read_stored, remove_credential, store_credential, stored_credential},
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
#[derive(Clone, PartialEq)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub client_id: String,
    pub redirect_uri: String,
}

/// The tokens never reach a log or a panic message.
impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tokens")
            .field("access_token", &"<hidden>")
            .field("refresh_token", &"<hidden>")
            .field("expires_at", &self.expires_at)
            .field("client_id", &self.client_id)
            .field("redirect_uri", &self.redirect_uri)
            .finish()
    }
}

/// The issuer of the client MCP on the API host of the env, and its token endpoint (login and refresh).
fn issuer_url(env: &str) -> String {
    format!("{}/oauth/client", base_url(env))
}
fn token_url(env: &str) -> String {
    format!("{}/token", issuer_url(env))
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

/// The stored login, with a keychain read error kept apart from "no login".
fn read(d: &Deps, env: &str) -> Result<Option<Tokens>, CliError> {
    read_stored(d, env, SURFACE)
        .map(|c| c.and_then(|c| Tokens::from_json(&c.key)))
        .map_err(read_error)
}
fn read_error(m: String) -> CliError {
    CliError::new(
        EXIT::GENERIC,
        "CREDENTIAL_READ_FAILED",
        vec![format!("The keychain did not give the browser login: {m}")],
    )
}
/// The program and arguments that open an address in the browser. On Windows `rundll32` takes the
/// address as one argument: no shell parses an `&` in it.
pub fn open_command(platform: &str, url: &str) -> (&'static str, Vec<String>) {
    match platform {
        "darwin" => ("open", vec![url.to_owned()]),
        "windows" => (
            "rundll32",
            vec!["url.dll,FileProtocolHandler".to_owned(), url.to_owned()],
        ),
        _ => ("xdg-open", vec![url.to_owned()]),
    }
}

pub fn load(d: &Deps, env: &str) -> Option<Tokens> {
    stored_credential(d, env, SURFACE).and_then(|c| Tokens::from_json(&c.key))
}
/// Login save, logout and refresh share the lock of the env: none of them undoes another.
fn locked<T>(d: &Deps, env: &str, f: impl FnMut() -> Result<T, CliError>) -> Result<T, CliError> {
    StateStore::new(d, format!("oauth-{env}"))
        .with_lock_timeout(LOCK_WAIT_MS, f)
        .map_err(|m| {
            CliError::new(
                EXIT::GENERIC,
                "OAUTH_REFRESH_BUSY",
                vec![format!(
                    "Another {} process uses the browser login ({m}). Try again in a moment.",
                    d.name
                )],
            )
        })?
}
pub fn save(d: &Deps, env: &str, tokens: &Tokens) -> Result<Source, CliError> {
    locked(d, env, || store(d, env, tokens))
}
pub fn remove(d: &Deps, env: &str) -> Result<(), CliError> {
    locked(d, env, || erase(d, env))
}
/// Stores the tokens, then reads them back. A keychain that refuses the write sends them to the file, but
/// `load` reads the keychain first: its old entry is deleted, else the save fails. Otherwise the next
/// refresh would spend the old refresh token, and the Backend would revoke the whole login.
fn store(d: &Deps, env: &str, tokens: &Tokens) -> Result<Source, CliError> {
    let failed = |m: String| CliError::new(EXIT::GENERIC, "CREDENTIAL_STORE_FAILED", vec![m]);
    let source = store_credential(d, env, SURFACE, &tokens.to_json()).map_err(failed)?;
    match read(d, env) {
        Ok(Some(back)) if back == *tokens => Ok(source),
        // The keychain took the write; a read that fails now says nothing about the entry: delete nothing.
        Err(_) if source == "keychain" => Ok(source),
        // The file got the tokens and the keychain still gives another login: delete that one only.
        Ok(Some(_)) if source == "file" => {
            if let Some(kc) = d.host.keychain() {
                let _ = kc.delete("purchasely-cli", &format!("{env}:{SURFACE}"));
            }
            match read(d, env) {
                Ok(Some(back)) if back == *tokens => Ok(source),
                _ => Err(failed(
                    "The keychain keeps an older browser login and refuses to change it.".into(),
                )),
            }
        }
        _ => Err(failed(
            "The browser login was written but cannot be read back.".into(),
        )),
    }
}
fn erase(d: &Deps, env: &str) -> Result<(), CliError> {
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
/// The login hint of `e`, with the env of the command: a bare one logs into production.
pub fn name_env(mut e: CliError, env: &str) -> CliError {
    if e.code == "UNAUTHORIZED" {
        for m in e.messages.iter_mut().filter(|m| !m.contains("--env")) {
            *m = m.replace(
                "auth login --browser`",
                &format!("auth login --browser --env {env}`"),
            );
        }
    }
    e
}
pub fn not_logged_in(name: &str) -> CliError {
    auth_error(format!(
        "No browser login. This command uses the browser login, not the Management API key. {}",
        login_hint(name)
    ))
}

/// The login (its access token and client) for the first MCP call of a command, refreshed under the lock of the env when it ends
/// within the hour. The Backend revokes the old access token on a refresh, and a refresh token spent twice
/// revokes the whole login: two processes must never refresh at once.
pub fn access_token(rt: &Runtime, env: &str) -> Result<Tokens, CliError> {
    let d = &rt.d;
    let tokens = read(d, env)?.ok_or_else(|| not_logged_in(&d.name))?;
    if tokens.expires_at - d.host.wall_now() >= REFRESH_MARGIN_MS {
        return Ok(tokens);
    }
    locked(d, env, || {
        // Read again under the lock: another process may have refreshed while this one waited.
        let stored = read_stored(d, env, SURFACE).map_err(read_error)?;
        let from_file = stored.as_ref().is_some_and(|c| c.source == "file");
        let tokens = stored
            .and_then(|c| Tokens::from_json(&c.key))
            .ok_or_else(|| not_logged_in(&d.name))?;
        if tokens.expires_at - d.host.wall_now() >= REFRESH_MARGIN_MS {
            return Ok(tokens);
        }
        // The server rotates the pair as soon as it gets the refresh token: a file-backed login that cannot
        // be written back (a symlinked credentials.json) must fail before the request, or the new pair is lost.
        if from_file {
            super::credentials::check_file_writable(d)
                .map_err(|m| CliError::new(EXIT::GENERIC, "CREDENTIAL_STORE_FAILED", vec![m]))?;
        }
        let result = token_request(
            d,
            &token_url(env),
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &tokens.refresh_token),
                ("client_id", &tokens.client_id),
            ],
            &tokens.client_id,
            &tokens.redirect_uri,
        );
        settle(d, env, &tokens, result)
    })
}

/// The end of a refresh, under the lock: its result applies only while the stored login is still the one
/// that was refreshed (same refresh token). After a logout or a new login, the result is dropped.
fn settle(
    d: &Deps,
    env: &str,
    spent: &Tokens,
    result: Result<Tokens, CliError>,
) -> Result<Tokens, CliError> {
    let current = match read(d, env) {
        Ok(current) => current,
        // The read failed, not the login: the rotated tokens are the only valid ones now (the old refresh
        // token is spent on the server). Keep them; on a failed refresh, delete nothing.
        Err(_) => {
            let fresh = result?;
            store(d, env, &fresh)?;
            return Ok(fresh);
        }
    };
    if current.as_ref().map(|t| &t.refresh_token) != Some(&spent.refresh_token) {
        return current.ok_or_else(|| not_logged_in(&d.name));
    }
    match result {
        Ok(fresh) => {
            store(d, env, &fresh)?;
            Ok(fresh)
        }
        Err(e) => {
            // invalid_grant: the login is spent or revoked. Keeping it would only fail again.
            if e.code == "UNAUTHORIZED" {
                let _ = erase(d, env);
            }
            Err(e)
        }
    }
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
/// How long one connection to the loopback may take to send its request.
const CONNECTION_READ: Duration = Duration::from_secs(5);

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
pub fn random_token() -> Result<String, CliError> {
    random_with(getrandom::fill)
}
fn random_with<E>(fill: impl FnOnce(&mut [u8]) -> Result<(), E>) -> Result<String, CliError> {
    let mut b = [0u8; 32];
    fill(&mut b).map_err(|_| login_error("The system gave no random bytes for the login."))?;
    Ok(base64url(&b))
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

/// The code of the redirect query, after the checks of `state`, `iss` and `error`.
fn query_param(query: &str, name: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == name)
        .and_then(|(_, v)| decode_component(&v.replace('+', " ")))
}

pub fn parse_callback(query: &str, state: &str, issuer: &str) -> Result<String, CliError> {
    let param = |name: &str| query_param(query, name);
    if param("state").as_deref() != Some(state) {
        return Err(login_error(
            "The redirect does not carry the state of this login. Nothing was stored.",
        ));
    }
    // The server says it sends iss (RFC 9207): a redirect without it is not from this login.
    match param("iss") {
        Some(iss) if iss == issuer => {}
        Some(iss) => {
            return Err(login_error(format!(
                "The redirect comes from the issuer {iss}, not {issuer}. Nothing was stored."
            )));
        }
        None => {
            return Err(login_error(
                "The redirect carries no iss. Nothing was stored.",
            ));
        }
    }
    if let Some(error) = param("error") {
        let description = param("error_description").unwrap_or_default();
        let message = format!("The login was refused: {error} {description}");
        return Err(login_error(message.trim_end()));
    }
    param("code").ok_or_else(|| login_error("The redirect carries no code."))
}

const PAGE: &str = "<!doctype html><meta charset=utf-8><title>Purchasely CLI</title><p>The Purchasely CLI received the answer of the login. You can close this tab and go back to the terminal.</p>";

/// Answers each request of the browser and returns the query of the first `GET /callback` with the `state`
/// of this login. A callback with another state (a page or a local process) gets a 400 and the wait goes on;
/// other requests (a favicon, a preconnect) get a 404.
pub fn wait_callback(
    listener: &TcpListener,
    timeout: Duration,
    state: &str,
) -> Result<String, CliError> {
    let deadline = Instant::now() + timeout;
    listener
        .set_nonblocking(true)
        .map_err(|e| login_error(e.to_string()))?;
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                // One connection reads for 5 s at most, and never past the deadline of the login.
                let stop = (Instant::now() + CONNECTION_READ).min(deadline);
                let mut buf = Vec::new();
                let mut chunk = [0u8; 2048];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16_384 {
                    let left = stop.saturating_duration_since(Instant::now());
                    if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
                        break;
                    }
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
                let ours = query.filter(|q| query_param(q, "state").as_deref() == Some(state));
                let (status, body) = match (query, ours) {
                    (_, Some(_)) => ("200 OK", PAGE),
                    (Some(_), None) => ("400 Bad Request", "Not the state of this login"),
                    (None, _) => ("404 Not Found", "Not found"),
                };
                let _ = stream.write_all(
                    format!(
                        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .as_bytes(),
                );
                if let Some(query) = ours {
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
/// The login page address. The scope asks for the consent of the support commands.
fn authorize_url(
    authorize: &str,
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    verifier: &str,
) -> String {
    format!(
        "{authorize}?response_type=code&client_id={}&redirect_uri={}&state={state}&code_challenge={}&code_challenge_method=S256",
        encode_component(client_id),
        encode_component(redirect_uri),
        challenge(verifier),
    )
}

pub fn login(rt: &Runtime, env: &str) -> Result<(Tokens, Source), CliError> {
    login_with(rt, env, bind_loopback()?, LOGIN_WAIT)
}

/// `login` with a listener already bound: the redirect URI must name its port before the registration.
pub fn login_with(
    rt: &Runtime,
    env: &str,
    listener: TcpListener,
    wait: Duration,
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
    // Pinned to the API host of the env: the metadata cannot send the code or the user elsewhere.
    let token_endpoint = token_url(env);
    if issuer != issuer_url(env) {
        return Err(login_error(format!(
            "The authorization server names the issuer {issuer}, not {}.",
            issuer_url(env)
        )));
    }
    if token != token_endpoint {
        return Err(login_error(format!(
            "The authorization server names the token endpoint {token}, not {token_endpoint}."
        )));
    }
    for url in [&authorize, &register] {
        if !url.starts_with(&format!("{base}/")) {
            return Err(login_error(format!(
                "The authorization server names {url}, outside {base}."
            )));
        }
    }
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
    let state = random_token()?;
    let verifier = random_token()?;
    let url = authorize_url(&authorize, &client_id, &redirect_uri, &state, &verifier);
    d.host.stderr(&format!(
        "Open this address in a browser to log in (the CLI waits 5 minutes):\n{url}\n"
    ));
    let (program, args) = open_command(d.platform, &url);
    // The address is printed above: a browser that does not open is not an error.
    let _ = d.host.exec(
        program,
        &args,
        super::deps::ExecOpts {
            timeout_ms: 10_000,
            ..Default::default()
        },
    );
    let query = wait_callback(&listener, wait, &state)?;
    drop(listener);
    let code = parse_callback(&query, &state, &issuer)?;
    let tokens = token_request(
        d,
        &token_endpoint,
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
    use crate::core::{
        app::testkit::runtime_with,
        deps::{
            ExecError, ExecOpts, ExecResult, Host, Io, Keychain, KeychainError, NetError, Response,
        },
    };
    use std::{cell::RefCell, collections::BTreeMap, path::PathBuf};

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
        assert_eq!(access_token(&rt, "prod").unwrap().access_token, "at_old");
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
        assert_eq!(access_token(&rt, "staging").unwrap().access_token, "at_new");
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
        // A spent or revoked login is removed: the next command asks for a login at once.
        assert!(load(&rt.d, "prod").is_none());
    }

    #[test]
    fn debug_hides_the_tokens() {
        let shown = format!("{:?}", tokens(NOW));
        assert!(
            !shown.contains("at_old") && !shown.contains("rt_old"),
            "{shown}"
        );
        assert!(shown.contains("cid"), "{shown}");
    }

    #[test]
    fn a_random_failure_fails_the_login() {
        let e = random_with(|_: &mut [u8]| Err(())).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::AUTH, "LOGIN_FAILED"));
    }

    /// The store of a rival process that holds the lock of `prod` for real. Its pid is 0: the fake
    /// host calls every pid dead, and a lock without a pid is live while its file is fresh.
    fn rival_lock<'a>(rival: &'a mut Deps, d: &Deps) -> StateStore<'a> {
        rival.state_dir = d.state_dir.clone();
        rival.pid = 0;
        StateStore::new(rival, "oauth-prod")
    }

    #[test]
    fn no_refresh_while_another_process_holds_the_lock() {
        // The rival comes first: building a testkit runtime wipes its temp root.
        let mut rival = runtime_with(&[], None, vec![]).0;
        let (rt, urls, _, _) = runtime_with(&[], None, vec![]);
        save(&rt.d, "prod", &tokens(NOW + 60_000)).unwrap();
        std::fs::create_dir_all(&rt.d.state_dir).unwrap();
        let e = rival_lock(&mut rival.d, &rt.d)
            .with_lock(|| access_token(&rt, "prod"))
            .unwrap()
            .unwrap_err();
        assert_eq!(e.code, "OAUTH_REFRESH_BUSY");
        assert!(urls.borrow().is_empty(), "{:?}", urls.borrow());
    }

    #[test]
    fn the_login_page_always_asks_for_the_support_scope() {
        let url = authorize_url(
            "https://api.purchasely.io/oauth/client/authorize",
            "cid",
            "http://127.0.0.1:1/callback",
            "st",
            "v",
        );
        assert!(!url.contains("scope="), "{url}");
        assert!(url.starts_with(
            "https://api.purchasely.io/oauth/client/authorize?response_type=code&client_id=cid&"
        ));
    }

    #[test]
    fn pkce_challenge_is_s256_in_base64url() {
        // Reference: Python `urlsafe_b64encode(sha256(verifier).digest()).rstrip(b"=")`.
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gWFrp6Ozo"),
            "GLanJTFZpkGxAKezYlm__VqZ8adxv2ddNfeB1lgAwpY"
        );
        assert_eq!(base64url(b"ab"), "YWI");
        let (a, b) = (random_token().unwrap(), random_token().unwrap());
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
        let ok = format!("code=c%2F1&state=s1&iss={}", encode_component(iss));
        assert_eq!(parse_callback(&ok, "s1", iss).unwrap(), "c/1");
    }

    #[test]
    fn the_callback_needs_iss() {
        let iss = "https://api.purchasely.io/oauth/client";
        let e = parse_callback("code=c1&state=s1", "s1", iss).unwrap_err();
        assert!(e.message().contains("iss"), "{e:?}");
    }

    #[test]
    fn the_callback_checks_iss() {
        let iss = "https://api.purchasely.io/oauth/client";
        let ok = format!("code=c1&state=s1&iss={}", encode_component(iss));
        assert_eq!(parse_callback(&ok, "s1", iss).unwrap(), "c1");
        let e =
            parse_callback("code=c1&state=s1&iss=https%3A%2F%2Fevil.test", "s1", iss).unwrap_err();
        assert!(e.message().contains("evil.test"), "{e:?}");
        let refused = parse_callback(
            &format!(
                "error=access_denied&error_description=No+consent&state=s1&iss={}",
                encode_component(iss)
            ),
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
        let query = wait_callback(&listener, Duration::from_secs(5), "s1");
        assert_eq!(query.unwrap(), "code=c1&state=s1");
        let (favicon, callback) = tab.join().unwrap();
        assert!(favicon.starts_with("HTTP/1.1 404"), "{favicon}");
        assert!(callback.starts_with("HTTP/1.1 200"), "{callback}");
    }

    #[test]
    fn a_forged_callback_gets_400_and_the_wait_goes_on() {
        let listener = bind_loopback().unwrap();
        let port = listener.local_addr().unwrap().port();
        // A page or a local process hits the redirect first; the browser comes next.
        let tab = std::thread::spawn(move || {
            let forged = browser(port, "/callback?code=stolen&state=forged")
                .join()
                .unwrap();
            (
                forged,
                browser(port, "/callback?code=c1&state=s1").join().unwrap(),
            )
        });
        let query = wait_callback(&listener, Duration::from_secs(5), "s1").unwrap();
        assert_eq!(query, "code=c1&state=s1");
        let (forged, real) = tab.join().unwrap();
        assert!(forged.starts_with("HTTP/1.1 400"), "{forged}");
        assert!(real.starts_with("HTTP/1.1 200"), "{real}");
    }

    const META: &str = r#"{"issuer":"https://api.purchasely.io/oauth/client","authorization_endpoint":"https://api.purchasely.io/oauth/client/authorize","token_endpoint":"https://api.purchasely.io/oauth/client/token","registration_endpoint":"https://api.purchasely.io/oauth/client/register"}"#;

    /// A login whose metadata names something else than the API host of the env: refused before registration.
    #[test]
    fn the_issuer_and_the_endpoints_are_pinned_to_the_api_host() {
        for (from, to) in [
            (
                r#""issuer":"https://api.purchasely.io/oauth/client""#,
                r#""issuer":"https://api.purchasely.io/oauth/other""#,
            ),
            (
                "https://api.purchasely.io/oauth/client/authorize",
                "https://api.purchasely.io.evil.test/authorize",
            ),
            (
                "https://api.purchasely.io/oauth/client/register",
                "https://evil.test/register",
            ),
            (
                "https://api.purchasely.io/oauth/client/token",
                "https://api.purchasely.io/oauth/other/token",
            ),
        ] {
            let meta: &'static str = Box::leak(META.replace(from, to).into_boxed_str());
            let (rt, urls, _, _) = runtime_with(
                &[],
                None,
                vec![(
                    "/.well-known/oauth-authorization-server/oauth/client",
                    200,
                    meta,
                )],
            );
            let e = login_with(
                &rt,
                "prod",
                bind_loopback().unwrap(),
                Duration::from_millis(200),
            )
            .unwrap_err();
            assert_eq!(e.code, "LOGIN_FAILED", "{to}: {e:?}");
            assert_eq!(urls.borrow().len(), 1, "{to}: {:?}", urls.borrow());
        }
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
                    META,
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
        let e = login_with(&rt, "prod", listener, Duration::from_secs(1)).unwrap_err();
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

    fn other_login() -> Tokens {
        Tokens {
            access_token: "at_other".into(),
            refresh_token: "rt_other".into(),
            ..tokens(NOW + 3_600_000)
        }
    }
    fn fresh() -> Tokens {
        Tokens {
            access_token: "at_fresh".into(),
            refresh_token: "rt_fresh".into(),
            ..tokens(NOW + 43_200_000)
        }
    }

    #[test]
    fn a_refresh_that_ends_after_a_logout_stores_nothing() {
        let (rt, _, _, _) = runtime_with(&[], None, vec![]);
        let e = settle(&rt.d, "prod", &tokens(NOW), Ok(fresh())).unwrap_err();
        assert_eq!(e.exit, EXIT::AUTH);
        assert!(load(&rt.d, "prod").is_none());
    }

    #[test]
    fn a_refresh_keeps_a_new_login_saved_meanwhile() {
        let (rt, _, _, _) = runtime_with(&[], None, vec![]);
        save(&rt.d, "prod", &other_login()).unwrap();
        assert_eq!(
            settle(&rt.d, "prod", &tokens(NOW), Ok(fresh()))
                .unwrap()
                .access_token,
            "at_other"
        );
        assert_eq!(load(&rt.d, "prod"), Some(other_login()));
        let spent = auth_error("invalid_grant".into());
        assert_eq!(
            settle(&rt.d, "prod", &tokens(NOW), Err(spent))
                .unwrap()
                .access_token,
            "at_other"
        );
        assert_eq!(
            load(&rt.d, "prod"),
            Some(other_login()),
            "invalid_grant of the old login keeps the new one"
        );
    }

    #[test]
    fn logout_waits_for_a_refresh_in_flight() {
        let mut rival = runtime_with(&[], None, vec![]).0;
        let (rt, _, _, _) = runtime_with(&[], None, vec![]);
        save(&rt.d, "prod", &tokens(NOW)).unwrap();
        std::fs::create_dir_all(&rt.d.state_dir).unwrap();
        let e = rival_lock(&mut rival.d, &rt.d)
            .with_lock(|| remove(&rt.d, "prod"))
            .unwrap()
            .unwrap_err();
        assert_eq!(e.code, "OAUTH_REFRESH_BUSY");
        assert!(load(&rt.d, "prod").is_some());
    }

    /// A keychain that holds an old login. `set` and `delete` work or not; the next `failing_gets` reads fail.
    #[derive(Default)]
    struct Kc {
        map: RefCell<BTreeMap<String, String>>,
        set_fails: bool,
        delete_fails: bool,
        failing_gets: std::cell::Cell<u32>,
        deletes: std::cell::Cell<u32>,
    }
    impl Keychain for &Kc {
        fn get(&self, _: &str, a: &str) -> Result<Option<String>, KeychainError> {
            if self.failing_gets.get() > 0 {
                self.failing_gets.set(self.failing_gets.get() - 1);
                return Err(KeychainError("interaction not allowed".into()));
            }
            Ok(self.map.borrow().get(a).cloned())
        }
        fn set(&self, _: &str, a: &str, k: &str) -> Result<(), KeychainError> {
            if self.set_fails {
                return Err(KeychainError("locked".into()));
            }
            self.map.borrow_mut().insert(a.into(), k.into());
            Ok(())
        }
        fn delete(&self, _: &str, a: &str) -> Result<(), KeychainError> {
            self.deletes.set(self.deletes.get() + 1);
            if self.delete_fails {
                return Err(KeychainError("locked".into()));
            }
            self.map.borrow_mut().remove(a);
            Ok(())
        }
    }
    struct KcHost(&'static Kc);
    impl Host for KcHost {
        fn fetch(&self, _: Request) -> Result<Response, NetError> {
            Err(NetError::default())
        }
        fn exec(&self, _: &str, _: &[String], _: ExecOpts) -> Result<ExecResult, ExecError> {
            Err(ExecError::NotFound)
        }
        fn prompt(&self, _: &str, _: bool) -> String {
            String::new()
        }
        fn read_stdin(&self) -> String {
            String::new()
        }
        fn now(&self) -> i64 {
            NOW
        }
        fn wall_now(&self) -> i64 {
            NOW
        }
        fn pid_alive(&self, _: u32) -> bool {
            false
        }
        fn sleep(&self, _: i64) {}
        fn stdout(&self, _: &str) {}
        fn stderr(&self, _: &str) {}
        fn keychain(&self) -> Option<&dyn Keychain> {
            Some(&self.0)
        }
        fn io(&self) -> Option<&dyn Io> {
            None
        }
    }
    /// The deps on a keychain that holds the old login, and that keychain (leaked: a test reads it after).
    fn keychain_deps(tag: &str, kc: Kc) -> (Deps, &'static Kc) {
        let dir = std::env::temp_dir().join(format!("oauth-kc-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        kc.map
            .borrow_mut()
            .insert("prod:oauth".into(), tokens(NOW).to_json());
        let kc: &'static Kc = Box::leak(Box::new(kc));
        let d = Deps {
            host: Box::new(KcHost(kc)),
            env: BTreeMap::new(),
            is_tty: false,
            config_dir: dir.clone(),
            state_dir: dir.join("state"),
            cache_dir: dir,
            version: "1.0.0".into(),
            pid: 1,
            name: "purchasely".into(),
            host_url: String::new(),
            ext: None,
            self_exe: PathBuf::new(),
            platform: "darwin",
            stdout_tty: false,
            stdin_tty: false,
            columns: None,
        };
        (d, kc)
    }

    #[test]
    fn a_failed_read_after_a_refresh_keeps_the_rotated_tokens() {
        let (d, kc) = keychain_deps("settle-read", Kc::default());
        // The read of settle fails; the keychain works again for the save and its read-back.
        kc.failing_gets.set(1);
        assert_eq!(
            settle(&d, "prod", &tokens(NOW), Ok(fresh()))
                .unwrap()
                .access_token,
            "at_fresh"
        );
        assert_eq!(load(&d, "prod"), Some(fresh()));
        assert_eq!(kc.deletes.get(), 0);
    }

    #[test]
    fn a_failed_read_back_deletes_nothing() {
        let (d, kc) = keychain_deps("readback", Kc::default());
        kc.failing_gets.set(1);
        save(&d, "prod", &fresh()).unwrap();
        assert_eq!(
            kc.deletes.get(),
            0,
            "the keychain write worked: nothing to delete"
        );
        assert_eq!(load(&d, "prod"), Some(fresh()));
    }

    #[test]
    fn a_save_that_falls_back_to_the_file_is_read_back() {
        let (d, _) = keychain_deps(
            "fallback",
            Kc {
                set_fails: true,
                ..Kc::default()
            },
        );
        save(&d, "prod", &fresh()).unwrap();
        assert_eq!(
            load(&d, "prod"),
            Some(fresh()),
            "the next refresh must not spend the old refresh token"
        );
    }

    #[test]
    fn a_save_that_cannot_be_read_back_fails() {
        let (d, _) = keychain_deps(
            "stuck",
            Kc {
                set_fails: true,
                delete_fails: true,
                ..Kc::default()
            },
        );
        let e = save(&d, "prod", &fresh()).unwrap_err();
        assert_eq!(e.code, "CREDENTIAL_STORE_FAILED");
    }

    #[test]
    fn a_slow_peer_does_not_hold_the_login() {
        let listener = bind_loopback().unwrap();
        let port = listener.local_addr().unwrap().port();
        // One byte a second keeps a read with a 5 s timeout busy for as long as the peer wants.
        std::thread::spawn(move || {
            let mut s = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            for _ in 0..12 {
                if s.write_all(b"G").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        });
        std::thread::sleep(Duration::from_millis(100));
        let real = browser(port, "/callback?code=c1&state=s1");
        let start = Instant::now();
        let query = wait_callback(&listener, Duration::from_secs(30), "s1").unwrap();
        assert_eq!(query, "code=c1&state=s1");
        assert!(
            start.elapsed() < Duration::from_secs(9),
            "{:?}",
            start.elapsed()
        );
        real.join().unwrap();
    }

    #[test]
    fn an_unreadable_keychain_is_not_a_missing_login() {
        let (d, kc) = keychain_deps("first-read", Kc::default());
        kc.failing_gets.set(1);
        let rt = Runtime::new(d);
        let e = access_token(&rt, "prod").unwrap_err();
        assert_eq!(e.code, "CREDENTIAL_READ_FAILED", "{e:?}");
    }

    #[cfg(unix)]
    #[test]
    fn no_refresh_is_sent_for_a_login_that_could_not_be_saved_back() {
        let (rt, urls, _, _) = runtime_with(&[], None, vec![]);
        // A file-backed login (no keychain) in a symlinked credentials.json, near its end.
        let target = rt.d.config_dir.join("elsewhere.json");
        let body = format!(
            r#"{{"prod":{{"oauth":{}}}}}"#,
            json::stringify(&Value::from(tokens(NOW + 60_000).to_json()), None).unwrap()
        );
        std::fs::write(&target, &body).unwrap();
        let link = crate::core::config::credentials_path(&rt.d.config_dir);
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(
            load(&rt.d, "prod").is_some(),
            "the login reads through the link"
        );
        let e = access_token(&rt, "prod").unwrap_err();
        assert!(e.message().contains("is a symbolic link"), "{e:?}");
        assert!(
            urls.borrow().is_empty(),
            "no refresh sent: {:?}",
            urls.borrow()
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), body);
    }

    /// Run by the `windows-check` CI job: the real host gives the browser program the address as one
    /// argument, `&` included. The test binary stands in for `rundll32` and prints what it gets.
    #[cfg(windows)]
    #[test]
    fn windows_browser_gets_the_address_with_an_ampersand_as_one_argument() {
        use crate::core::deps::{ExecOpts, Host};
        let url = "https://auth.example.test/authorize?a=1&b=two&state=x";
        let (program, args) = open_command("windows", url);
        assert_eq!(program, "rundll32");
        // Exactly two arguments, written out here: the handler, then the whole address.
        assert_eq!(args, ["url.dll,FileProtocolHandler", url]);
        let exe = std::env::current_exe().unwrap();
        let argv = [
            "--exact".to_owned(),
            "core::oauth::tests::browser_argv_child".to_owned(),
            "--nocapture".to_owned(),
        ]
        .into_iter()
        .chain(args.clone())
        .collect::<Vec<_>>();
        let out = crate::core::real::RealHost::new(BTreeMap::new())
            .exec(
                &exe.to_string_lossy(),
                &argv,
                ExecOpts {
                    timeout_ms: 60_000,
                    ..ExecOpts::default()
                },
            )
            .unwrap();
        assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
        let expected = format!("argv={:?}", ["url.dll,FileProtocolHandler", url]);
        assert!(out.stdout.contains(&expected), "{}", out.stdout);
    }

    /// The child of the test above: it prints its arguments after the test filters.
    #[cfg(windows)]
    #[test]
    fn browser_argv_child() {
        let args: Vec<String> = std::env::args().skip(4).collect();
        if args.first().map(String::as_str) == Some("url.dll,FileProtocolHandler") {
            println!("argv={args:?}");
        }
    }
}
