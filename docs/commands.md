<!-- Generated from purchasely reference --format markdown. Do not edit. -->

# purchasely command reference

```text
Usage: purchasely [options] [command]

Purchasely command line tool

Options:
  -V, --version                  output the version number
  -h, --help                     display help for command

Commands:
  auth                           Manage the Management API key
  usage [options]                Requests of the last hour, rejections, limiter and breaker state
  purge [options]                Delete the cached client data
  search [options] <task>        Find a command for a task
  reference [options]            Print the full command reference of this version (Markdown, man,
                                 HTML or JSON)
  ai                             Install the Purchasely AI plugin in your coding agents
  update [options]               Check for a new version and install it (managed install) or print
                                 the upgrade command
  games [game]                   Play a game in the terminal
  completion <shell>             Print a shell completion script (bash, zsh or fish)
  api [options] <method> <path>  Send a raw Management API request
  apply [options] <file>         Send the writes of a plan file, after a person reads them
  doctor [options]               Check the install, the key, the network and the version
  dashboard [options]            Analytics dashboards. Start with: dashboard summary --app <app_id>
                                 --output table
  demo [options]                 Try the CLI with no key: sample data of a fictional app, for a
                                 first test
  screens                        Management API: screens
  catalog                        Management API: catalog
  support [options]              Your support conversations: list, open, read, reply
  retention-messages             Apple Retention Messaging: the messages
  retention-images               Apple Retention Messaging: the images
  retention-rules                Apple Retention Messaging: the targeting rules
  ab-tests                       Management API: ab-tests
  answers                        Management API: answers
  applications|apps              Management API: applications
  apple-catalog                  Management API: apple-catalog
  audiences                      Management API: audiences
  campaigns                      Management API: campaigns
  category-tags                  Management API: category-tags
  client-errors                  Management API: client-errors
  custom-event-properties        Management API: custom-event-properties
  custom-events                  Management API: custom-events
  custom-properties              Management API: custom-properties
  flows                          Management API: flows
  web-activations                Management API: web-activations
  fonts                          Management API: fonts
  google-catalog                 Management API: google-catalog
  placements                     Management API: placements
  plans                          Management API: plans
  distributions                  Management API: distributions
  platforms                      Management API: platforms
  products                       Management API: products
  one-time-purchases             Management API: one-time-purchases
  subscriptions                  Management API: subscriptions
  screen-versions                Management API: screen-versions
  surveys                        Management API: surveys
  translations                   Management API: translations
  users                          Management API: users
  web-flows                      Management API: web-flows
  webhook-deliveries             Management API: webhook-deliveries
  webhooks                       Management API: webhooks
  open [options] <section> [id]  Open a Console page of an app in the browser
  storekit                       Management API: storekit
  status [options]               What stops an app from selling: one row per setup check
  help [command]                 display help for command

Conventions:
  JSON goes to stdout. An error goes to stderr as one JSON object.
  A command is <resource> <action>. The resource is the lowercase tag of the spec (ab-tests, custom-events).
  The action is list, get, create, update, delete, or a verb such as start or make-default. apps is an alias of applications.
  --app <id> is the application id (--app-id is an alias). A command that exists with and without an application
  (placements list) calls the global endpoint when you omit --app.
  The other path parameters are flags: --id, --plan-id, --store.
  The query parameters are flags in kebab case. An array takes --fields id,name or a repeated flag.
  --data '<json>', --data @file.json or --data - (stdin) is the body.
  --dry-run prints { method, url, headers, body } and sends nothing. It needs no key.
  --env is mandatory on every write (POST, PUT, PATCH, DELETE), also with --dry-run. Exit 10 without it.
  A risky change returns CONFIRMATION_REQUIRED with its impact and a confirm_token (valid 5 minutes, tied to the exact request).
  A JSON output over 200 KB is not printed. It goes to a file in the cache directory and the CLI prints {"file": "...", "bytes": 123}.
  --out <file> chooses the file. --out - forces stdout.

Examples:
  purchasely placements list --app app_xxx --fields id,vendor_id | jq -r '.placements[].id'
  purchasely screens list --app app_xxx
  purchasely placements get --app app_xxx --id <placement>
  purchasely placements update --app app_xxx --id plc_xxx --data @placement.json --env prod --dry-run
  purchasely reference --format man
```

## ab-tests

Management API: ab-tests

### `purchasely ab-tests`

```text
Usage: purchasely ab-tests [options] [command]

Management API: ab-tests

Options:
  -h, --help                                 display help for command

Commands:
  list [options]                             List AB tests
  create [options]                           Create an AB test
  get [options]                              Get an AB test
  update [options]                           Update an AB test
  delete [options]                           Delete a draft AB test
  ab-test-variants-detailed-stats [options]  Get detailed stats for an AB test variant
  start [options]                            Start an AB test
  terminate [options]                        Terminate an AB test
  help [command]                             display help for command
```

### `purchasely ab-tests ab-test-variants-detailed-stats`

```text
Usage: purchasely ab-tests ab-test-variants-detailed-stats [options]

Get detailed stats for an AB test variant

Options:
  --output <format>             json or table. Default: table in a terminal, json when piped, with
                                --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                                CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                   prod or staging. Mandatory for writes
  --dry-run                     print the request without sending it
  --yes                         accept the confirmation prompt of a risky change
  --reason <text>               why you run this command (sent in the User-Agent)
  --rate <n>                    requests per second, lower than the default
  --i-asked-backend             allow a rate above the hard cap
  --out <file>                  write the JSON output to a file, or - for stdout
  --app <app_id>                application public id (required)
  --id <value>                  Public ID of the resource. [string, required]
  --ab-test-variant-id <value>  Public ID of the resource. [string, required]
  --dimension <value>           Group the variant's conversions and revenue by this dimension:
                                country = store country (ISO code); plan = subscription plan;
                                platform = store platform. Required: there is no ungrouped result.
                                For a variant total, add the counts and revenue of one dimension's
                                groups; unique_viewers_count is the variant's total repeated in
                                every group (read it once) and the per-user averages are ratios, not
                                sums. [enum: country|plan|platform, required]
  --fields <a,b>                Field selection for token economy: an explicit list of field names
                                to include in the response, or ["*"] for every field. Omit for this
                                endpoint's own default field set. [array of string] comma separated
                                or repeated
  -h, --help                    display help for command

Per-dimension conversion + revenue stats for the variants of one AB test. Without ab_test_variant_id (MCP only), returns every variant in one call under `variants`, in position order. With it, returns one variant.

Required scope: experimentation.ab_tests:view
Request:
  GET /management/v1/applications/{application_id}/ab_tests/{id}/ab_test_variants/{ab_test_variant_id}/detailed_stats

Example:
  purchasely ab-tests ab-test-variants-detailed-stats --app app_xxx --id <id> --ab-test-variant-id <ab-test-variant-id> --dimension <dimension>
```

### `purchasely ab-tests create`

```text
Usage: purchasely ab-tests create [options]

Create an AB test

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create an AB test (draft) on an application.

Required scope: experimentation.ab_tests:create
Request:
  POST /management/v1/applications/{application_id}/ab_tests

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  ab_test_variants (array of object, required) Variants: [{ vendor_id, weight, position, config, presentable_id }, ...]. At least 2, positions 0..n-1, and weights (1-99 each) summing to 100 are required even when saving a draft.
  audience_id (string) Audience public ID (aud_… or caud_… or rtaud_…) to target; omit to run against all users.
  description (string) Free-text description of the test.
  name (string, required) Display name shown in console.
  placement_ids (array of string) Placement public IDs (plac_…) this test runs on.
  test_type (string) USER_INTERFACE or PRICING. Defaults to USER_INTERFACE.
  vendor_id (string, required) Stable machine identifier used in SDK calls.

Example:
  purchasely ab-tests create --app app_xxx --data @body.json --env prod
```

### `purchasely ab-tests delete`

```text
Usage: purchasely ab-tests delete [options]

Delete a draft AB test

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Permanently delete a DRAFT AB test. REST-only, requires confirmation.

Required scope: experimentation.ab_tests:delete
Request:
  DELETE /management/v1/applications/{application_id}/ab_tests/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely ab-tests delete --app app_xxx --id <id> --env prod
```

### `purchasely ab-tests get`

```text
Usage: purchasely ab-tests get [options]

Get an AB test

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show an AB test.

Required scope: experimentation.ab_tests:view
Request:
  GET /management/v1/applications/{application_id}/ab_tests/{id}

Example:
  purchasely ab-tests get --app app_xxx --id <id>
```

### `purchasely ab-tests list`

```text
Usage: purchasely ab-tests list [options]

List AB tests

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --status <value>    Filter by status: DRAFT, RUNNING, COMPLETED, or CANCELLED. [string]
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List AB tests for an application (excludes campaign-owned draft AB tests).

Required scope: experimentation.ab_tests:view
Request:
  GET /management/v1/applications/{application_id}/ab_tests  (with --app)
  GET /management/v1/ab_tests  (without --app)

Example:
  purchasely ab-tests list --app app_xxx
```

### `purchasely ab-tests start`

```text
Usage: purchasely ab-tests start [options]

Start an AB test

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Start a DRAFT AB test, wires it into its placements. Requires >= 2 variants with positions 0..n-1 and weights summing to 100.

Required scope: experimentation.ab_tests:edit
Request:
  PUT /management/v1/applications/{application_id}/ab_tests/{id}/start

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely ab-tests start --app app_xxx --id <id> --env prod
```

### `purchasely ab-tests terminate`

```text
Usage: purchasely ab-tests terminate [options]

Terminate an AB test

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Terminate a RUNNING AB test, unwires it from its placements.

Required scope: experimentation.ab_tests:edit
Request:
  PUT /management/v1/applications/{application_id}/ab_tests/{id}/terminate

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely ab-tests terminate --app app_xxx --id <id> --env prod
```

### `purchasely ab-tests update`

```text
Usage: purchasely ab-tests update [options]

Update an AB test

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update an AB test.

- Most fields apply only while the AB test is DRAFT (see individual field descriptions).
- `category_tag_ids` and `placement_ids`, when provided, fully replace the existing set: send the complete list, not a diff. Omit either to leave the existing set untouched.
- `ab_test_variants`, when provided, is a full resend of every variant.

Required scope: experimentation.ab_tests:edit
Request:
  PATCH /management/v1/applications/{application_id}/ab_tests/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  ab_test_variants (array of object) Variants to create/update/remove. DRAFT only. An entry with `id` (a variant's public_id) updates that variant; an existing variant whose id is NOT included is removed; an entry with no `id` creates a new variant.
  audience_id (string) Audience public ID (aud_… or caud_… or rtaud_…) to target. DRAFT only.
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate. Omit to leave existing category tags untouched.
  description (string) Free-text description of the test.
  name (string) Display name shown in console.
  placement_ids (array of string) Placement public IDs (plac_…) this test runs on. DRAFT only. Omit to leave existing placements untouched.
  test_type (string) USER_INTERFACE or PRICING. DRAFT only.
  vendor_id (string) Stable machine identifier used in SDK calls. DRAFT only.

Example:
  purchasely ab-tests update --app app_xxx --id <id> --data @body.json --env prod
```

## ai

Install the Purchasely AI plugin in your coding agents

### `purchasely ai`

```text
Usage: purchasely ai [options] [command]

Install the Purchasely AI plugin in your coding agents

Options:
  -h, --help           display help for command

Commands:
  install [options]    Install the plugin in every coding agent found on this machine
  update [options]     Update the plugin in the agents that ai install registered
  status [options]     Show the agents, the plugin version and how each one follows releases
  uninstall [options]  Remove the plugin from the agents that ai install registered
  help [command]       display help for command
```

### `purchasely ai install`

```text
Usage: purchasely ai install [options]

Install the plugin in every coding agent found on this machine

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --agent <name>     claude, codex, copilot, gemini, cursor, opencode or all (default: all)
  -h, --help         display help for command

Agents: claude, codex, copilot, gemini, cursor, opencode (default all). With --dry-run it runs read-only probes and prints the plan. PURCHASELY_OFFLINE=1 blocks it.
```

### `purchasely ai status`

```text
Usage: purchasely ai status [options]

Show the agents, the plugin version and how each one follows releases

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --agent <name>     claude, codex, copilot, gemini, cursor, opencode or all (default: all)
  -h, --help         display help for command

Per agent: detected, managed by ai install, installed by hand (true, false or unknown), plugin version, how it follows releases, last error. It changes nothing.
```

### `purchasely ai uninstall`

```text
Usage: purchasely ai uninstall [options]

Remove the plugin from the agents that ai install registered

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --agent <name>     claude, codex, copilot, gemini, cursor, opencode or all (default: all)
  -h, --help         display help for command

A marketplace is never removed.
```

### `purchasely ai update`

```text
Usage: purchasely ai update [options]

Update the plugin in the agents that ai install registered

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --agent <name>     claude, codex, copilot, gemini, cursor, opencode or all (default: all)
  -h, --help         display help for command

A copy agent (Cursor, OpenCode) updates only when a newer release exists.
```

## answers

Management API: answers

### `purchasely answers`

```text
Usage: purchasely answers [options] [command]

Management API: answers

Options:
  -h, --help        display help for command

Commands:
  list [options]    List survey answers
  create [options]  Add an answer to a survey
  help [command]    display help for command
```

### `purchasely answers create`

```text
Usage: purchasely answers create [options]

Add an answer to a survey

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Add a new answer option to an existing survey.

Required scope: setup.surveys:edit
Request:
  POST /management/v1/applications/{application_id}/answers

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  survey_id (string, required) Survey public_id (survey_...) this answer belongs to.
  vendor_id (string, required) Stable machine identifier for this answer option (unique within the survey).

Example:
  purchasely answers create --app app_xxx --data @body.json --env prod
```

### `purchasely answers list`

```text
Usage: purchasely answers list [options]

List survey answers

Options:
  --output <format>    json or table. Default: table in a terminal, json when piped, with --out, or
                       under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                       Use --output json to force json
  --env <env>          prod or staging. Mandatory for writes
  --dry-run            print the request without sending it
  --yes                accept the confirmation prompt of a risky change
  --reason <text>      why you run this command (sent in the User-Agent)
  --rate <n>           requests per second, lower than the default
  --i-asked-backend    allow a rate above the hard cap
  --out <file>         write the JSON output to a file, or - for stdout
  --app <app_id>       application public id (optional: omit for the saved or first app)
  --survey-id <value>  Survey public_id (survey_...) to list answers for. [string, required]
  --fields <a,b>       Field selection for token economy: an explicit list of field names to include
                       in the response, or ["*"] for every field. Omit for this endpoint's own
                       default field set. [array of string] comma separated or repeated
  --page <value>       Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>   Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help           display help for command

List answer options for a survey.

Required scope: setup.surveys:view
Request:
  GET /management/v1/applications/{application_id}/answers  (with --app)
  GET /management/v1/answers  (without --app)

Example:
  purchasely answers list --app app_xxx --survey-id <survey-id>
```

## api

Send a raw Management API request

### `purchasely api`

```text
Usage: purchasely api [options] <method> <path>

Send a raw Management API request

Arguments:
  method                   GET, POST, PUT, PATCH, DELETE
  path                     path under /management/v1, such as /applications/app_xxx/placements

Options:
  --output <format>        json (default) or table
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --query <k=v>            query parameter (repeatable) (default: [])
  --data <json>            request body: JSON, @file.json or - for stdin
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

The path is relative to /management/v1, or starts with it. The CLI sends it only to the Management API of --env.
A write (POST, PUT, PATCH, DELETE) needs --env prod or --env staging, also with --dry-run.
A risky change returns CONFIRMATION_REQUIRED: add --yes, answer the prompt, or resend with --confirm-token <token>.

Examples:
  purchasely api GET /applications/app_xxx/placements --query limit=10
  purchasely api PATCH /applications/app_xxx/placements/plc_xxx --data @placement.json --env prod --dry-run
```

## apple-catalog

Management API: apple-catalog

### `purchasely apple-catalog`

```text
Usage: purchasely apple-catalog [options] [command]

Management API: apple-catalog

Options:
  -h, --help                     display help for command

Commands:
  in-app-purchases [options]     List Apple in-app purchases
  subscription-groups [options]  List Apple subscription groups
  subscriptions [options]        List Apple subscriptions
  help [command]                 display help for command
```

### `purchasely apple-catalog in-app-purchases`

```text
Usage: purchasely apple-catalog in-app-purchases [options]

List Apple in-app purchases

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --cursor <value>         Opaque next_cursor from the previous page; valid with the same other
                           arguments. Absent for the first page. [string]
  --limit <value>          Maximum items per Apple page (1, 200, default 100). meta.next_cursor
                           names the next page while meta.has_more is true. [integer]
  --purchase-type <value>  Optional Apple type: CONSUMABLE, NON_CONSUMABLE or
                           NON_RENEWING_SUBSCRIPTION. Without it, the list covers all three.
                           Non-renewing duration is not supplied by Apple. [string]
  -h, --help               display help for command

List Apple consumables, non-consumables and non-renewing subscriptions for the configured iOS app. Optional purchase_type filter. Reads App Store Connect, not Purchasely plans. Requires an App Store Connect API key, not just the StoreKit 2 key. Does not include prices, localizations or offers.

Required scope: setup.apple_catalog:view
Request:
  GET /management/v1/applications/{application_id}/apple_catalog/in_app_purchases

Example:
  purchasely apple-catalog in-app-purchases --app app_xxx
```

### `purchasely apple-catalog subscription-groups`

```text
Usage: purchasely apple-catalog subscription-groups [options]

List Apple subscription groups

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --cursor <value>   Opaque next_cursor from the previous page; valid with the same other arguments.
                     Absent for the first page. [string]
  --limit <value>    Maximum items per Apple page (1, 200, default 100). meta.next_cursor names the
                     next page while meta.has_more is true. [integer]
  -h, --help         display help for command

List Apple subscription groups for the configured iOS app. A group's apple_id is the subscription_group_id of its Apple subscriptions. Requires an App Store Connect API key. This lists Apple groups, not Purchasely products.

Required scope: setup.apple_catalog:view
Request:
  GET /management/v1/applications/{application_id}/apple_catalog/subscription_groups

Example:
  purchasely apple-catalog subscription-groups --app app_xxx
```

### `purchasely apple-catalog subscriptions`

```text
Usage: purchasely apple-catalog subscriptions [options]

List Apple subscriptions

Options:
  --output <format>                json or table. Default: table in a terminal, json when piped,
                                   with --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID,
                                   GEMINI_CLI, CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                      prod or staging. Mandatory for writes
  --dry-run                        print the request without sending it
  --yes                            accept the confirmation prompt of a risky change
  --reason <text>                  why you run this command (sent in the User-Agent)
  --rate <n>                       requests per second, lower than the default
  --i-asked-backend                allow a rate above the hard cap
  --out <file>                     write the JSON output to a file, or - for stdout
  --app <app_id>                   application public id (required)
  --cursor <value>                 Opaque next_cursor from the previous page; valid with the same
                                   other arguments. Absent for the first page. [string]
  --limit <value>                  Maximum items per Apple page (1, 200, default 100).
                                   meta.next_cursor names the next page while meta.has_more is true.
                                   [integer]
  --subscription-group-id <value>  Optional Apple numeric subscription group ID (apple_id) of this
                                   application's Apple catalog. Without it, the list covers every
                                   group. [string]
  -h, --help                       display help for command

List Apple auto-renewing subscriptions of the configured iOS app: every subscription group in one call, or one group when subscription_group_id is given. Each record carries its subscription_group_id, SKU, state, period and group level; suggested_purchasely_level negates the Apple rank, matching the existing SKU lookup. The level mapping is a suggestion, not a check. Does not include prices, localizations or offers.

Required scope: setup.apple_catalog:view
Request:
  GET /management/v1/applications/{application_id}/apple_catalog/subscriptions

Example:
  purchasely apple-catalog subscriptions --app app_xxx
```

## applications

Management API: applications

### `purchasely applications`

```text
Usage: purchasely applications|apps [options] [command]

Management API: applications

Options:
  -h, --help                       display help for command

Commands:
  list [options]                   List applications
  get [options]                    Get an application
  update [options]                 Update an application
  colors-palette [options]         Get an application's colors palette
  setup-status [options]           Get an application's setup status
  update-colors-palette [options]  Replace an application's colors palette
  use [options] [app_id]           Save the default app of an env, used by every read without --app
  help [command]                   display help for command
```

### `purchasely applications colors-palette`

```text
Usage: purchasely applications colors-palette [options]

Get an application's colors palette

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show an application's colors palette.

Required scope: setup.apps:view
Request:
  GET /management/v1/applications/{application_id}/colors_palette

Example:
  purchasely applications colors-palette --app app_xxx
```

### `purchasely applications get`

```text
Usage: purchasely applications get [options]

Get an application

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show an application.

Required scope: setup.apps:view
Request:
  GET /management/v1/applications/{application_id}

Example:
  purchasely applications get --app app_xxx
```

### `purchasely applications list`

```text
Usage: purchasely applications list [options]

List applications

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List your applications.

Required scope: setup.apps:view
Request:
  GET /management/v1/applications

Example:
  purchasely applications list
```

### `purchasely applications setup-status`

```text
Usage: purchasely applications setup-status [options]

Get an application's setup status

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  -h, --help         display help for command

Check what stops an application from selling. Each check is `ok`, `warning` or `missing`; `ready` is true when no check is `missing`. It covers stores, store keys, products, plans, store product ids, stored prices, screens and the screen a placement shows. Prices come from what is already loaded and do not block.

Required scope: setup.apps:view
Request:
  GET /management/v1/applications/{application_id}/setup_status

Example:
  purchasely applications setup-status --app app_xxx
```

### `purchasely applications update`

```text
Usage: purchasely applications update [options]

Update an application

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update an application's settings. Configure store credentials on the corresponding platform.

Required scope: setup.apps:edit
Request:
  PATCH /management/v1/applications/{application_id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  client_webhook_url (string) URL Purchasely calls for client webhook notifications.
  default_dashboard_currency (string) Default currency for console dashboards (ISO 4217, e.g. EUR).
  default_integration_currency (string) Default currency used for SDK/API integration values (ISO 4217, e.g. EUR).
  default_screen_id (string) Public ID of the screen (pres_…) that is this app's default.
  icon_url (string) URL of the app's icon.
  name (string) Display name shown in console.

Example:
  purchasely applications update --app app_xxx --data @body.json --env prod
```

### `purchasely applications update-colors-palette`

```text
Usage: purchasely applications update-colors-palette [options]

Replace an application's colors palette

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Replace an application's colors palette.

Required scope: setup.apps:edit
Request:
  PATCH /management/v1/applications/{application_id}/update_colors_palette

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  colors_palette (object, required) Full colors palette object; replaces the app's current one entirely.

Example:
  purchasely applications update-colors-palette --app app_xxx --data @body.json --env prod
```

### `purchasely applications use`

```text
Usage: purchasely applications use [options] [app_id]

Save the default app of an env, used by every read without --app

Arguments:
  app_id             application public id

Options:
  --clear            remove the saved default app of this env
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

Order of the app of a command: --app, PURCHASELY_APP, .purchasely.json ({"app": "app_xxx"}, in the current
or a parent folder), this saved default, then, for a read only, the first app of the key.
A write never uses the first app.

Example:
  purchasely apps use app_xxx --env prod
```

## apply

Send the writes of a plan file, after a person reads them

### `purchasely apply`

```text
Usage: purchasely apply [options] <file>

Send the writes of a plan file, after a person reads them

Arguments:
  file               plan file from --plan

Options:
  --output <format>  json (default) or table
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

A plan file holds writes that a command recorded with --plan <file>. An agent can record them
with PURCHASELY_READ_ONLY=1 or with no key: nothing is sent. A person reads the plan, then applies it.

The CLI lists the writes and asks once (or --yes). A risky change still asks on its own in a terminal;
without a terminal, apply stops there (exit 8). Each applied write is marked in the file, so a second
run sends only the rest. apply stops at the first error: exit 9 when some writes were applied.

Examples:
  purchasely placements update --app app_xxx --id plc_xxx --data @placement.json --env prod --plan plan.json
  purchasely apply plan.json --dry-run
  purchasely apply plan.json
```

## audiences

Management API: audiences

### `purchasely audiences`

```text
Usage: purchasely audiences [options] [command]

Management API: audiences

Options:
  -h, --help         display help for command

Commands:
  list [options]     List audiences
  create [options]   Create an audience
  update [options]   Update an audience
  delete [options]   Delete an audience
  discard [options]  Discard an audience
  help [command]     display help for command
```

### `purchasely audiences create`

```text
Usage: purchasely audiences create [options]

Create an audience

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a targeting audience on an application.

Required scope: targeting.audiences:create
Request:
  POST /management/v1/applications/{application_id}/audiences

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate.
  definition (object, required) Targeting rule definition ({operator, criterias}).
  name (string, required) Display name shown in console.
  vendor_id (string) Stable machine identifier used in SDK calls.

Example:
  purchasely audiences create --app app_xxx --data @body.json --env prod
```

### `purchasely audiences delete`

```text
Usage: purchasely audiences delete [options]

Delete an audience

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --only-if-unused         Safe cleanup: when true, any incoming reference refuses the deletion and
                           no association is removed. Defaults to false. [boolean]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Delete an audience. Requires confirm_token, from a first request, when live placements, screens or flows still reference the audience.

Required scope: targeting.audiences:delete
Request:
  DELETE /management/v1/applications/{application_id}/audiences/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely audiences delete --app app_xxx --id <id> --env prod
```

### `purchasely audiences discard`

```text
Usage: purchasely audiences discard [options]

Discard an audience

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --data <json>            request body: JSON, @file.json or - for stdin
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Discard (soft-delete) an audience. Requires confirm_token on the second call if the audience is still targeted by live placements.

Required scope: targeting.audiences:delete
Request:
  POST /management/v1/applications/{application_id}/audiences/{id}/discard

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  confirm_token (string) Confirmation token from a prior call that returned CONFIRMATION_REQUIRED. Resend with identical params to proceed.
  only_if_unused (boolean) Safe cleanup: refuse any incoming references and never remove associations. Defaults to false.

Confirmation flow: a risky change first returns the impact and a confirm_token (body).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely audiences discard --app app_xxx --id <id> --data @body.json --env prod
```

### `purchasely audiences list`

```text
Usage: purchasely audiences list [options]

List audiences

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List audiences for an application.

Required scope: targeting.audiences:view
Request:
  GET /management/v1/applications/{application_id}/audiences  (with --app)
  GET /management/v1/audiences  (without --app)

Example:
  purchasely audiences list --app app_xxx
```

### `purchasely audiences update`

```text
Usage: purchasely audiences update [options]

Update an audience

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update an audience's name, vendor_id, targeting definition, and/or category tags.

Required scope: targeting.audiences:edit
Request:
  PATCH /management/v1/applications/{application_id}/audiences/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate. Replaces the existing set entirely.
  definition (object) Targeting rule definition ({operator, criterias}). Replaces the existing definition entirely.
  name (string) Display name shown in console.
  vendor_id (string) Stable machine identifier used in SDK calls.

Example:
  purchasely audiences update --app app_xxx --id <id> --data @body.json --env prod
```

