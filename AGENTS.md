# AGENTS.md

Rules for an AI coding agent that uses or changes the Purchasely CLI (`purchasely`). Do not create a `CLAUDE.md`. This file is the only agent file.

## Use the CLI

1. Find a command: `purchasely search "<task>"`. It returns a JSON array. The first item is the best match.
2. Read the help of that one command only: `purchasely <resource> <action> --help`.
3. Read stdout (JSON) and the exit code. Do not parse stderr, except for the error JSON.
4. Run `--dry-run` before every write. Show the request to the user.
5. A write needs `--env prod` or `--env staging`. Use `staging` unless the user says `prod`.
6. Do not pass `--yes` without the approval of the user. First show the impact (the `error.messages`).
7. For a confirmation, rerun the same command with `--confirm-token <token>` after the user approves. The token is in the stderr JSON. It lives 5 minutes.
8. Do not print the API key. Do not put it in a command. Use `PURCHASELY_API_KEY` or `purchasely auth login`.
9. Do not raise `--rate` and do not use `--i-asked-backend`. The limiter protects the server.
10. If you get exit 7, stop. Wait and read `purchasely usage`. Do not loop.
11. Add `--reason "<why>"` on every command. It goes to the server in the User-Agent.
12. Large answers go to a file (`{file, bytes}`). Read the file. Use `--fields` to ask for less.
13. Do not run `update` or `install.sh` unless the user asks.
14. A script that only reads (a dashboard, a report) sets `PURCHASELY_READ_ONLY=1`. Exit 10 with `Read-only mode` means the command writes. Do not remove the variable without the user.
15. Exit 10 with `write_allowlist` means the app is not in the list of the config. Do not add an app to the list without the user.
16. To change data for a person, prefer a plan: add `--plan plan.json` to each write, show the plan, and let the person run `purchasely apply plan.json`.
17. The user has no key yet: use demo mode (`PURCHASELY_DEMO=1`, see `purchasely demo`). Tell the user that the data is sample data of a fictional app, not their account.

18. The output is a table only for a person at a terminal. Then stdout and stdin are terminals, with no agent marker, no CI and no `--out`. Under an agent, a pipe or CI it is JSON. Pass `--output json` to be sure.
19. The app of a command comes from `--app`, `PURCHASELY_APP`, `.purchasely.json` (`{"app": "app_xxx"}`) or `purchasely apps use <app_id>`. A read with none of them uses the first app of the key. Stderr says `app=<id> source=<source>`. A write never uses the first app: pass `--app`. A `--dry-run` never looks up the first app.

Examples: `purchasely screens list --app app_xxx`, `purchasely placements get --app app_xxx --id <placement>`, `purchasely dashboard summary --app app_xxx` (key metrics; add `--output table` for charts when a person reads it).

## Which command for which question

| Question | Command |
|---|---|
| The key metrics of one app | `purchasely dashboard summary --app <app_id>` (or without `--app`: see rule 19) |
| The list of the dashboards | `purchasely dashboard --output json` (`command`, `description`, `required_flags`). Bare `dashboard` prints this list when it is not a person at a terminal. `dashboard pick` opens a menu and needs a terminal |
| A Management endpoint with no generated command | `purchasely api <METHOD> <path>` (same rules: `--dry-run`, `--env` on a write, the confirmation) |
| Create, edit or copy a screen with AI | `purchasely screens generate`, `screens ai-edit`, `screens copy` (`--help` of each). They need `purchasely auth login --browser`: the person logs in, not the agent. Run `--dry-run` first. The screen is a draft: do not publish it without the user |
| Open, read or answer a support conversation of the user | `purchasely support`, `support new`, `support show <id> --wait`, `support reply <id>` (`--help` of each). They need `purchasely auth login --browser`, with no separate consent: the person logs in, not the agent. A write needs `--env`; run `--dry-run` first and show the message to the user before the real run. The ticket reaches Percy first, then the team |
| Read Apple retention messages, or copy them from SANDBOX to PRODUCTION | `purchasely retention-messages list` and `copy`, `retention-images list`, `retention-rules list` and `copy` (`--help` of each). They need `purchasely auth login --browser`: the person logs in, not the agent. A copied message goes to Apple review at once and its content cannot change after that, and an active rule can start at once: run `--dry-run` first and show the requests and the warnings to the user |
| Delete an Apple retention message, or upload an image | `purchasely retention-messages delete rtm_xxx`, `purchasely retention-images upload icon.png --environment production --size bullet_point`. Browser login too. A delete cannot be undone: ask the user before `--yes` |
| Every command, for an agent | `purchasely reference --format json` |
| Any other task | `purchasely search "<task>"` |

The CLI gives no screen JSON. Do not look for a way to get it.

## Exit codes

See [docs/exit-codes.md](docs/exit-codes.md). The short rule: 7 means stop, 9 means the data is not complete, 10 means a write was refused.

## Change the CLI

- The commands come from `spec/management.json` at runtime. Do not edit that file by hand.
- Layout and rules: [docs/development.md](docs/development.md).
- `docs/commands.md` is generated from the command tree. Change the help text of the command, not the file, then run `scripts/gen-docs.sh`.
- A hand-written command may take over a generated name: register it before the surface and add `resource action` to `rt.taken`.
- Tests call `run(argv, deps)` with a fake `fetch`, keychain, clock and prompt. Do not call the network. Do not use real time in limiter tests.
- Build: `cargo build -p purchasely --bins`. Check: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- Run the tests of your change only: `cargo test -p purchasely <module>::tests`, or one contract file with `CONTRACT_FILTER=<file>::<test name prefix>` (for example `CONTRACT_FILTER=search:: cargo test -p contract --test replay`). The binary suite runs `target/debug/purchasely`: build it first (`cargo test -p contract --test binary`).
- The contract cases (`contract/cases/*.json` in process, `contract/bin/*.json` for the binary) are frozen fixtures. To add or update a case: write its inputs in the JSON file, run its test with `CONTRACT_BLESS=1` and a `CONTRACT_FILTER` that selects only that case, and read the diff. In `contract/cases`, first remove the outputs of a case that you update (`code`, `out`, `err`, `t_after`, `files_after`): the replay bless fails on an output that differs. Bless writes the outputs from the Rust run and marks the case `"source": "bless"`. Reviewers read that diff in the PR.
- Commits: atomic. Use Conventional Commits. The full suite runs in CI.
- Do not use em-dashes or en-dashes in docs or help text.
- Never write the key in a log, an error or a test snapshot.
