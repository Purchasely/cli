//! Owner: P5b
use crate::{
    cli::{Command, OptionDef, Parsed},
    core::{
        config,
        credentials::{credential_display, hint, remove_credential, store_credential, what},
        errors::{CliError, EXIT, usage},
        json::Value,
        oauth,
        runtime::{Runtime, add_globals},
    },
};

fn json_output(rt: &Runtime, value: Value) {
    rt.d.host.stdout(&format!(
        "{}\n",
        crate::core::json::stringify(&value, None).unwrap_or_else(|_| "{}".into())
    ));
}

fn login(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let env = rt.env(p.opt("env"))?;
    if p.flag("support") && !p.flag("browser") {
        return Err(usage("--support needs --browser."));
    }
    if p.flag("browser") {
        if p.opt("api-key").is_some() || p.opt("email").is_some() {
            return Err(usage(
                "--browser takes no --api-key and no --email: the browser login is a separate login.",
            ));
        }
        if p.flag("dry-run") {
            return Err(usage(
                "--browser takes no --dry-run: the login has no request to show before the browser opens.",
            ));
        }
        let (tokens, source) = oauth::login(rt, &env, p.flag("support"))?;
        json_output(
            rt,
            Value::Object(vec![
                ("stored".into(), Value::Bool(true)),
                ("env".into(), Value::from(env)),
                ("surface".into(), Value::from(oauth::SURFACE.to_owned())),
                ("source".into(), Value::from(source.to_owned())),
                (
                    "expires_at".into(),
                    Value::from(crate::core::time::iso_datetime(tokens.expires_at)),
                ),
            ]),
        );
        return Ok(());
    }
    let identity =
        rt.d.ext
            .as_ref()
            .is_some_and(|extension| extension.identity);
    let key = p
        .opt("api-key")
        .map(str::to_owned)
        .unwrap_or_else(|| {
            if rt.d.is_tty {
                rt.d.host.prompt("Management API key: ", true)
            } else {
                rt.d.host.read_stdin()
            }
        })
        .trim()
        .to_owned();
    if key.is_empty() {
        return Err(usage(format!(
            "No {}. Pass --api-key, type it at the prompt, or pipe it on stdin.",
            what("management").unwrap_or_else(|_| "Management API key".into())
        )));
    }
    let email = if identity {
        let supplied = p.opt("email").map(str::to_owned).unwrap_or_else(|| {
            if rt.d.is_tty {
                rt.d.host.prompt(
                    &format!(
                        "Your email [{}]: ",
                        rt.cfg.identity_email.as_deref().unwrap_or("")
                    ),
                    false,
                )
            } else {
                String::new()
            }
        });
        let email = if supplied.trim().is_empty() {
            rt.cfg.identity_email.clone().unwrap_or_default()
        } else {
            supplied.trim().to_owned()
        };
        if !email.is_empty() && !email.contains('@') {
            return Err(usage("The email is not valid."));
        }
        email
    } else {
        String::new()
    };
    let source = store_credential(&rt.d, &env, "management", &key).map_err(|message| {
        CliError::new(EXIT::GENERIC, "CREDENTIAL_STORE_FAILED", vec![message])
    })?;
    if identity {
        rt.cfg.identity_email = (!email.is_empty()).then_some(email.clone());
        let mut value = match config::read_config(&rt.d.config_dir) {
            Value::Object(entries) => entries,
            _ => vec![],
        };
        value.retain(|(name, _)| name != "identity_email");
        if let Some(address) = &rt.cfg.identity_email {
            value.push(("identity_email".into(), Value::from(address.clone())));
        }
        config::write_config(&rt.d.config_dir, &Value::Object(value)).map_err(|error| {
            CliError::new(
                EXIT::GENERIC,
                "CONFIG_WRITE_FAILED",
                vec![error.to_string()],
            )
        })?;
    }
    json_output(
        rt,
        Value::Object(vec![
            ("stored".into(), Value::Bool(true)),
            ("env".into(), Value::from(env)),
            ("surface".into(), Value::from("management".to_owned())),
            ("source".into(), Value::from(source.to_owned())),
            (
                "key".into(),
                Value::from(credential_display("management", Some(&key))),
            ),
            (
                "identity".into(),
                if email.is_empty() {
                    Value::Null
                } else {
                    Value::from(email)
                },
            ),
        ]),
    );
    Ok(())
}