## auth

Manage the Management API key

### `purchasely auth`

```text
Usage: purchasely auth [options] [command]

Manage the Management API key

Options:
  -h, --help        display help for command

Commands:
  login [options]   Store the Management API key
  status [options]  Show where the credential comes from
  logout [options]  Delete the stored credential
  help [command]    display help for command
```

### `purchasely auth login`

```text
Usage: purchasely auth login [options]

Store the Management API key

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --api-key <key>    the key (visible in the shell history: prefer the prompt or stdin)
  --browser          log in with the browser instead of a key (for the AI screens, support and Apple
                     retention messages)
  -h, --help         display help for command

The key comes from the hidden prompt, from --api-key or from stdin. It is not checked against the API: no read endpoint works for every Management scope.

--browser opens the login page of Purchasely in the browser (the address is also printed on stderr) and waits
5 minutes for the answer on 127.0.0.1. You choose the apps and the permissions there. The tokens go to the
keychain, or to the credentials file without a keychain. The key login stays for the other commands.
```

### `purchasely auth logout`

```text
Usage: purchasely auth logout [options]

Delete the stored credential

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

Deletes the key and the browser login stored in the keychain or in the file. A key in the environment is not
touched. The browser login is not revoked on the server: it ends with its tokens.
```

### `purchasely auth status`

```text
Usage: purchasely auth status [options]

Show where the credential comes from

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

Prints the source of the credential (env, keychain or file), its last 4 characters and the identity.
oauth is the browser login: its source and the end of its access token, or null. Exit 3 when there is no
Management API key, also with a browser login: the error JSON then carries oauth.
```

## campaigns

Management API: campaigns

### `purchasely campaigns`

```text
Usage: purchasely campaigns [options] [command]

Management API: campaigns

Options:
  -h, --help             display help for command

Commands:
  list [options]         List campaigns
  create [options]       Create a campaign
  index-stats [options]  Get campaign conversion stats
  positions [options]    Reorder running campaigns
  get [options]          Get a campaign
  update [options]       Update a campaign
  delete [options]       Delete a campaign
  help [command]         display help for command
```

### `purchasely campaigns create`

```text
Usage: purchasely campaigns create [options]

Create a campaign

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a campaign on an application.

Required scope: targeting.campaigns:create
Request:
  POST /management/v1/applications/{application_id}/campaigns

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate. Absent: the existing category tags stay.
  config (object) Campaign configuration. Drafts may be incomplete. Launching requires what, who and when; when must include frequency_cap, impression_cap and exposure_window. Reference persisted IDs, not vendor IDs.
  ends_at (string) ISO8601 end datetime.
  name (string, required) Display name shown in console.
  placement_ids (array of string) Placement public IDs (plac_…) this campaign targets. For Management/MCP drafts, saves the selection for the console editor; delivery starts only when running. Absent: the existing placements stay; [] clears them.
  starts_at (string) ISO8601 start datetime. Required by the model when status is running.
  status (enum: draft|running, required) Create a draft or running campaign. A deactivated campaign cannot be created.
  vendor_id (string, required) Stable machine identifier used in SDK calls.

Example:
  purchasely campaigns create --app app_xxx --data @body.json --env prod
```

### `purchasely campaigns delete`

```text
Usage: purchasely campaigns delete [options]

Delete a campaign

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Delete a campaign. REST-only, requires confirmation.

Required scope: targeting.campaigns:delete
Request:
  DELETE /management/v1/applications/{application_id}/campaigns/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely campaigns delete --app app_xxx --id <id> --env prod
```

### `purchasely campaigns get`

```text
Usage: purchasely campaigns get [options]

Get a campaign

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a campaign.

Required scope: targeting.campaigns:view
Request:
  GET /management/v1/applications/{application_id}/campaigns/{id}

Example:
  purchasely campaigns get --app app_xxx --id <id>
```

### `purchasely campaigns index-stats`

```text
Usage: purchasely campaigns index-stats [options]

Get campaign conversion stats

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (required)
  --status <value>          Filter by status: draft, running, or deactivated. [string]
  --search <value>          Filter by campaign name or vendor_id (case-insensitive substring match).
                            [string]
  --category-tag-ids <a,b>  Filter by category tag public IDs. [array of string] comma separated or
                            repeated
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

Conversion stats for campaigns matching the given filters.

Required scope: targeting.campaigns:view
Request:
  GET /management/v1/applications/{application_id}/campaigns/index_stats

Example:
  purchasely campaigns index-stats --app app_xxx
```

### `purchasely campaigns list`

```text
Usage: purchasely campaigns list [options]

List campaigns

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (optional: omit for the saved or first app)
  --status <value>          Filter by status: draft, running, or deactivated. [string]
  --search <value>          Filter by campaign name or vendor_id (case-insensitive substring match).
                            [string]
  --category-tag-ids <a,b>  Filter by category tag public IDs. [array of string] comma separated or
                            repeated
  --include <a,b>           Optional fields to include. ["stats"] with an application ID adds
                            conversion metrics. [array of enum: stats] comma separated or repeated
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  --page <value>            Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>        Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help                display help for command

List campaigns. Request stats to add conversion metrics to each campaign on the current page.

Required scope: targeting.campaigns:view
Request:
  GET /management/v1/applications/{application_id}/campaigns  (with --app)
  GET /management/v1/campaigns  (without --app)

Example:
  purchasely campaigns list --app app_xxx
```

### `purchasely campaigns positions`

```text
Usage: purchasely campaigns positions [options]

Reorder running campaigns

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Bulk-reorder running campaigns by public_id.

Required scope: targeting.campaigns:edit
Request:
  PUT /management/v1/applications/{application_id}/campaigns/positions

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  campaigns (array of object, required) Ordered list of { id: <campaign public_id>, position: <integer> }. Only RUNNING campaigns owned by this app are reordered; other entries are silently ignored.

Example:
  purchasely campaigns positions --app app_xxx --data @body.json --env prod
```

### `purchasely campaigns update`

```text
Usage: purchasely campaigns update [options]

Update a campaign

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a campaign. The request resends the full campaign object.

- `category_tag_ids` and `placement_ids`, if provided, fully replace the existing set.
- Omitted config, tags and placements are preserved.
- A running campaign cannot change its `vendor_id`, content or audience, and needs complete timing.
- A running campaign cannot return to draft.
- Request a deactivation separately from other field changes.

Required scope: targeting.campaigns:edit
Request:
  PATCH /management/v1/applications/{application_id}/campaigns/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate. Absent: the existing category tags stay.
  config (object) Campaign configuration. Drafts may be incomplete. Launching requires what, who and when; when must include frequency_cap, impression_cap and exposure_window. Reference persisted IDs, not vendor IDs.
  ends_at (string) ISO8601 end datetime.
  name (string, required) Display name shown in console.
  placement_ids (array of string) Placement public IDs (plac_…) this campaign targets. For Management/MCP drafts, saves the selection for the console editor; delivery starts only when running. Absent: the existing placements stay; [] clears them.
  starts_at (string) ISO8601 start datetime. Required by the model when status is running.
  status (enum: draft|running|deactivated, required) draft, running, or deactivated.
  vendor_id (string, required) Stable machine identifier used in SDK calls.

Example:
  purchasely campaigns update --app app_xxx --id <id> --data @body.json --env prod
```

## catalog

Management API: catalog

### `purchasely catalog`

```text
Usage: purchasely catalog [options] [command]

Management API: catalog

Options:
  -h, --help                display help for command

Commands:
  pull [options]            Read the store catalog of an app into a catalog file
  plan [options] <catalog>  Plan the products, plans and distributions that a catalog file adds
  help [command]            display help for command
```

### `purchasely catalog plan`

```text
Usage: purchasely catalog plan [options] <catalog>

Plan the products, plans and distributions that a catalog file adds

Arguments:
  catalog            catalog file

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps
                     use`
  --plan <file>      the plan file to write. It is replaced at each run. A person reads it, then
                     runs `apply <file>`
  -h, --help         display help for command

The CLI sends nothing. It reads the products and plans of the app, then writes the plan file.
One run plans one phase: the products, then the plans, then the distributions. Apply the plan, then run again,
until the output says {"pending":0,"blocked_by_parents":0}. Applying a plan asks you to confirm it.
The file needs, for each plan: level, product_type, period_type (a subscription only), commitment_billing_type
(a yearly renewing plan) and google_base_plan_backwards_compatible (a renewing Play plan).
A conflict with the app (a SKU or a vendor ID in use elsewhere) exits 2 and writes nothing.
Writes go to Purchasely only, never to a store. A write needs --env prod or --env staging. --app is required.

Example:
  purchasely catalog plan catalog.json --app app_xxx --env staging --plan plan.json
```

### `purchasely catalog pull`

```text
Usage: purchasely catalog pull [options]

Read the store catalog of an app into a catalog file

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --store <store>    app_store or play_store
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps
                     use`
  -h, --help         display help for command

Reads the catalog that the store holds, through the Management API (it follows the cursor). Needs the
store credentials in Purchasely. Write the file with --out, complete it (level, product_type and the other
fields that a store does not hold), then run `catalog plan`.
Example:
  purchasely catalog pull --store app_store --app app_xxx --out catalog.json
```

## category-tags

Management API: category-tags

### `purchasely category-tags`

```text
Usage: purchasely category-tags [options] [command]

Management API: category-tags

Options:
  -h, --help        display help for command

Commands:
  list [options]    List category tags
  create [options]  Create a category tag
  get [options]     Get a category tag
  delete [options]  Delete a category tag
  help [command]    display help for command
```

### `purchasely category-tags create`

```text
Usage: purchasely category-tags create [options]

Create a category tag

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a category tag on an application.

Required scope: experiences.category_tags:create
Request:
  POST /management/v1/applications/{application_id}/category_tags

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  name (string, required) Display name of the category tag.
  vendor_id (string, required) Stable machine identifier (unique within the app).

Example:
  purchasely category-tags create --app app_xxx --data @body.json --env prod
```

### `purchasely category-tags delete`

```text
Usage: purchasely category-tags delete [options]

Delete a category tag

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Permanently delete a category tag from an application. REST + client MCP only, requires confirmation.

Required scope: experiences.category_tags:delete
Request:
  DELETE /management/v1/applications/{application_id}/category_tags/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely category-tags delete --app app_xxx --id <id> --env prod
```

### `purchasely category-tags get`

```text
Usage: purchasely category-tags get [options]

Get a category tag

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a single category tag for an application.

Required scope: experiences.category_tags:view
Request:
  GET /management/v1/applications/{application_id}/category_tags/{id}

Example:
  purchasely category-tags get --app app_xxx --id <id>
```

### `purchasely category-tags list`

```text
Usage: purchasely category-tags list [options]

List category tags

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --search <value>    Case-insensitive search on the category tag's name. [string]
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List category tags for an application.

Required scope: experiences.category_tags:view
Request:
  GET /management/v1/applications/{application_id}/category_tags  (with --app)
  GET /management/v1/category_tags  (without --app)

Example:
  purchasely category-tags list --app app_xxx
```

## client-errors

Management API: client-errors

### `purchasely client-errors`

```text
Usage: purchasely client-errors [options] [command]

Management API: client-errors

Options:
  -h, --help                   display help for command

Commands:
  list [options]               List client errors
  update-collection [options]  Update client errors in bulk
  help [command]               display help for command
```

### `purchasely client-errors list`

```text
Usage: purchasely client-errors list [options]

List client errors

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List active, actionable client integration errors for an application (or across every application you can access).

Required scope: setup.client_errors:view
Request:
  GET /management/v1/applications/{application_id}/client_errors  (with --app)
  GET /management/v1/client_errors  (without --app)

Example:
  purchasely client-errors list --app app_xxx
```

### `purchasely client-errors update-collection`

```text
Usage: purchasely client-errors update-collection [options]

Update client errors in bulk

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Bulk-update client errors (mark read/unread, or resolved). Scoped to the applications you can access.

Required scope: setup.client_errors:edit
Request:
  PUT /management/v1/applications/{application_id}/client_errors/update_collection

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  client_errors (array of object, required) Array of {id, read, status}. id is required; read (boolean) and status ('resolved') are optional.

Example:
  purchasely client-errors update-collection --app app_xxx --data @body.json --env prod
```

## completion

Print a shell completion script (bash, zsh or fish)

### `purchasely completion`

```text
Usage: purchasely completion [options] <shell>

Print a shell completion script (bash, zsh or fish)

Arguments:
  shell       the shell of the script (choices: "bash", "zsh", "fish")

Options:
  -h, --help  display help for command

It prints the script and installs nothing. Put one line in the startup file of the shell:
  bash  source <(purchasely completion bash)     in ~/.bashrc
  zsh   source <(purchasely completion zsh)      in ~/.zshrc, after compinit
  fish  purchasely completion fish | source      in ~/.config/fish/config.fish
The script holds the commands, the subcommands and the long options of this version. It makes no request.
```

## custom-event-properties

Management API: custom-event-properties

### `purchasely custom-event-properties`

```text
Usage: purchasely custom-event-properties [options] [command]

Management API: custom-event-properties

Options:
  -h, --help        display help for command

Commands:
  list [options]    List custom event properties
  create [options]  Create a custom event property
  get [options]     Get a custom event property
  update [options]  Update a custom event property
  delete [options]  Delete a custom event property
  help [command]    display help for command
```

### `purchasely custom-event-properties create`

```text
Usage: purchasely custom-event-properties create [options]

Create a custom event property

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Declare a custom event property on an application. It is available to every custom event of the app. data_type is one of: int, bool, float, string, date, array_of_strings.

Required scope: setup.custom_events:create
Request:
  POST /management/v1/applications/{application_id}/custom_event_properties

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  data_type (string, required) One of: int, bool, float, string, date, array_of_strings.
  name (string, required) Property name, as the SDK sends it (unique within the app).
  position (integer) Display order within the application (default 0).

Example:
  purchasely custom-event-properties create --app app_xxx --data @body.json --env prod
```

### `purchasely custom-event-properties delete`

```text
Usage: purchasely custom-event-properties delete [options]

Delete a custom event property

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Permanently delete a custom event property from an application (and so from every custom event). Requires confirmation.

Required scope: setup.custom_events:edit
Request:
  DELETE /management/v1/applications/{application_id}/custom_event_properties/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely custom-event-properties delete --app app_xxx --id <id> --env prod
```

### `purchasely custom-event-properties get`

```text
Usage: purchasely custom-event-properties get [options]

Get a custom event property

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a single custom event property of an application.

Required scope: setup.custom_events:view
Request:
  GET /management/v1/applications/{application_id}/custom_event_properties/{id}

Example:
  purchasely custom-event-properties get --app app_xxx --id <id>
```

### `purchasely custom-event-properties list`

```text
Usage: purchasely custom-event-properties list [options]

List custom event properties

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --search <value>    Case-insensitive search on the property's name. [string]
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List the custom event properties of an application. Every property is available to every custom event of the app.

Required scope: setup.custom_events:view
Request:
  GET /management/v1/applications/{application_id}/custom_event_properties  (with --app)
  GET /management/v1/custom_event_properties  (without --app)

Example:
  purchasely custom-event-properties list --app app_xxx
```

### `purchasely custom-event-properties update`

```text
Usage: purchasely custom-event-properties update [options]

Update a custom event property

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a custom event property (partial, omitted fields are left untouched). data_type is one of: int, bool, float, string, date, array_of_strings.

Required scope: setup.custom_events:edit
Request:
  PATCH /management/v1/applications/{application_id}/custom_event_properties/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  data_type (string) One of: int, bool, float, string, date, array_of_strings.
  name (string) Property name, as the SDK sends it (unique within the app).
  position (integer) Display order within the application.

Example:
  purchasely custom-event-properties update --app app_xxx --id <id> --data @body.json --env prod
```

## custom-events

Management API: custom-events

### `purchasely custom-events`

```text
Usage: purchasely custom-events [options] [command]

Management API: custom-events

Options:
  -h, --help        display help for command

Commands:
  list [options]    List custom events
  create [options]  Create a custom event
  get [options]     Get a custom event
  update [options]  Update a custom event
  help [command]    display help for command
```

### `purchasely custom-events create`

```text
Usage: purchasely custom-events create [options]

Create a custom event

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a custom event (event-schema definition) on an application.

Required scope: setup.custom_events:create
Request:
  POST /management/v1/applications/{application_id}/custom_events

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  active (boolean) Whether the event is active.
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate with this event.
  color (string) Display color (hex) shown in console.
  custom_event_properties (array of object) Properties this event carries, fully replaces the existing set. Each entry is either { id } (an existing property public_id of the application) or { name, data_type, position? } (links the application's property with that name, or declares it; data_type is required and matches the existing property). A property is shared by every event of the application: it is renamed, retyped or deleted through the custom event properties endpoints. data_type is one of: int, bool, float, string, date, array_of_strings.
  name (string, required) Display name shown in console.
  tracked (boolean) Whether the event is tracked.
  vendor_id (string, required) Stable machine identifier used in SDK calls (unique within the app).

Example:
  purchasely custom-events create --app app_xxx --data @body.json --env prod
```

### `purchasely custom-events get`

```text
Usage: purchasely custom-events get [options]

Get a custom event

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a single custom event for an application.

Required scope: setup.custom_events:view
Request:
  GET /management/v1/applications/{application_id}/custom_events/{id}

Example:
  purchasely custom-events get --app app_xxx --id <id>
```

### `purchasely custom-events list`

```text
Usage: purchasely custom-events list [options]

List custom events

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --search <value>    Case-insensitive search on the custom event's name. [string]
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List custom events (event-schema definitions) for an application.

Required scope: setup.custom_events:view
Request:
  GET /management/v1/applications/{application_id}/custom_events  (with --app)
  GET /management/v1/custom_events  (without --app)

Example:
  purchasely custom-events list --app app_xxx
```

### `purchasely custom-events update`

```text
Usage: purchasely custom-events update [options]

Update a custom event

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a custom event (partial, omitted fields are left untouched, except category_tag_ids, which fully replaces the existing set when sent).

Required scope: setup.custom_events:edit
Request:
  PATCH /management/v1/applications/{application_id}/custom_events/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  active (boolean) Whether the event is active.
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate with this event, fully replaces the existing set.
  color (string) Display color (hex) shown in console.
  custom_event_properties (array of object) Properties this event carries, fully replaces the existing set. Each entry is either { id } (an existing property public_id of the application) or { name, data_type, position? } (links the application's property with that name, or declares it; data_type is required and matches the existing property). A property is shared by every event of the application: it is renamed, retyped or deleted through the custom event properties endpoints. data_type is one of: int, bool, float, string, date, array_of_strings.
  name (string) Display name shown in console.
  tracked (boolean) Whether the event is tracked.
  vendor_id (string) Stable machine identifier used in SDK calls (unique within the app).

Example:
  purchasely custom-events update --app app_xxx --id <id> --data @body.json --env prod
```

## custom-properties

Management API: custom-properties

### `purchasely custom-properties`

```text
Usage: purchasely custom-properties [options] [command]

Management API: custom-properties

Options:
  -h, --help        display help for command

Commands:
  list [options]    List custom properties
  create [options]  Create a custom property
  get [options]     Get a custom property
  update [options]  Update a custom property
  help [command]    display help for command
```

### `purchasely custom-properties create`

```text
Usage: purchasely custom-properties create [options]

Create a custom property

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a custom property (user-attribute schema definition) on an application. data_type is one of: bool, date, float, int, array_string, string, version.

Required scope: setup.user_attributes:create
Request:
  POST /management/v1/applications/{application_id}/custom_properties

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  category (string) Insight Attributes stores survey answers. Other values are ignored, matching the console.
  data_type (string, required) One of: bool, date, float, int, array_string, string, version.
  key (string, required) SDK key used to set this property's value. Alphanumeric, not starting with a digit.
  name (string, required) Display name shown in console.
  source (string) Who sets the value: sdk (the app, default) or server (the client server, through the server user attributes API). Needs the server user attributes feature, else ignored.

Example:
  purchasely custom-properties create --app app_xxx --data @body.json --env prod
```

### `purchasely custom-properties get`

```text
Usage: purchasely custom-properties get [options]

Get a custom property

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a single custom property for an application, or a global builtin property.

Required scope: setup.user_attributes:view
Request:
  GET /management/v1/applications/{application_id}/custom_properties/{id}

Example:
  purchasely custom-properties get --app app_xxx --id <id>
```

### `purchasely custom-properties list`

```text
Usage: purchasely custom-properties list [options]

List custom properties

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --source <value>    Filter by source: sdk or server. Builtin properties are sdk. Needs the server
                      user attributes feature, else ignored. [string]
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List custom properties (user-attribute schema definitions) for an application, including global builtin properties available to every app.

Required scope: setup.user_attributes:view
Request:
  GET /management/v1/applications/{application_id}/custom_properties  (with --app)
  GET /management/v1/custom_properties  (without --app)

Example:
  purchasely custom-properties list --app app_xxx
```

### `purchasely custom-properties update`

```text
Usage: purchasely custom-properties update [options]

Update a custom property

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a custom property (partial, omitted fields are left untouched). data_type is one of: bool, date, float, int, array_string, string, version. Builtin properties cannot be updated.

Required scope: setup.user_attributes:edit
Request:
  PATCH /management/v1/applications/{application_id}/custom_properties/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  data_type (string) One of: bool, date, float, int, array_string, string, version.
  key (string) SDK key used to set this property's value. Alphanumeric, not starting with a digit.
  name (string) Display name shown in console.
  source (string) Who sets the value: sdk (the app, default) or server (the client server, through the server user attributes API). Needs the server user attributes feature, else ignored.

Example:
  purchasely custom-properties update --app app_xxx --id <id> --data @body.json --env prod
```

## dashboard

Analytics dashboards. Start with: dashboard summary --app <app_id> --output table

### `purchasely dashboard`

```text
Usage: purchasely dashboard [options] [command]

Analytics dashboards. Start with: dashboard summary --app <app_id> --output table

Options:
  --output <format>                      json or table. Default: table in a terminal, json when
                                         piped, with --out, or under an agent (CLAUDECODE,
                                         CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI. Use
                                         --output json to force json
  --env <env>                            prod or staging. Mandatory for writes
  --dry-run                              print the request without sending it
  --yes                                  accept the confirmation prompt of a risky change
  --reason <text>                        why you run this command (sent in the User-Agent)
  --rate <n>                             requests per second, lower than the default
  --i-asked-backend                      allow a rate above the hard cap
  --out <file>                           write the JSON output to a file, or - for stdout
  --app <app_id>                         application public id. Without it: PURCHASELY_APP,
                                         .purchasely.json, `apps use`, then the first app of the key
  -h, --help                             display help for command

Commands:
  pick [options]                         Interactive menu: choose an app, then a dashboard, and run
                                         it for the last 30 days
  summary [options]                      Analytics dashboard of an app: MRR, subscriptions, viewers,
                                         conversions with trend charts
  composition-live [options]             Subscription composition
  events [options]                       Server-side event counts by period
  flow-paths [options]                   Flow paths funnel
  funnel [options]                       Subscription funnel by start cohort
  header-live [options]                  Live subscription and user status
  header-today [options]                 Today's key figures
  mrr-evolution-live [options]           MRR evolution
  one-time-purchases-revenues [options]  One-time purchase revenue by period
  one-time-purchases-stats [options]     One-time purchase counts and refunds
  subscriptions-revenues [options]       Subscription revenue by period
  subscriptions-stats [options]          Subscription refunds by start cohort
  trials-live [options]                  Free trial and intro offer cohorts
  conversion [options]                   Paywall conversion
  mau-reports [options]                  Monthly active users
  paid-subscription-movements [options]  Paid subscription movements
  paid-subscription-retention [options]  Paid-subscription retention cohort matrix for a single
                                         application
  paywall-latency [options]              Paywall latency
  sdk-evolution [options]                SDK version adoption over time
  sdk-versions [options]                 SDK versions in use
  subscription-activations [options]     Subscription activations
  subscription-evolution [options]       Active subscription base
  subscription-reactivations [options]   Subscription reactivations
  help [command]                         display help for command

Without a subcommand, a person at a terminal gets the summary of the app, as a table.
With --output json, or when the output is piped or run by an agent or CI, it prints the list of all the dashboards as JSON, with their required flags, and sends no request.
`dashboard pick` opens a menu of the apps and the dashboards. The menu leaves out the dashboards that need another flag (funnel, flow-paths): run them by name.

Example:
  purchasely dashboard --output json | jq -r '.[].command'
```

### `purchasely dashboard composition-live`

```text
Usage: purchasely dashboard composition-live [options]

Subscription composition

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (optional: omit for the saved or first app)
  --date-range <a,b>          Two-element [start_date, end_date] (ISO8601) window. [array of string,
                              required] comma separated or repeated
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

Subscription composition (by platform/plan/product/state) for an application, or across every application you can access.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/composition_live  (with --app)
  GET /management/v1/dashboard/composition_live  (without --app)

Example:
  purchasely dashboard composition-live --app app_xxx --date-range <date-range>
```

### `purchasely dashboard conversion`

