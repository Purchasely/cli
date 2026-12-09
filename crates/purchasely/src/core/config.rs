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
fn own_dir(dir: &Path) -> io::Result<()> {
    create_private_dir(dir)?;
    // Windows uses a directory that exists as it is; each secret file has its own owner-only ACL.
    #[cfg(unix)]
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    Ok(())
}
/// Creates a directory, and the missing ones above it, that only the user can open: mode 0700, or on
/// Windows an owner-only ACL that its new files inherit. A directory that exists is left as it is.
pub(crate) fn create_private_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
    }
    #[cfg(windows)]
    {
        if dir.is_dir() {
            return Ok(());
        }
        fs::create_dir_all(dir.parent().unwrap_or(Path::new("")))?;
        match win::create_owner_only_dir(dir) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && dir.is_dir() => Ok(()),
            result => result,
        }
    }
}
/// Writes the JSON at `file` itself (a symlink there is replaced, never followed), in a 0700 directory.
pub fn write_secret_json(file: impl AsRef<Path>, value: &Value) -> io::Result<()> {
    let file = file.as_ref();
    own_dir(file.parent().unwrap_or(Path::new(".")))?;
    write_atomic(file, value, true)
}
/// A new temp file next to `target`, then a rename: a reader sees the old file or the new one, never part.
/// Its name is random and create_new refuses an existing file: no planted file is reused.
fn write_atomic(target: &Path, value: &Value, secret: bool) -> io::Result<()> {
    let data = format!(
        "{}\n",
        json::stringify_pretty(value)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.message))?
    );
    write_atomic_str(target, &data, secret)
}

