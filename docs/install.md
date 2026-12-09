# Install and update

The installer is `install.sh`. Its line `HOST=` is set by `scripts/pack-release.sh` to the public host.

- Bootstrap: `curl -fsSL https://cli.purchasely.io/install.sh | sh` (Windows: see the last section)
- Prerequisites: `curl`, `tar`, `gzip`, `uname`, and `sha256sum` or `shasum`. No Node.js runtime is required.
- Install root: `${XDG_DATA_HOME:-~/.local/share}/purchasely/install`.
- Versions: the latest only (the site holds the latest release snapshot).

`PURCHASELY_INSTALL_ROOT` or `--root <dir>` changes the root. The root must be an absolute path without a single quote.

## Layout of a root

```
<root>/releases/<version>/   one directory per version with a native `bin/purchasely`
<root>/current-version       the active version
<root>/bin/<name>            launcher: sets PURCHASELY_MANAGED_INSTALL_ROOT, runs the active native binary
<root>/staging/              download area and lock
```

The PATH entry is a symlink `<bindir>/<name>` to `<root>/bin/<name>`.

## Bin dir and profile rule

1. `PURCHASELY_BIN_DIR` is set: use it. The installer edits no profile. It prints a hint when the directory is not on PATH.
2. Else the first of `~/.local/bin` and `~/bin` that exists, is writable and is already on PATH. No profile edit.
3. Else create `~/.local/bin` and add one line, guarded by the marker `# added by the purchasely installer`, to the profile of the login shell: `~/.zshrc` for zsh, `~/.bashrc` and `~/.bash_profile` for bash, `~/.profile` for anything else (fish included). A file that has the marker is never changed again.

The installer never uses `sudo`. After a profile edit it prints `open a new terminal if the command is not found`. It does not replace a real file at the link path, and it warns when another `<name>` comes first on PATH (an old npm install). `--upgrade-only` changes no link and no profile.

## Man page

Each release holds `man/<name>.1`, made by `<name> reference --format man`. After the switch, `install.sh` copies it to `${XDG_DATA_HOME:-$HOME/.local/share}/man/man1/<name>.1` (a temporary file, then `mv`). It does this on every successful install: a fresh install, the same version again (this repairs a missing page), an update and `--upgrade-only`. A release without a page changes nothing. A failed copy prints one warning and does not fail the install. An install of an older release without a page leaves the newer page in place.

A fresh install and a repeat install (not `--upgrade-only`) check that `man` finds the page. When `man` exists, the installer runs `man -w <name>` with the bin dir first on PATH, and prints `To read "man <name>", add to your shell profile: export MANPATH="<mandir>:$MANPATH"` only when `man` does not find the installed page. `man` adds `<dir without /bin>/share/man` for each PATH entry that ends in `/bin`, so the default layout (`~/.local/bin` and `~/.local/share`) needs no hint. When `man` is missing, the installer applies the same rule to the bin dir: an explicit man dir in `MANPATH` counts; a `MANPATH` with no empty component is the whole search path; an unset `MANPATH`, or one with an empty component, adds the dirs derived from PATH.

## `install.sh` arguments and exits

`install.sh [--version <ver>] [--keep <ver>] [--log <file>] [--root <dir>] [--upgrade-only] [--relaunch]`. `PURCHASELY_VERSION` also sets the version.

| Exit | Meaning |
|---|---|
| 0 | Installed, or already up to date |
| 1 | Download, checksum or smoke test failure |
| 2 | Prerequisite missing, or a bad argument |
| 3 | Another install holds the lock |

The script prints fixed messages only. It never prints the output of `curl`. The release is verified against `SHA256SUMS` and smoke tested (`--version`) before it becomes the active version.

## Site files (public host)

The Cloudflare Pages project `purchasely-cli` serves the landing page, `install.sh`, `install.ps1`, `latest.json`, target archives, the Windows zip, `SHA256SUMS` and `_headers`. The 0.9.0 bridge tarball remains available during the first two stable native releases. The host value lives in `packaging/site.env` (`HOST`) only.

