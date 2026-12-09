use super::json::{self, Value};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::{
    fs, io,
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
/// On Windows the directory keeps the ACL of its parent; each secret file has its own owner-only ACL.
fn own_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
    }
    #[cfg(windows)]
    fs::create_dir_all(dir)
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
    write_atomic_str(target, &data)
}

/// `write_atomic` for a body that is already text. The temp file is owner-only from its creation.
pub(crate) fn write_atomic_str(target: &Path, data: &str) -> io::Result<()> {
    let target_dir = target.parent().unwrap_or(Path::new("."));
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let (tmp, mut f) = {
        let mut tries = 0;
        loop {
            let mut r = [0u8; 8];
            getrandom::fill(&mut r).map_err(|e| io::Error::other(e.to_string()))?;
            let suffix: String = r.iter().map(|b| format!("{b:02x}")).collect();
            let tmp = target_dir.join(format!(".{name}.{}.{suffix}.tmp", std::process::id()));
            match create_private_new(&tmp) {
                Ok(f) => break (tmp, f),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && tries < 3 => tries += 1,
                Err(e) => return Err(e),
            }
        }
    };
    use std::io::Write;
    let written = seal(&f)
        .and_then(|()| f.write_all(data.as_bytes()))
        .and_then(|()| f.sync_all())
        .and_then(|()| {
            // Windows cannot replace a file that is open without delete sharing: close it first.
            drop(f);
            replace_file(&tmp, target)
        });
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}

#[cfg(unix)]
fn create_private_new(path: &Path) -> io::Result<fs::File> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

/// The last check of a new temp file before the secret goes in. On failure the caller removes the file.
#[cfg(unix)]
fn seal(f: &fs::File) -> io::Result<()> {
    // The umask can only remove bits, but an explicit mode keeps the file 0600 whatever it says.
    f.set_permissions(fs::Permissions::from_mode(0o600))
}

#[cfg(windows)]
fn seal(_: &fs::File) -> io::Result<()> {
    Ok(())
}

#[cfg(windows)]
fn create_private_new(path: &Path) -> io::Result<fs::File> {
    win::create_owner_only_new(path)
}

#[cfg(unix)]
fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    win::replace(from, to)
}

