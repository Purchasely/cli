//! Credential precedence, surface definitions, hashing, and macOS Security CLI adapter.
use super::{
    config::{credentials_path, write_secret_json},
    deps::{Deps, Keychain, KeychainError},
    json::Value,
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io::Write,
    process::{Command, Stdio},
    sync::{OnceLock, RwLock},
};
pub type Surface = String;
pub type Source = &'static str;
#[derive(Clone, Copy, Debug)]
pub struct Rate {
    pub default: f64,
    pub cap: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct SurfaceDef {
    pub env_var: &'static str,
    pub what: &'static str,
    pub hint: fn(&str) -> String,
    pub rate: Rate,
    pub display: Option<fn(&str) -> String>,
}
fn management_hint(name: &str) -> String {
    format!("Run `{name} auth login` or set PURCHASELY_API_KEY.")
}
fn registry() -> &'static RwLock<HashMap<String, SurfaceDef>> {
    static R: OnceLock<RwLock<HashMap<String, SurfaceDef>>> = OnceLock::new();
    R.get_or_init(|| {
        let mut m = HashMap::new();
        m.insert(
            "management".into(),
            SurfaceDef {
                env_var: "PURCHASELY_API_KEY",
                what: "Management API key",
                hint: management_hint,
                rate: Rate {
                    default: 0.8,
                    cap: 1.0,
                },
                display: None,
            },
        );
        RwLock::new(m)
    })
}
pub fn define_surface(id: impl Into<String>, def: SurfaceDef) {
    if let Ok(mut m) = registry().write() {
        m.insert(id.into(), def);
    }
}
pub fn surface_def(id: &str) -> Result<SurfaceDef, String> {
    registry()
        .read()
        .map_err(|_| "surface registry unavailable".to_string())?
        .get(id)
        .cloned()
        .ok_or_else(|| format!("unknown surface {id}"))
}
pub fn what(id: &str) -> Result<String, String> {
    Ok(surface_def(id)?.what.into())
}
pub fn hint(id: &str, name: &str) -> Result<String, String> {
    Ok((surface_def(id)?.hint)(name))
}
pub fn key_hash(key: &str) -> String {
    let h = Sha256::digest(key.as_bytes());
    h[..6].iter().map(|x| format!("{x:02x}")).collect()
}
pub fn redact(key: Option<&str>) -> String {
    key.map(|s| {
        format!(
            "…{}",
            s.chars()
                .rev()
                .take(4)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>()
        )
    })
    .unwrap_or_else(|| "-".into())
}
pub fn credential_display(surface: &str, key: Option<&str>) -> String {
    if let (Some(k), Ok(def)) = (key, surface_def(surface))
        && let Some(display) = def.display
    {
        return display(k);
    }
    redact(key)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credential {
    pub source: Source,
    pub key: String,
}
type Creds = HashMap<String, HashMap<String, String>>;
/// The read of a lookup. Unix follows a link (a dotfiles repo). Windows refuses a link or another reparse
/// point, as the refresh check and the mutations do: a lookup never finds a credential that cannot be saved.
fn read_creds(path: std::path::PathBuf) -> Creds {
    #[cfg(unix)]
    {
        creds_from(super::config::read_json(path, Value::Object(vec![])))
    }
    #[cfg(windows)]
    {
        read_creds_nofollow(&path).unwrap_or_default()
    }
}
fn creds_from(v: Value) -> Creds {
    let mut out = Creds::new();
    if let Value::Object(envs) = v {
        for (e, v) in envs {
            if let Value::Object(surfs) = v {
                for (s, v) in surfs {
                    if let Some(k) = v.as_str() {
                        out.entry(e.clone()).or_default().insert(s, k);
                    }
                }
            }
        }
    }
    out
}
/// `read_creds` for a mutation: the open refuses a link (O_NOFOLLOW), so a link put there after the check
/// fails the mutation instead of being read through. A missing file is an empty map.
fn read_creds_nofollow(path: &std::path::Path) -> Result<Creds, String> {
    use std::io::Read;
    #[cfg(unix)]
    let file = {
        use std::os::unix::fs::OpenOptionsExt;
        match std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path)
        {
            Ok(f) => Some(f),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    };
    #[cfg(windows)]
    let file = open_no_reparse(path)?;
    let Some(mut f) = file else {
        return Ok(Creds::new());
    };
    let mut text = String::new();
    f.read_to_string(&mut text)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(creds_from(
        super::json::parse(&text).unwrap_or(Value::Object(vec![])),
    ))
}
/// Windows: opens the file itself, never the target of a link or of another reparse point, and refuses a
/// reparse point by the attribute of the handle. A metadata error fails the check. `None`: no file.
#[cfg(windows)]
fn open_no_reparse(path: &std::path::Path) -> Result<Option<std::fs::File>, String> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    let f = match std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let meta = f
        .metadata()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(link_refused(path));
    }
    Ok(Some(f))
}
fn creds_value(c: &Creds) -> Value {
    Value::Object(
        c.iter()
            .map(|(e, ss)| {
                (
                    e.clone(),
                    Value::Object(
                        ss.iter()
                            .map(|(s, k)| (s.clone(), Value::from(k.clone())))
                            .collect(),
                    ),
                )
            })
            .collect(),
    )
}
pub fn resolve_credential(
    d: &Deps,
    env: &str,
    surface: &str,
) -> Result<Option<Credential>, String> {
    let def = surface_def(surface)?;
    if let Some(k) = d.env.get(def.env_var).filter(|k| !k.is_empty()) {
        return Ok(Some(Credential {
            source: "env",
            key: k.clone(),
        }));
    }
    Ok(stored_credential(d, env, surface))
}
/// The stored credential of a surface: the keychain, then the file. No environment variable.
pub fn stored_credential(d: &Deps, env: &str, surface: &str) -> Option<Credential> {
    read_stored(d, env, surface).unwrap_or_else(|_| file_credential(d, env, surface))
}
/// `stored_credential` that reports a keychain read error instead of reading the file: a keychain that does
/// not answer is not "no credential".
pub fn read_stored(d: &Deps, env: &str, surface: &str) -> Result<Option<Credential>, String> {
    if let Some(kc) = d.host.keychain() {
        match kc.get("purchasely-cli", &format!("{env}:{surface}")) {
            Err(e) => return Err(e.0),
            Ok(Some(k)) if !k.is_empty() => {
                return Ok(Some(Credential {
                    source: "keychain",
                    key: k,
                }));
            }
            Ok(_) => {}
        }
    }
    Ok(file_credential(d, env, surface))
}
fn file_credential(d: &Deps, env: &str, surface: &str) -> Option<Credential> {
    let file = read_creds(credentials_path(&d.config_dir));
    file.get(env)
        .and_then(|x| x.get(surface))
        .map(|k| Credential {
            source: "file",
            key: k.clone(),
        })
}
pub fn store_credential(d: &Deps, env: &str, surface: &str, key: &str) -> Result<Source, String> {
    let account = format!("{env}:{surface}");
    let stored = if let Some(kc) = d.host.keychain() {
        kc.set("purchasely-cli", &account, key)
    } else {
        Err(KeychainError("keychain unavailable".into()))
    };
    if stored.is_ok() {
        return Ok("keychain");
    }
    with_file_lock(d, || {
        let path = credentials_path(&d.config_dir);
        refuse_link(&path)?;
        let mut c = read_creds_nofollow(&path)?;
        c.entry(env.into())
            .or_default()
            .insert(surface.into(), key.into());
        write_secret_json(path, &creds_value(&c)).map_err(|e| e.to_string())
    })?;
    Ok("file")
}
/// Secrets never go through a link: a symlinked credentials file is refused for every write and removal.
/// The fallback file can take a write: it is not a symlink. A refresh checks it before it spends a token.
pub fn check_file_writable(d: &Deps) -> Result<(), String> {
    refuse_link(&credentials_path(&d.config_dir))
}
fn refuse_link(path: &std::path::Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(link_refused(path));
        }
        Ok(())
    }
    #[cfg(windows)]
    {
        open_no_reparse(path).map(drop)
    }
}
fn link_refused(path: &std::path::Path) -> String {
    format!(
        "{} is a symbolic link; the CLI does not write credentials through a link. Replace it with a regular file or use the keychain.",
        path.display()
    )
}
/// Every writer of the credentials file (both envs, the key and the browser login) reads, changes and
/// writes it under one lock next to the file in the config dir: two writers never lose each other's entry.
fn with_file_lock(d: &Deps, f: impl FnMut() -> Result<(), String>) -> Result<(), String> {
    super::state::StateStore::in_dir(d, d.config_dir.clone(), "credentials")
        .with_lock(f)
        .map_err(|m| format!("credentials file: {m}"))?
}
pub fn remove_credential(d: &Deps, env: &str, surface: &str) -> Result<(), String> {
    let account = format!("{env}:{surface}");
    // Both stores are tried; each failure is reported. A missing item is removed already.
    let mut failures = Vec::new();
    if let Some(kc) = d.host.keychain() {
        match kc.delete("purchasely-cli", &account) {
            Ok(()) => {}
            Err(e) if e.0 == NOT_FOUND => {}
            Err(e) => failures.push(format!("the keychain kept {account}: {}", e.0)),
        }
    }
    let file = with_file_lock(d, || {
        let path = credentials_path(&d.config_dir);
        refuse_link(&path)?;
        let mut c = read_creds_nofollow(&path)?;
        if let Some(x) = c.get_mut(env) {
            x.remove(surface);
            if x.is_empty() {
                c.remove(env);
            }
        }
        // Never unlink: a symlinked file would lose its link and keep its target. An empty map stays.
        write_secret_json(path, &creds_value(&c)).map_err(|e| e.to_string())
    });
    if let Err(e) = file {
        failures.push(format!("the credentials file kept {account}: {e}"));
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}
/// The macOS keychain through `/usr/bin/security` (D3). `program` is `security`; tests give a fake.
pub struct SecurityKeychain {
    pub program: std::path::PathBuf,
}
impl SecurityKeychain {
    fn call(&self, args: &[&str], input: Option<&[u8]>) -> Result<String, KeychainError> {
        let mut c = Command::new(&self.program);
        c.args(args).stdout(Stdio::piped()).stderr(Stdio::null());
        if input.is_some() {
            c.stdin(Stdio::piped());
        }
        let mut p = super::exec::spawn(&mut c).map_err(|e| KeychainError(e.to_string()))?;
        if let Some(bytes) = input
            && let Some(mut s) = p.stdin.take()
        {
            s.write_all(bytes)
                .map_err(|e| KeychainError(e.to_string()))?
        }
        let o = p
            .wait_with_output()
            .map_err(|e| KeychainError(e.to_string()))?;
        if !o.status.success() {
            return Err(KeychainError(match o.status.code() {
                Some(ITEM_NOT_FOUND) => NOT_FOUND.into(),
                _ => "security command failed".into(),
            }));
        }
        Ok(String::from_utf8_lossy(&o.stdout).trim().into())
    }
}
/// The exit code of `security` for errSecItemNotFound.
const ITEM_NOT_FOUND: i32 = 44;
pub const NOT_FOUND: &str = "keychain item not found";
impl Keychain for SecurityKeychain {
    fn get(&self, s: &str, a: &str) -> Result<Option<String>, KeychainError> {
        // A missing item is no item; a real read error stays an error for read_stored.
        match self.call(&["find-generic-password", "-s", s, "-a", a, "-w"], None) {
            Ok(o) => Ok((!o.is_empty()).then_some(o)),
            Err(e) if e.0 == NOT_FOUND => Ok(None),
            Err(e) => Err(e),
        }
    }
    fn set(&self, s: &str, a: &str, k: &str) -> Result<(), KeychainError> {
        let hex = k
            .as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        self.call(
            &["-i"],
            Some(format!("add-generic-password -U -s {s} -a {a} -X {hex}\n").as_bytes()),
        )
        .map(|_| ())
    }
    fn delete(&self, s: &str, a: &str) -> Result<(), KeychainError> {
        self.call(&["delete-generic-password", "-s", s, "-a", a], None)
            .map(|_| ())
    }
}
pub fn default_keychain(platform: &str) -> Option<SecurityKeychain> {
    (platform == "darwin").then(|| SecurityKeychain {
        program: "security".into(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    /// `security` exits 44 (errSecItemNotFound) for a missing item: that is no item, not a read error.
    #[cfg(unix)]
    #[test]
    fn a_missing_keychain_item_is_none_and_other_failures_stay_errors() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("kc-exit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = |name: &str, code: i32| {
            let path = dir.join(name);
            std::fs::write(&path, format!("#!/bin/sh\nexit {code}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            SecurityKeychain { program: path }
        };
        assert!(matches!(script("missing", 44).get("s", "a"), Ok(None)));
        assert!(script("broken", 1).get("s", "a").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
    use crate::core::deps::*;
    use std::{collections::BTreeMap, path::PathBuf};
    struct H {
        kc: Option<Box<dyn Keychain>>,
    }
    impl Host for H {
        fn fetch(&self, _: Request) -> Result<Response, NetError> {
            Ok(Response::default())
        }
        fn exec(&self, _: &str, _: &[String], _: ExecOpts) -> Result<ExecResult, ExecError> {
            Ok(ExecResult::default())
        }
        fn prompt(&self, _: &str, _: bool) -> String {
            String::new()
        }
        fn read_stdin(&self) -> String {
            String::new()
        }
        fn now(&self) -> i64 {
            0
        }
        fn wall_now(&self) -> i64 {
            0
        }
        // A lock of another thread of this test is a live lock.
        fn pid_alive(&self, _: u32) -> bool {
            true
        }
        fn sleep(&self, _: i64) {}
        fn stdout(&self, _: &str) {}
        fn stderr(&self, _: &str) {}
        fn keychain(&self) -> Option<&dyn Keychain> {
            self.kc.as_deref()
        }
        fn io(&self) -> Option<&dyn Io> {
            None
        }
    }
    fn d(dir: PathBuf, kc: Option<Box<dyn Keychain>>) -> Deps {
        Deps {
            host: Box::new(H { kc }),
            env: BTreeMap::new(),
            is_tty: false,
            config_dir: dir.clone(),
            state_dir: dir.clone(),
            cache_dir: dir,
            version: "x".into(),
            pid: 1,
            name: "purchasely".into(),
            host_url: String::new(),
            ext: None,
            self_exe: PathBuf::new(),
            platform: "linux",
            stdout_tty: false,
            stdin_tty: false,
            columns: None,
        }
    }
    #[cfg(unix)]
    #[test]
    fn keychain_via_fake_security() {
        let root = std::env::temp_dir().join(format!("fake-security-{}", std::process::id()));
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let script = bin.join("security");
        std::fs::write(&script,"#!/bin/sh\nif [ \"$1\" = find-generic-password ]; then echo keychain-secret; exit 0; fi\nexit 0\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let kc = SecurityKeychain { program: script };
        assert_eq!(
            kc.get("purchasely-cli", "prod:management")
                .unwrap()
                .as_deref(),
            Some("keychain-secret")
        );
        let _ = std::fs::remove_dir_all(root);
    }
    struct BrokenKeychain;
    impl Keychain for BrokenKeychain {
        fn get(&self, _: &str, _: &str) -> Result<Option<String>, KeychainError> {
            Err(KeychainError("unavailable".into()))
        }
        fn set(&self, _: &str, _: &str, _: &str) -> Result<(), KeychainError> {
            Err(KeychainError("unavailable".into()))
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), KeychainError> {
            Err(KeychainError("unavailable".into()))
        }
    }
    #[test]
    fn fallback_on_failure() {
        let dir = std::env::temp_dir().join(format!("credential-fallback-{}", std::process::id()));
        let d = d(dir.clone(), Some(Box::new(BrokenKeychain)));
        let creds = Value::Object(vec![(
            "prod".into(),
            Value::Object(vec![(
                "management".into(),
                Value::from("file-secret".into()),
            )]),
        )]);
        write_secret_json(credentials_path(&dir), &creds).unwrap();
        let got = resolve_credential(&d, "prod", "management")
            .unwrap()
            .unwrap();
        assert_eq!(got.source, "file");
        assert_eq!(got.key, "file-secret");
        let _ = std::fs::remove_dir_all(dir);
    }

    struct MissingKeychain;
    impl Keychain for MissingKeychain {
        fn get(&self, _: &str, _: &str) -> Result<Option<String>, KeychainError> {
            Ok(None)
        }
        fn set(&self, _: &str, _: &str, _: &str) -> Result<(), KeychainError> {
            Ok(())
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), KeychainError> {
            Err(KeychainError(NOT_FOUND.into()))
        }
    }
    #[test]
    fn remove_reports_a_keychain_that_refuses_the_delete() {
        let dir = std::env::temp_dir().join(format!("credential-remove-{}", std::process::id()));
        let broken = d(dir.clone(), Some(Box::new(BrokenKeychain)));
        let e = remove_credential(&broken, "prod", "management").unwrap_err();
        assert!(e.contains("unavailable"), "{e}");
        let missing = d(dir.clone(), Some(Box::new(MissingKeychain)));
        assert_eq!(remove_credential(&missing, "prod", "oauth"), Ok(()));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Two processes (here threads with their own deps) write the file for two envs at once.
    #[test]
    fn concurrent_file_writes_keep_every_entry_and_never_show_a_partial_file() {
        let dir = std::env::temp_dir().join(format!("credential-race-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = credentials_path(&dir);
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let reader = {
            let (file, stop) = (file.clone(), stop.clone());
            std::thread::spawn(move || {
                let mut partial = 0;
                while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                    if let Ok(text) = std::fs::read_to_string(&file)
                        && crate::core::json::parse(&text).is_err()
                    {
                        partial += 1;
                    }
                }
                partial
            })
        };
        let writers: Vec<_> = [(1u32, "prod"), (2, "staging")]
            .into_iter()
            .map(|(pid, env)| {
                let dir = dir.clone();
                std::thread::spawn(move || {
                    let mut deps = d(dir, None);
                    deps.pid = pid;
                    for i in 0..60 {
                        store_credential(&deps, env, &format!("s{i}"), "k").unwrap();
                    }
                })
            })
            .collect();
        writers.into_iter().for_each(|w| w.join().unwrap());
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(reader.join().unwrap(), 0, "a reader saw a partial file");
        let creds = read_creds(file);
        for env in ["prod", "staging"] {
            assert_eq!(
                creds.get(env).map(|s| s.len()),
                Some(60),
                "{env}: lost writes"
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn remove_reports_a_fallback_file_that_cannot_be_unlinked() {
        let dir = std::env::temp_dir().join(format!("credential-unlink-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // A directory where the file should be: unlink fails with an error other than NotFound.
        std::fs::create_dir_all(credentials_path(&dir)).unwrap();
        let e = remove_credential(&d(dir.clone(), None), "prod", "management").unwrap_err();
        assert!(e.contains("credentials file"), "{e}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn remove_cleans_the_file_even_when_the_keychain_refuses() {
        let dir = std::env::temp_dir().join(format!("credential-both-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let creds = Value::Object(vec![(
            "prod".into(),
            Value::Object(vec![(
                "management".into(),
                Value::from("file-secret".into()),
            )]),
        )]);
        write_secret_json(credentials_path(&dir), &creds).unwrap();
        let e = remove_credential(
            &d(dir.clone(), Some(Box::new(BrokenKeychain))),
            "prod",
            "management",
        )
        .unwrap_err();
        assert!(e.contains("keychain"), "{e}");
        let left = std::fs::read_to_string(credentials_path(&dir)).unwrap();
        assert!(
            !left.contains("file-secret"),
            "the file entry is removed anyway: {left}"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_credentials_file_is_never_written_or_removed() {
        let root = std::env::temp_dir().join(format!("credential-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (config, shared) = (root.join("config"), root.join("dotfiles"));
        std::fs::create_dir_all(&config).unwrap();
        std::fs::create_dir_all(&shared).unwrap();
        let target = shared.join("credentials.json");
        let before = r#"{"prod":{"management":"pk_linked"}}"#;
        std::fs::write(&target, before).unwrap();
        let link = credentials_path(&config);
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let deps = d(config.clone(), None);
        let e = store_credential(&deps, "prod", "oauth", "secret").unwrap_err();
        assert!(e.contains("is a symbolic link"), "{e}");
        let e = remove_credential(&deps, "prod", "management").unwrap_err();
        assert!(e.contains("is a symbolic link"), "{e}");
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            std::fs::read_to_string(&target).unwrap(),
            before,
            "the target is unchanged"
        );
        // Reads still follow the link.
        assert_eq!(
            stored_credential(&deps, "prod", "management").map(|c| c.key),
            Some("pk_linked".into())
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn the_mutation_read_does_not_follow_a_link() {
        let dir = std::env::temp_dir().join(format!("credential-nofollow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let regular = dir.join("regular.json");
        std::fs::write(&regular, r#"{"prod":{"management":"k"}}"#).unwrap();
        assert_eq!(
            read_creds_nofollow(&regular).unwrap()["prod"]["management"],
            "k"
        );
        assert!(
            read_creds_nofollow(&dir.join("missing.json"))
                .unwrap()
                .is_empty()
        );
        let link = dir.join("link.json");
        std::os::unix::fs::symlink(&regular, &link).unwrap();
        assert!(
            read_creds_nofollow(&link).is_err(),
            "a link must fail the read"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Run by the `windows-check` CI job: a link (a reparse point) fails the read of a mutation.
    #[cfg(windows)]
    #[test]
    fn windows_refuses_a_reparse_point() {
        let dir = std::env::temp_dir().join(format!("credential-reparse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let regular = dir.join("regular.json");
        std::fs::write(&regular, r#"{"prod":{"management":"k"}}"#).unwrap();
        assert_eq!(
            read_creds_nofollow(&regular).unwrap()["prod"]["management"],
            "k"
        );
        assert!(
            read_creds_nofollow(&dir.join("missing.json"))
                .unwrap()
                .is_empty()
        );
        let link = dir.join("link.json");
        std::os::windows::fs::symlink_file(&regular, &link).unwrap();
        let error = read_creds_nofollow(&link).unwrap_err();
        assert!(error.contains("is a symbolic link"), "{error}");
        // The lookup, the refresh check and both mutations refuse the same link.
        let config = dir.join("config");
        std::fs::create_dir_all(&config).unwrap();
        std::os::windows::fs::symlink_file(&regular, credentials_path(&config)).unwrap();
        let deps = d(config, None);
        assert_eq!(
            stored_credential(&deps, "prod", "management").map(|c| c.key),
            None
        );
        for error in [
            check_file_writable(&deps).unwrap_err(),
            store_credential(&deps, "prod", "oauth", "secret").unwrap_err(),
            remove_credential(&deps, "prod", "management").unwrap_err(),
        ] {
            assert!(error.contains("is a symbolic link"), "{error}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