```text
Usage: purchasely dashboard conversion [options]

Paywall conversion

Options:
  --output <format>                    json or table. Default: table in a terminal, json when piped,
                                       with --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID,
                                       GEMINI_CLI, CURSOR_AGENT) or CI. Use --output json to force
                                       json
  --env <env>                          prod or staging. Mandatory for writes
  --dry-run                            print the request without sending it
  --yes                                accept the confirmation prompt of a risky change
  --reason <text>                      why you run this command (sent in the User-Agent)
  --rate <n>                           requests per second, lower than the default
  --i-asked-backend                    allow a rate above the hard cap
  --out <file>                         write the JSON output to a file, or - for stdout
  --app <app_id>                       application public id (required)
  --date-range <a,b>                   Two-element [start_date, end_date] window of ISO8601 dates
                                       (YYYY-MM-DD); both ends inclusive (the end date's events are
                                       counted). Every time-series tool in this namespace needs it.
                                       REST form: date_range[]=2026-10-01&date_range[]=2026-10-25.
                                       [array of string, required] comma separated or repeated
  --periodicity <value>                Bucket granularity. Defaults to MONTH. DAY suits ranges up to
                                       ~60 days, WEEK up to ~6 months, MONTH beyond. Each row's
                                       `period` is the bucket's start date. [enum:
                                       DAY|WEEK|MONTH|YEAR]
  --countries <a,b>                    Filter by store country ISO codes. [array of string] comma
                                       separated or repeated
  --platform-names <a,b>               Filter by platform name. [array of enum:
                                       AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or
                                       repeated
  --audiences <a,b>                    Filter by audience public_id. [array of string] comma
                                       separated or repeated
  --campaigns <a,b>                    Filter by campaign public_id. [array of string] comma
                                       separated or repeated
  --placements <a,b>                   Filter by placement public_id. [array of string] comma
                                       separated or repeated
  --screens <a,b>                      Filter by screen (paywall) public_id. [array of string] comma
                                       separated or repeated
  --ab-test-variants <a,b>             Filter by A/B test variant public_id. [array of string] comma
                                       separated or repeated
  --offer-types <a,b>                  Filter by offer type. [array of enum:
                                       NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE]
                                       comma separated or repeated
  --primary-metric-group-by <value>    Split the paywall views / unique viewers (primary metric) by
                                       one dimension. Without it, a single, ungrouped series. Values
                                       beyond the 10 largest groups are collapsed into one "Other"
                                       row. platform = store platform (ios, android, …); screen =
                                       paywall screen the subscription was purchased from; placement
                                       = placement the paywall was shown at; audience = audience the
                                       user matched; ab_test_variant = A/B test variant; country =
                                       store country (ISO code). [enum:
                                       platform|screen|placement|audience|ab_test_variant|country]
  --secondary-metric-group-by <value>  Split the purchases / conversions (secondary metric) by one
                                       dimension. Without it, a single, ungrouped series. Values
                                       beyond the 10 largest groups are collapsed into one "Other"
                                       row. platform = store platform (ios, android, …); screen =
                                       paywall screen the subscription was purchased from; placement
                                       = placement the paywall was shown at; audience = audience the
                                       user matched; plan = subscription plan; ab_test_variant = A/B
                                       test variant; country = store country (ISO code). [enum:
                                       platform|screen|placement|audience|plan|ab_test_variant|country]
  --fields <a,b>                       Field selection for token economy: an explicit list of field
                                       names to include in the response, or ["*"] for every field.
                                       Omit for this endpoint's own default field set. [array of
                                       string] comma separated or repeated
  -h, --help                           display help for command

Paywall conversion: paywall views and the purchases they led to, from 2024-01-01 onwards.

Returns one object with five keys:

- `primary_metric_by_period`: `[{period, group_by, group_by_public_id, group_by_name, presentation_views_count, unique_viewers_count}]`. Views and distinct viewers per period, split by `primary_metric_group_by`.
- `secondary_metric_by_period`: `[{period, group_by, group_by_public_id, group_by_name, purchase_tapped_count, conversions_to_offer_count, conversions_to_regular_count, total_conversions_count, conversions_to_offer_ratio, conversions_to_regular_ratio, total_conversions_ratio, click_through_rate_purchase_tapped_ratio}]`. Counts split by `secondary_metric_group_by`. Each ratio divides the group's count by the unique viewers of the whole period, not of the group.
- `primary_metric_table` and `secondary_metric_table`: the same counts totalled over the whole range per dimension value, with `*_by_presentation_views_ratio` and `*_by_unique_viewers_ratio`.
- `kpi`: `[{presentation_views_count, unique_viewers_count, paywalls_viewed_per_user_average, conversions_to_offer_ratio, conversions_to_regular_ratio, total_conversions_ratio}]` for the whole range.

Definitions:

- `conversions_to_offer`: free-trial, intro-offer and promotional-offer starts.
- `conversions_to_regular`: those offers converting to paid, plus direct full-price purchases.
- `total_conversions`: offer starts plus direct purchases.

Units and constraints:

- Units: counts, and ratios of a count to a viewer count. A viewer can start several subscriptions, so a ratio can exceed 1. A ratio is not a percentage.
- `date_range` is mandatory here.
- Recommended periodicity: WEEK or MONTH.
- Single application only.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/conversion

Example:
  purchasely dashboard conversion --app app_xxx --date-range <date-range>
```

### `purchasely dashboard events`

```text
Usage: purchasely dashboard events [options]

Server-side event counts by period

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (optional: omit for the saved or first app)
  --date-range <a,b>        Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                            both ends inclusive (the end date's events are counted). REST form:
                            date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                            required] comma separated or repeated
  --periodicity <value>     Bucket granularity: DAY, WEEK, MONTH or YEAR (default MONTH). [enum:
                            DAY|WEEK|MONTH|YEAR]
  --countries <a,b>         Filter by store country ISO codes (or "Unknown"). [array of string]
                            comma separated or repeated
  --platform-names <a,b>    Filter by platform name. [array of enum:
                            AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>      Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                            P1Y). [array of string] comma separated or repeated
  --plans <a,b>             Filter by subscription plan public_id. [array of string] comma separated
                            or repeated
  --audiences <a,b>         Filter by audience public_id. [array of string] comma separated or
                            repeated
  --campaigns <a,b>         Filter by campaign public_id. [array of string] comma separated or
                            repeated
  --placements <a,b>        Filter by placement public_id. [array of string] comma separated or
                            repeated
  --screens <a,b>           Filter by screen (paywall) public_id. [array of string] comma separated
                            or repeated
  --ab-test-variants <a,b>  Filter by A/B test variant public_id. [array of string] comma separated
                            or repeated
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

Server-side events recorded by Purchasely, counted per period and per event type: the raw layer under every other chart, with the webhook event names.

- Returns `{data: {"<period>": {period, Activate: n, SubscriptionStarted: n, SubscriptionRenewed: n, TransactionProcessed: n, ...}}}`: one object per period, one key per event type that occurred, names in CamelCase (`SUBSCRIPTION_STARTED` → `SubscriptionStarted`). Every event type is returned, there is no event selection.
- Definition: one count per backend event, dated on the day Purchasely created it. No deduplication and no lifecycle logic: a renewal counts one `SubscriptionRenewed`, one `TransactionProcessed` and one `Activate` the same day. `Activate` / `Deactivate` are entitlement events (access granted or removed) and fire on every receipt; the others are lifecycle events.
- Counted: production events, one-time purchase events included, every listed event type included (`RetentionMessageRequested`, `InstallmentPaid`, `RenewalDisabled`, `SubscriptionDeferred`, ...). Not counted: sandbox, SDK events, future-dated events, and the events of subscriptions received through Family Sharing (family members' subscriptions; the purchaser's own is counted), so `FamilySharedRevoked` is 0 here.
- Unit: count of events. A flow: summable across periods, not comparable to subscription counts (the activation and paid-movement counts dedup per subscription and apply rules).
- Filters applied: platform_names, plans, period_types, countries (store country), audiences, placements, screens, campaigns, ab_test_variants. The table has no offer type, promotional offer or family-sharing column, so those filters are not offered. Omitting `application_id` blends every app you can access.
- Not covered here: activations, movements, retention, revenue, each in its own chart. This chart audits volumes (billing retries, grace periods, refunds, pauses) and reconciles with webhooks.
- Store specifics: pause events are Google Play only; `InstallmentPaid` / `InstallmentRefunded` are App Store monthly-commitment plans only.
- How it is computed and the edge cases: https://docs.purchasely.com/docs/subscription-events
- Recommended periodicity: DAY for ranges up to ~60 days, WEEK up to ~6 months, MONTH beyond.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/events  (with --app)
  GET /management/v1/dashboard/events  (without --app)

Example:
  purchasely dashboard events --app app_xxx --date-range <date-range>
```

### `purchasely dashboard flow-paths`

```text
Usage: purchasely dashboard flow-paths [options]

Flow paths funnel

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (required)
  --date-range <a,b>          Two-element [start_date, end_date] window of ISO8601 dates
                              (YYYY-MM-DD); both ends inclusive (the end date's events are counted).
                              REST form: date_range[]=2026-10-01&date_range[]=2026-10-25. [array of
                              string, required] comma separated or repeated
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --flow-id <value>           Restrict to a single Flow, by public_id. [string, required]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

Flow-paths funnel for a single application.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/flow_paths

Example:
  purchasely dashboard flow-paths --app app_xxx --date-range <date-range> --flow-id <flow-id>
```

### `purchasely dashboard funnel`

```text
Usage: purchasely dashboard funnel [options]

Subscription funnel by start cohort

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (optional: omit for the saved or first app)
  --date-range <a,b>          Two-element [start_date, end_date] window of ISO8601 dates
                              (YYYY-MM-DD); both ends inclusive (the end date's events are counted).
                              REST form: date_range[]=2026-10-01&date_range[]=2026-10-25. [array of
                              string, required] comma separated or repeated
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --dimension <value>         Group funnel steps by this dimension: country = store country (ISO
                              code); placement = placement the paywall was shown at; plan =
                              subscription plan; platform = store platform (ios, android, …); screen
                              = paywall screen. One result group per dimension value. [enum:
                              country|placement|plan|platform|screen, required]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

Subscription funnel for the subscriptions that **started** in the date range, grouped by one `dimension` (platform, country, plan, placement, screen). Distinct subscriptions per step; the console draws it as a Sankey diagram with a table.

- Returns `{data: [{name, results: {subscription_started_count, trial_started_count, trial_converted_count, trial_not_converted_count, first_renewals_count, subscription_terminated_count}}]}`: one entry per dimension value. No periods: one funnel for the whole range.
- Cohort: subscriptions whose original purchase date falls in `date_range` (both ends inclusive). Their later events count whatever their date, so a recent cohort shows few conversions and renewals yet, and a past cohort keeps moving.
- Steps: `subscription_started_count` = started (or reactivated) directly at full price, without offer. `trial_started_count` = started with an offer of any kind: free trial, intro offer, promo code, promotional offer (the console labels it "Trial started"). `trial_converted_count` / `trial_not_converted_count` = those offers converted to paid, or ended without converting (the rest are still running). `first_renewals_count` = subscriptions with at least one renewal following a full-price period, converted offers included. `subscription_terminated_count` = full-price direct starts that ended without ever renewing; a converted offer that churns later is not counted here.
- Reactivations: a lapsed subscriber who comes back on the same subscription counts as a start in the cohort of the original purchase date, not of the comeback.
- Not counted: sandbox, subscriptions received through Family Sharing (the purchaser's own is counted), one-time purchases. Data exists since 2024 (the start date varies per app); older cohorts are partial.
- Dimension values: `screen`, `placement` and `plan` are the ones attached to the subscription at purchase ("Unknown" when none); `country` = store country ("Unknown" = blank); `platform` in upper case (IOS, ANDROID, ...).
- Filters applied: platform_names, plans, period_types (through the plan distributions), countries (store country). Declared but NOT applied: screens, placements, audiences, campaigns, ab_test_variants, offer_types, family_sharing, promotional_offers. Omitting `application_id` blends every app you can access.
- Use other charts for paywall conversion, activation counts, and raw event volumes.
- How it is computed and the edge cases: https://docs.purchasely.com/docs/funnel

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/funnel  (with --app)
  GET /management/v1/dashboard/funnel  (without --app)

Example:
  purchasely dashboard funnel --app app_xxx --date-range <date-range> --dimension <dimension>
```

### `purchasely dashboard header-live`

```text
Usage: purchasely dashboard header-live [options]

Live subscription and user status

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (optional: omit for the saved or first app)
  --date-range <a,b>          Two-element [start_date, end_date] (ISO8601) window. [array of string,
                              required] comma separated or repeated
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --category <value>          Restrict to one header card (perf optimization); omit to receive all
                              cards. active_subscriptions_statuses = active subscriptions split by
                              status; active_subscribers = live users (the most expensive card);
                              inactive_subscriptions_causes = inactive subscriptions split by cause.
                              [enum:
                              active_subscriptions_statuses|active_subscribers|inactive_subscriptions_causes]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

Live header cards (active-subscriptions statuses, live users, inactive-subscriptions causes) for an application, or across every application you can access.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/header_live  (with --app)
  GET /management/v1/dashboard/header_live  (without --app)

Example:
  purchasely dashboard header-live --app app_xxx --date-range <date-range>
```

### `purchasely dashboard header-today`

```text
Usage: purchasely dashboard header-today [options]

Today's key figures

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (optional: omit for the saved or first app)
  --date-range <a,b>          Two-element [start_date, end_date] window of ISO8601 dates
                              (YYYY-MM-DD); both ends inclusive (the end date's events are counted).
                              REST form: date_range[]=2026-10-01&date_range[]=2026-10-25. [array of
                              string, required] comma separated or repeated
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

Today's header card for an application, or across every application you can access.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/header_today  (with --app)
  GET /management/v1/dashboard/header_today  (without --app)

Example:
  purchasely dashboard header-today --app app_xxx --date-range <date-range>
```

### `purchasely dashboard mau-reports`

```text
Usage: purchasely dashboard mau-reports [options]

Monthly active users

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --date-range <a,b>  Optional two-element [start_date, end_date] window of ISO8601 dates
                      (YYYY-MM-DD); both ends inclusive. Defaults to the last 12 months. Data starts
                      on 2025-06-01. REST form: date_range[]=2026-10-01&date_range[]=2026-10-25.
                      [array of string] comma separated or repeated
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  -h, --help          display help for command

Monthly active users: app starts and distinct users who started the app, per calendar month, over the rolling 12 months ending today, or over `date_range` when you give one.

- Monthly only: takes no `periodicity` or other filter.
- `date_range` is optional and starts no earlier than 2025-06-01, the first day with data. Without it, the window is the last 12 months.
- For one application, returns `{data: {app_starts: [{period: "YYYY-MM", value}], unique_users: [{period, value}]}}`.
- Without `application_id`, returns `{data: {applications: [{mobile_application_id, mobile_application_name, client_name, chart_data: {app_starts, unique_users}}]}}`, with one entry per application you can access. Values are not summed across applications.
- Unit: count of app starts, or of unique users, per month.
- `unique_users` is a per-month distinct count: a sum across months counts a user once per month.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/mau_reports  (with --app)
  GET /management/v1/dashboard_v2/mau_reports  (without --app)

Example:
  purchasely dashboard mau-reports --app app_xxx
```

### `purchasely dashboard mrr-evolution-live`

```text
Usage: purchasely dashboard mrr-evolution-live [options]

MRR evolution

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (optional: omit for the saved or first app)
  --date-range <a,b>          Two-element [start_date, end_date] window of ISO8601 dates
                              (YYYY-MM-DD); both ends inclusive (the end date's events are counted).
                              REST form: date_range[]=2026-10-01&date_range[]=2026-10-25. [array of
                              string, required] comma separated or repeated
  --periodicity <value>       Bucket granularity: DAY, WEEK, MONTH or YEAR (default MONTH). [enum:
                              DAY|WEEK|MONTH|YEAR]
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

MRR: monthly recurring revenue as a snapshot on each date, in the app's dashboard currency.

- Returns `{data: {mrr: {values: {by_day: [...], by_month: [...]}, variations: []}}}`. `by_day`: one `{period, value}` per period boundary of `date_range` (the first day of each month in MONTH periodicity, each Monday in WEEK). `by_month`: four snapshots tagged in `date_kinds`: `selected_date` (the range end date, capped at today) and `one_month_before`, `three_months_before`, `six_months_before`, taken from the calendar boundary of the last period, not from the end date. `variations` is empty: `by_month` carries the snapshots to compare.
- Definition: on a date, the sum over every paid subscription transaction whose service period covers that date of its amount divided by the days of that period, times 30, converted at that date's rate, rounded. A weekly plan at 7 counts 30; a yearly plan at 100 counts about 8.2; a free trial counts 0; a paid intro offer counts its real price over its real period. Based on transaction amounts and service dates, not on entitlement: a pause or a billing retry changes nothing until the paid period ends.
- Refunds: the refund is spread over the service period it refunds, so MRR is restated back to that period's start; it does not drop on the refund date.
- Unit: amount in the app's dashboard currency. A stock, not a flow: a sum or an average of points has no meaning; each point is the value on one date. A month-end figure is `selected_date` with a `date_range` ending on the last day of the month, or the last point with `periodicity=DAY`.
- Filters applied: platform_names, countries (store country), plans, period_types, screens, placements, audiences, ab_test_variants, offer_types. There is no campaign filter: an MRR per campaign has no meaning here. Omitting `application_id` blends every app the caller can access, converted in one dashboard currency.
- Not covered here: cash revenue by day, the paying base, entries into and exits from the paid base.
- How it is computed and the edge cases: https://docs.purchasely.com/docs/mrr
- Recommended periodicity: MONTH for trends, DAY for a precise date.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/mrr_evolution_live  (with --app)
  GET /management/v1/dashboard/mrr_evolution_live  (without --app)

Example:
  purchasely dashboard mrr-evolution-live --app app_xxx --date-range <date-range>
```

### `purchasely dashboard one-time-purchases-revenues`

```text
Usage: purchasely dashboard one-time-purchases-revenues [options]

One-time purchase revenue by period

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (optional: omit for the saved or first app)
  --date-range <a,b>          Two-element [start_date, end_date] window of ISO8601 dates
                              (YYYY-MM-DD); both ends inclusive (the end date's events are counted).
                              REST form: date_range[]=2026-10-01&date_range[]=2026-10-25. [array of
                              string, required] comma separated or repeated
  --periodicity <value>       Bucket granularity: DAY, WEEK, MONTH or YEAR (default MONTH). [enum:
                              DAY|WEEK|MONTH|YEAR]
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

One-time purchase revenue: gross money paid by users for consumables and non-consumables, tax included, before store commission, in the app's dashboard currency. Slow, and scheduled to be rebuilt on the faster analytics stack.

- Returns `{data: {revenue: {values: [{period, apple, google, ...}]}, revenue_by_country: {values: [{period, <country name>: amount, ...}]}, revenue_by_plan: {values: [{period, <plan name>: amount, ...}]}}}`. Three views of the same total; amounts in the dashboard currency, with up to two decimals.
- Cash on the day of the purchase; an App Store refund is a negative amount on the day Apple processed it. A Google Play voided purchase creates no negative amount today.
- Converted from USD at the exchange rate of the day before the transaction. Estimated when the store gives no price.
- Filters applied: platform_names, plans, countries (store country). Declared but not meaningful or not applied here: period_types, offer_types, screens, placements, audiences, campaigns, ab_test_variants, family_sharing.
- Not this tool: subscription revenue (`subscriptions_revenues`), purchase counts and refund rate (`one_time_purchases_stats`).
- Omitting `application_id` blends every app you can access, in the currency of the oldest one.
- How it is computed and the edge cases: https://docs.purchasely.com/docs/revenue

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/one_time_purchases_revenues  (with --app)
  GET /management/v1/dashboard/one_time_purchases_revenues  (without --app)

Example:
  purchasely dashboard one-time-purchases-revenues --app app_xxx --date-range <date-range>
```

### `purchasely dashboard one-time-purchases-stats`

```text
Usage: purchasely dashboard one-time-purchases-stats [options]

One-time purchase counts and refunds

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (optional: omit for the saved or first app)
  --date-range <a,b>          Two-element [start_date, end_date] window of ISO8601 dates
                              (YYYY-MM-DD); both ends inclusive (the end date's events are counted).
                              REST form: date_range[]=2026-10-01&date_range[]=2026-10-25. [array of
                              string, required] comma separated or repeated
  --periodicity <value>       Bucket granularity: DAY, WEEK, MONTH or YEAR (default MONTH). [enum:
                              DAY|WEEK|MONTH|YEAR]
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --product-types <a,b>       Filter by product type (CONSUMABLE or NON_CONSUMABLE). [array of enum:
                              CONSUMABLE|NON_CONSUMABLE|NON_RENEWING_SUBSCRIPTION|RENEWING_SUBSCRIPTION]
                              comma separated or repeated
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

One-time purchases (consumables, non-consumables) made in each period, by store and by plan, and the share since refunded. Slow, and scheduled to be rebuilt together with subscription refunds.

- Returns `{data: {otp_by_store: {values: [{period, apple, google, ...}]}, otp_by_plan: {values: [{period, <plan name>: count, ...}]}, otp_refunds: {values: [{period, percent}]}}}`. Counts of purchases, dated at the purchase.
- `otp_refunds.percent`: among the purchases made in the period, the share now in the REFUNDED_REVOKED state (App Store refund or revoke, Huawei refund). A purchase counts once. Past periods rise when a refund arrives. Only the rate is returned, not the counts.
- Google Play is NOT covered by the refund rate: a voided purchase ends in the CANCELLED state, which this chart ignores on both sides of the ratio. Pending and cancelled purchases are never counted.
- Filters applied: platform_names, plans, countries (store country), product_types (CONSUMABLE, NON_CONSUMABLE). Declared but not read by this query: screens, placements, audiences, campaigns, ab_test_variants, offer_types, period_types, family_sharing (purchases received through Family Sharing always excluded; the purchaser's own is counted).
- Not this tool: one-time purchase revenue (`one_time_purchases_revenues`), subscription refunds (`subscriptions_stats`).
- Latency: prefer MONTH and ranges under a year. Omitting `application_id` blends every app you can access.
- How it is computed and the edge cases: https://docs.purchasely.com/docs/iap-refunds

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/one_time_purchases_stats  (with --app)
  GET /management/v1/dashboard/one_time_purchases_stats  (without --app)

Example:
  purchasely dashboard one-time-purchases-stats --app app_xxx --date-range <date-range>
```

### `purchasely dashboard paid-subscription-movements`

```text
Usage: purchasely dashboard paid-subscription-movements [options]

Paid subscription movements

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (required)
  --date-range <a,b>        Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                            both ends inclusive (the end date's events are counted). Every
                            time-series tool in this namespace needs it. REST form:
                            date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                            required] comma separated or repeated
  --periodicity <value>     Bucket granularity. Defaults to MONTH. DAY suits ranges up to ~60 days,
                            WEEK up to ~6 months, MONTH beyond. Each row's `period` is the bucket's
                            start date. [enum: DAY|WEEK|MONTH|YEAR]
  --countries <a,b>         Filter by store country ISO codes. [array of string] comma separated or
                            repeated
  --platform-names <a,b>    Filter by platform name. [array of enum:
                            AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --audiences <a,b>         Filter by audience public_id. [array of string] comma separated or
                            repeated
  --campaigns <a,b>         Filter by campaign public_id. [array of string] comma separated or
                            repeated
  --placements <a,b>        Filter by placement public_id. [array of string] comma separated or
                            repeated
  --screens <a,b>           Filter by screen (paywall) public_id. [array of string] comma separated
                            or repeated
  --ab-test-variants <a,b>  Filter by A/B test variant public_id. [array of string] comma separated
                            or repeated
  --offer-types <a,b>       Filter by offer type. [array of enum:
                            NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                            separated or repeated
  --plans <a,b>             Filter by subscription plan public_id. [array of string] comma separated
                            or repeated
  --period-types <a,b>      Filter by plan billing period, ISO 8601 (P1W, P1M, P3M, P1Y, ...).
                            [array of string] comma separated or repeated
  --group-by <value>        Split the movements by one dimension. Without it, a single, ungrouped
                            series. Values beyond the 10 largest groups are collapsed into one
                            "Other" row. platform = store platform (ios, android, …); screen =
                            paywall screen the subscription was purchased from; placement =
                            placement the paywall was shown at; audience = audience the user
                            matched; ab_test_variant = A/B test variant; plan = subscription plan;
                            country = store country (ISO code); offer_types = offer type (NONE,
                            FREE_TRIAL, INTRO_OFFER, PROMO_CODE, PROMOTIONAL_OFFER); payment_types =
                            payment type (FULL_PRICE, PAID_OFFER, FREE_OFFER); period_types = plan
                            billing period (P1W, P1M, P1Y, …); campaign = campaign; event_types =
                            movement type, entries: ACTIVATION, TRIAL_CONVERTED,
                            INTRO_OFFER_STARTED/CONVERTED, PROMO_CODE_STARTED/CONVERTED,
                            PROMOTIONAL_OFFER_STARTED/CONVERTED, REACTIVATION; exits:
                            VOLUNTARY_CHURN, INVOLUNTARY_CHURN, REFUND (each row then carries only
                            the count that applies). [enum:
                            platform|screen|placement|audience|ab_test_variant|plan|country|offer_types|payment_types|period_types|campaign|event_types]
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

Paid subscription movements: for each period, how many PAYING subscriptions (full price or paid offer) entered the paid base and how many left it.

- Returns an array of `{period, group_by, group_by_public_id, group_by_name, total_activations_count, total_churns_count, net_movement_count}` rows.
- `total_activations_count`: subscriptions that entered the paid base (direct purchases, paid offer starts, trial/intro/promo conversions, reactivations). Despite the name, this includes reactivations: it counts entries into the paid base, not subscription activations. A paid offer enters on the day it starts, not again when it converts to full price.
- `total_churns_count`: subscriptions that left it (voluntary churn incl. Google Play pause, involuntary/billing-failure churn, refunds).
- Not a movement: a paid-to-paid plan change, a grace period (access kept), a paid offer converting to full price. Entering billing retry is an exit and the recovery an entry, so a recovered payment failure shows as one churn and one entry; same for pause and resume.
- Entries are comparable across stores: a returning iOS customer is a REACTIVATION, a returning Android customer an ACTIVATION (Google does not link a purchase to an expired one), both counted here.
- `net_movement_count`: `total_activations_count - total_churns_count`.
- Unit: count of subscriptions. A flow: summable across periods.
- Restricted to the paid segment (no `segment` parameter). It is the paid counterpart of the subscription activation count.
- These movements do not reconcile exactly with the active subscription base: a close is not the previous close plus `net_movement_count`, because the two follow different rules. Movements count only classified store events and apply the paid filter to each event. ENTERED_BILLING_RETRY and GRACE_PERIOD_TERMINATED count as involuntary churn on their date, and a switch from paid to free without DEACTIVATE counts no churn.
- The exact base on a date is the active subscription base on that date, not a close minus movements.
- Recommended periodicity: MONTH.
- Single application only.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/paid_subscription_movements

Example:
  purchasely dashboard paid-subscription-movements --app app_xxx --date-range <date-range>
```

### `purchasely dashboard paid-subscription-retention`