/// The Win32 side of a private file: an ACL with one entry, the current user, set at creation.
#[cfg(windows)]
pub(crate) mod win {
    use std::{
        ffi::OsStr,
        fs, io,
        os::windows::{ffi::OsStrExt, io::FromRawHandle},
        path::Path,
        ptr,
    };
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GENERIC_WRITE, INVALID_HANDLE_VALUE, LocalFree},
        Security::{
            Authorization::{
                ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
                SDDL_REVISION_1,
            },
            GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
        },
        Storage::FileSystem::{
            CREATE_NEW, CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_DELETE, FILE_SHARE_READ,
            FILE_SHARE_WRITE, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
        },
        System::Threading::{GetCurrentProcess, OpenProcessToken},
    };

    fn wide(text: &OsStr) -> Vec<u16> {
        text.encode_wide().chain(Some(0)).collect()
    }

    /// The SID of the current user as a string such as `S-1-5-21-...`.
    fn current_user_sid() -> io::Result<String> {
        // SAFETY: each pointer below is valid for its call; the token and the SID string are freed here.
        unsafe {
            let mut token = 0;
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return Err(io::Error::last_os_error());
            }
            let result = (|| {
                let mut size = 0;
                GetTokenInformation(token, TokenUser, ptr::null_mut(), 0, &mut size);
                // u64 elements keep the buffer aligned for TOKEN_USER.
                let mut buffer = vec![0u64; (size as usize).div_ceil(8).max(1)];
                if GetTokenInformation(
                    token,
                    TokenUser,
                    buffer.as_mut_ptr().cast(),
                    size,
                    &mut size,
                ) == 0
                {
                    return Err(io::Error::last_os_error());
                }
                let sid = (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid;
                let mut text = ptr::null_mut();
                if ConvertSidToStringSidW(sid, &mut text) == 0 {
                    return Err(io::Error::last_os_error());
                }
                let len = (0..).take_while(|&i| *text.add(i) != 0).count();
                let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
                LocalFree(text.cast());
                Ok(sid)
            })();
            CloseHandle(token);
            result
        }
    }

    /// Creates a new file that only the current user can open: a protected ACL (`D:P`, no inherited entry)
    /// with one entry for the user, given to `CreateFileW` so it holds from the first byte.
    pub fn create_owner_only_new(path: &Path) -> io::Result<fs::File> {
        let sddl = wide(OsStr::new(&format!("D:P(A;;FA;;;{})", current_user_sid()?)));
        // SAFETY: the descriptor from the SDDL string is freed after the call; the handle moves into a File.
        unsafe {
            let mut descriptor = ptr::null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                ptr::null_mut(),
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let attributes = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor,
                bInheritHandle: 0,
            };
            let handle = CreateFileW(
                wide(path.as_os_str()).as_ptr(),
                GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                &attributes,
                CREATE_NEW,
                FILE_ATTRIBUTE_NORMAL,
                0,
            );
            let error = io::Error::last_os_error();
            LocalFree(descriptor);
            if handle == INVALID_HANDLE_VALUE {
                return Err(error);
            }
            Ok(fs::File::from_raw_handle(handle as _))
        }
    }

    /// Moves `from` over `to` and returns when the move is on disk. The file keeps its ACL.
    pub fn replace(from: &Path, to: &Path) -> io::Result<()> {
        // SAFETY: both paths are nul-terminated and outlive the call.
        let moved = unsafe {
            MoveFileExW(
                wide(from.as_os_str()).as_ptr(),
                wide(to.as_os_str()).as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if moved == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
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

    #[test]
    fn a_planted_temp_is_not_reused_and_the_target_is_replaced() {
        let dir = std::env::temp_dir().join(format!("secret-replace-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let planted = dir.join(format!(".credentials.json.{}.tmp", std::process::id()));
        fs::write(&planted, "planted").unwrap();
        let file = credentials_path(&dir);
        fs::write(&file, "old").unwrap();
        write_secret_json(
            &file,
            &Value::Object(vec![("k".into(), Value::from("v".to_owned()))]),
        )
        .unwrap();
        assert_eq!(fs::read_to_string(&planted).unwrap(), "planted");
        assert!(fs::read_to_string(&file).unwrap().contains("\"k\": \"v\""));
        let temps: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".tmp") && !n.contains(&format!(".{}.tmp", std::process::id())))
            .collect();
        assert!(temps.is_empty(), "a temp file is left behind: {temps:?}");
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    mod temp_file_tests {
        use super::*;
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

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

        /// A temp file whose mode cannot be set is removed: the write fails and leaves no copy.
        /// The child runs under a macOS sandbox that refuses every mode change.
        #[cfg(target_os = "macos")]
        #[test]
        fn a_temp_whose_mode_cannot_be_set_is_removed() {
            let dir = std::env::temp_dir().join(format!("secret-chmod-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let out = std::process::Command::new("sandbox-exec")
                .args(["-p", "(version 1)(allow default)(deny file-write-mode)"])
                .arg(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "core::config::tests::temp_file_tests::mode_child",
                    "--nocapture",
                ])
                .env("SECRET_CHMOD_DIR", &dir)
                .output()
                .unwrap();
            let left: Vec<_> = fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().file_name())
                .collect();
            let _ = fs::remove_dir_all(&dir);
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stdout)
            );
            assert!(left.is_empty(), "a temp file is left behind: {left:?}");
        }

        #[test]
        fn mode_child() {
            let Some(dir) = std::env::var_os("SECRET_CHMOD_DIR") else {
                return;
            };
            let target = Path::new(&dir).join("credentials.json");
            assert!(
                write_atomic_str(&target, "{}").is_err(),
                "the mode change must fail"
            );
        }
    }

    /// Run by the `windows-check` CI job: the ACL of a new secret file has one entry, the current user,
    /// and no inherited entry, also in a folder that others can read.
    #[cfg(windows)]
    #[test]
    fn windows_temp_file_is_owner_only_from_creation() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("secret-acl-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("secret.tmp");
        let mut f = win::create_owner_only_new(&path).unwrap();
        f.write_all(b"secret").unwrap();
        drop(f);
        let out = std::process::Command::new("icacls")
            .arg(&path)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let user = std::env::var("USERNAME").unwrap().to_lowercase();
        assert_eq!(text.matches(":(").count(), 1, "one ACL entry: {text}");
        assert!(
            text.to_lowercase().contains(&user),
            "the user owns it: {text}"
        );
        assert!(!text.contains("(I)"), "no inherited entry: {text}");
        assert!(
            !text.contains("Everyone") && !text.contains("BUILTIN"),
            "{text}"
        );
        // A second create at the same path is refused: no planted file is reused.
        assert_eq!(
            win::create_owner_only_new(&path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let _ = fs::remove_dir_all(dir);
    }
}
