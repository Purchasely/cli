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
pub fn write_secret_json(file: impl AsRef<Path>, value: &Value) -> io::Result<()> {
    let file = file.as_ref();
    let dir = file.parent().unwrap_or(Path::new("."));
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    let data = format!(
        "{}\n",
        json::stringify_pretty(value)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.message))?
    );
    // A symlinked file (a dotfiles repo) is written at its target: the rename must not replace the link.
    let target = if fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink()) {
        fs::canonicalize(file).or_else(|_| fs::read_link(file).map(|t| dir.join(t)))?
    } else {
        file.to_path_buf()
    };
    // A temp file next to the target, then a rename: a reader sees the old file or the new one, never part.
    let target_dir = target.parent().unwrap_or(dir);
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let tmp = target_dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let mut opts = fs::OpenOptions::new();
    opts.create(true).truncate(true).write(true).mode(0o600);
    use std::io::Write;
    let mut f = opts.open(&tmp)?;
    let written = f
        .write_all(data.as_bytes())
        .and_then(|()| f.set_permissions(fs::Permissions::from_mode(0o600)))
        .and_then(|()| f.sync_all())
        .and_then(|()| fs::rename(&tmp, &target));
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
pub fn write_config(dir: impl AsRef<Path>, value: &Value) -> io::Result<()> {
    write_secret_json(config_path(dir), value)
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
}