```text
Usage: purchasely dashboard paid-subscription-retention [options]

Paid-subscription retention cohort matrix for a single application

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (required)
  --date-range <a,b>        Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                            both ends inclusive (the end date's events are counted). Every
                            time-series tool in this namespace needs it. REST form:
                            date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                            required] comma separated or repeated
  --periodicity <value>     Bucket granularity. Defaults to MONTH. DAY suits ranges up to ~60 days,
                            WEEK up to ~6 months, MONTH beyond. Each row's `period` is the bucket's
                            start date. [enum: DAY|WEEK|MONTH|YEAR]
  --countries <a,b>         Filter by store country ISO codes. [array of string] comma separated or
                            repeated
  --platform-names <a,b>    Filter by platform name. [array of enum:
                            AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --audiences <a,b>         Filter by audience public_id. [array of string] comma separated or
                            repeated
  --campaigns <a,b>         Filter by campaign public_id. [array of string] comma separated or
                            repeated
  --placements <a,b>        Filter by placement public_id. [array of string] comma separated or
                            repeated
  --screens <a,b>           Filter by screen (paywall) public_id. [array of string] comma separated
                            or repeated
  --ab-test-variants <a,b>  Filter by A/B test variant public_id. [array of string] comma separated
                            or repeated
  --offer-types <a,b>       Filter by offer type. [array of enum:
                            NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                            separated or repeated
  --plans <a,b>             Filter by subscription plan public_id. [array of string] comma separated
                            or repeated
  --period-types <a,b>      Filter by plan billing period, ISO 8601 (P1W, P1M, P3M, P1Y, ...).
                            [array of string] comma separated or repeated
  --segment <value>         Restrict to a payment segment. all = paid and free subscriptions
                            (default). In all, a free trial start is an entry, and a conversion to
                            paid continues that entry. paid = paid subscriptions only; a free trial
                            is not an entry. full_price = subscriptions that pay the regular price.
                            A subscription enters a cohort when its last payment starts to match the
                            segment. A payment that does not match ends the entry, counted as a
                            churn. A return is a new entry. [enum: all|paid|full_price]
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

Subscription retention: a cohort matrix. Subscriptions are grouped by the period in which they entered the selected segment, and each cohort is followed period after period to see how many are still in it, with the revenue each cohort has generated.

- Returns `{rows, totals, grand_total}`. `rows`: one per (`cohort_date`, `period_date`), with `period_name` ("MONTH 3"), `retained_count`, `retained_ratio` (a 0 to 1 fraction, not a percentage) and `is_partial` (the period is still running). `totals`: one per cohort, with `total_count`, `total_revenue_in_dashboard_currency` and `revenue_per_subscription_in_dashboard_currency`. `grand_total`: the "Total" row of the console, where each period's ratio is computed only over the cohorts old enough to have reached it (not an average of the rows).
- The segment is a payment state: a subscription is in it while its last payment matches it. `all` (default, console "All subscriptions"): full price, paid offers and free periods. A free trial enters at its start and its conversion to paid continues the same entry; an unpaid trial churns at its end. `paid`: full price and paid intro or promotional offers. A free trial enters at its first payment (a trial started on January 28 that converts on February 4 joins the February cohort) and an unpaid trial is in no cohort. `full_price`: full-price payments only; a paid intro offer started in January that converts in April enters January under `paid` and April under `full_price`. There is no `free` or `discounted` segment.
- Cohort entry: the period in which the subscription starts to match the segment, after no payment or after a payment that does not match. Cohort exit, counted as churn: the first of a churn of the subscription (termination at expiry, cancellation during a grace period, Google Play pause, entering billing retry, grace period ended unpaid, refund, refund of the first payment after an offer) or a later payment that no longer matches the segment (under `paid`, a free period; under `full_price`, a paid offer or a free period). A return is a new entry: a reactivation, a billing retry recovery, an unpause, or a payment that matches the segment again. So one subscription can have several entries, and `total_count` counts entries, not unique subscribers.
- Retained in period N: the entry has not ended by the end of period N. An entry that ends during period N is not retained in period N, so period 0 can be below 1; a subscription that starts and churns in the same period is in that cohort and not retained in period 0. A grace period keeps the entry retained. A plan change is not a churn, but under `paid` or `full_price` it ends the entry, or starts one, when it changes the payment type.
- Cohorts are the entries inside `date_range`, from the start of its first period; the retention periods run until today (100 at most). Events before the first cohort period are not read: a subscription that already matched the segment before it is in no cohort until it returns after an exit, so this is not the active base.
- Revenue: the transactions of the cohort's entries from their entry until their exit (the payment that ends an entry counts in that entry) or today, refunds deducted, including transactions after the `date_range` end date, converted to the app's dashboard currency (app settings) at the rate of the cohort date. `revenue_per_subscription` divides it by the cohort size.
- Unit: counts of subscriptions and 0 to 1 ratios; revenue in the app's dashboard currency. Cohorts do not add up across periods, and totals do not reconcile across periodicities: monthly cohorts hide churn-and-recovery pairs that weekly cohorts show twice.
- Not covered here: the active base per period, entries and exits per period, the conversion of trials and intro offers (no v2 tool yet).
- How each number is computed and the edge cases (subscriptions already active before the range, same-period churn, reactivations across weekly cohorts, currency conversion): https://docs.purchasely.com/docs/subscription-retention
- Recommended periodicity: MONTH, matched to the plans' billing period with `period_types`. Filters apply to the latest state of each subscription's lifecycle, not to its state at entry. Single application only.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/paid_subscription_retention

Example:
  purchasely dashboard paid-subscription-retention --app app_xxx --date-range <date-range>
```

### `purchasely dashboard paywall-latency`

```text
Usage: purchasely dashboard paywall-latency [options]

Paywall latency

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (optional: omit for the saved or first app)
  --period <value>   Lookback window in days, clamped to [7, 90] (default 30). [string]
  --countries <a,b>  Filter by store country ISO codes. [array of string] comma separated or
                     repeated
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Paywall-serving latency percentiles (p50/p95/p99) for an application, or aggregated across every application you can access.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/paywall_latency  (with --app)
  GET /management/v1/dashboard_v2/paywall_latency  (without --app)

Example:
  purchasely dashboard paywall-latency --app app_xxx
```

### `purchasely dashboard pick`

```text
Usage: purchasely dashboard pick [options]

Interactive menu: choose an app, then a dashboard, and run it for the last 30 days

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (skips the app menu)
  -h, --help         display help for command
```

### `purchasely dashboard sdk-evolution`

```text
Usage: purchasely dashboard sdk-evolution [options]

SDK version adoption over time

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (required)
  --date-range <a,b>        Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                            both ends inclusive (the end date's events are counted). Every
                            time-series tool in this namespace needs it. REST form:
                            date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                            required] comma separated or repeated
  --periodicity <value>     Bucket granularity. Defaults to MONTH. DAY suits ranges up to ~60 days,
                            WEEK up to ~6 months, MONTH beyond. Each row's `period` is the bucket's
                            start date. [enum: DAY|WEEK|MONTH|YEAR]
  --countries <a,b>         Filter by store country ISO codes. [array of string] comma separated or
                            repeated
  --platform-names <a,b>    Filter by platform name. [array of enum:
                            AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --audiences <a,b>         Filter by audience public_id. [array of string] comma separated or
                            repeated
  --campaigns <a,b>         Filter by campaign public_id. [array of string] comma separated or
                            repeated
  --placements <a,b>        Filter by placement public_id. [array of string] comma separated or
                            repeated
  --screens <a,b>           Filter by screen (paywall) public_id. [array of string] comma separated
                            or repeated
  --ab-test-variants <a,b>  Filter by A/B test variant public_id. [array of string] comma separated
                            or repeated
  --offer-types <a,b>       Filter by offer type. [array of enum:
                            NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                            separated or repeated
  --group-by <value>        Split the series by one dimension. Without it, a single, ungrouped
                            series. With sdk_version, a version gets its own series when it reaches
                            3% of app starts in at least one period. The newest version gets its own
                            series. At most 8 versions get their own series. The other versions are
                            summed into one "Other" series. sdk_running_mode is not collapsed.
                            sdk_version = SDK version; sdk_running_mode = SDK running mode. [enum:
                            sdk_version|sdk_running_mode]
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

SDK-version adoption series over time for a single application.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/sdk_evolution

Example:
  purchasely dashboard sdk-evolution --app app_xxx --date-range <date-range>
```

### `purchasely dashboard sdk-versions`

```text
Usage: purchasely dashboard sdk-versions [options]

SDK versions in use

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (required)
  --date-range <a,b>        Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                            both ends inclusive (the end date's events are counted). Every
                            time-series tool in this namespace needs it. REST form:
                            date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string] comma
                            separated or repeated
  --countries <a,b>         Filter by store country ISO codes. [array of string] comma separated or
                            repeated
  --platform-names <a,b>    Filter by platform name. [array of enum:
                            AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --audiences <a,b>         Filter by audience public_id. [array of string] comma separated or
                            repeated
  --campaigns <a,b>         Filter by campaign public_id. [array of string] comma separated or
                            repeated
  --placements <a,b>        Filter by placement public_id. [array of string] comma separated or
                            repeated
  --screens <a,b>           Filter by screen (paywall) public_id. [array of string] comma separated
                            or repeated
  --ab-test-variants <a,b>  Filter by A/B test variant public_id. [array of string] comma separated
                            or repeated
  --offer-types <a,b>       Filter by offer type. [array of enum:
                            NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                            separated or repeated
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

Current SDK-version breakdown for a single application.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/sdk_versions

Example:
  purchasely dashboard sdk-versions --app app_xxx
```

### `purchasely dashboard subscription-activations`

```text
Usage: purchasely dashboard subscription-activations [options]

Subscription activations

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (required)
  --date-range <a,b>        Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                            both ends inclusive (the end date's events are counted). Every
                            time-series tool in this namespace needs it. REST form:
                            date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                            required] comma separated or repeated
  --periodicity <value>     Bucket granularity. Defaults to MONTH. DAY suits ranges up to ~60 days,
                            WEEK up to ~6 months, MONTH beyond. Each row's `period` is the bucket's
                            start date. [enum: DAY|WEEK|MONTH|YEAR]
  --countries <a,b>         Filter by store country ISO codes. [array of string] comma separated or
                            repeated
  --platform-names <a,b>    Filter by platform name. [array of enum:
                            AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --audiences <a,b>         Filter by audience public_id. [array of string] comma separated or
                            repeated
  --campaigns <a,b>         Filter by campaign public_id. [array of string] comma separated or
                            repeated
  --placements <a,b>        Filter by placement public_id. [array of string] comma separated or
                            repeated
  --screens <a,b>           Filter by screen (paywall) public_id. [array of string] comma separated
                            or repeated
  --ab-test-variants <a,b>  Filter by A/B test variant public_id. [array of string] comma separated
                            or repeated
  --offer-types <a,b>       Filter by offer type. [array of enum:
                            NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                            separated or repeated
  --plans <a,b>             Filter by subscription plan public_id. [array of string] comma separated
                            or repeated
  --period-types <a,b>      Filter by plan billing period, ISO 8601 (P1W, P1M, P3M, P1Y, ...).
                            [array of string] comma separated or repeated
  --group-by <value>        Split the series by one dimension. Without it, a single, ungrouped
                            series. Values beyond the 10 largest groups are collapsed into one
                            "Other" row. platform = store platform (ios, android, …); screen =
                            paywall screen the subscription was purchased from; placement =
                            placement the paywall was shown at; audience = audience the user
                            matched; ab_test_variant = A/B test variant; plan = subscription plan;
                            country = store country (ISO code); offer_types = offer type (NONE,
                            FREE_TRIAL, INTRO_OFFER, PROMO_CODE, PROMOTIONAL_OFFER); payment_types =
                            payment type (FULL_PRICE, PAID_OFFER, FREE_OFFER); period_types = plan
                            billing period (P1W, P1M, P1Y, …); campaign = campaign; event_types =
                            activation event (SUBSCRIPTION_STARTED, TRIAL_STARTED, TRIAL_CONVERTED,
                            INTRO_OFFER_STARTED/CONVERTED, PROMO_CODE_STARTED/CONVERTED,
                            PROMOTIONAL_OFFER_STARTED/CONVERTED). [enum:
                            platform|screen|placement|audience|ab_test_variant|plan|country|offer_types|payment_types|period_types|campaign|event_types]
  --segment <value>         Restrict to a revenue segment. all = every subscription (default); paid
                            = paying, at full price or on a paid (discounted) offer; full_price =
                            paying the regular price; discounted = paying a reduced
                            introductory/promotional price; free = on a free trial or free offer.
                            [enum: all|paid|full_price|discounted|free]
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

Subscription activations: how many subscriptions started in each period.

- Returns an array of `{period, group_by, group_by_public_id, group_by_name, total_activations_count}` rows, one per period (and per `group_by` value when set).
- Each subscription counts once, on its first activation event inside the chosen segment: direct purchase, free-trial/intro/promo start, or trial/intro/promo conversion to paid.
- For `segment=paid`, only the first PAYING activation counts.
- Reactivations, billing-retry recoveries and unpauses are not counted, but they take part in choosing a subscription's earliest event and can hide a later start. Family-shared subscriptions are excluded.
- Store asymmetry: on iOS a customer who resubscribes in the same subscription group continues the same subscription (a reactivation, not an activation); on Android a purchase after full expiry is a new subscription (Google does not link it to the old one), so a returning Android customer IS an activation, usually at full price. iOS and Android activations are not comparable one to one; entries into the paid base are comparable across stores.
- Filter order: `platform_names`, `countries` and `segment` apply before the earliest event is chosen; `plans`, `period_types`, `screens`, `placements`, `audiences`, `campaigns`, `ab_test_variants` and `offer_types` apply after and can only remove activations. `offer_types` is the offer of the earliest event (FREE_TRIAL returns subscriptions that started with a trial).
- Unit: count of subscriptions, not people. Dated on the day Purchasely recorded the event, not the store purchase date. A flow: summable across periods.
- Recommended periodicity: MONTH, or WEEK for ranges under ~6 months.
- Single application only.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/subscription_activations

Example:
  purchasely dashboard subscription-activations --app app_xxx --date-range <date-range>
```

### `purchasely dashboard subscription-evolution`

```text
Usage: purchasely dashboard subscription-evolution [options]

Active subscription base

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (required)
  --date-range <a,b>        Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                            both ends inclusive (the end date's events are counted). Every
                            time-series tool in this namespace needs it. REST form:
                            date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                            required] comma separated or repeated
  --periodicity <value>     Bucket granularity. Defaults to MONTH. DAY suits ranges up to ~60 days,
                            WEEK up to ~6 months, MONTH beyond. Each row's `period` is the bucket's
                            start date. [enum: DAY|WEEK|MONTH|YEAR]
  --countries <a,b>         Filter by store country ISO codes. [array of string] comma separated or
                            repeated
  --platform-names <a,b>    Filter by platform name. [array of enum:
                            AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --audiences <a,b>         Filter by audience public_id. [array of string] comma separated or
                            repeated
  --campaigns <a,b>         Filter by campaign public_id. [array of string] comma separated or
                            repeated
  --placements <a,b>        Filter by placement public_id. [array of string] comma separated or
                            repeated
  --screens <a,b>           Filter by screen (paywall) public_id. [array of string] comma separated
                            or repeated
  --ab-test-variants <a,b>  Filter by A/B test variant public_id. [array of string] comma separated
                            or repeated
  --offer-types <a,b>       Filter by offer type. [array of enum:
                            NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                            separated or repeated
  --plans <a,b>             Filter by subscription plan public_id. [array of string] comma separated
                            or repeated
  --period-types <a,b>      Filter by plan billing period, ISO 8601 (P1W, P1M, P3M, P1Y, ...).
                            [array of string] comma separated or repeated
  --group-by <value>        Split the active base by one dimension. Without it, a single, ungrouped
                            series. Values beyond the 10 largest groups are collapsed into one
                            "Other" row. platform = store platform (ios, android, …); screen =
                            paywall screen the subscription was purchased from; placement =
                            placement the paywall was shown at; audience = audience the user
                            matched; ab_test_variant = A/B test variant; plan = subscription plan;
                            country = store country (ISO code); offer_types = offer type (NONE,
                            FREE_TRIAL, INTRO_OFFER, PROMO_CODE, PROMOTIONAL_OFFER); payment_types =
                            payment type (FULL_PRICE, PAID_OFFER, FREE_OFFER); period_types = plan
                            billing period (P1W, P1M, P1Y, …); subscription_status = subscription
                            status (AUTO_RENEWING, AUTO_RENEWING_CANCELED, IN_GRACE_PERIOD);
                            campaign = campaign. [enum:
                            platform|screen|placement|audience|ab_test_variant|plan|country|offer_types|payment_types|period_types|subscription_status|campaign]
  --segment <value>         Restrict to a revenue segment. all = every subscription (default); paid
                            = paying, at full price or on a paid (discounted) offer; full_price =
                            paying the regular price; discounted = paying a reduced
                            introductory/promotional price; free = on a free trial or free offer.
                            [enum: all|paid|full_price|discounted|free]
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

Active subscription base per period.

- Returns an array of `{period, group_by, group_by_public_id, group_by_name, count}` rows, one per period (and per `group_by` value when set).
- `count`: the number of subscriptions active at the close of the period. The last row is the number active at the end of `date_range` (end date included), so a range ending mid-period reads the base on that date.
- Auto-renewing, cancelled-but-not-expired and grace-period subscriptions all count as active. Not active: billing retry (on hold), paused, expired, revoked, refunded. Family-shared subscriptions and transfers are excluded.
- The console's "Subscription Status" chart is this tool with `group_by=subscription_status` (AUTO_RENEWING, AUTO_RENEWING_CANCELED, IN_GRACE_PERIOD); there is no separate status tool.
- `segment` reads the price at which the subscription's current segment opened: a free trial moves from `free` to `paid` on the day it converts, so a drop of the free base is usually conversions, not churn.
- Unit: count of active subscriptions. A stock, not a flow: a sum across periods has no meaning. The last period is the current base.
- The paid subscription movements do not reconcile exactly with this base: a close is not the previous close plus `net_movement_count`, because the two follow different rules. This base counts every ACTIVATE and DEACTIVATE, keeps a grace-period subscription active until its DEACTIVATE, and ends a paid segment when the offer changes from paid to free.
- The exact base on a date is the last row of a `date_range` that ends on that date, or a `periodicity=DAY` row, not a close plus movements.
- Recommended periodicity: MONTH (WEEK for a close look at the last few months).
- Single application only.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/subscription_evolution

Example:
  purchasely dashboard subscription-evolution --app app_xxx --date-range <date-range>
```

### `purchasely dashboard subscription-reactivations`

```text
Usage: purchasely dashboard subscription-reactivations [options]

Subscription reactivations

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (required)
  --date-range <a,b>        Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                            both ends inclusive (the end date's events are counted). Every
                            time-series tool in this namespace needs it. REST form:
                            date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                            required] comma separated or repeated
  --periodicity <value>     Bucket granularity. Defaults to MONTH. DAY suits ranges up to ~60 days,
                            WEEK up to ~6 months, MONTH beyond. Each row's `period` is the bucket's
                            start date. [enum: DAY|WEEK|MONTH|YEAR]
  --countries <a,b>         Filter by store country ISO codes. [array of string] comma separated or
                            repeated
  --platform-names <a,b>    Filter by platform name. [array of enum:
                            AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --audiences <a,b>         Filter by audience public_id. [array of string] comma separated or
                            repeated
  --campaigns <a,b>         Filter by campaign public_id. [array of string] comma separated or
                            repeated
  --placements <a,b>        Filter by placement public_id. [array of string] comma separated or
                            repeated
  --screens <a,b>           Filter by screen (paywall) public_id. [array of string] comma separated
                            or repeated
  --ab-test-variants <a,b>  Filter by A/B test variant public_id. [array of string] comma separated
                            or repeated
  --offer-types <a,b>       Filter by offer type. [array of enum:
                            NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                            separated or repeated
  --plans <a,b>             Filter by subscription plan public_id. [array of string] comma separated
                            or repeated
  --period-types <a,b>      Filter by plan billing period, ISO 8601 (P1W, P1M, P3M, P1Y, ...).
                            [array of string] comma separated or repeated
  --group-by <value>        Split the series by one dimension. Without it, a single, ungrouped
                            series. Values beyond the 10 largest groups are collapsed into one
                            "Other" row. platform = store platform (ios, android, …); screen =
                            paywall screen the subscription was purchased from; placement =
                            placement the paywall was shown at; audience = audience the user
                            matched; ab_test_variant = A/B test variant; plan = subscription plan;
                            country = store country (ISO code); offer_types = offer type (NONE,
                            FREE_TRIAL, INTRO_OFFER, PROMO_CODE, PROMOTIONAL_OFFER); payment_types =
                            payment type (FULL_PRICE, PAID_OFFER, FREE_OFFER); period_types = plan
                            billing period (P1W, P1M, P1Y, …); campaign = campaign; event_types =
                            reactivation cause (SUBSCRIPTION_REACTIVATED,
                            SUBSCRIPTION_RECOVERED_FROM_BILLING_RETRY, SUBSCRIPTION_UNPAUSED), or
                            the offer conversion it revealed (TRIAL_CONVERTED,
                            INTRO_OFFER_CONVERTED, PROMO_CODE_CONVERTED,
                            PROMOTIONAL_OFFER_CONVERTED). [enum:
                            platform|screen|placement|audience|ab_test_variant|plan|country|offer_types|payment_types|period_types|campaign|event_types]
  --segment <value>         Restrict to a revenue segment. all = every subscription (default); paid
                            = paying, at full price or on a paid (discounted) offer; full_price =
                            paying the regular price; discounted = paying a reduced
                            introductory/promotional price; free = on a free trial or free offer.
                            [enum: all|paid|full_price|discounted|free]
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  -h, --help                display help for command

Subscription reactivations: how many subscriptions known to Purchasely regained access in each period after having lost it.

- Returns an array of `{period, group_by, group_by_public_id, group_by_name, total_reactivations_count}` rows, one per period (and per `group_by` value when set).
- Counted, for the SAME store subscription: a re-subscription after expiry or cancellation (iOS: any product of the same subscription group, identified by Apple's original transaction id; Android: the same purchase token, or a token Google linked to it, which only happens before the previous subscription expired), a recovery after a billing retry, a resume after a Google Play pause.
- Not counted: a grace-period recovery (access was not lost), a refund reversal, a plan change, and any return with a NEW store subscription. On Android a purchase after full expiry gets a new, unlinked token: it is a subscription activation, even when the customer is known. Android reactivations are therefore structurally low and are not a win-back measure; most Android SUBSCRIPTION_REACTIVATED events are renewals confirmed by Google just after Purchasely terminated the subscription at its expiry time.
- `group_by=event_types`: SUBSCRIPTION_REACTIVATED (re-subscription), SUBSCRIPTION_RECOVERED_FROM_BILLING_RETRY, SUBSCRIPTION_UNPAUSED. When the offer changed at the reactivation (a trial converting during a billing retry recovery), the row is labelled TRIAL_CONVERTED, INTRO_OFFER_CONVERTED, PROMO_CODE_CONVERTED or PROMOTIONAL_OFFER_CONVERTED instead. It separates voluntary returns from billing recoveries.
- `segment` is the price the subscription came back at: `free` (a free win-back offer; the stores rarely grant a second free trial), `discounted` (paid offer), `full_price`, `paid`.
- One count per subscription per day. Family-shared subscriptions and transfers are excluded.
- Unit: count of subscriptions. A flow: summable across periods. A reactivation is not an activation; a reactivation at a paid price is also an entry into the paid base. To compare stores, add activations and reactivations.
- Recommended periodicity: MONTH; DAY to read the days after a win-back campaign.
- How it is computed and the edge cases: https://docs.purchasely.com/docs/subscription-reactivations
- Single application only.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard_v2/subscription_reactivations

Example:
  purchasely dashboard subscription-reactivations --app app_xxx --date-range <date-range>
```

### `purchasely dashboard subscriptions-revenues`

```text
Usage: purchasely dashboard subscriptions-revenues [options]

Subscription revenue by period

Options:
  --output <format>       json or table. Default: table in a terminal, json when piped, with --out,
                          or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                          or CI. Use --output json to force json
  --env <env>             prod or staging. Mandatory for writes
  --dry-run               print the request without sending it
  --yes                   accept the confirmation prompt of a risky change
  --reason <text>         why you run this command (sent in the User-Agent)
  --rate <n>              requests per second, lower than the default
  --i-asked-backend       allow a rate above the hard cap
  --out <file>            write the JSON output to a file, or - for stdout
  --app <app_id>          application public id (optional: omit for the saved or first app)
  --date-range <a,b>      Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                          both ends inclusive (the end date's events are counted). REST form:
                          date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                          required] comma separated or repeated
  --periodicity <value>   Bucket granularity: DAY, WEEK, MONTH or YEAR (default MONTH). [enum:
                          DAY|WEEK|MONTH|YEAR]
  --countries <a,b>       Filter by store country ISO codes (or "Unknown"). [array of string] comma
                          separated or repeated
  --platform-names <a,b>  Filter by platform name. [array of enum:
                          AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>    Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                          P1Y). [array of string] comma separated or repeated
  --plans <a,b>           Filter by subscription plan public_id. [array of string] comma separated
                          or repeated
  --family-sharing <a,b>  Filter by family-sharing flag ("true"/"false" strings). [array of string]
                          comma separated or repeated
  --offer-types <a,b>     Filter by offer type. [array of enum:
                          NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma separated
                          or repeated
  --fields <a,b>          Field selection for token economy: an explicit list of field names to
                          include in the response, or ["*"] for every field. Omit for this
                          endpoint's own default field set. [array of string] comma separated or
                          repeated
  -h, --help              display help for command

Subscription revenue: gross money paid by users for subscriptions (purchases and renewals), tax included, before store commission, in the app's dashboard currency. Slow, and scheduled to be rebuilt on the faster analytics stack.

- Returns `{data: {revenue: {values: [{period, apple, google, stripe, ...}]}, revenue_by_country: {values: [{period, <country name>: amount, ...}]}, revenue_by_plan: {values: [{period, <plan name>: amount, ...}]}}}`. Three views of the same total; amounts in the dashboard currency, with up to two decimals.
- Cash on the day of the transaction: a yearly plan shows its full price on its purchase day; a refund is a negative amount on the day the store processed it. Not MRR (`mrr_evolution_live` spreads and normalises). Intro and promotional offers count at their real price; free trials count nothing.
- Converted from USD at the exchange rate of the day before the transaction. Estimated when the store gives no price (guessed from the plan pricing). Subscriptions received through Family Sharing (family members' subscriptions; the purchaser's own is counted) excluded unless `family_sharing` asks for them.
- Filters: platform_names, plans, period_types, countries (store country), offer_types, family_sharing. The revenue transactions do not record the screen, placement, audience, campaign, A/B test variant or promotional offer. This tool cannot filter by them.
- Not this tool: one-time purchase revenue (`one_time_purchases_revenues`), the recurring run rate (`mrr_evolution_live`), refund rates (`subscriptions_stats`).
- Latency: prefer MONTH and ranges under a year. Omitting `application_id` blends every app you can access, in the currency of the oldest one.
- How it is computed and the edge cases: https://docs.purchasely.com/docs/revenue

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/subscriptions_revenues  (with --app)
  GET /management/v1/dashboard/subscriptions_revenues  (without --app)

Example:
  purchasely dashboard subscriptions-revenues --app app_xxx --date-range <date-range>
```

### `purchasely dashboard subscriptions-stats`