## Update mechanics

- Install kind: `managed` when `PURCHASELY_MANAGED_INSTALL_ROOT` is set (the launcher sets it), `brew` when the path of the executable (after links) holds `/Cellar/`, else `npm`.
- The first command of each day (the record `update.<name>.check.json` in the state dir) starts a detached `update --background`. The parent never waits. For a managed install the child runs `install.sh --upgrade-only`. The log is `update.<name>.log`.
- Notices (stderr, once a day, only when the record holds a newer version): managed, none; brew, `brew upgrade purchasely`; npm, `curl -fsSL https://cli.purchasely.io/install.sh | sh` (Windows: `irm https://cli.purchasely.io/install.ps1 | iex`).
- Off: `PURCHASELY_DISABLE_AUTOUPDATE=1`, `PURCHASELY_OFFLINE=1`, `CI` set, or `"auto_update": false` in `~/.config/purchasely/config.json`.
- `update` checks now and, for a managed install, installs. For other kinds it prints the upgrade command.

## Plugin update mechanics

`purchasely ai install` registers the Purchasely AI plugin in a coding agent and writes the record `ai.plugin.json` in the state dir. Only the CLI writes it.

- Once a day (daily): the detached `update --background` child runs the plugin step after the CLI step, in its own `try/catch`, with its own `checked_at`. The parent starts the child when the CLI check or the plugin check is due. Only the agents in the record are updated.
- Ownership: before every update and uninstall the CLI probes the agent again and compares the recorded identity. It refuses when the plugin is replaced, ambiguous or cannot be probed. The CLI never touches a plugin that you installed by hand.
- Native agents (Claude Code, Codex, Copilot CLI, Gemini CLI) run their own plugin commands. Cursor and OpenCode get a copy of the files of the latest plugin release.
- Off: the same opt-outs as the CLI update (`PURCHASELY_DISABLE_AUTOUPDATE=1`, `PURCHASELY_OFFLINE=1`, `CI`, `"auto_update": false`). `ai install` and `ai update` also stop under `PURCHASELY_OFFLINE=1`, because the agent CLIs use the network.

## Paths

Config `~/.config/purchasely`, state `~/.local/state/purchasely`, cache `~/.cache/purchasely`, and the keychain service `purchasely-cli`.

## Uninstall

- Remove `<bindir>/purchasely` and `~/.local/share/purchasely/install`.
- Delete by hand the profile line that ends with `# added by the purchasely installer`, if the installer added it.
- Optional: `purchasely auth logout`, and delete the config, state and cache directories.
- On Windows: delete the install root, and remove `<root>\bin` from the user `PATH`.

## Troubleshooting

- First run `purchasely doctor`. It checks the install, the version, the key, the Management API and the AI plugin, and never prints the key. Send its output to support.
- `command not found`: open a new terminal. With fish, add `~/.local/bin` to PATH by hand.
- `only the latest version ... is published`: do not pass `--version`.
- `<name> exists but is incomplete`: remove that release directory and run again. (On Windows, `install.ps1` expands the release again by itself.)
- An old npm copy comes first on PATH: uninstall it (`npm uninstall -g @purchasely/cli`).

## Windows

The installer is `install.ps1`. Its line `$SiteHost = ''` is set by `scripts/pack-release.sh` to the public host, as `HOST=` is in `install.sh`. It runs in Windows PowerShell 5.1 and in PowerShell 7, on 64-bit Windows. The file is ASCII only. Its `param` block belongs to an inner script block, so `irm | iex` does not change the variables of your session.

- Bootstrap: `irm https://cli.purchasely.io/install.ps1 | iex`. With a root: `& ([scriptblock]::Create((irm https://cli.purchasely.io/install.ps1))) -Root 'D:\tools\purchasely'`.
- Arguments: `-Version`, `-Keep`, `-Root`, `-Log`, `-UpgradeOnly`, as for `install.sh`. `PURCHASELY_INSTALL_ROOT` also sets the root. The default root is `%LOCALAPPDATA%\purchasely\install`.
- A failure is an exception, not an `exit`, so `irm | iex` never closes your shell. A failure under `-File` exits with 1.
- Release asset: `purchasely-<version>-windows-x64.zip`, with `purchasely.exe`, `purchasely-launcher.exe`, `install.ps1` and `LICENSE` at its top. `latest.json` names it in `windows_x64` (`name`, `sha256`). `install.ps1` checks it against `SHA256SUMS`.