/// `write_atomic` for a body that is already text. The temp file is owner-only from its creation.
pub(crate) fn write_atomic_str(target: &Path, data: &str, secret: bool) -> io::Result<()> {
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
    let written = seal(&f, secret)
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
fn seal(f: &fs::File, _secret: bool) -> io::Result<()> {
    // The umask can only remove bits, but an explicit mode keeps the file 0600 whatever it says.
    f.set_permissions(fs::Permissions::from_mode(0o600))
}

#[cfg(windows)]
/// Only a secret needs a volume with ACLs: `config.json` holds none and may live on FAT.
fn seal(f: &fs::File, secret: bool) -> io::Result<()> {
    if secret {
        win::require_persistent_acls(f)
    } else {
        Ok(())
    }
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
        os::windows::{
            ffi::OsStrExt,
            io::{AsRawHandle, FromRawHandle},
        },
        path::Path,
        ptr,
    };
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GENERIC_WRITE, INVALID_HANDLE_VALUE, LocalFree, PSID},
        Security::{
            Authorization::{
                ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
                SDDL_REVISION_1,
            },
            GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
        },
        Storage::FileSystem::{
            CREATE_NEW, CreateDirectoryW, CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_DELETE,
            FILE_SHARE_READ, FILE_SHARE_WRITE, GetVolumeInformationByHandleW,
            MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
        },
        System::Threading::{GetCurrentProcess, OpenProcessToken},
    };
    /// In `Win32_System_SystemServices`, a feature that this crate does not enable.
    const FILE_PERSISTENT_ACLS: u32 = 8;

    fn wide(text: &OsStr) -> Vec<u16> {
        text.encode_wide().chain(Some(0)).collect()
    }

    /// A SID as a string such as `S-1-5-21-...`.
    pub fn sid_string(sid: PSID) -> io::Result<String> {
        // SAFETY: `sid` is a valid SID; the string is freed after the copy.
        unsafe {
            let mut text = ptr::null_mut();
            if ConvertSidToStringSidW(sid, &mut text) == 0 {
                return Err(io::Error::last_os_error());
            }
            let len = (0..).take_while(|&i| *text.add(i) != 0).count();
            let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
            LocalFree(text.cast());
            Ok(sid)
        }
    }

    /// The SID of the current user as a string.
    pub fn current_user_sid() -> io::Result<String> {
        // SAFETY: each pointer below is valid for its call; the token is closed here.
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
                sid_string((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid)
            })();
            CloseHandle(token);
            result
        }
    }

    /// Calls `create` with a protected ACL (`D:P`, no inherited entry) that has one entry, the current
    /// user. `inherit` passes the entry on to the files and folders of a new folder.
    fn with_owner_only<T>(
        inherit: bool,
        create: impl FnOnce(&SECURITY_ATTRIBUTES) -> io::Result<T>,
    ) -> io::Result<T> {
        let flags = if inherit { "OICI" } else { "" };
        let sddl = format!("D:P(A;{flags};FA;;;{})", current_user_sid()?);
        // SAFETY: the descriptor from the SDDL string lives until the LocalFree after `create`.
        unsafe {
            let mut descriptor = ptr::null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide(OsStr::new(&sddl)).as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                ptr::null_mut(),
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let result = create(&SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor,
                bInheritHandle: 0,
            });
            LocalFree(descriptor);
            result
        }
    }

    /// Creates a new file that only the current user can open: the ACL is given to `CreateFileW`, so it
    /// holds from the first byte.
    pub fn create_owner_only_new(path: &Path) -> io::Result<fs::File> {
        with_owner_only(false, |attributes| {
            // SAFETY: the path is nul-terminated; the handle moves into a File.
            let handle = unsafe {
                CreateFileW(
                    wide(path.as_os_str()).as_ptr(),
                    GENERIC_WRITE,
                    FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                    attributes,
                    CREATE_NEW,
                    FILE_ATTRIBUTE_NORMAL,
                    0,
                )
            };
            if handle == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }
            Ok(unsafe { fs::File::from_raw_handle(handle as _) })
        })
    }

    /// Creates a folder that only the current user can open. Its new files and folders inherit the entry.
    pub fn create_owner_only_dir(path: &Path) -> io::Result<()> {
        with_owner_only(true, |attributes| {
            // SAFETY: the path is nul-terminated and outlives the call.
            if unsafe { CreateDirectoryW(wide(path.as_os_str()).as_ptr(), attributes) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        })
    }

    /// Refuses a volume that keeps no ACL (FAT, exFAT): there an owner-only file is open to all.
    pub fn require_persistent_acls(f: &fs::File) -> io::Result<()> {
        let mut flags = 0;
        // SAFETY: the handle is open; only the flags are asked for.
        let ok = unsafe {
            GetVolumeInformationByHandleW(
                f.as_raw_handle() as _,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut flags,
                ptr::null_mut(),
                0,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        if flags & FILE_PERSISTENT_ACLS == 0 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "this volume keeps no access control list (for example FAT), so the file cannot be owner-only. Set XDG_CONFIG_HOME to a folder on an NTFS volume.",
            ));
        }
        Ok(())
    }

    /// Moves `from` over `to` and returns when the move is on disk. The file keeps its ACL. When a reader
    /// (another CLI) holds `to` open, MoveFileExW is denied: std's rename then retries with a POSIX-semantics
    /// rename (FileRenameInfoEx), which replaces an open file but does not wait for the disk.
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
            return fs::rename(from, to);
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
    write_atomic(&resolve_target(&config_path(dir))?, value, false)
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
        assert_eq!(config_path("/tmp/x"), Path::new("/tmp/x/config.json"));
        assert_eq!(
            credentials_path("/tmp/x"),
            Path::new("/tmp/x/credentials.json")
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
                write_atomic_str(&target, "{}", true).is_err(),
                "the mode change must fail"
            );
        }
    }

    /// The one ACL entry of a file or folder: (SID, access mask, ACE flags), and whether the ACL is
    /// protected from the entries of its parent.
    #[cfg(windows)]
    fn only_ace(path: &Path) -> (String, u32, u8, bool) {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::{
            Foundation::LocalFree,
            Security::{
                ACCESS_ALLOWED_ACE, ACL, Authorization::GetNamedSecurityInfoW,
                Authorization::SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, GetAce,
                GetSecurityDescriptorControl, SE_DACL_PROTECTED,
            },
        };
        let name: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: the out pointers are valid; the descriptor that owns the ACL is freed at the end.
        unsafe {
            let (mut dacl, mut descriptor) = (std::ptr::null_mut::<ACL>(), std::ptr::null_mut());
            let rc = GetNamedSecurityInfoW(
                name.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut dacl,
                std::ptr::null_mut(),
                &mut descriptor,
            );
            assert_eq!(rc, 0, "GetNamedSecurityInfoW {}", path.display());
            assert_eq!((*dacl).AceCount, 1, "one entry on {}", path.display());
            let (mut control, mut revision) = (0u16, 0u32);
            assert_ne!(
                GetSecurityDescriptorControl(descriptor, &mut control, &mut revision),
                0
            );
            let mut ace = std::ptr::null_mut();
            assert_ne!(GetAce(dacl, 0, &mut ace), 0);
            let ace = ace.cast::<ACCESS_ALLOWED_ACE>();
            let sid = win::sid_string(std::ptr::addr_of_mut!((*ace).SidStart).cast()).unwrap();
            let entry = (
                sid,
                (*ace).Mask,
                (*ace).Header.AceFlags,
                control & SE_DACL_PROTECTED != 0,
            );
            LocalFree(descriptor);
            entry
        }
    }

    /// Run by the `windows-check` CI job. In a folder that everyone can change, the temp file and the
    /// final file have one ACL entry, the current user with full access, and no entry of the parent.
    /// A folder that the CLI creates gets the same entry, passed on to its files.
    #[cfg(windows)]
    #[test]
    fn windows_temp_file_is_owner_only_from_creation() {
        use std::io::Write;
        use windows_sys::Win32::{
            Security::{CONTAINER_INHERIT_ACE, OBJECT_INHERIT_ACE},
            Storage::FileSystem::FILE_ALL_ACCESS,
        };
        let dir = std::env::temp_dir().join(format!("secret-acl-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let granted = std::process::Command::new("icacls")
            .arg(&dir)
            .args(["/grant", "*S-1-1-0:(OI)(CI)F"])
            .output()
            .unwrap();
        assert!(granted.status.success(), "{granted:?}");
        let user = win::current_user_sid().unwrap();
        let path = dir.join("secret.tmp");
        let mut f = win::create_owner_only_new(&path).unwrap();
        f.write_all(b"secret").unwrap();
        drop(f);
        assert_eq!(only_ace(&path), (user.clone(), FILE_ALL_ACCESS, 0, true));
        // A second create at the same path is refused: no planted file is reused.
        assert_eq!(
            win::create_owner_only_new(&path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let file = credentials_path(&dir);
        write_secret_json(&file, &Value::Object(vec![])).unwrap();
        assert_eq!(only_ace(&file), (user.clone(), FILE_ALL_ACCESS, 0, true));
        let own = dir.join("new").join("purchasely");
        write_secret_json(credentials_path(&own), &Value::Object(vec![])).unwrap();
        let inherit = (OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE) as u8;
        assert_eq!(
            only_ace(&own),
            (user.clone(), FILE_ALL_ACCESS, inherit, true)
        );
        let _ = fs::remove_dir_all(dir);
    }
}