```text
Usage: purchasely dashboard subscriptions-stats [options]

Subscription refunds by start cohort

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (optional: omit for the saved or first app)
  --date-range <a,b>          Two-element [start_date, end_date] window of ISO8601 dates
                              (YYYY-MM-DD); both ends inclusive (the end date's events are counted).
                              REST form: date_range[]=2026-10-01&date_range[]=2026-10-25. [array of
                              string, required] comma separated or repeated
  --periodicity <value>       Bucket granularity: DAY, WEEK or MONTH (default MONTH). YEAR is not
                              supported by this tool. [enum: DAY|WEEK|MONTH]
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --survey <value>            Filter by survey identifier. [string]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

Subscription refunds by start cohort. Slow, and scheduled to be rebuilt; some rules below will change then.

- Returns `{data: {new_churn: {values: [{period, new, churn, sum}], variations: []}, refund: {values: [{period, refund_count, subscription_count, percent}]}}}`. `active` (active subscribers per store) is only returned to the console.
- `refund`: for the subscriptions that STARTED in each period (cohort dated at the original purchase, never at the refund), `subscription_count` = subscriptions started, free trials included; `refund_count` = refund events (SUBSCRIPTION_REFUNDED_REVOKED) received so far on them, a subscription refunded twice counts twice; `percent` = refund_count / subscription_count × 100. Past periods rise when a refund arrives; recent periods read low.
- A refund is counted when the store revokes the subscription: Apple refund, Google revoke or voided purchase, Google expiry with a developer-initiated cancellation. Not counted: an Apple refund of a past instalment of a monthly-commitment plan, refund reversals, Amazon refunds.
- Filters applied: platform_names, plans, period_types, countries (store country), offer_types, family_sharing (subscriptions received through Family Sharing excluded by default; the purchaser's own is counted). Declared but NOT applied by the refund query: screens, placements, audiences, campaigns, ab_test_variants.
- Use subscription revenues for refund amounts and paid subscription movements for new subscriptions and churn.
- Latency: up to 80 s on large apps, times out on wide ranges. Use MONTH and ranges under a year. Omitting `application_id` blends every app you can access.
- How it is computed and the edge cases: https://docs.purchasely.com/docs/subscription-refunds

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/subscriptions_stats  (with --app)
  GET /management/v1/dashboard/subscriptions_stats  (without --app)

Example:
  purchasely dashboard subscriptions-stats --app app_xxx --date-range <date-range>
```

### `purchasely dashboard summary`

```text
Usage: purchasely dashboard summary [options]

Analytics dashboard of an app: MRR, subscriptions, viewers, conversions with trend charts

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps
                     use`, then the first app of the key
  --days <n>         number of days up to today, from 2 to 730 (default: "30")
  -h, --help         display help for command

Shows the MRR, the active subscriptions, the paywall unique viewers and the conversions of one app.
The default output is JSON. --output table draws one line per metric with a sparkline.
MRR is today's value, in the dashboard currency of the app. Active subscriptions is the current base.
Viewers and conversions are the total of the range.
It sends 3 requests (4 when --days is above 60).

Example:
  purchasely dashboard summary --app app_xxx --output table
  purchasely dashboard summary --app app_xxx --days 90 --output table
```

### `purchasely dashboard trials-live`

```text
Usage: purchasely dashboard trials-live [options]

Free trial and intro offer cohorts

