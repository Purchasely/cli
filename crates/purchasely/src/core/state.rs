//! JSON state shared across CLI processes, protected by an exclusive PID lock.
use super::{
    deps::Deps,
    json::{self, Value},
};
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};
#[cfg(unix)]
use std::{io::Read, os::unix::fs::MetadataExt, path::Path, time::Duration};
pub struct StateStore<'a> {
    d: &'a Deps,
    dir: PathBuf,
    key: String,
}
impl<'a> StateStore<'a> {
    pub fn new(d: &'a Deps, key: impl Into<String>) -> Self {
        Self::in_dir(d, d.state_dir.clone(), key)
    }
    /// A store (and its lock) in another directory: the lock of a file sits next to that file.
    pub fn in_dir(d: &'a Deps, dir: PathBuf, key: impl Into<String>) -> Self {
        // TS `mkdirSync(stateDir, { recursive: true, mode: 0o700 })`: the mode applies to a new dir only.
        let _ = super::config::create_private_dir(&dir);
        Self {
            d,
            dir,
            key: key.into(),
        }
    }
    fn path(&self, n: &str) -> PathBuf {
        self.dir.join(format!("{}.{}", self.key, n))
    }
    pub fn read(&self, n: &str, fallback: Value) -> Value {
        fs::read_to_string(self.path(&format!("{n}.json")))
            .ok()
            .and_then(|x| json::parse(&x).ok())
            .unwrap_or(fallback)
    }
    pub fn write(&self, n: &str, v: &Value) -> io::Result<()> {
        let p = self.path(&format!("{n}.json"));
        let tmp = self.path(&format!("{n}.{}.tmp", self.d.pid));
        let mut o = fs::OpenOptions::new();
        o.create(true).truncate(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        let mut f = o.open(&tmp)?;
        f.write_all(json::stringify(v, None).unwrap_or_default().as_bytes())?;
        f.sync_all()?;
        fs::rename(tmp, p)
    }
    /// Removes the lock when it is stale: the pid is dead or, without a pid, the file is older
    /// than 10 s. An OS lock on the file lets one process at a time take it over, and the inode
    /// check keeps the unlink away from a fresh lock that another process put at the same path.
    #[cfg(unix)]
    fn remove_stale(&self, lock: &Path) -> bool {
        let Ok(mut fd) = fs::File::open(lock) else {
            return false;
        };
        // shortcut: a filesystem without flock keeps the unlocked check, as in the TS CLI.
        if matches!(fd.try_lock(), Err(fs::TryLockError::WouldBlock)) {
            return false;
        }
        let mut content = String::new();
        let _ = fd.read_to_string(&mut content);
        let Ok(meta) = fd.metadata() else {
            return false;
        };
        let pid = content.trim().parse::<u32>().unwrap_or(0);
        let stale = if pid == 0 {
            meta.modified()
                .map(|m| m.elapsed().unwrap_or_default() > Duration::from_secs(10))
                .unwrap_or(false)
        } else {
            !self.d.host.pid_alive(pid)
        };
        let same_file =
            fs::metadata(lock).is_ok_and(|now| (now.dev(), now.ino()) == (meta.dev(), meta.ino()));
        stale && same_file && fs::remove_file(lock).is_ok()
    }
    pub fn with_lock<T>(&self, f: impl FnMut() -> T) -> Result<T, String> {
        self.with_lock_timeout(5000, f)
    }
    /// TS `withLock(fn, timeoutMs)`: `ai` waits 300,000 ms, and -1 tries once (background).
    pub fn with_lock_timeout<T>(
        &self,
        timeout_ms: i64,
        mut f: impl FnMut() -> T,
    ) -> Result<T, String> {
        let lock = self.path("lock");
        let start = self.d.host.wall_now();
        // Windows: an OS lock (LockFileEx) on a lock file that stays. The handle holds it through the
        // critical section, and its close frees it, also when the process dies: no stale lock to remove.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // No FILE_SHARE_DELETE: while the lock is held, a cleanup cannot rename the file away and
            // let a second CLI lock a fresh one. 3 = FILE_SHARE_READ | FILE_SHARE_WRITE.
            let fd = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .share_mode(3)
                .open(&lock)
                .map_err(|e| e.to_string())?;
            loop {
                match fd.try_lock() {
                    Ok(()) => break,
                    Err(fs::TryLockError::WouldBlock) => {
                        if self.d.host.wall_now() - start > timeout_ms {
                            return Err("state lock timeout".into());
                        }
                        self.d.host.sleep(10)
                    }
                    Err(fs::TryLockError::Error(e)) => return Err(e.to_string()),
                }
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&mut f));
            drop(fd);
            match result {
                Ok(x) => Ok(x),
                Err(p) => std::panic::resume_unwind(p),
            }
        }
        #[cfg(unix)]
        loop {
            let mut o = fs::OpenOptions::new();
            o.write(true).create_new(true);
            {
                use std::os::unix::fs::OpenOptionsExt;
                o.mode(0o600);
            }
            match o.open(&lock) {
                Ok(mut fd) => {
                    write!(fd, "{}", self.d.pid).map_err(|e| e.to_string())?;
                    drop(fd);
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&mut f));
                    let _ = fs::remove_file(&lock);
                    return match result {
                        Ok(x) => Ok(x),
                        Err(p) => std::panic::resume_unwind(p),
                    };
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    if self.remove_stale(&lock) {
                        continue;
                    }
                    if self.d.host.wall_now() - start > timeout_ms {
                        return Err("state lock timeout".into());
                    }
                    self.d.host.sleep(10)
                }
                Err(e) => return Err(e.to_string()),
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::deps::*;
    use std::{collections::BTreeMap, path::PathBuf, process::Command, time::Duration};
    struct H;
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
        fn pid_alive(&self, p: u32) -> bool {
            crate::core::real::RealHost::default().pid_alive(p)
        }
        fn sleep(&self, n: i64) {
            std::thread::sleep(Duration::from_millis(n as u64))
        }
        fn stdout(&self, _: &str) {}
        fn stderr(&self, _: &str) {}
        fn keychain(&self) -> Option<&dyn Keychain> {
            None
        }
        fn io(&self) -> Option<&dyn Io> {
            None
        }
    }
    const DEAD: u32 = i32::MAX as u32;
    const RIVAL: u32 = 1;
    /// `sleep` advances the clock. `rival` is a process that takes the stale lock over while
    /// this one checks the dead pid.
    #[derive(Default)]
    struct Fake {
        clock: std::sync::atomic::AtomicI64,
        rival: Option<PathBuf>,
        real_sleep: bool,
    }
    impl Host for Fake {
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
            self.wall_now()
        }
        fn wall_now(&self) -> i64 {
            self.clock.load(std::sync::atomic::Ordering::SeqCst)
        }
        fn pid_alive(&self, p: u32) -> bool {
            if p == DEAD
                && let Some(lock) = &self.rival
            {
                fs::remove_file(lock).unwrap();
                fs::write(lock, RIVAL.to_string()).unwrap();
            }
            p != DEAD
        }
        fn sleep(&self, n: i64) {
            self.clock.fetch_add(n, std::sync::atomic::Ordering::SeqCst);
            if self.real_sleep {
                std::thread::sleep(Duration::from_millis(n as u64))
            }
        }
        fn stdout(&self, _: &str) {}
        fn stderr(&self, _: &str) {}
        fn keychain(&self) -> Option<&dyn Keychain> {
            None
        }
        fn io(&self) -> Option<&dyn Io> {
            None
        }
    }
    fn deps(dir: PathBuf) -> Deps {
        deps_with(dir, Box::new(H))
    }
    fn deps_with(dir: PathBuf, host: Box<dyn Host>) -> Deps {
        Deps {
            host,
            env: BTreeMap::new(),
            is_tty: false,
            config_dir: dir.clone(),
            state_dir: dir.clone(),
            cache_dir: dir,
            version: "x".into(),
            pid: std::process::id(),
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
    /// state-lock.test.ts "async callback keeps the lock": a second caller starts after the first ends.
    #[test]
    fn a_held_lock_keeps_the_second_caller_out_until_it_ends() {
        let d = tempfile_dir();
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::<&str>::new()));
        let (open, gate) = std::sync::mpsc::channel::<()>();
        let (started, a_started) = std::sync::mpsc::channel::<()>();
        let (dir, a_log) = (d.clone(), log.clone());
        let a = std::thread::spawn(move || {
            let dep = deps(dir);
            StateStore::new(&dep, "k")
                .with_lock(|| {
                    a_log.lock().unwrap().push("a start");
                    started.send(()).unwrap();
                    gate.recv().unwrap();
                    a_log.lock().unwrap().push("a end");
                })
                .unwrap();
        });
        a_started.recv().unwrap();
        let (dir, b_log) = (d.clone(), log.clone());
        let b = std::thread::spawn(move || {
            let dep = deps(dir);
            StateStore::new(&dep, "k")
                .with_lock(|| {
                    b_log.lock().unwrap().push("b start");
                    b_log.lock().unwrap().push("b end");
                })
                .unwrap();
        });
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(*log.lock().unwrap(), ["a start"]);
        open.send(()).unwrap();
        a.join().unwrap();
        b.join().unwrap();
        assert_eq!(
            *log.lock().unwrap(),
            ["a start", "a end", "b start", "b end"]
        );
        let _ = fs::remove_dir_all(d);
    }
    /// state-lock.test.ts "live owner is not stolen": an old lock of a live pid stays; a dead pid and an
    /// old empty lock are taken over.
    #[cfg(unix)]
    #[test]
    fn a_live_owner_is_not_stolen() {
        let d = tempfile_dir();
        let lock = d.join("k.lock");
        let back = |ms: u64| {
            let old = std::time::SystemTime::now() - Duration::from_millis(ms);
            fs::File::options()
                .write(true)
                .open(&lock)
                .unwrap()
                .set_modified(old)
                .unwrap();
        };
        // The fake clock moves with each sleep, so the 150 ms timeout ends; DEAD is a dead pid.
        let host = Fake {
            real_sleep: true,
            ..Fake::default()
        };
        let dep = deps_with(d.clone(), Box::new(host));
        let s = StateStore::new(&dep, "k");
        fs::write(&lock, std::process::id().to_string()).unwrap();
        back(11_000);
        assert_eq!(
            s.with_lock_timeout(150, || 1),
            Err("state lock timeout".into())
        );
        assert!(lock.exists());
        fs::write(&lock, DEAD.to_string()).unwrap();
        assert_eq!(s.with_lock(|| "taken"), Ok("taken"));
        fs::write(&lock, "").unwrap();
        back(11_000);
        assert_eq!(s.with_lock(|| "empty and old"), Ok("empty and old"));
        assert!(!lock.exists());
        let _ = fs::remove_dir_all(d);
    }
    #[cfg(unix)]
    #[test]
    fn lock_file_is_exclusive_and_released() {
        let d = tempfile_dir();
        let dep = deps(d.clone());
        let store = StateStore::new(&dep, "t");
        assert_eq!(store.with_lock(|| 7).unwrap(), 7);
        assert!(!d.join("t.lock").exists());
        let _ = fs::remove_dir_all(d);
    }
    #[cfg(unix)]
    #[test]
    fn timeout_minus_one_tries_once_and_a_long_timeout_waits() {
        let d = tempfile_dir();
        // A live holder: this process.
        fs::write(d.join("t.lock"), std::process::id().to_string()).unwrap();
        let host = Fake::default();
        let dep = deps_with(d.clone(), Box::new(host));
        let store = StateStore::new(&dep, "t");
        assert_eq!(
            store.with_lock_timeout(-1, || 1),
            Err("state lock timeout".into())
        );
        assert_eq!(dep.host.wall_now(), 0, "-1 must not sleep");
        assert_eq!(
            store.with_lock_timeout(300_000, || 1),
            Err("state lock timeout".into())
        );
        assert!(
            dep.host.wall_now() > 300_000,
            "300,000 ms must wait past 5 s"
        );
        let _ = fs::remove_dir_all(d);
    }
    #[cfg(unix)]
    #[test]
    fn stale_takeover_keeps_a_lock_created_meanwhile() {
        let d = tempfile_dir();
        let lock = d.join("t.lock");
        fs::write(&lock, DEAD.to_string()).unwrap();
        let host = Fake {
            rival: Some(lock.clone()),
            ..Fake::default()
        };
        let dep = deps_with(d.clone(), Box::new(host));
        let mut ran = false;
        let result = StateStore::new(&dep, "t").with_lock(|| ran = true);
        assert_eq!(result, Err("state lock timeout".into()));
        assert!(
            !ran,
            "the critical section ran while the rival held the lock"
        );
        assert_eq!(fs::read_to_string(&lock).unwrap(), RIVAL.to_string());
        let _ = fs::remove_dir_all(d);
    }
    #[cfg(unix)]
    #[test]
    fn stale_takeover_waits_for_a_takeover_in_progress() {
        let d = tempfile_dir();
        let lock = d.join("t.lock");
        fs::write(&lock, DEAD.to_string()).unwrap();
        // Another process is in the middle of the takeover: it holds the OS lock.
        let other = fs::File::open(&lock).unwrap();
        other.try_lock().unwrap();
        let dep = deps_with(d.clone(), Box::new(Fake::default()));
        let mut ran = false;
        let result = StateStore::new(&dep, "t").with_lock(|| ran = true);
        assert_eq!(result, Err("state lock timeout".into()));
        assert!(!ran);
        assert_eq!(fs::read_to_string(&lock).unwrap(), DEAD.to_string());
        let _ = fs::remove_dir_all(d);
    }
    #[cfg(unix)]
    #[test]
    fn stale_lock_that_cannot_be_removed_times_out() {
        let d = tempfile_dir();
        // A directory stands for a stale lock that `unlink` cannot remove.
        let lock = d.join("t.lock");
        fs::create_dir(&lock).unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(11);
        fs::File::open(&lock).unwrap().set_modified(old).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let dir = d.clone();
        std::thread::spawn(move || {
            let dep = deps_with(dir, Box::new(Fake::default()));
            let _ = tx.send(StateStore::new(&dep, "t").with_lock(|| ()));
        });
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(5)),
            Ok(Err("state lock timeout".into()))
        );
        let _ = fs::remove_dir_all(d);
    }
    /// Run by the `windows-check` CI job. The lock is an OS lock on a file that stays: a file left by a
    /// dead process does not block, a held lock does, and the close of its handle frees it.
    #[cfg(windows)]
    #[test]
    fn windows_lock_is_an_os_lock_on_a_file_that_stays() {
        let d = tempfile_dir();
        let lock = d.join("t.lock");
        let dep = deps_with(d.clone(), Box::new(Fake::default()));
        let store = StateStore::new(&dep, "t");
        assert_eq!(store.with_lock(|| 7), Ok(7));
        assert!(lock.exists(), "the lock file stays");
        fs::write(&lock, DEAD.to_string()).unwrap();
        assert_eq!(store.with_lock_timeout(-1, || 8), Ok(8));
        let holder = fs::OpenOptions::new().write(true).open(&lock).unwrap();
        holder.try_lock().unwrap();
        assert_eq!(
            store.with_lock_timeout(-1, || 9),
            Err("state lock timeout".into())
        );
        assert_eq!(dep.host.wall_now(), 0, "-1 must not sleep");
        assert_eq!(
            store.with_lock_timeout(150, || 9),
            Err("state lock timeout".into())
        );
        assert!(dep.host.wall_now() > 150);
        drop(holder);
        assert_eq!(store.with_lock_timeout(-1, || 10), Ok(10));
        let _ = fs::remove_dir_all(d);
    }
    /// Run by the `windows-check` CI job. A held lock file cannot be renamed away.
    #[cfg(windows)]
    #[test]
    fn windows_lock_file_cannot_be_renamed_while_held() {
        let d = tempfile_dir();
        let dep = deps_with(d.clone(), Box::new(Fake::default()));
        let store = StateStore::new(&dep, "t");
        let lock = d.join("t.lock");
        let moved = store
            .with_lock(|| fs::rename(&lock, d.join("t.moved")))
            .unwrap();
        assert!(moved.is_err(), "a held lock file must not be renamed");
        assert!(lock.exists());
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn threads_and_crashed_holders_lose_no_update() {
        let d = tempfile_dir();
        let threads = (0..4)
            .map(|t| {
                let dir = d.clone();
                std::thread::spawn(move || {
                    let host = Fake {
                        real_sleep: true,
                        ..Fake::default()
                    };
                    let dep = deps_with(dir.clone(), Box::new(host));
                    let s = StateStore::new(&dep, "t");
                    for i in 0..25 {
                        // A holder that crashed: it took the lock and left it with a dead pid.
                        let mut o = fs::OpenOptions::new();
                        // Windows has no pid lock file: a lock left by a crash is freed by the OS.
                        if cfg!(unix)
                            && (i + t) % 5 == 0
                            && let Ok(mut f) =
                                o.write(true).create_new(true).open(dir.join("t.lock"))
                        {
                            write!(f, "{DEAD}").unwrap();
                        }
                        s.with_lock(|| {
                            let Value::Number(n) = s.read("counter", Value::Number(0.0)) else {
                                panic!("counter")
                            };
                            s.write("counter", &Value::Number(n + 1.0)).unwrap();
                        })
                        .unwrap();
                    }
                })
            })
            .collect::<Vec<_>>();
        for t in threads {
            t.join().unwrap();
        }
        let dep = deps(d.clone());
        let total = StateStore::new(&dep, "t").read("counter", Value::Number(0.0));
        assert_eq!(total, Value::Number(100.0));
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn two_processes() {
        let exe = std::env::current_exe().unwrap();
        let dir = tempfile_dir();
        let children = (0..2)
            .map(|_| {
                Command::new(&exe)
                    .args(["--exact", "core::state::tests::lock_child", "--nocapture"])
                    .env("P4_STATE_DIR", &dir)
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        for child in children {
            let out = child.wait_with_output().unwrap();
            assert!(
                out.status.success(),
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let value = fs::read_to_string(dir.join("child.counter.json")).unwrap();
        assert_eq!(json::parse(&value).unwrap(), Value::Number(2.0));
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn lock_child() {
        if std::env::var_os("P4_STATE_DIR").is_none() {
            return;
        }
        let d = PathBuf::from(std::env::var_os("P4_STATE_DIR").unwrap());
        let deps = deps(d.clone());
        let s = StateStore::new(&deps, "child");
        s.with_lock(|| {
            let previous = s.read("counter", Value::Number(0.0));
            let next = if let Value::Number(n) = previous {
                Value::Number(n + 1.0)
            } else {
                Value::Number(1.0)
            };
            std::thread::sleep(Duration::from_millis(40));
            s.write("counter", &next).unwrap();
        })
        .unwrap();
    }
    fn tempfile_dir() -> PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let p =
            std::env::temp_dir().join(format!("purchasely-state-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }
}
