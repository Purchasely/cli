use super::{
    deps::Deps,
    json::{self, Value},
};
pub const MAX_STDOUT_BYTES: usize = 200 * 1024;
const CACHE_TTL_MS: i64 = 24 * 3_600_000;
/// Terminal-safe text for a human output boundary: C0 controls (`\n` and `\t` too, unless `layout`), DEL, C1
/// controls and bidi controls become U+FFFD, one for one, so a column keeps its width. JSON never goes through it.
pub fn safe(s: &str, layout: bool) -> String {
    s.chars()
        .map(|c| match c {
            '\n' | '\t' if layout => c,
            '\u{0}'..='\u{1f}'
            | '\u{7f}'..='\u{9f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}' => '\u{fffd}',
            _ => c,
        })
        .collect()
}
fn cell(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => String::from_utf16_lossy(s),
        Value::Object(_) | Value::Array(_) => json::stringify(v, None).unwrap_or_default(),
        _ => json::stringify(v, None).unwrap_or_default(),
    }
}
/// TS `grid`: lengths, cuts and padding count UTF-16 code units, as JS strings do.
fn grid(rows: &[Vec<String>], width: usize) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let rows: Vec<Vec<Vec<u16>>> = rows
        .iter()
        .map(|r| {
            r.iter()
                .map(|c| safe(c, false).encode_utf16().collect())
                .collect()
        })
        .collect();
    let n = rows[0].len();
    let mut widths: Vec<usize> = (0..n)
        .map(|i| {
            rows.iter()
                .map(|r| r.get(i).map_or(0, Vec::len))
                .max()
                .unwrap_or(0)
        })
        .collect();
    while widths.iter().sum::<usize>() + 2 * n.saturating_sub(1) > width {
        // `widths.indexOf(Math.max(...widths))`: the first widest column.
        // The id column stays whole: show and reply need the full id.
        let cuttable = |i: &usize| {
            rows[0]
                .get(*i)
                .is_none_or(|h| h != &"id".encode_utf16().collect::<Vec<u16>>())
        };
        let max = (0..n)
            .filter(cuttable)
            .map(|i| widths[i])
            .max()
            .unwrap_or(0);
        let Some(i) = (0..n).filter(cuttable).find(|i| widths[*i] == max) else {
            break;
        };
        if widths[i] <= 3 {
            break;
        }
        widths[i] -= 1;
    }
    rows.iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(i, c)| {
                    let w = widths[i];
                    let mut cut = if c.len() > w {
                        // `c.slice(0, w - 3)`: a cut surrogate pair prints as U+FFFD.
                        format!("{}...", String::from_utf16_lossy(&c[..w.saturating_sub(3)]))
                    } else {
                        String::from_utf16_lossy(c)
                    };
                    let units = c.len().min(w);
                    cut.extend(std::iter::repeat_n(' ', w - units));
                    cut
                })
                .collect::<Vec<_>>()
                .join("  ")
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn to_table(rows: &[(&str, &str)], width: usize) -> String {
    let mut data = vec![vec!["key".into(), "value".into()]];
    data.extend(rows.iter().map(|(k, v)| vec![(*k).into(), (*v).into()]));
    grid(&data, width)
}
pub fn to_table_value(value: &Value, fields: Option<&[String]>, width: usize) -> Option<String> {
    let Value::Object(root) = value else {
        return None;
    };
    let roots: Vec<_> = root.iter().filter(|(k, _)| k != "meta").collect();
    // TS: one root that is a list of records is a grid; one root that is a record, or any other body, is key/value.
    let body = match roots.as_slice() {
        [(_, inner @ Value::Object(_))] => inner,
        _ => value,
    };
    if let [(_, Value::Array(items))] = roots.as_slice()
        && !items.is_empty()
        && items.iter().all(|v| matches!(v, Value::Object(_)))
    {
        let mut keys = Vec::<String>::new();
        for item in items {
            if let Value::Object(o) = item {
                for (k, _) in o {
                    if !keys.contains(k) {
                        keys.push(k.clone())
                    }
                }
            }
        }
        let scalars: Vec<_> = keys
            .iter()
            .filter(|k| {
                items.iter().all(|v| {
                    if let Value::Object(o) = v {
                        o.iter().find(|(x, _)| x == *k).is_none_or(|(_, v)| {
                            matches!(
                                v,
                                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_)
                            )
                        })
                    } else {
                        false
                    }
                })
            })
            .cloned()
            .collect();
        let pick = if scalars.is_empty() { keys } else { scalars };
        let selected: Vec<String> =
            if let Some(f) = fields.filter(|f| !f.is_empty() && !f.iter().any(|x| x == "*")) {
                f.to_vec()
            } else {
                let mut v: Vec<_> = ["id", "vendor_id", "name", "status", "type"]
                    .iter()
                    .filter(|k| pick.iter().any(|x| x == **k))
                    .map(|x| x.to_string())
                    .collect();
                for x in pick {
                    if v.len() >= 6 {
                        break;
                    }
                    if !v.contains(&x) {
                        v.push(x)
                    }
                }
                v
            };
        let mut rows = vec![selected.clone()];
        for item in items {
            if let Value::Object(o) = item {
                rows.push(
                    selected
                        .iter()
                        .map(|k| {
                            o.iter()
                                .find(|(x, _)| x == k)
                                .map(|(_, v)| cell(v))
                                .unwrap_or_default()
                        })
                        .collect(),
                )
            }
        }
        return Some(grid(&rows, width));
    }
    let o = if let Value::Object(inner) = body {
        inner
    } else {
        return None;
    };
    Some(grid(
        &std::iter::once(vec!["key".into(), "value".into()])
            .chain(o.iter().map(|(k, v)| vec![k.clone(), cell(v)]))
            .collect::<Vec<_>>(),
        width,
    ))
}
/// TS `cacheDirFor`: `<cache>/<env>/<key hash or anonymous>`, 0700 up to the cache dir, files older than the
/// TTL (by the clock of the host) removed.
pub fn cache_dir_for(d: &Deps, env: &str, key: Option<&str>) -> std::path::PathBuf {
    use std::fs;
    let name = key.map_or_else(|| "anonymous".to_owned(), super::credentials::key_hash);
    let dir = d.cache_dir.join(env).join(name);
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    let _ = builder.create(&dir);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p = dir.as_path();
        while p.starts_with(&d.cache_dir) && p != d.cache_dir {
            let _ = fs::set_permissions(p, fs::Permissions::from_mode(0o700));
            p = p.parent().unwrap_or(&d.cache_dir);
        }
    }
    let now = d.host.now();
    if let Ok(entries) = fs::read_dir(&dir) {
        for e in entries.flatten() {
            let mtime = e
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |t| t.as_millis() as i64);
            if now - mtime > CACHE_TTL_MS {
                let _ = fs::remove_file(e.path());
            }
        }
    }
    dir
}
/// Table or JSON. `--output` wins. `--out` means JSON. Else a table only for a person at a terminal:
/// stdout and stdin are terminals, and the caller is no known agent and no CI. Stderr is not part of the rule.
pub fn wants_table(d: &Deps, output: Option<&str>, out: Option<&str>) -> bool {
    match output {
        Some(format) => format == "table",
        None => {
            let runner = super::http::runner(d);
            out.is_none()
                && d.stdout_tty
                && d.stdin_tty
                && !runner.starts_with("agent:")
                && runner != "ci"
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct EmitOptions {
    pub table: bool,
    pub out: Option<String>,
    pub env: String,
    pub key: Option<String>,
    pub name: String,
    pub columns: Option<Vec<String>>,
    pub width: usize,
}
/// TS lets `writeFileSync` throw: a file that cannot be written is an error, never a silent exit 0.
pub fn emit(d: &Deps, value: &Value, opts: &EmitOptions) -> Result<(), super::errors::CliError> {
    emit_linked(d, value, opts, None)
}
/// `emit`, then `Console: <url>` on stdout when the table was printed. JSON output never carries the line.
pub fn emit_linked(
    d: &Deps,
    value: &Value,
    opts: &EmitOptions,
    console: Option<&str>,
) -> Result<(), super::errors::CliError> {
    if opts.table
        && let Some(t) = to_table_value(
            value,
            opts.columns.as_deref(),
            if opts.width == 0 { 120 } else { opts.width },
        )
    {
        d.host.stdout(&format!("{t}\n"));
        if let Some(url) = console {
            d.host.stdout(&format!("Console: {url}\n"));
        }
        return Ok(());
    }
    let text = format!(
        "{}\n",
        json::stringify_pretty(value).unwrap_or_else(|_| "null".into())
    );
    let bytes = text.len();
    if opts.out.as_deref() == Some("-") || (opts.out.is_none() && bytes <= MAX_STDOUT_BYTES) {
        d.host.stdout(&text);
        return Ok(());
    }
    let file = if let Some(file) = &opts.out {
        // TS `resolve()`: absolute, no symlink resolution.
        std::path::absolute(file).unwrap_or_else(|_| file.into())
    } else {
        let dir = cache_dir_for(d, &opts.env, opts.key.as_deref());
        // TS `name.replace(/\W+/g, "-")`: each run of non-word characters becomes one dash.
        let mut name = String::new();
        for c in opts.name.chars() {
            if c.is_ascii_alphanumeric() || c == '_' {
                name.push(c);
            } else if !name.ends_with('-') {
                name.push('-');
            }
        }
        dir.join(format!("{}-{name}.json", d.host.now()))
    };
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = options
        .open(&file)
        .and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes()));
    written.map_err(|e| super::breaker::state_error(format!("{e}, open '{}'", file.display())))?;
    {
        d.host.stdout(&format!(
            "{}\n",
            json::stringify(
                &Value::Object(vec![
                    (
                        "file".into(),
                        Value::from(file.to_string_lossy().into_owned())
                    ),
                    ("bytes".into(), Value::Number(bytes as f64))
                ]),
                None
            )
            .unwrap_or_default()
        ))
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    /// Oracle: TS `grid` in Node 22. Widths, cuts and padding count UTF-16 code units, the widest column
    /// is the first one of that width, and a cut surrogate pair prints as U+FFFD.
    #[test]
    fn grid_counts_utf16_units_like_js() {
        let e = "é".repeat(100);
        let five = format!("{}x", "😀".repeat(5));
        let ten = "😀".repeat(10);
        let rows = [
            ("name", e.as_str()),
            ("emoji", five.as_str()),
            ("cut", ten.as_str()),
            ("aaaaaaaaaa", "bbbbbbbbbb"),
        ];
        assert_eq!(
            to_table(&rows, 30),
            "key         value\nname        ééééééééééééééé...\nemoji       😀😀😀😀😀x\ncut         😀😀😀😀😀😀😀\u{fffd}...\naaaaaaaaaa  bbbbbbbbbb"
        );
        assert_eq!(to_table(&[("aaaaa", "bbbbb")], 9), "key  v...\n...  b...");
    }

    use super::*;
    #[test]
    fn table_falls_back_to_key_value_as_in_ts() {
        let table =
            |text: &str| to_table_value(&crate::core::json::parse(text).unwrap(), None, 120);
        assert_eq!(
            table(r#"{"tool":"t","ok":true}"#).unwrap(),
            "key   value\ntool  t\nok    true"
        );
        assert!(table(r#"{"data":{"a":1}}"#).unwrap().starts_with("key"));
        assert!(table(r#"{"data":[]}"#).unwrap().contains("data"));
        assert!(
            table(r#"{"rows":[{"a":{"x":1}}]}"#)
                .unwrap()
                .starts_with("a")
        );
        assert!(table("[1]").is_none());
    }
    fn tty_deps(stdout: bool, stdin: bool, env: &[(&str, &str)]) -> Deps {
        let mut d = crate::commands::ai::tests::test_deps();
        d.stdout_tty = stdout;
        d.stdin_tty = stdin;
        d.env = env
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        d
    }
    #[test]
    fn wants_table_tty_human() {
        assert!(wants_table(&tty_deps(true, true, &[]), None, None));
    }
    #[test]
    fn wants_table_pipe_is_json() {
        assert!(!wants_table(&tty_deps(false, true, &[]), None, None));
    }
    #[test]
    fn wants_table_agent_env_is_json() {
        for var in [
            "CLAUDECODE",
            "CODEX_THREAD_ID",
            "GEMINI_CLI",
            "CURSOR_AGENT",
        ] {
            assert!(!wants_table(
                &tty_deps(true, true, &[(var, "1")]),
                None,
                None
            ));
        }
    }
    #[test]
    fn wants_table_ci_is_json() {
        assert!(!wants_table(
            &tty_deps(true, true, &[("CI", "true")]),
            None,
            None
        ));
    }
    #[test]
    fn wants_table_explicit_flag_wins() {
        let pipe = tty_deps(false, false, &[("CI", "1")]);
        assert!(wants_table(&pipe, Some("table"), None));
        assert!(!wants_table(&tty_deps(true, true, &[]), Some("json"), None));
    }
    #[test]
    fn wants_table_out_file_is_json() {
        assert!(!wants_table(
            &tty_deps(true, true, &[]),
            None,
            Some("a.json")
        ));
    }
    #[test]
    fn wants_table_stderr_redirected_is_table() {
        let mut d = tty_deps(true, true, &[]);
        d.is_tty = false; // is_tty needs stderr; the table rule ignores it
        assert!(wants_table(&d, None, None));
    }
    #[test]
    fn wants_table_stdin_redirected_is_json() {
        assert!(!wants_table(&tty_deps(true, false, &[]), None, None));
    }
    #[test]
    fn out_file_failure_is_an_error() {
        let d = crate::commands::ai::tests::test_deps();
        let missing =
            std::env::temp_dir().join(format!("emit-missing-{}/answer.json", std::process::id()));
        let opts = EmitOptions {
            out: Some(missing.to_string_lossy().into_owned()),
            ..EmitOptions::default()
        };
        let e = emit(&d, &Value::Null, &opts).unwrap_err();
        assert_eq!(
            (e.exit, e.code.as_str()),
            (crate::core::errors::EXIT::GENERIC, "INTERNAL_ERROR")
        );
        assert!(!missing.exists());
    }
    #[test]
    fn stdout_limit_is_200_kib() {
        assert_eq!(MAX_STDOUT_BYTES, 200 * 1024)
    }
    fn hostile() -> Value {
        json::parse(
            r#"{"items":[{"id":"1","ti\u001b]0;k\u0007tle":"a\u001b]0;pwned\u0007b\u202ec\u0085d\u007fe\nf"}]}"#,
        )
        .unwrap()
    }
    #[test]
    fn a_table_prints_no_control_in_a_cell_or_a_key() {
        let table = to_table_value(&hostile(), None, 120).unwrap();
        assert!(
            !table
                .chars()
                .any(|c| c != '\n' && safe(&c.to_string(), false) != c.to_string()),
            "{table:?}"
        );
        assert!(
            table.contains("a\u{fffd}]0;pwned\u{fffd}b\u{fffd}c\u{fffd}d\u{fffd}e\u{fffd}f"),
            "{table:?}"
        );
        assert!(table.contains("ti\u{fffd}]0;k\u{fffd}tle"), "{table:?}");
    }
    #[test]
    fn json_keeps_the_raw_value() {
        let text = json::stringify_pretty(&hostile()).unwrap();
        // JSON escapes C0 itself and keeps the rest raw: the CLI changes neither.
        assert!(
            text.contains("\\u001b") && text.contains('\u{202e}') && !text.contains('\u{fffd}'),
            "{text}"
        );
    }
    #[test]
    fn a_body_keeps_its_layout_only() {
        assert_eq!(safe("a\nb\tc\x1bd", true), "a\nb\tc\u{fffd}d");
        assert_eq!(safe("a\nb\tc", false), "a\u{fffd}b\u{fffd}c");
        assert_eq!(
            safe("\u{9f}\u{2066}\u{2069}ok \u{e9}\u{1f600}", true),
            "\u{fffd}\u{fffd}\u{fffd}ok \u{e9}\u{1f600}"
        );
    }
    #[test]
    fn table_formats_rows() {
        assert_eq!(
            to_table(&[("id", "1"), ("name", "Ada")], 80),
            "key   value\nid    1\nname  Ada"
        )
    }

    #[test]
    fn the_id_column_is_never_cut() {
        let id = "3f1c2a9e-0000-4000-8000-000000000000";
        let rows = vec![
            vec!["id".to_owned(), "title".to_owned()],
            vec![
                id.to_owned(),
                "a very long title that must give way to the id column".to_owned(),
            ],
        ];
        let table = grid(&rows, 50);
        assert!(table.lines().nth(1).unwrap().starts_with(id), "{table}");
        assert!(table.contains("..."), "{table}");
    }
}