Options:
  --output <format>       json or table. Default: table in a terminal, json when piped, with --out,
                          or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                          or CI. Use --output json to force json
  --env <env>             prod or staging. Mandatory for writes
  --dry-run               print the request without sending it
  --yes                   accept the confirmation prompt of a risky change
  --reason <text>         why you run this command (sent in the User-Agent)
  --rate <n>              requests per second, lower than the default
  --i-asked-backend       allow a rate above the hard cap
  --out <file>            write the JSON output to a file, or - for stdout
  --app <app_id>          application public id (optional: omit for the saved or first app)
  --date-range <a,b>      Two-element [start_date, end_date] window of ISO8601 dates (YYYY-MM-DD);
                          both ends inclusive (the end date's events are counted). REST form:
                          date_range[]=2026-10-01&date_range[]=2026-10-25. [array of string,
                          required] comma separated or repeated
  --periodicity <value>   Bucket granularity: DAY, WEEK, MONTH or YEAR (default MONTH). [enum:
                          DAY|WEEK|MONTH|YEAR]
  --countries <a,b>       Filter by store country ISO codes (or "Unknown"). [array of string] comma
                          separated or repeated
  --platform-names <a,b>  Filter by platform name. [array of enum:
                          AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>    Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                          P1Y). [array of string] comma separated or repeated
  --plans <a,b>           Filter by subscription plan public_id. [array of string] comma separated
                          or repeated
  --fields <a,b>          Field selection for token economy: an explicit list of field names to
                          include in the response, or ["*"] for every field. Omit for this
                          endpoint's own default field set. [array of string] comma separated or
                          repeated
  -h, --help              display help for command

Free trials and introductory offers by **start cohort**: for the subscriptions that started with a free trial, or with an intro offer, in each period, how many have converted to paid, how many ended without converting, and how many are still running, split by renewal status. The console page "Subscription Intro Offers" draws two stacked-column charts from it: "New free trials" and "New paid trials" (paid trial = intro offer).

- Available in the Purchasely console (including Ask your data). API keys and third-party MCP clients get a 403. It takes up to 70 s on large apps: prefer MONTH and ranges under a year.
- Returns `{data: {trials: {values}, intro_offers: {values}, trials_balance: {values}, intro_offers_balance: {values}}}`. `trials` and `intro_offers` are the cohorts: one row per period of subscription start with `*_converted`, `*_not_converted`, `*_ongoing_auto_renewing`, `*_ongoing_non_auto_renewing`, `*_ongoing_billing_retry`, `*_ongoing_grace_period`. The values drawn below the axis in the console are negative in the response (not converted, billing retry, grace period, ongoing non-renewing). Use their absolute value.
- Cohort rows read the subscription's **current** state: "ongoing auto-renewing" = offers started in the period, still running, renewal on; "ongoing non auto-renewing" = still running but renewal already turned off (they will not convert); billing retry and grace period = still running, payment failing. Converted and not converted are the offers that ended. Conversion rate in the console = converted / (converted + not converted + billing retry): `trials_converted / (trials_converted + |trials_not_converted| + |trials_ongoing_billing_retry|)`, and the same with the `intro_offers_*` fields.
- `*_ongoing_auto_renewing` and `*_ongoing_non_auto_renewing` are floored at 0 (absolute value). When TrialStarted or IntroOfferStarted events are missing, they show 0, not the real count.
- `trials_balance` and `intro_offers_balance` count events by **event date** (started, converted, not converted, and a running balance), not by cohort. The console no longer draws them.
- Scope: free trials (`TrialStarted/Converted/NotConverted` events) and intro offers (`IntroOffer*` events) only. Promo codes and promotional offers are not on this page: promotional offers have their own console endpoint, not exposed here.
- Not counted: sandbox, subscriptions received through Family Sharing (the purchaser's own is counted), one-time purchases. Counts are events, not distinct subscriptions. On iOS, a subscription that changed plan is attached to one record: filtering on a plan can miss it.
- Filters applied: platform_names, plans, period_types (through the plan distributions), countries (store country). Attribution filters (screens, placements, audiences, campaigns, ab_test_variants), offer_types, promotional_offers and family_sharing are not offered: the balances cannot apply them. Omitting `application_id` blends every app you can access.
- The events chart counts offer starts across all offer types. The funnel chart groups trial-to-paid conversion by dimension.
- Recommended periodicity: MONTH; a recent cohort reads mostly "ongoing" until its offers end.

Required scope: analytics.dashboards:view
Request:
  GET /management/v1/applications/{application_id}/dashboard/trials_live  (with --app)
  GET /management/v1/dashboard/trials_live  (without --app)

Example:
  purchasely dashboard trials-live --app app_xxx --date-range <date-range>
```

## demo

Try the CLI with no key: sample data of a fictional app, for a first test

### `purchasely demo`

```text
Usage: purchasely demo [options]

Try the CLI with no key: sample data of a fictional app, for a first test

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

Demo mode answers every read from the built-in sample data of one fictional app (app_demo).
It needs no key and sends no request. The data is not real. A write exits 10; --dry-run and --plan still work.
Each run prints demo=on in the stderr header line.

Example:
  export PURCHASELY_DEMO=1
  purchasely dashboard summary --app app_demo --output table
  unset PURCHASELY_DEMO
```

## distributions

Management API: distributions

### `purchasely distributions`

```text
Usage: purchasely distributions [options] [command]

Management API: distributions

Options:
  -h, --help        display help for command

Commands:
  list [options]    List store distributions
  create [options]  Create a store distribution
  get [options]     Get a store distribution
  update [options]  Update a store distribution
  delete [options]  Delete a store distribution
  help [command]    display help for command
```

### `purchasely distributions create`

```text
Usage: purchasely distributions create [options]

Create a store distribution

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --plan-id <value>  Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Add a store distribution (the store SKU / store_product_id) to a plan. Requires that store's platform configured on the app. For stripe, store_product_ids carries (an array of Stripe price IDs). store_product_id is frozen once a purchase has been made.

Required scope: setup.plans:edit
Request:
  POST /management/v1/applications/{application_id}/plans/{plan_id}/distributions

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  google_base_plan_backwards_compatible (boolean) play_store subscriptions only, true keeps Google Play Billing v4 backwards compatibility, false is v5-only. REQUIRED for a Play Store renewing subscription (a DB default of true would otherwise apply silently); the value is the user's choice, with no safe default. Ignored for one-time purchases; forced to false for non-renewing subs.
  google_base_plan_id (string) play_store subscriptions only, the Google Play base plan id (Billing v5): the part after ":" in a combined "<subscription_id>:<base_plan_id>" SKU. Absent when store_product_id already carries ":<base_plan_id>".
  is_swg (boolean) play_store only, mark this as a Subscribe with Google distribution.
  only_if_new (boolean) When true, refuse replacing any existing has-one store distribution or re-adding a linked Stripe price. New Stripe prices remain additive. A repeated import changes no existing distribution.
  store (string, required) Which store this SKU is for: app_store (iOS), play_store (Android), amazon, huawei, or stripe.
  store_product_id (string) The store SKU / product identifier for app_store/play_store/amazon/huawei. Frozen once a purchase has been made against it. For a play_store subscription the Google Play SKU is "<subscription_id>:<base_plan_id>" (":" separator). This field takes either the combined value, or the subscription_id alone with the base plan id in google_base_plan_id. A base plan id in both places is duplicated.
  store_product_ids (array of string) stripe only, the Stripe price IDs. A plan can have many stripe distributions; this field carries the full set (stripe is has_many, not one-per-plan).

Example:
  purchasely distributions create --app app_xxx --plan-id <plan-id> --data @body.json --env prod
```

### `purchasely distributions delete`

```text
Usage: purchasely distributions delete [options]

Delete a store distribution

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --plan-id <value>  Public ID of the resource. [string, required]
  --store <value>    Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Remove a store's distribution from a plan. For stripe this clears the plan's entire stripe set. A distribution that already has purchases cannot be removed.

Required scope: setup.plans:edit
Request:
  DELETE /management/v1/applications/{application_id}/plans/{plan_id}/distributions/{store}

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely distributions delete --app app_xxx --plan-id <plan-id> --store <store> --env prod
```

### `purchasely distributions get`

```text
Usage: purchasely distributions get [options]

Get a store distribution

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --plan-id <value>  Public ID of the resource. [string, required]
  --store <value>    Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a plan's distribution for one store (app_store/play_store/amazon/huawei/stripe). Stripe returns an array (a plan can have many stripe distributions).

Required scope: setup.plans:view
Request:
  GET /management/v1/applications/{application_id}/plans/{plan_id}/distributions/{store}

Example:
  purchasely distributions get --app app_xxx --plan-id <plan-id> --store <store>
```

### `purchasely distributions list`

```text
Usage: purchasely distributions list [options]

List store distributions

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --plan-id <value>  Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

List every store distribution (SKU) configured for a plan.

Required scope: setup.plans:view
Request:
  GET /management/v1/applications/{application_id}/plans/{plan_id}/distributions

Example:
  purchasely distributions list --app app_xxx --plan-id <plan-id>
```

### `purchasely distributions update`

```text
Usage: purchasely distributions update [options]

Update a store distribution

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --plan-id <value>  Public ID of the resource. [string, required]
  --store <value>    Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a store's distribution on a plan (its store_product_id and, for play_store, the Google Play base plan / SwG settings). For stripe, store_product_ids REPLACES the whole stripe set. store_product_id is frozen once a purchase has been made.

Required scope: setup.plans:edit
Request:
  PATCH /management/v1/applications/{application_id}/plans/{plan_id}/distributions/{store}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  google_base_plan_backwards_compatible (boolean) play_store subscriptions only, true keeps Google Play Billing v4 backwards compatibility, false is v5-only. REQUIRED for a Play Store renewing subscription (a DB default of true would otherwise apply silently); the value is the user's choice, with no safe default. Ignored for one-time purchases; forced to false for non-renewing subs.
  google_base_plan_id (string) play_store subscriptions only, the Google Play base plan id (Billing v5): the part after ":" in a combined "<subscription_id>:<base_plan_id>" SKU. Absent when store_product_id already carries ":<base_plan_id>".
  is_swg (boolean) play_store only, mark this as a Subscribe with Google distribution.
  store_product_id (string) The store SKU / product identifier for app_store/play_store/amazon/huawei. Frozen once a purchase has been made against it. For a play_store subscription the Google Play SKU is "<subscription_id>:<base_plan_id>" (":" separator). This field takes either the combined value, or the subscription_id alone with the base plan id in google_base_plan_id. A base plan id in both places is duplicated.
  store_product_ids (array of string) stripe only, the Stripe price IDs. REPLACES the plan's entire stripe distribution set: the full desired set; an existing price id absent from it is removed.

Example:
  purchasely distributions update --app app_xxx --plan-id <plan-id> --store <store> --data @body.json --env prod
```

## doctor

Check the install, the key, the network and the version

### `purchasely doctor`

```text
Usage: purchasely doctor [options]

Check the install, the key, the network and the version

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

Checks the install, the key, the network, the version and the AI plugin. It sends one read request.
It never prints the key. Exit 1 when a check fails. Send the output to support when you ask for help.

Examples:
  purchasely doctor
  purchasely doctor --output table
```

## flows

Management API: flows

### `purchasely flows`

```text
Usage: purchasely flows [options] [command]

Management API: flows

Options:
  -h, --help        display help for command

Commands:
  list [options]    List in-app flows
  create [options]  Create an in-app flow
  get [options]     Get an in-app flow
  update [options]  Update an in-app flow
  delete [options]  Delete an in-app flow
  help [command]    display help for command
```

### `purchasely flows create`

```text
Usage: purchasely flows create [options]

Create an in-app flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create an in-app flow: a graph of steps, each displaying a screen, that the SDK opens through the deeplink ply/flows/<vendor_id>. content equal to draft_content publishes it right away.

Required scope: experiences.flows:create
Request:
  POST /management/v1/applications/{application_id}/flows

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  app_flow (boolean) Defaults to true.
  content (object) Published content. The same value as draft_content publishes the flow on creation.
  default_presentation_store_public_id (string) Screen public id (pres_…) shown when a step cannot be resolved.
  draft_content (object) Draft content edited in the console before publishing.
  name (string, required) Display name shown in console.
  vendor_id (string, required) Stable machine identifier used by the SDK deeplink ply/flows/<vendor_id>; unique within the app.
  web_flow (boolean) Only false is accepted: web2app flows are not available on this API.

Example:
  purchasely flows create --app app_xxx --data @body.json --env prod
```

### `purchasely flows delete`

```text
Usage: purchasely flows delete [options]

Delete an in-app flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Delete an in-app flow. Refused while a draft or running A/B test uses it.

Required scope: experiences.flows:delete
Request:
  DELETE /management/v1/applications/{application_id}/flows/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely flows delete --app app_xxx --id <id> --env prod
```

### `purchasely flows get`

```text
Usage: purchasely flows get [options]

Get an in-app flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show an in-app flow with its published and draft content.

Required scope: experiences.flows:view
Request:
  GET /management/v1/applications/{application_id}/flows/{id}

Example:
  purchasely flows get --app app_xxx --id <id>
```

### `purchasely flows list`

```text
Usage: purchasely flows list [options]

List in-app flows

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (required)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List the in-app flows of an application, newest first. Web2app flows are not listed here.

Required scope: experiences.flows:view
Request:
  GET /management/v1/applications/{application_id}/flows

Example:
  purchasely flows list --app app_xxx
```

### `purchasely flows update`

```text
Usage: purchasely flows update [options]

Update an in-app flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update an in-app flow (partial: omitted fields are left untouched). Sending content publishes it; draft_content only changes the draft edited in the console.

Required scope: experiences.flows:edit
Request:
  PATCH /management/v1/applications/{application_id}/flows/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  app_flow (boolean) Defaults to true.
  content (object) Published content. The same value as draft_content publishes the draft.
  default_presentation_store_public_id (string) Screen public id (pres_…) shown when a step cannot be resolved.
  draft_content (object) Draft content edited in the console before publishing.
  name (string) Display name shown in console.
  vendor_id (string) Stable machine identifier used by the SDK deeplink ply/flows/<vendor_id>; unique within the app.
  web_flow (boolean) Only false is accepted: web2app flows are not available on this API.

Example:
  purchasely flows update --app app_xxx --id <id> --data @body.json --env prod
```

## fonts

Management API: fonts

### `purchasely fonts`

```text
Usage: purchasely fonts [options] [command]

Management API: fonts

Options:
  -h, --help        display help for command

Commands:
  list [options]    List custom fonts
  create [options]  Create a custom font
  get [options]     Get a custom font
  update [options]  Update a custom font
  help [command]    display help for command
```

### `purchasely fonts create`

```text
Usage: purchasely fonts create [options]

Create a custom font

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a custom font on an application.

Required scope: setup.fonts:create
Request:
  POST /management/v1/applications/{application_id}/fonts

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  android_name (string) Android-specific font family name.
  ios_name (string) iOS-specific PostScript font name.
  name (string, required) Font family display name (unique within the app).
  url (string) URL the custom font file is hosted at.

Example:
  purchasely fonts create --app app_xxx --data @body.json --env prod
```

### `purchasely fonts get`

```text
Usage: purchasely fonts get [options]

Get a custom font

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a single custom font for an application.

Required scope: setup.fonts:view
Request:
  GET /management/v1/applications/{application_id}/fonts/{id}

Example:
  purchasely fonts get --app app_xxx --id <id>
```

### `purchasely fonts list`

```text
Usage: purchasely fonts list [options]

List custom fonts

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --search <value>    Case-insensitive search on the font's name. [string]
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List custom fonts for an application.

Required scope: setup.fonts:view
Request:
  GET /management/v1/applications/{application_id}/fonts  (with --app)
  GET /management/v1/fonts  (without --app)

Example:
  purchasely fonts list --app app_xxx
```

### `purchasely fonts update`

```text
Usage: purchasely fonts update [options]

Update a custom font

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a custom font on an application.

Required scope: setup.fonts:edit
Request:
  PATCH /management/v1/applications/{application_id}/fonts/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  android_name (string) Android-specific font family name.
  ios_name (string) iOS-specific PostScript font name.
  name (string) Font family display name (unique within the app).
  url (string) URL the custom font file is hosted at.

Example:
  purchasely fonts update --app app_xxx --id <id> --data @body.json --env prod
```

## games

Play a game in the terminal

### `purchasely games`

```text
Usage: purchasely games [options] [game]

Play a game in the terminal

Arguments:
  game        The name of the game. Without a name, a menu shows the games

Options:
  -h, --help  display help for command

Games: 2048, invaders, minesweeper, pong, snake, tetris.
Keys: arrows or WASD move, space acts, q, Esc or Ctrl-C quits.
It needs an interactive Unix terminal (macOS or Linux). It uses no key and sends no request.
Example:
  purchasely games snake
```

## google-catalog

Management API: google-catalog

### `purchasely google-catalog`

```text
Usage: purchasely google-catalog [options] [command]

Management API: google-catalog

Options:
  -h, --help                   display help for command

Commands:
  offers [options]             List Google Play offers
  one-time-products [options]  List Google Play one-time products
  subscriptions [options]      List Google Play subscriptions
  help [command]               display help for command
```

### `purchasely google-catalog offers`

```text
Usage: purchasely google-catalog offers [options]

List Google Play offers

Options:
  --output <format>       json or table. Default: table in a terminal, json when piped, with --out,
                          or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                          or CI. Use --output json to force json
  --env <env>             prod or staging. Mandatory for writes
  --dry-run               print the request without sending it
  --yes                   accept the confirmation prompt of a risky change
  --reason <text>         why you run this command (sent in the User-Agent)
  --rate <n>              requests per second, lower than the default
  --i-asked-backend       allow a rate above the hard cap
  --out <file>            write the JSON output to a file, or - for stdout
  --app <app_id>          application public id (required)
  --cursor <value>        Opaque next_cursor from the previous page; valid with the same other
                          arguments. [string]
  --limit <value>         Maximum items per Google page (1, 200, default 20). meta.next_cursor names
                          the next page while meta.has_more is true. [integer]
  --regions <a,b>         Two-letter region codes (e.g. ["US", "FR"]) whose full regional entries
                          are returned. Without it, each regional list is replaced by
                          regional_prices_summary (region_count and reference_prices for US, FR, GB,
                          DE, JP). ["ALL"] returns every region (very large). A next_cursor is valid
                          with the same value. [array of string] comma separated or repeated
  --product-id <value>    Google subscription product_id, as in the app's Google Play subscription
                          catalog. [string, required]
  --base-plan-id <value>  Google base_plan_id within that subscription. [string, required]
  -h, --help              display help for command

List Google Play offers for one subscription base plan, including phases, eligibility and regional configuration. product_id and base_plan_id come from the app's Google Play subscription catalog. Does not create offers or modify the store.

Required scope: setup.google_catalog:view
Request:
  GET /management/v1/applications/{application_id}/google_catalog/offers

Example:
  purchasely google-catalog offers --app app_xxx --product-id <product-id> --base-plan-id <base-plan-id>
```

### `purchasely google-catalog one-time-products`

```text
Usage: purchasely google-catalog one-time-products [options]

List Google Play one-time products

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --cursor <value>   Opaque next_cursor from the previous page; valid with the same other arguments.
                     [string]
  --limit <value>    Maximum items per Google page (1, 200, default 20). meta.next_cursor names the
                     next page while meta.has_more is true. [integer]
  --regions <a,b>    Two-letter region codes (e.g. ["US", "FR"]) whose full regional entries are
                     returned. Without it, each regional list is replaced by regional_prices_summary
                     (region_count and reference_prices for US, FR, GB, DE, JP). ["ALL"] returns
                     every region (very large). A next_cursor is valid with the same value. [array
                     of string] comma separated or repeated
  -h, --help         display help for command

List Google Play one-time products with localized listings and purchase options. Uses the configured Android package and service account. Google Play does not say whether a product is consumable, and a purchase option has no Purchasely distribution mapping.

Required scope: setup.google_catalog:view
Request:
  GET /management/v1/applications/{application_id}/google_catalog/one_time_products

Example:
  purchasely google-catalog one-time-products --app app_xxx
```

### `purchasely google-catalog subscriptions`

```text
Usage: purchasely google-catalog subscriptions [options]

List Google Play subscriptions

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --cursor <value>   Opaque next_cursor from the previous page; valid with the same other arguments.
                     [string]
  --limit <value>    Maximum items per Google page (1, 200, default 20). meta.next_cursor names the
                     next page while meta.has_more is true. [integer]
  --regions <a,b>    Two-letter region codes (e.g. ["US", "FR"]) whose full regional entries are
                     returned. Without it, each regional list is replaced by regional_prices_summary
                     (region_count and reference_prices for US, FR, GB, DE, JP). ["ALL"] returns
                     every region (very large). A next_cursor is valid with the same value. [array
                     of string] comma separated or repeated
  -h, --help         display help for command

List Google Play subscriptions with base plans, billing periods, state, a regional price summary (full prices per region with the regions argument) and renewal/prepaid/installment details. Uses the configured Android package and service account. store_product_id combines productId:basePlanId. Google provides no ranking level: the Purchasely level of a mapped plan is the user's choice. No plans or distributions are created.

Required scope: setup.google_catalog:view
Request:
  GET /management/v1/applications/{application_id}/google_catalog/subscriptions

Example:
  purchasely google-catalog subscriptions --app app_xxx
```

## one-time-purchases

Management API: one-time-purchases

### `purchasely one-time-purchases`

```text
Usage: purchasely one-time-purchases [options] [command]

Management API: one-time-purchases

Options:
  -h, --help      display help for command

Commands:
  list [options]  List one-time purchases
  get [options]   Get a one-time purchase
  help [command]  display help for command
```

### `purchasely one-time-purchases get`

```text
Usage: purchasely one-time-purchases get [options]

Get a one-time purchase

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a one-time purchase, including its webhook delivery history.

Required scope: customers.one_time_purchases:view
Request:
  GET /management/v1/applications/{application_id}/purchasely_one_time_purchases/{id}

Example:
  purchasely one-time-purchases get --app app_xxx --id <id>
```

### `purchasely one-time-purchases list`

```text
Usage: purchasely one-time-purchases list [options]

List one-time purchases

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id (optional: omit for the saved or first app)
  --countries <a,b>         Filter by store country ISO codes. [array of string] comma separated or
                            repeated
  --otp-plans <a,b>         Filter by (one-time-purchase) plan public_id. [array of string] comma
                            separated or repeated
  --purchase-state <a,b>    Filter by purchase state. [array of string] comma separated or repeated
  --transaction-id <value>  Filter by exact original_purchase_id (transaction id). [string]
  --fields <a,b>            Field selection for token economy: an explicit list of field names to
                            include in the response, or ["*"] for every field. Omit for this
                            endpoint's own default field set. [array of string] comma separated or
                            repeated
  --page <value>            Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>        Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help                display help for command

List one-time purchases for an application (or across every application you can access).

Required scope: customers.one_time_purchases:view
Request:
  GET /management/v1/applications/{application_id}/purchasely_one_time_purchases  (with --app)
  GET /management/v1/purchasely_one_time_purchases  (without --app)

Example:
  purchasely one-time-purchases list --app app_xxx
```

## open

Open a Console page of an app in the browser

### `purchasely open`

```text
Usage: purchasely open [options] <section> [id]

Open a Console page of an app in the browser

Arguments:
  section            products, placements, dashboard, pulse, ...
  id                 the id of one item, for a section with a detail page

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps
                     use`, then the first app of the key
  --print            print the address, open nothing
  -h, --help         display help for command

Sections: ab-tests, ai-library, audiences, audit-trails, campaigns, chat, custom-events, dashboards, events, experiments, external-integrations, flows, issues, one-time-purchases, placements, products-plans, quizzes, retention-messages, screens, segments, settings, subscriptions, user-attributes, users, webhooks.
Aliases: products (products-plans), dashboard (dashboards/overview), pulse (chat).
`open products prod_xxx` opens the page of one product.

Example:
  purchasely open placements --print
```

## placements

Management API: placements

### `purchasely placements`

```text
Usage: purchasely placements [options] [command]

Management API: placements

Options:
  -h, --help                     display help for command

Commands:
  list [options]                 List placements
  create [options]               Create a placement
  get [options]                  Get a placement
  update [options]               Update a placement
  delete [options]               Delete a placement
  audiences [options]            Replace a placement's audiences
  delete-audience [options]      Remove an audience from a placement
  duplicate [options]            Duplicate a placement's targeting
  make-default [options]         Set the default placement
  preview [options] <placement>  What the SDK gets for a placement: served, fallback or none, with
                                 the A/B test and campaign
  help [command]                 display help for command
```

### `purchasely placements audiences`

```text
Usage: purchasely placements audiences [options]

Replace a placement's audiences

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Replace the ordered audience-targeting list for a placement. A list without every currently-targeted audience (even unchanged) is outdated and rejected with VALIDATION_FAILED. An audience or presentable of another application is rejected.

Required scope: targeting.placements:edit
Request:
  PUT /management/v1/applications/{application_id}/placements/{id}/audiences

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  audiences (array of object, required) Ordered list of { id: <audience public_id>, priority: <integer>, presentable_id: <optional> }. Fully replaces the existing targeting list. A list without every currently-targeted audience (even unchanged) is rejected as stale; new entries may be added. Every audience/presentable belongs to this placement's mobile application, or the request is rejected.

Example:
  purchasely placements audiences --app app_xxx --id <id> --data @body.json --env prod
```

### `purchasely placements create`

```text
Usage: purchasely placements create [options]

Create a placement

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a placement on an application. The first placement created for an app automatically becomes its default.

Required scope: targeting.placements:create
Request:
  POST /management/v1/applications/{application_id}/placements

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate.
  default_presentable_id (string) Screen/flow (pres_.../flow_...) shown when no targeting audience matches.
  description (string) Free-text description of the placement.
  name (string, required) Display name shown in console.
  vendor_id (string, required) Stable machine identifier used in SDK calls.

Example:
  purchasely placements create --app app_xxx --data @body.json --env prod
```

### `purchasely placements delete`

```text
Usage: purchasely placements delete [options]

Delete a placement

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --only-if-unused         Safe cleanup: when true, any incoming reference refuses the deletion and
                           no association is removed. Defaults to false. [boolean]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Delete a placement. Requires confirm_token on retry if the placement is still associated with running campaigns/audiences. Blocked outright (non-overridable) if the placement has draft/running AB tests or is the app's default placement.

Required scope: targeting.placements:delete
Request:
  DELETE /management/v1/applications/{application_id}/placements/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely placements delete --app app_xxx --id <id> --env prod
```

### `purchasely placements delete-audience`

```text
Usage: purchasely placements delete-audience [options]

Remove an audience from a placement

Options:
  --output <format>      json or table. Default: table in a terminal, json when piped, with --out,
                         or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                         or CI. Use --output json to force json
  --env <env>            prod or staging. Mandatory for writes
  --dry-run              print the request without sending it
  --yes                  accept the confirmation prompt of a risky change
  --reason <text>        why you run this command (sent in the User-Agent)
  --rate <n>             requests per second, lower than the default
  --i-asked-backend      allow a rate above the hard cap
  --out <file>           write the JSON output to a file, or - for stdout
  --app <app_id>         application public id (required)
  --id <value>           Public ID of the resource. [string, required]
  --audience-id <value>  Public ID of the resource. [string, required]
  --fields <a,b>         Field selection for token economy: an explicit list of field names to
                         include in the response, or ["*"] for every field. Omit for this endpoint's
                         own default field set. [array of string] comma separated or repeated
  --plan <file>          record the write in this plan file, send nothing. A person reads it, then
                         runs `apply <file>`
  -h, --help             display help for command

Remove a single audience-targeting rule from a placement, by the audience's public_id.

Required scope: targeting.placements:edit
Request:
  DELETE /management/v1/applications/{application_id}/placements/{id}/audiences/{audience_id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely placements delete-audience --app app_xxx --id <id> --audience-id <audience-id> --env prod
```

### `purchasely placements duplicate`

```text
Usage: purchasely placements duplicate [options]

Duplicate a placement's targeting

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Duplicate a placement's audience-targeting configuration, either into a NEW placement (name + vendor_id) or by copying it onto an EXISTING placement (target_id). Exactly one of target_id or (name and vendor_id) is required.

Required scope: targeting.placements:create
Request:
  POST /management/v1/applications/{application_id}/placements/{id}/duplicate

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  name (string) Display name for the new placement. Required when target_id is omitted.
  target_id (string) Existing placement public_id to copy audiences onto. Mutually exclusive with name/vendor_id.
  vendor_id (string) Stable machine identifier for the new placement. Required when target_id is omitted.

Example:
  purchasely placements duplicate --app app_xxx --id <id> --data @body.json --env prod
```

### `purchasely placements get`

```text
Usage: purchasely placements get [options]

Get a placement

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a placement.

Required scope: targeting.placements:view
Request:
  GET /management/v1/applications/{application_id}/placements/{id}

Example:
  purchasely placements get --app app_xxx --id <id>
```

### `purchasely placements list`

```text
Usage: purchasely placements list [options]

List placements

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List placements for an application.

Required scope: targeting.placements:view
Request:
  GET /management/v1/applications/{application_id}/placements  (with --app)
  GET /management/v1/placements  (without --app)

Example:
  purchasely placements list --app app_xxx
```

### `purchasely placements make-default`

```text
Usage: purchasely placements make-default [options]

Set the default placement

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Set a placement as the application's default placement (shown when no other placement matches).

Required scope: targeting.placements:edit
Request:
  PUT /management/v1/applications/{application_id}/placements/{id}/make_default

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely placements make-default --app app_xxx --id <id> --env prod
```

### `purchasely placements preview`

```text
Usage: purchasely placements preview [options] <placement>

What the SDK gets for a placement: served, fallback or none, with the A/B test and campaign

Arguments:
  placement                 placement vendor id

Options:
  --output <format>         json or table. Default: table in a terminal, json when piped, with
                            --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                            CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>               prod or staging. Mandatory for writes
  --dry-run                 print the request without sending it
  --yes                     accept the confirmation prompt of a risky change
  --reason <text>           why you run this command (sent in the User-Agent)
  --rate <n>                requests per second, lower than the default
  --i-asked-backend         allow a rate above the hard cap
  --out <file>              write the JSON output to a file, or - for stdout
  --app <app_id>            application public id. Without it: PURCHASELY_APP, .purchasely.json,
                            `apps use`, then the first app of the key
  --platform <platform>     android or ios (default: "android")
  --user-anonymous-id <id>  the anonymous user of the call. Default: one fixed id derived from the
                            app id
  -h, --help                display help for command

Sends the call that the SDK sends, with the SDK key and the package id of the app, and a fixed test identity.
The screen JSON is never printed. result is served, fallback, client (the app draws its own paywall) or none. A/B tests bucket by identity: the
default identity gives the same variant on each run, which may differ from a real user.

Example:
  purchasely placements preview onboarding --platform ios
```

### `purchasely placements update`

```text
Usage: purchasely placements update [options]

Update a placement

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a placement (partial, omitted fields are left untouched, except category_tag_ids, which fully replaces the existing set when sent).

Required scope: targeting.placements:edit
Request:
  PATCH /management/v1/applications/{application_id}/placements/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  category_tag_ids (array of string) Category tag public IDs (cat_…) to associate. Fully replaces the existing set when sent.
  default_presentable_id (string) Screen/flow (pres_.../flow_...) shown when no targeting audience matches.
  description (string) Free-text description of the placement.
  name (string) Display name shown in console.
  vendor_id (string) Stable machine identifier used in SDK calls.

Example:
  purchasely placements update --app app_xxx --id <id> --data @body.json --env prod
```

## plans

Management API: plans

### `purchasely plans`

```text
Usage: purchasely plans [options] [command]

Management API: plans

Options:
  -h, --help               display help for command

Commands:
  plan-pricings [options]  List plan prices
  list [options]           List plans
  create [options]         Create a plan
  get [options]            Get a plan
  update [options]         Update a plan
  delete [options]         Delete a plan
  help [command]           display help for command
```

### `purchasely plans create`

```text
Usage: purchasely plans create [options]

Create a plan

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --data <json>            request body: JSON, @file.json or - for stdin
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Create a plan for a product. product_type/period_type/level define the plan and cannot be changed once it has purchases. Their values are the user's choice, with no safe default. Store distributions (SKUs) are managed separately, via the distributions endpoints.

Required scope: setup.plans:create
Request:
  POST /management/v1/applications/{application_id}/plans

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  commitment_billing_type (string) iOS App Store commitment billing mode for a subscription (optional). "up_front" = charged the full period at purchase ("1 Year Upfront", the default behavior). "monthly" = "Monthly with 12-Month Commitment", charged monthly with a 12-month commitment; requires a matching SKU in App Store Connect (SDK v6.0+, iOS 26.4+). Worth surfacing for yearly subscription plans; leave blank otherwise.
  confirm_token (string) Confirmation token from a prior confirmation_required response; required to actually create the plan.
  default_screen_id (string) Public ID of the screen (pres_…) that is this plan's default.
  internal_notes (string) Internal-only notes, not shown to end users.
  level (integer, required) Ranking level (integer) used to compare plans for upgrade/downgrade detection. The value is the user's choice, with no default.
  name (string, required) Display name shown in console.
  period_type (string) ISO-8601-ish billing period, e.g. P1M, P1Y. REQUIRED for subscription plans (RENEWING_SUBSCRIPTION / NON_RENEWING_SUBSCRIPTION); leave blank for CONSUMABLE / NON_CONSUMABLE. Effectively permanent once the plan has purchases; the value is the user's choice.
  product_id (string, required) Public ID of the product (prod_…) this plan belongs to.
  product_type (string, required) One of CONSUMABLE, NON_CONSUMABLE, NON_RENEWING_SUBSCRIPTION, RENEWING_SUBSCRIPTION. PERMANENT, cannot be changed once the plan has purchases. The value is the user's choice, with no safe default.
  promo_offers (array of object) Promo offers for this plan.
  vendor_id (string, required) Unique vendor identifier for this plan, scoped to the mobile application.

Confirmation flow: a risky change first returns the impact and a confirm_token (body).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely plans create --app app_xxx --data @body.json --env prod
```

### `purchasely plans delete`

```text
Usage: purchasely plans delete [options]

Delete a plan

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Permanently delete a plan. REST-only, requires confirmation.

Required scope: setup.plans:delete
Request:
  DELETE /management/v1/applications/{application_id}/plans/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely plans delete --app app_xxx --id <id> --env prod
```

### `purchasely plans get`

```text
Usage: purchasely plans get [options]

Get a plan

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a plan.

Required scope: setup.plans:view
Request:
  GET /management/v1/applications/{application_id}/plans/{id}

Example:
  purchasely plans get --app app_xxx --id <id>
```

### `purchasely plans list`

```text
Usage: purchasely plans list [options]

List plans

Options:
  --output <format>     json or table. Default: table in a terminal, json when piped, with --out, or
                        under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or
                        CI. Use --output json to force json
  --env <env>           prod or staging. Mandatory for writes
  --dry-run             print the request without sending it
  --yes                 accept the confirmation prompt of a risky change
  --reason <text>       why you run this command (sent in the User-Agent)
  --rate <n>            requests per second, lower than the default
  --i-asked-backend     allow a rate above the hard cap
  --out <file>          write the JSON output to a file, or - for stdout
  --app <app_id>        application public id (required)
  --product-id <value>  Public ID of the product whose plans to list. [string, required]
  --fields <a,b>        Field selection for token economy: an explicit list of field names to
                        include in the response, or ["*"] for every field. Omit for this endpoint's
                        own default field set. [array of string] comma separated or repeated
  -h, --help            display help for command

List every plan configured for a product.

Required scope: setup.plans:view
Request:
  GET /management/v1/applications/{application_id}/plans

Example:
  purchasely plans list --app app_xxx --product-id <product-id>
```

### `purchasely plans plan-pricings`

```text
Usage: purchasely plans plan-pricings [options]

List plan prices

Options:
  --output <format>     json or table. Default: table in a terminal, json when piped, with --out, or
                        under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or
                        CI. Use --output json to force json
  --env <env>           prod or staging. Mandatory for writes
  --dry-run             print the request without sending it
  --yes                 accept the confirmation prompt of a risky change
  --reason <text>       why you run this command (sent in the User-Agent)
  --rate <n>            requests per second, lower than the default
  --i-asked-backend     allow a rate above the hard cap
  --out <file>          write the JSON output to a file, or - for stdout
  --app <app_id>        application public id (required)
  --country <value>     ISO 3166 country code, with platform. [string]
  --platform <value>    Store, for example APPLE_APP_STORE or GOOGLE_PLAY_STORE, with country.
                        [string]
  --currency <value>    ISO 4217 currency code, instead of country and platform. [string]
  --product-id <value>  Public ID of a product: only the prices of its plans. [string]
  --fields <a,b>        Field selection for token economy: an explicit list of field names to
                        include in the response, or ["*"] for every field. Omit for this endpoint's
                        own default field set. [array of string] comma separated or repeated
  -h, --help            display help for command

The prices of the app's plans per country and platform: price, intro price and period, the plan and offer ids, and the Google base-plan id. Filter by country and platform, or by currency. The answer is `pending` with no row while the prices are being built (try again in a minute), `ready` otherwise, `stale: true` when they are over an hour old.

Required scope: setup.plans:view
Request:
  GET /management/v1/applications/{application_id}/plan_pricings

Example:
  purchasely plans plan-pricings --app app_xxx
```

### `purchasely plans update`

```text
Usage: purchasely plans update [options]

Update a plan

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a plan's attributes and/or promo offers. Store distributions (SKUs) are managed separately, via the distributions endpoints.

Required scope: setup.plans:edit
Request:
  PATCH /management/v1/applications/{application_id}/plans/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  commitment_billing_type (string) iOS App Store commitment billing mode for a subscription (optional). "up_front" = charged the full period at purchase ("1 Year Upfront", the default behavior). "monthly" = "Monthly with 12-Month Commitment", charged monthly with a 12-month commitment; requires a matching SKU in App Store Connect (SDK v6.0+, iOS 26.4+). Worth surfacing for yearly subscription plans; leave blank otherwise.
  default_screen_id (string) Public ID of the screen (pres_…) that is this plan's default.
  internal_notes (string) Internal-only notes, not shown to end users.
  level (integer) Ranking level used to compare plans (upgrade/downgrade detection).
  name (string) Display name shown in console.
  period_type (string) ISO-8601-ish duration, e.g. P1M, P1Y (required for subscriptions).
  product_type (string) One of CONSUMABLE, NON_CONSUMABLE, NON_RENEWING_SUBSCRIPTION, RENEWING_SUBSCRIPTION.
  promo_offers (array of object) Promo offers for this plan. Each item accepts id (public_id) + _destroy to edit/remove an existing one.
  vendor_id (string) Unique vendor identifier for this plan, scoped to the mobile application.

Example:
  purchasely plans update --app app_xxx --id <id> --data @body.json --env prod
```

## platforms

Management API: platforms

### `purchasely platforms`

```text
Usage: purchasely platforms [options] [command]

Management API: platforms

Options:
  -h, --help        display help for command

Commands:
  list [options]    List store platforms
  create [options]  Add a store platform
  get [options]     Get a store platform
  update [options]  Update a store platform
  help [command]    display help for command
```

### `purchasely platforms create`

```text
Usage: purchasely platforms create [options]

Add a store platform

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Configure a store platform (app_store/play_store/amazon/huawei) for an application. Provide the store's credentials as flat fields; they are write-only and never returned. Stripe is connected out-of-band and cannot be configured here.

Required scope: setup.platforms:edit
Request:
  POST /management/v1/applications/{application_id}/platforms

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  app_id (string) app_store only, the numeric Apple App Store ID (Apple's "Apple ID" for the app).
  app_package_id (string, required) Store package / bundle identifier (e.g. com.acme.app). Cannot be changed once a purchase has been made.
  app_scheme (string) Used to preview paywalls. EITHER a bare URL-scheme name WITHOUT "://" (e.g. "myapp", not "myapp://") OR a full http/https universal-link prefix (e.g. "https://acme.com/app"). A scheme written with a trailing "://" is rejected.
  app_store_connect_api_key_id (string) app_store only, the App Store Connect API Key ID (e.g. ABC123DEFG). Create the key in App Store Connect > Users and Access > Integrations > App Store Connect API. Used for Apple catalogue discovery (SKUs) and Retention Messaging. Distinct from the legacy In-App Purchase key (private_key_name / private_key_value). Write-only, never returned.
  app_store_connect_api_key_value (string) app_store only, the full contents of the App Store Connect API private key (.p8 file, including the BEGIN/END PRIVATE KEY lines), paired with app_store_connect_api_key_id and issuer_id. Used for Apple catalogue discovery (SKUs) and Retention Messaging. Distinct from the legacy In-App Purchase key (private_key_name / private_key_value). Write-only, never returned.
  client_id (string) huawei only, the Huawei AppGallery OAuth client id.
  issuer_id (string) app_store only, the App Store Connect API Issuer ID (a UUID). Find it in App Store Connect > Users and Access > Integrations > App Store Connect API, at the top of the Active keys list. Write-only, never returned. Setup: https://docs.purchasely.com/docs/app-store-configuration
  private_key_name (string) app_store only, legacy in-app-purchase private key name. Write-only.
  private_key_value (string) app_store only, legacy in-app-purchase private key value. Write-only.
  public_key (string) huawei only, the AppGallery public key. Write-only.
  shared_app_secret (string) app_store: App-Specific Shared Secret. play_store: the Google service-account JSON credentials (as a JSON string). amazon/huawei: the store shared secret. Write-only, never returned. Setup: https://docs.purchasely.com/docs/app-store-configuration (iOS), https://docs.purchasely.com/docs/play-store-configuration (Android).
  store (string, required) Which store to configure: app_store (iOS), play_store (Android), amazon, or huawei. Stripe is NOT configurable here (connected out-of-band via Stripe Connect).

Example:
  purchasely platforms create --app app_xxx --data @body.json --env prod
```

### `purchasely platforms get`

```text
Usage: purchasely platforms get [options]

Get a store platform

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --store <value>    Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show one store platform configured for an application.

Required scope: setup.platforms:view
Request:
  GET /management/v1/applications/{application_id}/platforms/{store}

Example:
  purchasely platforms get --app app_xxx --store <store>
```

### `purchasely platforms list`

```text
Usage: purchasely platforms list [options]

List store platforms

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (required)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List the store platforms (app_store/play_store/amazon/huawei) configured for an application.

Required scope: setup.platforms:view
Request:
  GET /management/v1/applications/{application_id}/platforms

Example:
  purchasely platforms list --app app_xxx
```

### `purchasely platforms update`

```text
Usage: purchasely platforms update [options]

Update a store platform

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --store <value>    Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a store platform's settings and/or credentials for an application. Credential fields are write-only and never returned.

Required scope: setup.platforms:edit
Request:
  PATCH /management/v1/applications/{application_id}/platforms/{store}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  app_id (string) app_store only, the numeric Apple App Store ID (Apple's "Apple ID" for the app).
  app_package_id (string) Store package / bundle identifier. Cannot be changed once a purchase has been made.
  app_scheme (string) Used to preview paywalls. EITHER a bare URL-scheme name WITHOUT "://" (e.g. "myapp", not "myapp://") OR a full http/https universal-link prefix (e.g. "https://acme.com/app"). A scheme written with a trailing "://" is rejected.
  app_store_connect_api_key_id (string) app_store only, the App Store Connect API Key ID (e.g. ABC123DEFG). Create the key in App Store Connect > Users and Access > Integrations > App Store Connect API. Used for Apple catalogue discovery (SKUs) and Retention Messaging. Distinct from the legacy In-App Purchase key (private_key_name / private_key_value). Write-only, never returned.
  app_store_connect_api_key_value (string) app_store only, the full contents of the App Store Connect API private key (.p8 file, including the BEGIN/END PRIVATE KEY lines), paired with app_store_connect_api_key_id and issuer_id. Used for Apple catalogue discovery (SKUs) and Retention Messaging. Distinct from the legacy In-App Purchase key (private_key_name / private_key_value). Write-only, never returned.
  client_id (string) huawei only, the Huawei AppGallery OAuth client id.
  issuer_id (string) app_store only, the App Store Connect API Issuer ID (a UUID). Find it in App Store Connect > Users and Access > Integrations > App Store Connect API, at the top of the Active keys list. Write-only, never returned. Setup: https://docs.purchasely.com/docs/app-store-configuration
  private_key_name (string) app_store only, legacy in-app-purchase private key name. Write-only.
  private_key_value (string) app_store only, legacy in-app-purchase private key value. Write-only.
  public_key (string) huawei only, the AppGallery public key. Write-only.
  shared_app_secret (string) app_store: App-Specific Shared Secret. play_store: the Google service-account JSON credentials (as a JSON string). amazon/huawei: the store shared secret. Write-only, never returned. Setup: https://docs.purchasely.com/docs/app-store-configuration (iOS), https://docs.purchasely.com/docs/play-store-configuration (Android).

Example:
  purchasely platforms update --app app_xxx --store <store> --data @body.json --env prod
```

## products

Management API: products

### `purchasely products`

```text
Usage: purchasely products [options] [command]

Management API: products

Options:
  -h, --help           display help for command

Commands:
  list [options]       List products
  create [options]     Create a product
  get [options]        Get a product
  update [options]     Update a product
  delete [options]     Delete a product
  show [options] <id>  A product with its plans and their prices in one country
  help [command]       display help for command
```

### `purchasely products create`

```text
Usage: purchasely products create [options]

Create a product

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a product for an application.

Required scope: setup.products:create
Request:
  POST /management/v1/applications/{application_id}/products

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  default_screen_id (string) Public ID of the screen (pres_…) that is this product's default.
  description (string) Free-text description of the product.
  icon_url (string) URL of the product's icon.
  name (string, required) Display name shown in console.
  vendor_id (string, required) Unique vendor identifier for this product, scoped to the mobile application.

Example:
  purchasely products create --app app_xxx --data @body.json --env prod
```

### `purchasely products delete`

```text
Usage: purchasely products delete [options]

Delete a product

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Permanently delete a product. REST-only, requires confirmation.

Required scope: setup.products:delete
Request:
  DELETE /management/v1/applications/{application_id}/products/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely products delete --app app_xxx --id <id> --env prod
```

### `purchasely products get`

```text
Usage: purchasely products get [options]

Get a product

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a product.

Required scope: setup.products:view
Request:
  GET /management/v1/applications/{application_id}/products/{id}

Example:
  purchasely products get --app app_xxx --id <id>
```

### `purchasely products list`

```text
Usage: purchasely products list [options]

List products

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List products for an application.

Required scope: setup.products:view
Request:
  GET /management/v1/applications/{application_id}/products  (with --app)
  GET /management/v1/products  (without --app)

Example:
  purchasely products list --app app_xxx
```

### `purchasely products show`

```text
Usage: purchasely products show [options] <id>

A product with its plans and their prices in one country

Arguments:
  id                 product public id

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps
                     use`, then the first app of the key
  --country <code>   ISO 3166 country code of the prices (default: "US")
  -h, --help         display help for command

Sends products get, plans list, then one plan_pricings read per store of the plans.
Each plan has prices: a list of rows, "unavailable" (the store has no price in this country), or
"pending" (the Backend builds the prices: retry in a few minutes). stores is the raw value of plans list.

Example:
  purchasely products show prod_xxx --country FR
```

### `purchasely products update`

```text
Usage: purchasely products update [options]

Update a product

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a product's name, description, icon, and/or default screen.

Required scope: setup.products:edit
Request:
  PATCH /management/v1/applications/{application_id}/products/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  default_screen_id (string) Public ID of the screen (pres_…) that is this product's default.
  description (string) Free-text description of the product.
  icon_url (string) URL of the product's icon.
  name (string) Display name shown in console.

Example:
  purchasely products update --app app_xxx --id <id> --data @body.json --env prod
```

## purge

Delete the cached client data

### `purchasely purge`

```text
Usage: purchasely purge [options]

Delete the cached client data

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

Deletes the cached outputs over 200 KB. Without --env it deletes the cache of every environment.
```

## reference

Print the full command reference of this version (Markdown, man, HTML or JSON)

### `purchasely reference`

```text
Usage: purchasely reference [options]

Print the full command reference of this version (Markdown, man, HTML or JSON)

Options:
  --format <format>  markdown (default), man, html or json (default: "markdown")
  -h, --help         display help for command

--format json prints the tree of commands, arguments and options as JSON, for agents. Hidden commands are left out.
```

## retention-images

Apple Retention Messaging: the images

### `purchasely retention-images`

```text
Usage: purchasely retention-images [options] [command]

Apple Retention Messaging: the images

Options:
  -h, --help               display help for command

Commands:
  list [options]           List the Apple retention images and their review status
  upload [options] <file>  Upload an image for Apple retention messages
  help [command]           display help for command
```

### `purchasely retention-images list`

```text
Usage: purchasely retention-images list [options]

List the Apple retention images and their review status

Options:
  --output <format>            json or table. Default: table in a terminal, json when piped, with
                               --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                               CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                  prod or staging. Mandatory for writes
  --dry-run                    print the request without sending it
  --yes                        accept the confirmation prompt of a risky change
  --reason <text>              why you run this command (sent in the User-Agent)
  --rate <n>                   requests per second, lower than the default
  --i-asked-backend            allow a rate above the hard cap
  --out <file>                 write the JSON output to a file, or - for stdout
  --app <app_id>               application public id. Without it: PURCHASELY_APP, .purchasely.json,
                               then `apps use`
  --environment <environment>  sandbox or production: the environment of Apple (default: both)
  --fields <a,b>               the fields to print, or * for all of them
  -h, --help                   display help for command

Needs the browser login (`purchasely auth login --browser`), not the Management API key.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.
--env is the Purchasely server. SANDBOX and PRODUCTION are the environments of Apple: both are on --env prod.

Example:
  purchasely retention-images list --app app_xxx --environment sandbox
```

### `purchasely retention-images upload`

```text
Usage: purchasely retention-images upload [options] <file>

Upload an image for Apple retention messages

Arguments:
  file                         a PNG, 10 MB at most

Options:
  --output <format>            json or table. Default: table in a terminal, json when piped, with
                               --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                               CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                  prod or staging. Mandatory for writes
  --dry-run                    print the request without sending it
  --yes                        accept the confirmation prompt of a risky change
  --reason <text>              why you run this command (sent in the User-Agent)
  --rate <n>                   requests per second, lower than the default
  --i-asked-backend            allow a rate above the hard cap
  --out <file>                 write the JSON output to a file, or - for stdout
  --app <app_id>               application public id. Without it: PURCHASELY_APP, .purchasely.json,
                               then `apps use`
  --environment <environment>  sandbox or production: the environment of Apple (required)
  --size <size>                bullet_point (an icon) or full_size (a banner) (required)
  --name <name>                the name of the image (default: the file name without .png)
  -h, --help                   display help for command

Needs the browser login (`purchasely auth login --browser`), not the Management API key.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.
--env is the Purchasely server. SANDBOX and PRODUCTION are the environments of Apple: both are on --env prod.

bullet_point: 1024 x 1024 px, no transparency. full_size: 3840 px wide, 160 to 2160 px high.
An image for production goes to Apple review at once. retention-messages copy finds the PRODUCTION image by
its name and size: give it the name of the SANDBOX image.
A write: it needs --env prod or --env staging.

Example:
  purchasely retention-images upload videos.png --environment production --size bullet_point --app app_xxx --env prod
```

## retention-messages

Apple Retention Messaging: the messages

### `purchasely retention-messages`

```text
Usage: purchasely retention-messages [options] [command]

Apple Retention Messaging: the messages

Options:
  -h, --help                    display help for command

Commands:
  list [options]                List the Apple retention messages
  copy [options] <messages...>  Copy Apple retention messages from SANDBOX to PRODUCTION
  delete [options] <message>    Delete an Apple retention message, in Purchasely and at Apple
  help [command]                display help for command
```

### `purchasely retention-messages copy`

```text
Usage: purchasely retention-messages copy [options] <messages...>

Copy Apple retention messages from SANDBOX to PRODUCTION

Arguments:
  messages           ids or vendor ids of SANDBOX messages

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps
                     use`
  --with-defaults    also make each copy the default message of the same products, while they have
                     none. Needs images that Apple approved
  -h, --help         display help for command

Needs the browser login (`purchasely auth login --browser`), not the Management API key.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.
--env is the Purchasely server. SANDBOX and PRODUCTION are the environments of Apple: both are on --env prod.

The copy has the same name, vendor id, languages and texts. Each image becomes the PRODUCTION image with the
same name and size: upload that one first in the Console. Its review at Apple can still be open.
Each language goes to Apple review at once, and Apple never lets a message change. Run --dry-run first: it
reads the messages, prints the requests and creates nothing. A message whose vendor id is already in
PRODUCTION is skipped, so the same command can run again after an error.
A write: it needs --env prod or --env staging.

Example:
  purchasely retention-messages copy yearly_offer monthly_offer --app app_xxx --env prod --dry-run
```

### `purchasely retention-messages delete`

```text
Usage: purchasely retention-messages delete [options] <message>

Delete an Apple retention message, in Purchasely and at Apple

Arguments:
  message            id of the message (rtm_...), from retention-messages list

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps
                     use`
  -h, --help         display help for command

Needs the browser login (`purchasely auth login --browser`), not the Management API key.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.
--env is the Purchasely server. SANDBOX and PRODUCTION are the environments of Apple: both are on --env prod.

Deletes every language of the message. This cannot be undone. A message that a targeting rule uses is
refused: delete the rule first in the Console. If Apple refuses one language, run the same command again to
finish. A write: it needs --env prod or --env staging, and a confirmation or --yes.

Example:
  purchasely retention-messages delete rtm_xxx --app app_xxx --env prod
```

### `purchasely retention-messages list`

```text
Usage: purchasely retention-messages list [options]

List the Apple retention messages

Options:
  --output <format>            json or table. Default: table in a terminal, json when piped, with
                               --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                               CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                  prod or staging. Mandatory for writes
  --dry-run                    print the request without sending it
  --yes                        accept the confirmation prompt of a risky change
  --reason <text>              why you run this command (sent in the User-Agent)
  --rate <n>                   requests per second, lower than the default
  --i-asked-backend            allow a rate above the hard cap
  --out <file>                 write the JSON output to a file, or - for stdout
  --app <app_id>               application public id. Without it: PURCHASELY_APP, .purchasely.json,
                               then `apps use`
  --environment <environment>  sandbox or production: the environment of Apple (default: both)
  --fields <a,b>               the fields to print, or * for all of them
  -h, --help                   display help for command

Needs the browser login (`purchasely auth login --browser`), not the Management API key.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.
--env is the Purchasely server. SANDBOX and PRODUCTION are the environments of Apple: both are on --env prod.

Example:
  purchasely retention-messages list --app app_xxx --environment sandbox
```

## retention-rules

Apple Retention Messaging: the targeting rules

### `purchasely retention-rules`

```text
Usage: purchasely retention-rules [options] [command]

Apple Retention Messaging: the targeting rules

Options:
  -h, --help                 display help for command

Commands:
  list [options]             List the retention targeting rules
  copy [options] <rules...>  Copy retention targeting rules from SANDBOX to PRODUCTION
  help [command]             display help for command
```

### `purchasely retention-rules copy`

```text
Usage: purchasely retention-rules copy [options] <rules...>

Copy retention targeting rules from SANDBOX to PRODUCTION

Arguments:
  rules              ids of SANDBOX rules (retention-rules list)

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps
                     use`
  -h, --help         display help for command

Needs the browser login (`purchasely auth login --browser`), not the Management API key.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.
--env is the Purchasely server. SANDBOX and PRODUCTION are the environments of Apple: both are on --env prod.

The copy keeps the audience, the offer or the plan, and the active state. Its message is the PRODUCTION
message with the same vendor id: run retention-messages copy first. Copies go after the rules that
PRODUCTION already has, in their SANDBOX order. An active rule starts to answer Apple when its message is
approved. A rule that PRODUCTION already has is skipped. --dry-run reads the rules and prints the
requests, and creates nothing. A write: it needs --env prod or --env staging.

Example:
  purchasely retention-rules copy rtrule_xxx rtrule_yyy --app app_xxx --env prod --dry-run
```

### `purchasely retention-rules list`

```text
Usage: purchasely retention-rules list [options]

List the retention targeting rules

Options:
  --output <format>            json or table. Default: table in a terminal, json when piped, with
                               --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                               CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                  prod or staging. Mandatory for writes
  --dry-run                    print the request without sending it
  --yes                        accept the confirmation prompt of a risky change
  --reason <text>              why you run this command (sent in the User-Agent)
  --rate <n>                   requests per second, lower than the default
  --i-asked-backend            allow a rate above the hard cap
  --out <file>                 write the JSON output to a file, or - for stdout
  --app <app_id>               application public id. Without it: PURCHASELY_APP, .purchasely.json,
                               then `apps use`
  --environment <environment>  sandbox or production: the environment of Apple (default: both)
  --fields <a,b>               the fields to print, or * for all of them
  -h, --help                   display help for command

Needs the browser login (`purchasely auth login --browser`), not the Management API key.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.
--env is the Purchasely server. SANDBOX and PRODUCTION are the environments of Apple: both are on --env prod.

Example:
  purchasely retention-rules list --app app_xxx --environment sandbox
```

## screen-versions

Management API: screen-versions

### `purchasely screen-versions`

```text
Usage: purchasely screen-versions [options] [command]

Management API: screen-versions

Options:
  -h, --help         display help for command

Commands:
  list [options]     List screen versions
  get [options]      Get a screen version
  restore [options]  Restore a screen version
  help [command]     display help for command
```

### `purchasely screen-versions get`

```text
Usage: purchasely screen-versions get [options]

Get a screen version

Options:
  --output <format>    json or table. Default: table in a terminal, json when piped, with --out, or
                       under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                       Use --output json to force json
  --env <env>          prod or staging. Mandatory for writes
  --dry-run            print the request without sending it
  --yes                accept the confirmation prompt of a risky change
  --reason <text>      why you run this command (sent in the User-Agent)
  --rate <n>           requests per second, lower than the default
  --i-asked-backend    allow a rate above the hard cap
  --out <file>         write the JSON output to a file, or - for stdout
  --app <app_id>       application public id (required)
  --screen-id <value>  Public ID of the resource. [string, required]
  --id <value>         Public ID of the resource. [string, required]
  --fields <a,b>       Field selection for token economy: an explicit list of field names to include
                       in the response, or ["*"] for every field. Omit for this endpoint's own
                       default field set. [array of string] comma separated or repeated
  -h, --help           display help for command

Show a screen version (version metadata; the raw store content is returned only with the experiences.screens:edit scope).

Required scope: experiences.screens:view
Request:
  GET /management/v1/applications/{application_id}/screens/{screen_id}/screen_versions/{id}

Example:
  purchasely screen-versions get --app app_xxx --screen-id <screen-id> --id <id>
```

### `purchasely screen-versions list`

```text
Usage: purchasely screen-versions list [options]

List screen versions

Options:
  --output <format>    json or table. Default: table in a terminal, json when piped, with --out, or
                       under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                       Use --output json to force json
  --env <env>          prod or staging. Mandatory for writes
  --dry-run            print the request without sending it
  --yes                accept the confirmation prompt of a risky change
  --reason <text>      why you run this command (sent in the User-Agent)
  --rate <n>           requests per second, lower than the default
  --i-asked-backend    allow a rate above the hard cap
  --out <file>         write the JSON output to a file, or - for stdout
  --app <app_id>       application public id (required)
  --screen-id <value>  Public ID of the resource. [string, required]
  --fields <a,b>       Field selection for token economy: an explicit list of field names to include
                       in the response, or ["*"] for every field. Omit for this endpoint's own
                       default field set. [array of string] comma separated or repeated
  -h, --help           display help for command

List a screen's versions (version metadata; the raw store content blob is not included).

Required scope: experiences.screens:view
Request:
  GET /management/v1/applications/{application_id}/screens/{screen_id}/screen_versions

Example:
  purchasely screen-versions list --app app_xxx --screen-id <screen-id>
```

### `purchasely screen-versions restore`

```text
Usage: purchasely screen-versions restore [options]

Restore a screen version

Options:
  --output <format>    json or table. Default: table in a terminal, json when piped, with --out, or
                       under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                       Use --output json to force json
  --env <env>          prod or staging. Mandatory for writes
  --dry-run            print the request without sending it
  --yes                accept the confirmation prompt of a risky change
  --reason <text>      why you run this command (sent in the User-Agent)
  --rate <n>           requests per second, lower than the default
  --i-asked-backend    allow a rate above the hard cap
  --out <file>         write the JSON output to a file, or - for stdout
  --app <app_id>       application public id (required)
  --screen-id <value>  Public ID of the resource. [string, required]
  --id <value>         Public ID of the resource. [string, required]
  --fields <a,b>       Field selection for token economy: an explicit list of field names to include
                       in the response, or ["*"] for every field. Omit for this endpoint's own
                       default field set. [array of string] comma separated or repeated
  --plan <file>        record the write in this plan file, send nothing. A person reads it, then
                       runs `apply <file>`
  -h, --help           display help for command

Write the content of an earlier screen version as the draft of the screen. Does not publish.

Required scope: experiences.screens:restore
Request:
  POST /management/v1/applications/{application_id}/screens/{screen_id}/screen_versions/{id}/restore

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely screen-versions restore --app app_xxx --screen-id <screen-id> --id <id> --env prod
```

## screens

Management API: screens

### `purchasely screens`

```text
Usage: purchasely screens [options] [command]

Management API: screens

Options:
  -h, --help                            display help for command

Commands:
  generate [options]                    Generate a new screen with AI from a brief
  ai-edit [options] <screen_id>         Edit the draft of a screen with AI
  copy [options]                        Copy a screen from screenshots with AI
  generation-status [options] <run_id>  Read a run of screens generate, ai-edit or copy
  restore [options] <screen_id>         Restore an earlier version of a screen as its draft
  list [options]                        List screens
  create [options]                      Create a screen
  get [options]                         Get a screen
  delete [options]                      Delete a screen
  duplicate [options]                   Duplicate a screen
  make-default [options]                Set the default screen
  publish [options]                     Publish a screen draft
  update-draft [options]                Update a screen draft
  validate [options]                    Validate a screen draft
  help [command]                        display help for command
```

### `purchasely screens ai-edit`

```text
Usage: purchasely screens ai-edit [options] <screen_id>

Edit the draft of a screen with AI

Arguments:
  screen_id                screen public id

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id. Without it: PURCHASELY_APP, .purchasely.json, then
                           `apps use`
  --no-wait                print the run at once, do not wait for its end
  --idempotency-key <key>  a key unique to this request: the same key never starts a second run
  --prompt <text>          what to change: texts, colors, layout, elements
  -h, --help               display help for command

Needs the browser login (`purchasely auth login --browser`): the Management API key does not reach the AI tools.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.

Only the draft changes: the published screen stays as it is until screens publish.
Waits until the run ends (progress on stderr, at most 10 minutes), then prints the run: its id, the
screen id, the console link and a preview link. --no-wait prints the run id at once: read it later with
screens generation-status. Waiting reads the run with the experiences.screens:view scope of the login:
without it, the error names the run to read later. The screen is a draft: nothing is published.

Example:
  purchasely screens ai-edit pres_xxx --app app_xxx --env staging --prompt "Make the button green"
```

### `purchasely screens copy`

```text
Usage: purchasely screens copy [options]

Copy a screen from screenshots with AI

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id. Without it: PURCHASELY_APP, .purchasely.json, then
                           `apps use`
  --no-wait                print the run at once, do not wait for its end
  --idempotency-key <key>  a key unique to this request: the same key never starts a second run
  --screenshot <url>       https URL of a screenshot, in order (repeat it, at most 10)
  --mode <mode>            identical keeps the look; adapted redraws it with the colors and fonts of
                           the app (choices: "identical", "adapted")
  --message <text>         what to change or keep in the copy
  --name <name>            the name of the screen in the Console (default: "New screen")
  -h, --help               display help for command

Needs the browser login (`purchasely auth login --browser`): the Management API key does not reach the AI tools.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.

Each screenshot is an https URL that the AI service reads. A local file must be uploaded first.
Waits until the run ends (progress on stderr, at most 10 minutes), then prints the run: its id, the
screen id, the console link and a preview link. --no-wait prints the run id at once: read it later with
screens generation-status. Waiting reads the run with the experiences.screens:view scope of the login:
without it, the error names the run to read later. The screen is a draft: nothing is published.

Example:
  purchasely screens copy --app app_xxx --env staging --mode adapted \
    --screenshot https://example.com/top.png --screenshot https://example.com/bottom.png
```

### `purchasely screens create`

```text
Usage: purchasely screens create [options]

Create a screen

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a screen from a store payload. Fails if the store does not render.

Required scope: experiences.screens:create
Request:
  POST /management/v1/applications/{application_id}/screens

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  store (object, required) Screen store payload (same shape as a screen's content).

Example:
  purchasely screens create --app app_xxx --data @body.json --env prod
```

### `purchasely screens delete`

```text
Usage: purchasely screens delete [options]

Delete a screen

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --id <value>             Public ID of the resource. [string, required]
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Delete a screen. Requires confirm_token on retry if the screen is still associated with placements/audiences. Blocked outright (non-overridable) if the screen has draft/running A/B tests, is the app's default screen, or is referenced by other screens/flows.

Required scope: experiences.screens:delete
Request:
  DELETE /management/v1/applications/{application_id}/screens/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Confirmation flow: a risky change first returns the impact and a confirm_token (query).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely screens delete --app app_xxx --id <id> --env prod
```

### `purchasely screens duplicate`

```text
Usage: purchasely screens duplicate [options]

Duplicate a screen

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Duplicate a screen (content and draft) under a new name and vendor_id.

Required scope: experiences.screens:create
Request:
  POST /management/v1/applications/{application_id}/screens/{id}/duplicate

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely screens duplicate --app app_xxx --id <id> --env prod
```

### `purchasely screens generate`

```text
Usage: purchasely screens generate [options]

Generate a new screen with AI from a brief

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id. Without it: PURCHASELY_APP, .purchasely.json, then
                           `apps use`
  --no-wait                print the run at once, do not wait for its end
  --idempotency-key <key>  a key unique to this request: the same key never starts a second run
  --brief <text>           what the screen is for: purpose, audience, offers, tone, copy to keep
  --brief-file <path>      read the brief from a file, or - for stdin
  --layout <layout>        how the screen is laid out (choices: "sticky_bottom", "scroll",
                           "fill_height", "header_sticky")
  --display-mode <mode>    how the screen is presented (choices: "full_screen", "push", "modal",
                           "drawer", "popin", "inline_paywall")
  --name <name>            the name of the screen in the Console (default: "New screen")
  -h, --help               display help for command

Needs the browser login (`purchasely auth login --browser`): the Management API key does not reach the AI tools.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.

Without --layout or --display-mode the Backend starts nothing and answers NEEDS_CHOICE.
Waits until the run ends (progress on stderr, at most 10 minutes), then prints the run: its id, the
screen id, the console link and a preview link. --no-wait prints the run id at once: read it later with
screens generation-status. Waiting reads the run with the experiences.screens:view scope of the login:
without it, the error names the run to read later. The screen is a draft: nothing is published.

Example:
  purchasely screens generate --app app_xxx --env staging --layout scroll --display-mode full_screen \
    --name "Spring sale" --brief "A spring sale paywall with a yearly plan first"
```

### `purchasely screens generation-status`

```text
Usage: purchasely screens generation-status [options] <run_id>

Read a run of screens generate, ai-edit or copy

Arguments:
  run_id             run id printed by generate, ai-edit or copy

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps
                     use`
  -h, --help         display help for command

Needs the browser login (`purchasely auth login --browser`): the Management API key does not reach the AI tools.
The app comes from --app, PURCHASELY_APP, .purchasely.json or `apps use`, never from the first app of a key.

Prints the run once: pending or running, completed with the screen id and a preview link, or failed
with the reason.

Example:
  purchasely screens generation-status run_xxx --app app_xxx
```

### `purchasely screens get`

```text
Usage: purchasely screens get [options]

Get a screen

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a screen (paywall). content/draft_content are returned only with the experiences.screens:edit scope.

Required scope: experiences.screens:view
Request:
  GET /management/v1/applications/{application_id}/screens/{id}

Example:
  purchasely screens get --app app_xxx --id <id>
```

### `purchasely screens list`

```text
Usage: purchasely screens list [options]

List screens

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List screens (paywalls) for an application, metadata only, no content/draft_content.

Required scope: experiences.screens:view
Request:
  GET /management/v1/applications/{application_id}/screens  (with --app)
  GET /management/v1/screens  (without --app)

Example:
  purchasely screens list --app app_xxx
```

### `purchasely screens make-default`

```text
Usage: purchasely screens make-default [options]

Set the default screen

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Set a screen as the application's default screen.

Required scope: experiences.screens:publish
Request:
  PUT /management/v1/applications/{application_id}/screens/{id}/make_default

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely screens make-default --app app_xxx --id <id> --env prod
```

### `purchasely screens publish`

```text
Usage: purchasely screens publish [options]

Publish a screen draft

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Publish the draft of a screen as its content. Fails, and changes nothing, if the draft does not render.

Required scope: experiences.screens:publish
Request:
  POST /management/v1/applications/{application_id}/screens/{id}/publish

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely screens publish --app app_xxx --id <id> --env prod
```

### `purchasely screens restore`

```text
Usage: purchasely screens restore [options] <screen_id>

Restore an earlier version of a screen as its draft

Arguments:
  screen_id          screen public id

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, then `apps
                     use`
  --version <id>     screen version public id. Without it: the most recent published version that
                     differs from the live one
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

The result is a draft: the published screen does not change. Run `screens publish` to publish the draft.
Required scope: experiences.screens:restore.
A write needs --env prod or --env staging, also with --dry-run. --app is required.

Example:
  purchasely screens restore pres_xxx --app app_xxx --env staging --dry-run
```

### `purchasely screens update-draft`

```text
Usage: purchasely screens update-draft [options]

Update a screen draft

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Replace the draft of a screen with a store payload. The published content is not changed.

Required scope: experiences.screens:edit
Request:
  PUT /management/v1/applications/{application_id}/screens/{id}/update_draft

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  store (object, required) Screen store payload (same shape as a screen's draft_content).

Example:
  purchasely screens update-draft --app app_xxx --id <id> --data @body.json --env prod
```

### `purchasely screens validate`

```text
Usage: purchasely screens validate [options]

Validate a screen draft

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Render the draft of a screen the way a publish would and return { valid, errors }. Saves nothing. The check samples one non-default language, so a valid result is not exhaustive.

Required scope: experiences.screens:view
Request:
  GET /management/v1/applications/{application_id}/screens/{id}/validate

Example:
  purchasely screens validate --app app_xxx --id <id>
```

## search

Find a command for a task

### `purchasely search`

```text
Usage: purchasely search [options] <task>

Find a command for a task

Arguments:
  task               what you want to do

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --limit <n>        number of results (default: "10")
  -h, --help         display help for command

Prints a JSON array, best match first. It needs no credential.
Example:
  purchasely search "list the placements of an app"
```

## status

What stops an app from selling: one row per setup check

### `purchasely status`

```text
Usage: purchasely status [options]

What stops an app from selling: one row per setup check

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps
                     use`, then the first app of the key
  -h, --help         display help for command

It sends one read request. Each check is ok, warning or missing. Prices and store keys that are only
incomplete are warnings.
Exit 0: no check is missing (warnings exit 0). Exit 9 with SETUP_INCOMPLETE: a check is missing, after the
output. Any other error code: the check did not run.
--output json prints the body of the API as it is.

Example:
  purchasely status --app app_xxx --output table
```

## storekit

Management API: storekit

### `purchasely storekit`

```text
Usage: purchasely storekit [options] [command]

Management API: storekit

Options:
  -h, --help          display help for command

Commands:
  generate [options]  An Xcode .storekit file from the App Store plans and prices of an app
  help [command]      display help for command
```

### `purchasely storekit generate`

```text
Usage: purchasely storekit generate [options]

An Xcode .storekit file from the App Store plans and prices of an app

Options:
  --output <format>    not used: the file is always JSON
  --env <env>          prod or staging. Mandatory for writes
  --dry-run            not supported: the command only reads, use --dry-run on products list and
                       plans list
  --yes                accept the confirmation prompt of a risky change
  --reason <text>      why you run this command (sent in the User-Agent)
  --rate <n>           requests per second, lower than the default
  --i-asked-backend    allow a rate above the hard cap
  --out <file>         write the JSON output to a file, or - for stdout
  --app <app_id>       application public id. Without it: PURCHASELY_APP, .purchasely.json, `apps
                       use`, then the first app of the key
  --country <code>     ISO 3166 country code of the prices (default: "US")
  --storefront <code>  alpha-3 storefront of the file, 3 upper-case letters (for example USA, FRA).
                       Optional with --country US, required otherwise
  -h, --help           display help for command

Reads products list, plans list, then the App Store prices of each product. Writes nothing to the account.
The file goes to the path of --out, or to stdout (--out - forces stdout, whatever the size).
Without --out, a file over 200 KiB goes to the cache and stdout shows its path.
Exit 9: an App Store price is pending, or a plan has no App Store price or no renewal amount in the
country, so the file would be wrong. The file is not written. A plan that has only promotional prices,
a plan that is not a plain recurring term, and a plan of another type are listed in skipped on stderr.
The warnings on stderr list the stale prices and the offers that are left out.
A paid introductory or promotional offer is written as payUpFront: the API gives no payment mode.
A free offer is written as free. Code offers and win-back offers are not written.
A subscription is written only with an upfront or empty commitment billing and a period of P1W, P1M,
P2M, P3M, P6M or P1Y. Group levels are ranked from 1 (the highest Purchasely level).
Every product is written with familyShareable false and an en_US localization. Ask to Buy is off.

Example:
  purchasely storekit generate --app app_xxx --country US --out Products.storekit
```

## subscriptions

Management API: subscriptions

### `purchasely subscriptions`

```text
Usage: purchasely subscriptions [options] [command]

Management API: subscriptions

Options:
  -h, --help                 display help for command

Commands:
  list [options]             List subscriptions
  get [options]              Get a subscription
  redemption-link [options]  Create a redemption link
  help [command]             display help for command
```

### `purchasely subscriptions get`

```text
Usage: purchasely subscriptions get [options]

Get a subscription

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a subscription, including its webhook delivery history.

Required scope: customers.subscriptions:view
Request:
  GET /management/v1/applications/{application_id}/purchasely_subscriptions/{id}

Example:
  purchasely subscriptions get --app app_xxx --id <id>
```

### `purchasely subscriptions list`

```text
Usage: purchasely subscriptions list [options]

List subscriptions

Options:
  --output <format>            json or table. Default: table in a terminal, json when piped, with
                               --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                               CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                  prod or staging. Mandatory for writes
  --dry-run                    print the request without sending it
  --yes                        accept the confirmation prompt of a risky change
  --reason <text>              why you run this command (sent in the User-Agent)
  --rate <n>                   requests per second, lower than the default
  --i-asked-backend            allow a rate above the hard cap
  --out <file>                 write the JSON output to a file, or - for stdout
  --app <app_id>               application public id (optional: omit for the saved or first app)
  --countries <a,b>            Filter by store country ISO codes. [array of string] comma separated
                               or repeated
  --period-types <a,b>         Filter by plan billing period, case-insensitive: ISO 8601 billing
                               periods such as P1D, P3D, P1W, P2W, P4W, P1M, P2M, P3M, P4M, P6M,
                               P8M, P1Y, P2Y (aliases: DAY, WEEK, MONTH, YEAR). [array of string]
                               comma separated or repeated
  --plans <a,b>                Filter by plan public_id. [array of string] comma separated or
                               repeated
  --platform <a,b>             Filter by platform name, case-insensitive (IOS, ANDROID, AMAZON,
                               HUAWEI, STRIPE). [array of string] comma separated or repeated
  --status <a,b>               Filter by subscription status, case-insensitive (ACTIVE, EXPIRED,
                               BILLING_RETRY_PERIOD, BILLING_GRACE_PERIOD, PAUSED, REVOKED, UNPAID).
                               [array of string] comma separated or repeated
  --ab-test-variant <value>    Filter by ab_test_variant public_id. [string]
  --audience <value>           Filter by audience public_id. [string]
  --redemption-status <value>  Filter web2app subscriptions by redemption, case-insensitive
                               (redeemed, not_redeemed). A subscription without a redemption link
                               matches neither value. [string]
  --placement <value>          Filter by placement public_id. [string]
  --created-after <value>      Only subscriptions created in Purchasely at or after this time, ISO
                               8601 (2026-10-17 or 2026-10-17T00:00:00Z, UTC when no offset). A date
                               bound reaches older subscriptions without a high page number. The
                               creation date is when Purchasely started to track the subscription,
                               not when the user subscribed in the store: the user can have held it
                               for much longer. [string]
  --created-before <value>     Only subscriptions created in Purchasely before this time, ISO 8601
                               (2026-10-17 or 2026-10-17T00:00:00Z, UTC when no offset). A date
                               bound reaches older subscriptions without a high page number. The
                               creation date is when Purchasely started to track the subscription,
                               not when the user subscribed in the store: the user can have held it
                               for much longer. [string]
  --screens <a,b>              Filter by the public_id of the screen (paywall) of the purchase. A
                               deleted screen still matches. [array of string] comma separated or
                               repeated
  --offer-types <a,b>          Filter by offer type, case-insensitive (NONE, FREE_TRIAL,
                               INTRO_OFFER, PROMOTIONAL_OFFER, PROMO_CODE). [array of string] comma
                               separated or repeated
  --promotional-offers <a,b>   Filter by promotional offer public_id. [array of string] comma
                               separated or repeated
  --auto-renew                 Filter on the store's auto-renewal flag. An expired subscription can
                               keep true: add status ACTIVE for live subscriptions. [boolean]
  --purchase-date-range <a,b>  Two-element [start_date, end_date] window of ISO 8601 dates on the
                               first purchase date (original_purchased_at), both ends inclusive.
                               REST form:
                               purchase_date_range[]=2026-10-01&purchase_date_range[]=2026-10-25.
                               [array of string] comma separated or repeated
  --fields <a,b>               Field selection for token economy: an explicit list of field names to
                               include in the response, or ["*"] for every field. Omit for this
                               endpoint's own default field set. [array of string] comma separated
                               or repeated
  --page <value>               Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>           Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help                   display help for command

List subscriptions for an application (or across every application you can access).

Required scope: customers.subscriptions:view
Request:
  GET /management/v1/applications/{application_id}/purchasely_subscriptions  (with --app)
  GET /management/v1/purchasely_subscriptions  (without --app)

Example:
  purchasely subscriptions list --app app_xxx
```

### `purchasely subscriptions redemption-link`

```text
Usage: purchasely subscriptions redemption-link [options]

Create a redemption link

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Returns the URL, app deeplinks, and expiry date for an active web2app subscription. The live link expires 3 days after the request. When the last link has expired, a new link is created, with no email sent. Errors: ALREADY_REDEEMED (409), NOT_REDEEMABLE (422), LINK_LIMIT_REACHED (422).

Required scope: customers.redemption_links:create
Request:
  POST /management/v1/applications/{application_id}/purchasely_subscriptions/{id}/redemption_link

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely subscriptions redemption-link --app app_xxx --id <id> --env prod
```

## support

Your support conversations: list, open, read, reply

### `purchasely support`

```text
Usage: purchasely support [options] [command]

Your support conversations: list, open, read, reply

Options:
  --output <format>     json or table. Default: table in a terminal, json when piped, with --out, or
                        under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or
                        CI. Use --output json to force json
  --env <env>           prod or staging. Mandatory for writes
  --dry-run             print the request without sending it
  --yes                 accept the confirmation prompt of a risky change
  --reason <text>       why you run this command (sent in the User-Agent)
  --rate <n>            requests per second, lower than the default
  --i-asked-backend     allow a rate above the hard cap
  --out <file>          write the JSON output to a file, or - for stdout
  --status <status>     waiting_for_client, waiting_for_us, escalated, resolved, open or closed
  --limit <n>           conversations per page (the server caps it at 50)
  --cursor <cursor>     the meta.next_cursor of the previous page
  -h, --help            display help for command

Commands:
  list [options]        List your support conversations
  new [options]         Open a support conversation
  show [options] <id>   Read a support conversation
  reply [options] <id>  Reply in a support conversation

Needs the browser login: `purchasely auth login --browser`, with no separate consent. Each command calls a support tool of the Purchasely MCP with that login. It reads and writes only your own tickets, as the support portal does.

Without a subcommand it lists the conversations (support list).
```

### `purchasely support list`

```text
Usage: purchasely support list [options]

List your support conversations

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --status <status>  waiting_for_client, waiting_for_us, escalated, resolved, open or closed
  --limit <n>        conversations per page (the server caps it at 50)
  --cursor <cursor>  the meta.next_cursor of the previous page
  -h, --help         display help for command

Needs the browser login: `purchasely auth login --browser`, with no separate consent. Each command calls a support tool of the Purchasely MCP with that login. It reads and writes only your own tickets, as the support portal does.

Example:
  purchasely support list --status waiting_for_client
```

### `purchasely support new`

```text
Usage: purchasely support new [options]

Open a support conversation

Options:
  --output <format>      json or table. Default: table in a terminal, json when piped, with --out,
                         or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                         or CI. Use --output json to force json
  --env <env>            prod or staging. Mandatory for writes
  --dry-run              print the request without sending it
  --yes                  accept the confirmation prompt of a risky change
  --reason <text>        why you run this command (sent in the User-Agent)
  --rate <n>             requests per second, lower than the default
  --i-asked-backend      allow a rate above the hard cap
  --out <file>           write the JSON output to a file, or - for stdout
  --message <text>       the text of the message
  --operation-id <uuid>  resume a write that failed: the id that the error names (default: a new
                         one)
  --message-file <path>  read the message from a file, or - for stdin (stdin is the default)
  --wait                 wait for the answer of Percy or of the team
  --timeout <minutes>    how long --wait waits (default 10, at most 30)
  --title <text>         the title (default: the first line of the message)
  --app <app_id>         the application of the request
  --screen <id>          the screen of the request
  --placement <id>       the placement of the request
  --flow <id>            the flow of the request
  --campaign <id>        the campaign of the request
  --ab-test <id>         the A/B test of the request
  --audience <id>        the audience of the request
  -h, --help             display help for command

Needs the browser login: `purchasely auth login --browser`, with no separate consent. Each command calls a support tool of the Purchasely MCP with that login. It reads and writes only your own tickets, as the support portal does.

A write: it needs --env prod or --env staging, and --dry-run shows the requests. The context flags are sent with the ticket. The ticket reaches Percy first, then the team, as on the portal.
--wait reads the conversation every 5 seconds. It stops on a new message of Percy or of the team, or when the status is error, and prints only what the server sent. --timeout sets the minutes to wait (default 10, at most 30). At the end of the time it prints the command that resumes the wait.

Example:
  purchasely support new --env prod --app app_xxx --placement onboarding --message "The paywall does not show" --wait
```

### `purchasely support reply`

```text
Usage: purchasely support reply [options] <id>

Reply in a support conversation

Arguments:
  id                     conversation id

Options:
  --output <format>      json or table. Default: table in a terminal, json when piped, with --out,
                         or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                         or CI. Use --output json to force json
  --env <env>            prod or staging. Mandatory for writes
  --dry-run              print the request without sending it
  --yes                  accept the confirmation prompt of a risky change
  --reason <text>        why you run this command (sent in the User-Agent)
  --rate <n>             requests per second, lower than the default
  --i-asked-backend      allow a rate above the hard cap
  --out <file>           write the JSON output to a file, or - for stdout
  --message <text>       the text of the message
  --operation-id <uuid>  resume a write that failed: the id that the error names (default: a new
                         one)
  --message-file <path>  read the message from a file, or - for stdin (stdin is the default)
  --wait                 wait for the answer of Percy or of the team
  --timeout <minutes>    how long --wait waits (default 10, at most 30)
  -h, --help             display help for command

Needs the browser login: `purchasely auth login --browser`, with no separate consent. Each command calls a support tool of the Purchasely MCP with that login. It reads and writes only your own tickets, as the support portal does.

A write: it needs --env prod or --env staging.
--wait reads the conversation every 5 seconds. It stops on a new message of Percy or of the team, or when the status is error, and prints only what the server sent. --timeout sets the minutes to wait (default 10, at most 30). At the end of the time it prints the command that resumes the wait.

Example:
  purchasely support reply 3f1c2a9e-0000-4000-8000-000000000000 --env prod --message "Thanks, it works now"
```

### `purchasely support show`

```text
Usage: purchasely support show [options] <id>

Read a support conversation

Arguments:
  id                    conversation id

Options:
  --output <format>     json or table. Default: table in a terminal, json when piped, with --out, or
                        under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or
                        CI. Use --output json to force json
  --env <env>           prod or staging. Mandatory for writes
  --dry-run             print the request without sending it
  --yes                 accept the confirmation prompt of a risky change
  --reason <text>       why you run this command (sent in the User-Agent)
  --rate <n>            requests per second, lower than the default
  --i-asked-backend     allow a rate above the hard cap
  --out <file>          write the JSON output to a file, or - for stdout
  --wait                wait for the answer of Percy or of the team
  --timeout <minutes>   how long --wait waits (default 10, at most 30)
  --after <message_id>  only the messages after this one (a timeout names the id to resume with)
  -h, --help            display help for command

Needs the browser login: `purchasely auth login --browser`, with no separate consent. Each command calls a support tool of the Purchasely MCP with that login. It reads and writes only your own tickets, as the support portal does.

Reading a conversation marks it as read, as the portal does.
--wait reads the conversation every 5 seconds. It stops on a new message of Percy or of the team, or when the status is error, and prints only what the server sent. --timeout sets the minutes to wait (default 10, at most 30). At the end of the time it prints the command that resumes the wait.

Example:
  purchasely support show 3f1c2a9e-0000-4000-8000-000000000000 --wait
```

## surveys

Management API: surveys

### `purchasely surveys`

```text
Usage: purchasely surveys [options] [command]

Management API: surveys

Options:
  -h, --help         display help for command

Commands:
  list [options]     List surveys
  get [options]      Get a survey
  results [options]  Get survey results
  help [command]     display help for command
```

### `purchasely surveys get`

```text
Usage: purchasely surveys get [options]

Get a survey

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a single survey for an application.

Required scope: setup.surveys:view
Request:
  GET /management/v1/applications/{application_id}/surveys/{id}

Example:
  purchasely surveys get --app app_xxx --id <id>
```

### `purchasely surveys list`

```text
Usage: purchasely surveys list [options]

List surveys

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --search <value>    Case-insensitive search on the survey's name. [string]
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List surveys for an application.

Required scope: setup.surveys:view
Request:
  GET /management/v1/applications/{application_id}/surveys  (with --app)
  GET /management/v1/surveys  (without --app)

Example:
  purchasely surveys list --app app_xxx
```

### `purchasely surveys results`

```text
Usage: purchasely surveys results [options]

Get survey results

Options:
  --output <format>           json or table. Default: table in a terminal, json when piped, with
                              --out, or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI,
                              CURSOR_AGENT) or CI. Use --output json to force json
  --env <env>                 prod or staging. Mandatory for writes
  --dry-run                   print the request without sending it
  --yes                       accept the confirmation prompt of a risky change
  --reason <text>             why you run this command (sent in the User-Agent)
  --rate <n>                  requests per second, lower than the default
  --i-asked-backend           allow a rate above the hard cap
  --out <file>                write the JSON output to a file, or - for stdout
  --app <app_id>              application public id (required)
  --id <value>                Public ID of the resource. [string, required]
  --date-range <a,b>          Two-element [start_date, end_date] window of ISO8601 dates
                              (YYYY-MM-DD); both ends inclusive (the end date's events are counted).
                              REST form: date_range[]=2026-10-01&date_range[]=2026-10-25. [array of
                              string, required] comma separated or repeated
  --periodicity <value>       Bucket granularity: DAY, WEEK, MONTH or YEAR (default MONTH). [enum:
                              DAY|WEEK|MONTH|YEAR]
  --countries <a,b>           Filter by store country ISO codes (or "Unknown"). [array of string]
                              comma separated or repeated
  --platform-names <a,b>      Filter by platform name. [array of enum:
                              AMAZON|ANDROID|HUAWEI|IOS|STRIPE|SWG] comma separated or repeated
  --period-types <a,b>        Filter by plan billing period, as an ISO 8601 duration (e.g. P1W, P1M,
                              P1Y). [array of string] comma separated or repeated
  --plans <a,b>               Filter by subscription plan public_id. [array of string] comma
                              separated or repeated
  --family-sharing <a,b>      Filter by family-sharing flag ("true"/"false" strings). [array of
                              string] comma separated or repeated
  --offer-types <a,b>         Filter by offer type. [array of enum:
                              NONE|FREE_TRIAL|INTRO_OFFER|PROMOTIONAL_OFFER|PROMO_CODE] comma
                              separated or repeated
  --promotional-offers <a,b>  Filter by promotional offer public_id. [array of string] comma
                              separated or repeated
  --audiences <a,b>           Filter by audience public_id. [array of string] comma separated or
                              repeated
  --campaigns <a,b>           Filter by campaign public_id. [array of string] comma separated or
                              repeated
  --placements <a,b>          Filter by placement public_id. [array of string] comma separated or
                              repeated
  --screens <a,b>             Filter by screen (paywall) public_id. [array of string] comma
                              separated or repeated
  --ab-test-variants <a,b>    Filter by A/B test variant public_id. [array of string] comma
                              separated or repeated
  --unique-users <value>      Restrict to unique users ("true"/"false"). [string]
  --fields <a,b>              Field selection for token economy: an explicit list of field names to
                              include in the response, or ["*"] for every field. Omit for this
                              endpoint's own default field set. [array of string] comma separated or
                              repeated
  -h, --help                  display help for command

Aggregated results for a survey: answer distribution and total presentation views.

Required scope: setup.surveys:view
Request:
  GET /management/v1/applications/{application_id}/surveys/{id}/results

Example:
  purchasely surveys results --app app_xxx --id <id> --date-range <date-range>
```

## translations

Management API: translations

### `purchasely translations`

```text
Usage: purchasely translations [options] [command]

Management API: translations

Options:
  -h, --help          display help for command

Commands:
  list [options]      Get translation status
  create [options]    Replace all translations from a CSV file
  download [options]  Download translations
  help [command]      display help for command
```

### `purchasely translations create`

```text
Usage: purchasely translations create [options]

Replace all translations from a CSV file

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --data <json>            request body: JSON, @file.json or - for stdin
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Replace ALL translations for an application from a CSV upload (key,<lang1>,<lang2>,... header). Destructive, requires confirmation.

Required scope: setup.translations:edit
Request:
  POST /management/v1/applications/{application_id}/translations

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  confirm_token (string) Confirmation token from a prior confirmation_required response; required to actually replace translations.
  csv (string, required) Raw CSV content, header row `key,<lang1>,<lang2>,...` (e.g. "key,en,fr\ntitle,Title,Titre").

Confirmation flow: a risky change first returns the impact and a confirm_token (body).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely translations create --app app_xxx --data @body.json --env prod
```

### `purchasely translations download`

```text
Usage: purchasely translations download [options]

Download translations

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

Download translation content (structured key/value map + raw CSV) for an application, or across every application you can reach.

Required scope: setup.translations:view
Request:
  GET /management/v1/applications/{application_id}/translations/download  (with --app)
  GET /management/v1/translations/download  (without --app)

Example:
  purchasely translations download --app app_xxx
```

### `purchasely translations list`

```text
Usage: purchasely translations list [options]

Get translation status

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (optional: omit for the saved or first app)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List translation state (languages, key count, timestamps) for an application, or across every application you can reach.

Required scope: setup.translations:view
Request:
  GET /management/v1/applications/{application_id}/translations  (with --app)
  GET /management/v1/translations  (without --app)

Example:
  purchasely translations list --app app_xxx
```

## update

Check for a new version and install it (managed install) or print the upgrade command

### `purchasely update`

```text
Usage: purchasely update [options]

Check for a new version and install it (managed install) or print the upgrade command

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

A managed install installs the new version. Another install prints the upgrade command. See docs/install.md.
```

## usage

Requests of the last hour, rejections, limiter and breaker state

### `purchasely usage`

```text
Usage: purchasely usage [options]

Requests of the last hour, rejections, limiter and breaker state

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  -h, --help         display help for command

Management API only.
```

## users

Management API: users

### `purchasely users`

```text
Usage: purchasely users [options] [command]

Management API: users

Options:
  -h, --help      display help for command

Commands:
  list [options]  Find a user by ID
  get [options]   Get a user profile
  help [command]  display help for command
```

### `purchasely users get`

```text
Usage: purchasely users get [options]

Get a user profile

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a full end-user profile, including transaction/event history and devices.

Required scope: customers.users:view
Request:
  GET /management/v1/applications/{application_id}/users/{id}

Example:
  purchasely users get --app app_xxx --id <id>
```

### `purchasely users list`

```text
Usage: purchasely users list [options]

Find a user by ID

Options:
  --output <format>     json or table. Default: table in a terminal, json when piped, with --out, or
                        under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or
                        CI. Use --output json to force json
  --env <env>           prod or staging. Mandatory for writes
  --dry-run             print the request without sending it
  --yes                 accept the confirmation prompt of a risky change
  --reason <text>       why you run this command (sent in the User-Agent)
  --rate <n>            requests per second, lower than the default
  --i-asked-backend     allow a rate above the hard cap
  --out <file>          write the JSON output to a file, or - for stdout
  --app <app_id>        application public id (optional: omit for the saved or first app)
  --identifier <value>  The user's anonymous_id or vendor_id to search for. [string, required]
  --fields <a,b>        Field selection for token economy: an explicit list of field names to
                        include in the response, or ["*"] for every field. Omit for this endpoint's
                        own default field set. [array of string] comma separated or repeated
  -h, --help            display help for command

Search for an end user by anonymous_id or vendor_id (returns 0 or 1 result).

Required scope: customers.users:view
Request:
  GET /management/v1/applications/{application_id}/users  (with --app)
  GET /management/v1/users  (without --app)

Example:
  purchasely users list --app app_xxx --identifier <identifier>
```

## web-activations

Management API: web-activations

### `purchasely web-activations`

```text
Usage: purchasely web-activations [options] [command]

Management API: web-activations

Options:
  -h, --help                   display help for command

Commands:
  flow [options]               Get the web activation of a flow
  screen [options]             Get the web activation of a screen
  activate-web-flow [options]  Activate a web flow
  help [command]               display help for command
```

### `purchasely web-activations activate-web-flow`

```text
Usage: purchasely web-activations activate-web-flow [options]

Activate a web flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Activate a web2app flow: creates or enables its web slug and returns the public and sandbox URLs. Idempotent.

Required scope: experiences.web2app:publish
Request:
  POST /management/v1/applications/{application_id}/web_flows/{id}/activate

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely web-activations activate-web-flow --app app_xxx --id <id> --env prod
```

### `purchasely web-activations flow`

```text
Usage: purchasely web-activations flow [options]

Get the web activation of a flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show the web-activation status (slug, public/sandbox URL) for a flow. Read-only, does not toggle activation.

Required scope: experiences.web2app:view
Request:
  GET /management/v1/applications/{application_id}/flows/{id}/web_activation

Example:
  purchasely web-activations flow --app app_xxx --id <id>
```

### `purchasely web-activations screen`

```text
Usage: purchasely web-activations screen [options]

Get the web activation of a screen

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show the web-activation status (slug, public/sandbox URL) for a screen (paywall). Read-only, does not toggle activation.

Required scope: experiences.web2app:view
Request:
  GET /management/v1/applications/{application_id}/screens/{id}/web_activation

Example:
  purchasely web-activations screen --app app_xxx --id <id>
```

## web-flows

Management API: web-flows

### `purchasely web-flows`

```text
Usage: purchasely web-flows [options] [command]

Management API: web-flows

Options:
  -h, --help        display help for command

Commands:
  list [options]    List web flows
  create [options]  Create a web flow
  get [options]     Get a web flow
  update [options]  Update a web flow
  delete [options]  Delete a web flow
  help [command]    display help for command
```

### `purchasely web-flows create`

```text
Usage: purchasely web-flows create [options]

Create a web flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Create a web2app flow: a graph of steps, each displaying a screen, served as a funnel in the browser once activated. content equal to draft_content publishes it right away.

Required scope: experiences.web2app:create
Request:
  POST /management/v1/applications/{application_id}/web_flows

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  app_flow (boolean) Fixed to false; any other value is refused.
  content (object) Published content. The same value as draft_content publishes the flow on creation.
  default_presentation_store_public_id (string) Screen public id (pres_…) shown when a step cannot be resolved.
  draft_content (object) Draft content edited in the console before publishing.
  name (string, required) Display name shown in console.
  vendor_id (string, required) Stable machine identifier used by the SDK deeplink ply/flows/<vendor_id>; unique within the app.
  web_flow (boolean) Fixed to true; any other value is refused.

Example:
  purchasely web-flows create --app app_xxx --data @body.json --env prod
```

### `purchasely web-flows delete`

```text
Usage: purchasely web-flows delete [options]

Delete a web flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Delete a web2app flow. Refused while a draft or running A/B test uses it.

Required scope: experiences.web2app:delete
Request:
  DELETE /management/v1/applications/{application_id}/web_flows/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Example:
  purchasely web-flows delete --app app_xxx --id <id> --env prod
```

### `purchasely web-flows get`

```text
Usage: purchasely web-flows get [options]

Get a web flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show a web2app flow with its published and draft content.

Required scope: experiences.web2app:view
Request:
  GET /management/v1/applications/{application_id}/web_flows/{id}

Example:
  purchasely web-flows get --app app_xxx --id <id>
```

### `purchasely web-flows list`

```text
Usage: purchasely web-flows list [options]

List web flows

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id (required)
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List the web2app flows (funnels opened in the browser) of an application, newest first.

Required scope: experiences.web2app:view
Request:
  GET /management/v1/applications/{application_id}/web_flows

Example:
  purchasely web-flows list --app app_xxx
```

### `purchasely web-flows update`

```text
Usage: purchasely web-flows update [options]

Update a web flow

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  --data <json>      request body: JSON, @file.json or - for stdin
  --plan <file>      record the write in this plan file, send nothing. A person reads it, then runs
                     `apply <file>`
  -h, --help         display help for command

Update a web2app flow (partial: omitted fields are left untouched). Sending content publishes it; draft_content only changes the draft edited in the console.

Required scope: experiences.web2app:edit
Request:
  PATCH /management/v1/applications/{application_id}/web_flows/{id}

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  app_flow (boolean) Fixed to false; any other value is refused.
  content (object) Published content. The same value as draft_content publishes the draft.
  default_presentation_store_public_id (string) Screen public id (pres_…) shown when a step cannot be resolved.
  draft_content (object) Draft content edited in the console before publishing.
  name (string) Display name shown in console.
  vendor_id (string) Stable machine identifier used by the SDK deeplink ply/flows/<vendor_id>; unique within the app.
  web_flow (boolean) Fixed to true; any other value is refused.

Example:
  purchasely web-flows update --app app_xxx --id <id> --data @body.json --env prod
```

## webhook-deliveries

Management API: webhook-deliveries

### `purchasely webhook-deliveries`

```text
Usage: purchasely webhook-deliveries [options] [command]

Management API: webhook-deliveries

Options:
  -h, --help      display help for command

Commands:
  get [options]   Get webhook delivery details
  list [options]  List webhook deliveries for a user
  help [command]  display help for command
```

### `purchasely webhook-deliveries get`

```text
Usage: purchasely webhook-deliveries get [options]

Get webhook delivery details

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --id <value>       Public ID of the resource. [string, required]
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show the webhook delivery history/log for a single event.

Required scope: integrations.webhook_deliveries:view
Request:
  GET /management/v1/applications/{application_id}/webhook_deliveries/{id}

Example:
  purchasely webhook-deliveries get --app app_xxx --id <id>
```

### `purchasely webhook-deliveries list`

```text
Usage: purchasely webhook-deliveries list [options]

List webhook deliveries for a user

Options:
  --output <format>   json or table. Default: table in a terminal, json when piped, with --out, or
                      under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                      Use --output json to force json
  --env <env>         prod or staging. Mandatory for writes
  --dry-run           print the request without sending it
  --yes               accept the confirmation prompt of a risky change
  --reason <text>     why you run this command (sent in the User-Agent)
  --rate <n>          requests per second, lower than the default
  --i-asked-backend   allow a rate above the hard cap
  --out <file>        write the JSON output to a file, or - for stdout
  --app <app_id>      application public id
  --user-id <value>   Public ID of the resource. [string, required]
  --fields <a,b>      Field selection for token economy: an explicit list of field names to include
                      in the response, or ["*"] for every field. Omit for this endpoint's own
                      default field set. [array of string] comma separated or repeated
  --page <value>      Page number (1-indexed). Defaults to 1. [integer]
  --per-page <value>  Results per page. Defaults to 25, capped at 100. [integer]
  -h, --help          display help for command

List webhook delivery events for a user.

Required scope: integrations.webhook_deliveries:view
Request:
  GET /management/v1/users/{user_id}/webhook_deliveries

Example:
  purchasely webhook-deliveries list --user-id <user-id>
```

## webhooks

Management API: webhooks

### `purchasely webhooks`

```text
Usage: purchasely webhooks [options] [command]

Management API: webhooks

Options:
  -h, --help        display help for command

Commands:
  list [options]    Get webhook event settings
  update [options]  Update webhook event settings
  help [command]    display help for command
```

### `purchasely webhooks list`

```text
Usage: purchasely webhooks list [options]

Get webhook event settings

Options:
  --output <format>  json or table. Default: table in a terminal, json when piped, with --out, or
                     under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT) or CI.
                     Use --output json to force json
  --env <env>        prod or staging. Mandatory for writes
  --dry-run          print the request without sending it
  --yes              accept the confirmation prompt of a risky change
  --reason <text>    why you run this command (sent in the User-Agent)
  --rate <n>         requests per second, lower than the default
  --i-asked-backend  allow a rate above the hard cap
  --out <file>       write the JSON output to a file, or - for stdout
  --app <app_id>     application public id (required)
  --fields <a,b>     Field selection for token economy: an explicit list of field names to include
                     in the response, or ["*"] for every field. Omit for this endpoint's own default
                     field set. [array of string] comma separated or repeated
  -h, --help         display help for command

Show the per-event webhook delivery toggle config for an application.

Required scope: integrations.webhooks:view
Request:
  GET /management/v1/applications/{application_id}/webhooks

Example:
  purchasely webhooks list --app app_xxx
```

### `purchasely webhooks update`

```text
Usage: purchasely webhooks update [options]

Update webhook event settings

Options:
  --output <format>        json or table. Default: table in a terminal, json when piped, with --out,
                           or under an agent (CLAUDECODE, CODEX_THREAD_ID, GEMINI_CLI, CURSOR_AGENT)
                           or CI. Use --output json to force json
  --env <env>              prod or staging. Mandatory for writes
  --dry-run                print the request without sending it
  --yes                    accept the confirmation prompt of a risky change
  --reason <text>          why you run this command (sent in the User-Agent)
  --rate <n>               requests per second, lower than the default
  --i-asked-backend        allow a rate above the hard cap
  --out <file>             write the JSON output to a file, or - for stdout
  --app <app_id>           application public id (required)
  --fields <a,b>           Field selection for token economy: an explicit list of field names to
                           include in the response, or ["*"] for every field. Omit for this
                           endpoint's own default field set. [array of string] comma separated or
                           repeated
  --data <json>            request body: JSON, @file.json or - for stdin
  --confirm-token <token>  token from a CONFIRMATION_REQUIRED response
  --plan <file>            record the write in this plan file, send nothing. A person reads it, then
                           runs `apply <file>`
  -h, --help               display help for command

Update per-event webhook delivery toggles for an application. Always requires confirmation.

Required scope: integrations.webhooks:edit
Request:
  PUT /management/v1/applications/{application_id}/webhooks

A write needs --env prod or --env staging. Run it with --dry-run first.

Body (required): --data '<json>' or --data @file.json or --data -
  confirm_token (string) Confirmation token from a prior confirmation_required response; required to actually apply the update.
  events (object) Event-name -> {enabled: true/false} map. Events omitted or set to false are disabled, except always-on default events, which stay enabled regardless.

Confirmation flow: a risky change first returns the impact and a confirm_token (body).
  Add --yes to confirm at once, answer the prompt, or resend with --confirm-token <token>.

Example:
  purchasely webhooks update --app app_xxx --data @body.json --env prod
```
