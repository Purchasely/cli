//! The Windows launcher, `{root}\\bin\\purchasely.exe`. It reads the version pointer `{root}\\current-version`
//! and runs `{root}\\releases\\{v}\\purchasely.exe` with the same arguments. An upgrade replaces only the
//! pointer, so a running release is never touched. Off Windows it does nothing.

/// The version in the text of a pointer file: `[0-9][0-9A-Za-z.-]*` (the grammar of install.ps1), around any
/// white space. A first digit refuses `.` and `..`, which would leave the releases folder.
#[cfg(any(windows, test))]
fn valid_version(text: &str) -> Option<&str> {
    let version = text.trim();
    (version.starts_with(|c: char| c.is_ascii_digit())
        && version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'))
    .then_some(version)
}

/// The pointer, read up to three times: an upgrade can replace the file at that moment.
#[cfg(any(windows, test))]
fn read_pointer(mut read: impl FnMut() -> Option<String>, pause: impl Fn()) -> Option<String> {
    for attempt in 0..3 {
        if attempt > 0 {
            pause();
        }
        if let Some(text) = read()
            && let Some(version) = valid_version(&text)
        {
            return Some(version.to_owned());
        }
    }
    None
}

#[cfg(windows)]
fn main() {
    use std::{env, fs, process::Command, thread, time::Duration};

    // Ctrl+C reaches every process of the console: the child decides, the launcher waits for it. A handler
    // that returns TRUE is not inherited, a NULL handler is (the child would ignore Ctrl+C too).
    unsafe extern "system" fn ignore(_: u32) -> i32 {
        1
    }
    // SAFETY: `ignore` is a plain function that takes no state.
    unsafe { windows_sys::Win32::System::Console::SetConsoleCtrlHandler(Some(ignore), 1) };

    let fail = |message: &str| -> ! {
        eprintln!(
            "purchasely: {message}. Reinstall: irm https://cli.purchasely.io/install.ps1 | iex"
        );
        std::process::exit(1)
    };
    let Some(root) = env::current_exe()
        .ok()
        .and_then(|exe| exe.parent()?.parent().map(|root| root.to_path_buf()))
    else {
        fail("cannot find the install folder")
    };
    let Some(version) = read_pointer(
        || fs::read_to_string(root.join("current-version")).ok(),
        || thread::sleep(Duration::from_millis(20)),
    ) else {
        fail("no valid installed version")
    };
    let status = Command::new(root.join("releases").join(version).join("purchasely.exe"))
        .args(env::args_os().skip(1))
        .env("PURCHASELY_MANAGED_INSTALL_ROOT", &root)
        .status();
    match status {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(_) => fail("cannot start the installed version"),
    }
}

#[cfg(not(windows))]
fn main() {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn pointer_is_a_plain_version() {
        assert_eq!(valid_version("1.2.3\n"), Some("1.2.3"));
        assert_eq!(valid_version("1.2.3-rc.1\r\n"), Some("1.2.3-rc.1"));
        for bad in [
            "",
            "\n",
            "1.2 3",
            "../x",
            "1/2",
            "a\\b",
            "\u{feff}1.2.3",
            "1.2.3\n4",
            ".",
            "..",
            "-1.2.3",
        ] {
            assert_eq!(valid_version(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn pointer_is_read_again_then_refused() {
        let reads = Cell::new(0);
        let pauses = Cell::new(0);
        // A missing file, then a half-written one, then the version: the third read wins.
        let got = read_pointer(
            || {
                reads.set(reads.get() + 1);
                [None, Some("1.\0".to_owned()), Some("1.2.3\n".to_owned())][reads.get() - 1].clone()
            },
            || pauses.set(pauses.get() + 1),
        );
        assert_eq!(got.as_deref(), Some("1.2.3"));
        assert_eq!((reads.get(), pauses.get()), (3, 2));
        // A pointer that never becomes valid: three reads, then a failure.
        reads.set(0);
        pauses.set(0);
        let got = read_pointer(
            || {
                reads.set(reads.get() + 1);
                Some("bad version".to_owned())
            },
            || pauses.set(pauses.get() + 1),
        );
        assert_eq!(got, None);
        assert_eq!(reads.get(), 3);
    }
}