fn status(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let env = rt.env(p.opt("env"))?;
    let credential = rt
        .credential(&env, "management")
        .map_err(|message| CliError::new(EXIT::GENERIC, "CREDENTIAL_READ_FAILED", vec![message]))?;
    let browser = oauth::status(&rt.d, &env);
    let Some(credential) = credential else {
        let mut e = CliError::new(
            EXIT::AUTH,
            "UNAUTHORIZED",
            vec![format!(
                "No {}. {}",
                what("management").unwrap_or_default(),
                hint("management", &rt.d.name).unwrap_or_default()
            )],
        );
        // The browser login is still worth knowing: its source and end, never a token.
        e.extra.insert("oauth".into(), browser);
        return Err(e);
    };
    let identity = if rt
        .d
        .ext
        .as_ref()
        .is_some_and(|extension| extension.identity)
    {
        rt.cfg
            .identity_email
            .clone()
            .map(Value::from)
            .unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    json_output(
        rt,
        Value::Object(vec![
            ("env".into(), Value::from(env)),
            ("surface".into(), Value::from("management".to_owned())),
            ("source".into(), Value::from(credential.source.to_owned())),
            (
                "key".into(),
                Value::from(credential_display("management", Some(&credential.key))),
            ),
            ("identity".into(), identity),
            ("oauth".into(), browser),
        ]),
    );
    Ok(())
}

fn logout(p: &Parsed, rt: &mut Runtime) -> Result<(), CliError> {
    let env = rt.env(p.opt("env"))?;
    if p.flag("dry-run") {
        return Err(usage(
            "auth logout takes no --dry-run: it sends no request, it deletes the stored credentials.",
        ));
    }
    // Every store of both surfaces is tried; the error lists each one that kept a credential.
    let mut failures = Vec::new();
    let mut removed = Vec::new();
    match remove_credential(&rt.d, &env, "management") {
        Ok(()) => removed.push(Value::from("management".to_owned())),
        Err(message) => failures.push(message),
    }
    match oauth::remove(&rt.d, &env) {
        Ok(()) => removed.push(Value::from(oauth::SURFACE.to_owned())),
        Err(e) => failures.extend(e.messages),
    }
    if !failures.is_empty() {
        let mut e = CliError::new(EXIT::GENERIC, "CREDENTIAL_REMOVE_FAILED", failures);
        e.extra.insert("removed".into(), Value::Array(removed));
        return Err(e);
    }
    json_output(
        rt,
        Value::Object(vec![
            ("removed".into(), Value::Bool(true)),
            ("env".into(), Value::from(env)),
            ("surface".into(), Value::from("management".to_owned())),
        ]),
    );
    Ok(())
}

pub fn register(program: &mut Command, rt: &mut Runtime) {
    let mut auth = Command::new("auth").description("Manage the Management API key");
    for name in ["login", "status", "logout"] {
        rt.taken.insert(format!("auth {name}"));
    }
    let mut login_command = Command::new("login").description("Store the Management API key");
    add_globals(&mut login_command);
    login_command.options.push(OptionDef::value(
        "--api-key <key>",
        "the key (visible in the shell history: prefer the prompt or stdin)",
    ));
    if rt
        .d
        .ext
        .as_ref()
        .is_some_and(|extension| extension.identity)
    {
        login_command.options.push(OptionDef::value(
            "--email <email>",
            "your email, sent in the User-Agent",
        ));
    }
    login_command.options.push(OptionDef::boolean(
        "--browser",
        "log in with the browser instead of a key (for screens generate, ai-edit, copy, and support)",
    ));
    login_command.options.push(OptionDef::boolean(
        "--support",
        "with --browser: also ask for the Support conversations consent (needed by the support commands)",
    ));
    login_command = login_command.after_help("\nThe key comes from the hidden prompt, from --api-key or from stdin. It is not checked against the API: no read endpoint works for every Management scope.\n\n--browser opens the login page of Purchasely in the browser (the address is also printed on stderr) and waits\n5 minutes for the answer on 127.0.0.1. You choose the apps and the permissions there. The tokens go to the\nkeychain, or to the credentials file without a keychain. The key login stays for the other commands.\n");
    login_command = login_command.action(login);
    let mut status_command =
        Command::new("status").description("Show where the credential comes from");
    add_globals(&mut status_command);
    status_command = status_command.after_help("\nPrints the source of the credential (env, keychain or file), its last 4 characters and the identity.\noauth is the browser login: its source and the end of its access token, or null. Exit 3 when there is no\nManagement API key, also with a browser login: the error JSON then carries oauth.\n");
    status_command = status_command.action(status);
    let mut logout_command = Command::new("logout").description("Delete the stored credential");
    add_globals(&mut logout_command);
    logout_command = logout_command.after_help("\nDeletes the key and the browser login stored in the keychain or in the file. A key in the environment is not\ntouched. The browser login is not revoked on the server: it ends with its tokens.\n");
    logout_command = logout_command.action(logout);
    auth.commands
        .extend([login_command, status_command, logout_command]);
    program.commands.push(auth);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{
        app::testkit::runtime,
        oauth::{Tokens, load, save},
    };

    fn browser_login(rt: &Runtime) {
        save(
            &rt.d,
            "prod",
            &Tokens {
                access_token: "at_secret".into(),
                refresh_token: "rt_secret".into(),
                expires_at: 0,
                client_id: "cid".into(),
                redirect_uri: "http://127.0.0.1:5555/callback".into(),
            },
        )
        .unwrap();
    }

    #[test]
    fn status_shows_the_key_and_the_browser_login_without_tokens() {
        let (mut rt, _, out) = runtime(&[], None);
        browser_login(&rt);
        status(&Parsed::default(), &mut rt).unwrap();
        let out = out.borrow().concat();
        assert!(
            out.contains(r#""source":"env""#)
                && out.contains(
                    r#""oauth":{"source":"file","expires_at":"1970-01-01T00:00:00.000Z"}"#
                ),
            "{out}"
        );
        assert!(!out.contains("at_secret") && !out.contains("rt_secret"));
    }

    #[test]
    fn status_keeps_exit_3_without_a_key_even_with_a_browser_login() {
        let (mut rt, _, out) = runtime(&[], None);
        rt.d.env.remove("PURCHASELY_API_KEY");
        browser_login(&rt);
        let e = status(&Parsed::default(), &mut rt).unwrap_err();
        assert_eq!((e.exit, e.code.as_str()), (EXIT::AUTH, "UNAUTHORIZED"));
        let json = e.to_json();
        assert!(
            json.contains(r#""oauth":{"source":"file","expires_at":"#),
            "{json}"
        );
        assert!(
            !json.contains("at_secret") && !json.contains("rt_secret"),
            "{json}"
        );
        assert!(out.borrow().is_empty());
    }

    #[test]
    fn browser_login_refuses_a_key_or_an_email() {
        for flag in ["api-key", "email"] {
            let (mut rt, urls, _) = runtime(&[], None);
            let mut p = Parsed::default();
            p.options.insert("browser".into(), vec!["true".into()]);
            p.options.insert(flag.into(), vec!["x".into()]);
            let e = login(&p, &mut rt).unwrap_err();
            assert_eq!(e.exit, EXIT::USAGE, "{flag}: {e:?}");
            assert!(urls.borrow().is_empty());
        }
    }

    #[test]
    fn logout_removes_the_browser_login_too() {
        let (mut rt, _, _) = runtime(&[], None);
        browser_login(&rt);
        logout(&Parsed::default(), &mut rt).unwrap();
        assert!(load(&rt.d, "prod").is_none());
    }

    #[test]
    fn browser_login_refuses_dry_run() {
        let (mut rt, urls, _) = runtime(&[], None);
        let mut p = Parsed::default();
        p.options.insert("browser".into(), vec!["true".into()]);
        p.options.insert("dry-run".into(), vec!["true".into()]);
        let e = login(&p, &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::USAGE, "{e:?}");
        assert!(urls.borrow().is_empty());
    }

    #[test]
    fn logout_refuses_dry_run_and_keeps_both_logins() {
        let (rt, _, _) = runtime(&[("PURCHASELY_DISABLE_AUTOUPDATE", "1")], None);
        store_credential(&rt.d, "prod", "management", "pk_kept").unwrap();
        browser_login(&rt);
        let file = crate::core::config::credentials_path(&rt.d.config_dir);
        let argv = ["auth", "logout", "--dry-run"].map(String::from).to_vec();
        assert_eq!(crate::run::run(argv, rt.d), EXIT::USAGE);
        let kept = std::fs::read_to_string(file).unwrap();
        assert!(
            kept.contains("pk_kept") && kept.contains("at_secret"),
            "{kept}"
        );
    }

    /// A keychain that answers no item, refuses writes (the file gets them) and refuses deletes.
    struct LockedKeychain;
    impl crate::core::deps::Keychain for LockedKeychain {
        fn get(
            &self,
            _: &str,
            _: &str,
        ) -> Result<Option<String>, crate::core::deps::KeychainError> {
            Ok(None)
        }
        fn set(&self, _: &str, _: &str, _: &str) -> Result<(), crate::core::deps::KeychainError> {
            Err(crate::core::deps::KeychainError("locked".into()))
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), crate::core::deps::KeychainError> {
            Err(crate::core::deps::KeychainError("locked".into()))
        }
    }

    #[test]
    fn logout_tries_every_store_and_lists_what_failed() {
        let (mut rt, _, out) =
            crate::core::app::testkit::runtime_with_keychain(&[], Box::new(LockedKeychain));
        store_credential(&rt.d, "prod", "management", "pk_kept").unwrap();
        browser_login(&rt);
        let e = logout(&Parsed::default(), &mut rt).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (EXIT::GENERIC, "CREDENTIAL_REMOVE_FAILED")
        );
        let all = e.message();
        assert!(
            all.contains("prod:management") && all.contains("prod:oauth"),
            "{all}"
        );
        let file = crate::core::config::credentials_path(&rt.d.config_dir);
        let left = std::fs::read_to_string(file).unwrap();
        assert!(
            !left.contains("pk_kept") && !left.contains("at_secret"),
            "the file entries of both surfaces are removed: {left}"
        );
        assert!(out.borrow().is_empty(), "no removed:true");
    }

    #[test]
    fn save_and_logout_refuse_a_symlinked_credentials_file() {
        let (mut rt, _, out) = runtime(&[], None);
        let target = rt.d.config_dir.join("elsewhere.json");
        std::fs::write(&target, "{}").unwrap();
        let link = crate::core::config::credentials_path(&rt.d.config_dir);
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let tokens = Tokens {
            access_token: "at_secret".into(),
            refresh_token: "rt_secret".into(),
            expires_at: 0,
            client_id: "cid".into(),
            redirect_uri: "http://127.0.0.1:5555/callback".into(),
        };
        let e = save(&rt.d, "prod", &tokens).unwrap_err();
        assert_eq!(e.code, "CREDENTIAL_STORE_FAILED");
        assert!(e.message().contains("is a symbolic link"), "{e:?}");
        let e = logout(&Parsed::default(), &mut rt).unwrap_err();
        assert_eq!(e.code, "CREDENTIAL_REMOVE_FAILED");
        assert!(e.message().contains("is a symbolic link"), "{e:?}");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "{}");
        assert!(out.borrow().is_empty());
    }

    #[test]
    fn support_needs_the_browser_login() {
        let (mut rt, urls, _) = crate::core::app::testkit::runtime(&[], None);
        let mut p = Parsed::default();
        p.options.insert("support".into(), vec!["true".into()]);
        let e = login(&p, &mut rt).unwrap_err();
        assert_eq!(e.exit, EXIT::USAGE);
        assert!(e.message().contains("--support needs --browser"), "{e:?}");
        assert!(urls.borrow().is_empty());
    }
}