```
<root>\bin\purchasely.exe              the launcher (a copy of purchasely-launcher.exe)
<root>\current-version                 the pointer: the active version
<root>\releases\<version>\            purchasely.exe, purchasely-launcher.exe, install.ps1
<root>\install.lock                    held by a running install
```

The launcher reads the pointer and validates it (`[0-9][0-9A-Za-z.-]*`, three reads 20 ms apart). It starts `releases\<version>\purchasely.exe` with the same arguments and `PURCHASELY_MANAGED_INSTALL_ROOT`. It exits with the code of the child. An upgrade replaces only the pointer, so a running version is never touched. A stop at any point leaves a runnable install, except during the repair of a damaged release folder (step 4).

The install does these steps in order:

1. Take `install.lock` (wait up to 60 seconds). The OS frees it when the process dies.
2. Delete `releases\.<version>.partial` folders and `bin\purchasely.new.exe`. Restore `bin\purchasely.exe` from `bin\purchasely.old.exe` when it is missing.
3. Download the zip and `SHA256SUMS`. Stop on a mismatch.
4. Expand into `releases\.<version>.partial`. Run `purchasely.exe --version`, which must print the version. Rename to `releases\<version>`. A release folder that lacks `purchasely.exe`, `purchasely-launcher.exe` or `install.ps1` is not deleted. Each missing file is copied into it from the verified zip as `<name>.tmp`, then renamed.
5. Replace the launcher only when its hash differs. Copy it to `bin\purchasely.new.exe`, check its hash, then replace `bin\purchasely.exe` in one step. The old file becomes `purchasely.old.exe`. If Windows refuses (the launcher is in use), the old launcher stays.
6. Write `current-version.tmp` and replace `current-version` with it.
7. Keep this version, `-Keep` and the newest other release. Delete every older folder `releases\<version>` that holds `purchasely.exe`. Leave all other folders. A release whose `purchasely.exe` is in use is left for the next install. A `previous-version` file of an earlier build is ignored and deleted.
8. Add `<root>\bin` to the end of the user `PATH` and of the process `PATH` once (a fresh install only, not `-UpgradeOnly`).

The installer installs only the latest version, as `install.sh` does. To go back to the kept release by hand, write its version into `<root>\current-version`. The next `purchasely update` installs the latest version again.

The `releases` folder under the install root belongs to the installer. Do not keep other files there.

The test hook `PURCHASELY_INSTALL_TEST_EXIT=after_stage` (after step 4, before the rename) or `after_switch` (after step 6) makes the script exit with 99 there.

`purchasely update` on Windows finds the root from the environment or from the path of the exe (`<root>\releases\<version>\purchasely.exe` with `<root>\current-version`). It waits for `powershell -NoProfile -ExecutionPolicy Bypass -File <root>\releases\<current>\install.ps1 -Version .. -Keep .. -Root .. -UpgradeOnly`. The old `purchasely.exe` stays the running image during the install.

In Windows PowerShell 5.1, a native command loses the double quotes inside an argument. Pass a JSON body from a file, with the quotes: `--data '@body.json'`. In PowerShell, `@body.json` without quotes is a splatting error.

PowerShell 7.3 and later (`$PSNativeCommandArgumentPassing = 'Standard'`) pass the quotes unchanged. In `cmd`, write each inner quote as `\"` and each quote of a string value as `\\\"`, as in `--data "{\"name\":\"a b\",\"q\":\"\\\"x\\\"\"}"`.

Config and state are in `%APPDATA%\purchasely` and the cache in `%LOCALAPPDATA%\purchasely`, unless `XDG_*` is set.
