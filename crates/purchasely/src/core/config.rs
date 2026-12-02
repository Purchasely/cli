use super::json::{self, Value};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub identity_email: Option<String>,
    pub rate: Option<Vec<(String, f64)>>,
    pub auto_update: Option<bool>,
    pub read_only: Option<bool>,
    pub write_allowlist: Option<Value>,
    /// An object keyed by env (`{"prod": "app_x"}`): prod ids do not exist in staging.
    pub default_app: Option<Value>,
}
pub fn read_json(file: impl AsRef<Path>, fallback: Value) -> Value {
    fs::read_to_string(file)
        .ok()
        .and_then(|s| json::parse(&s).ok())
        .unwrap_or(fallback)
}
/// The file that a config write changes: the target of a symlink (a dotfiles repo), else the path itself.
fn resolve_target(file: &Path) -> io::Result<PathBuf> {
    if fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink()) {
        let dir = file.parent().unwrap_or(Path::new("."));
        fs::canonicalize(file).or_else(|_| fs::read_link(file).map(|t| dir.join(t)))
    } else {
        Ok(file.to_path_buf())
    }
}
/// Creates a CLI directory (mode 0700, also for an existing one). Only the CLI's own directories.
fn own_dir(dir: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
}
/// Writes the JSON at `file` itself (a symlink there is replaced, never followed), in a 0700 directory.
pub fn write_secret_json(file: impl AsRef<Path>, value: &Value) -> io::Result<()> {
    let file = file.as_ref();
    own_dir(file.parent().unwrap_or(Path::new(".")))?;
    write_atomic(file, value)
}
/// A new temp file next to `target`, then a rename: a reader sees the old file or the new one, never part.
/// Its name is random and create_new refuses an existing file: no planted file is reused.
fn write_atomic(target: &Path, value: &Value) -> io::Result<()> {
    let data = format!(
        "{}\n",
        json::stringify_pretty(value)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.message))?
    );
    let target_dir = target.parent().unwrap_or(Path::new("."));
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let (tmp, mut f) = {
        let mut tries = 0;
        loop {
            let mut r = [0u8; 8];
            getrandom::fill(&mut r).map_err(|e| io::Error::other(e.to_string()))?;
            let suffix: String = r.iter().map(|b| format!("{b:02x}")).collect();
            let tmp = target_dir.join(format!(".{name}.{}.{suffix}.tmp", std::process::id()));
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&tmp)
            {
                Ok(f) => break (tmp, f),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && tries < 3 => tries += 1,
                Err(e) => return Err(e),
            }
        }
    };
    use std::io::Write;
    let written = f
        .write_all(data.as_bytes())
        .and_then(|()| f.set_permissions(fs::Permissions::from_mode(0o600)))
        .and_then(|()| f.sync_all())
        .and_then(|()| fs::rename(&tmp, target));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}
pub fn config_path(dir: impl AsRef<Path>) -> PathBuf {
    dir.as_ref().join("config.json")
}
pub fn credentials_path(dir: impl AsRef<Path>) -> PathBuf {
    dir.as_ref().join("credentials.json")
}
pub fn read_config(dir: impl AsRef<Path>) -> Value {
    read_json(config_path(dir), Value::Object(Vec::new()))
}
/// `config.json` holds no secret: a symlinked one is written at its target, resolved once. Only the CLI's
/// config directory gets mode 0700, never the directory of the target.
pub fn write_config(dir: impl AsRef<Path>, value: &Value) -> io::Result<()> {
    let dir = dir.as_ref();
    own_dir(dir)?;
    write_atomic(&resolve_target(&config_path(dir))?, value)
}
/// Save (or clear, with `None`) the default app of one env. The other keys of `config.json` stay.
pub fn set_default_app(dir: impl AsRef<Path>, env: &str, app: Option<&str>) -> io::Result<()> {
    let dir = dir.as_ref();
    let Value::Object(mut config) = read_config(dir) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "config.json is not an object",
        ));
    };
    let mut per_env = match config.iter().position(|(k, _)| k == "default_app") {
        Some(i) => match config.remove(i).1 {
            Value::Object(v) => v,
            _ => Vec::new(),
        },
        None => Vec::new(),
    };
    per_env.retain(|(k, _)| k != env);
    if let Some(app) = app {
        per_env.push((env.to_owned(), Value::from(app.to_owned())));
    }
    if !per_env.is_empty() {
        config.push(("default_app".into(), Value::Object(per_env)));
    }
    write_config(dir, &Value::Object(config))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_file_names() {
        assert_eq!(
            config_path("/tmp/x").to_string_lossy(),
            "/tmp/x/config.json"
        );
        assert_eq!(
            credentials_path("/tmp/x").to_string_lossy(),
            "/tmp/x/credentials.json"
        );
    }

    #[cfg(test)]
    mod temp_file_tests {
        use super::*;
        use std::os::unix::fs::MetadataExt;

        #[test]
        fn a_planted_temp_file_is_not_reused_and_the_new_file_is_0600() {
            let dir = std::env::temp_dir().join(format!("secret-tmp-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            // A file at the old fixed temp name, open to everyone.
            let planted = dir.join(format!(".credentials.json.{}.tmp", std::process::id()));
            fs::write(&planted, "planted").unwrap();
            fs::set_permissions(&planted, fs::Permissions::from_mode(0o666)).unwrap();
            let file = credentials_path(&dir);
            write_secret_json(&file, &Value::Object(vec![])).unwrap();
            assert_eq!(
                fs::read_to_string(&planted).unwrap(),
                "planted",
                "the planted file is left alone"
            );
            assert_eq!(fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
            let _ = fs::remove_dir_all(dir);
        }
    }
}
