# Release

1. Set the version in `crates/purchasely/Cargo.toml` and commit it.
2. Push the matching `v<version>` tag. Pull requests also build all five targets.
3. `.github/workflows/release.yml` calls `.github/workflows/build.yml`. The matrix builds darwin-arm64, darwin-x64, linux-x64, linux-arm64 and windows-x64 (the CLI and its launcher). It strips and ad hoc signs macOS binaries, and checks the file architecture. It runs `--version` on available target runners. It packs and smoke checks the release before publishing. Linux binaries use static musl.
4. The release workflow publishes immutable GitHub assets, then deploys the checked files to Pages with `npx --yes wrangler@4.148.0 pages deploy out --project-name=purchasely-cli --branch=main`.
5. For stable versions after 0.9.0, the workflow verifies each immutable asset against `SHA256SUMS`, renders `Formula/purchasely.rb`, checks it with `ruby -c`, and commits it to `main` as `chore(formula): purchasely <version>`. The bridge release has no formula. Install with `brew tap purchasely/cli https://github.com/Purchasely/cli`, `brew trust purchasely/cli` (Homebrew 7 and later refuses a formula from an untrusted tap) and `brew install purchasely`.

`scripts/pack-release.sh` writes target archives containing `bin/purchasely`, the man page, `README.md`, `LICENSE` and the native `install.sh`. For Windows it writes `purchasely-<version>-windows-x64.zip` (`purchasely.exe`, `purchasely-launcher.exe`, `install.ps1`, `LICENSE`, flat) and `install.ps1`. Both are listed in `SHA256SUMS`. `latest.json` gets a `windows_x64` key (`name`, `sha256` of the zip). The `windows-acceptance` job of `build.yml` installs that zip on `windows-latest` from a local folder. The bridge mode creates the 0.9.0 legacy archive for existing managed installs. During the first two stable native releases, Pages also serves that bridge archive. In that window `latest.json` keeps `version` at `0.9.0`, with the native version in `native`. From the third stable native release, the site publishes only the current native release.

The workflow attests the release archives, `install.sh` and `install.ps1`; verify an asset with `gh attestation verify <file> -R Purchasely/cli`. The Pages snapshot contains the landing page, `reference.html`, `install.sh`, `install.ps1`, `latest.json`, `SHA256SUMS`, `_headers` and the target archives. The packer rejects output over the 24 MiB bridge safety threshold. `install.sh` has the `HOST` and bridge version written into it by the packer.

Every action is pinned to a commit SHA. The wrangler version is pinned in the deploy command. Repository secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` are required for Pages deployment.

A failed release is corrected with a new version and tag. Never move a published tag or rebuild its immutable assets.
