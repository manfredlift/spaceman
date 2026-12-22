# Running the personal fork

## Build and promotion

Keep the public fork's default branch on `automation`. Its history is separate from the
application, so inherited CI, Blacksmith, AWS, release and website deployment definitions
are absent here. Keep them disabled. GitHub lists the active workflows with
`gh workflow list --all --repo manfredlift/spaceman`. Never push directly to dev or run
upstream release workflows. The application source retains upstream files verbatim, including
the workflow definitions. The sync token's pushes do not normally trigger other workflows.
A branch rule on dev must permit the bot's leased non-fast-forward updates.

The [workflow](https://github.com/manfredlift/spaceman/actions/workflows/sync.yml) runs on
push, dispatch and at minute 17 every six hours UTC. Public fork schedules can be disabled
after 60 days of inactivity. Check Actions if the scheduled runs stop. Enable GitHub
**Settings → Notifications → System → Actions** email for failed runs. The run summary
and logs are the failure report. Fork issues are disabled, so no automated issues or PRs
are created. A push may supersede an older pending run.

```sh
repo=manfredlift/spaceman
gh run list --repo "$repo" --workflow sync.yml
gh workflow run sync.yml --repo "$repo" --ref automation -f dry_run=true -f force=true
# Freeze future promotions. Cancel an already running promotion separately.
gh variable set SPACEMAN_SYNC_ENABLED --body false --repo "$repo"
# Resume and validate immediately.
gh variable set SPACEMAN_SYNC_ENABLED --body true --repo "$repo"
gh workflow run sync.yml --repo "$repo" --ref automation -f dry_run=false -f force=true
```

The default is enabled when the variable is absent. Only a successful validation can
promote. An unchanged upstream SHA, automation revision and manifest skip macOS. A manual
forced run can revalidate identical inputs. Validation uses the pinned Rust toolchain
(1.100.0 at bootstrap), locked Rune dependencies, Xcode 26, cargo-audit, the full
`scripts/check --no-web` suite and an unsigned build. It validates both arm64 executables,
icons and plist. The installer tests use fixtures. No live window tests or installs run.
Only standard hosted runners are used. The Git bundle expires after one day.

If the macOS 15 Apple Silicon runner is not acquired, a manual run can select
`-f runner=macos-26` or `-f runner=xcode-27` for another standard Apple Silicon image.
The validation job's `timeout-minutes` starts once a runner is executing it; increasing
it does not extend the hosted runner allocation window. If Xcode 26.3's `actool` fails
with missing CoreMedia symbols or an `AssetCatalogAgent-AssetRuntime` disconnect after
compilation, repeat a dry run on `macos-26` with its image-default Xcode before changing
the scheduled runner. To diagnose macOS compilation and tests while Apple Silicon
runners are unavailable, select `-f runner=macos-26-intel`.
Intel jobs are diagnostic only, even when `dry_run=false`. The scheduled runs use macOS 15.

Promotion checks the artifact ID and digests, exact tested commit, upstream, pins, automation,
previous dev and state, without checking out candidate files. It pushes all refs atomically
with explicit leases. Old tags stay put. The state branch records previous and current
SHAs, tags, patch order, digests, time, checks and a run URL in `build.json`. Read history with
`git log origin/mf-state` and `git show origin/mf-state:build.json`. Tags are append-only by
convention. Configure a GitHub tag ruleset disallowing updates and deletion for stronger protection.

If upstream changes workflow files, promotion stops before any privileged push. Review
`git diff origin/dev upstream/dev -- .github/workflows`. On this fork the built-in token
successfully created a tag and atomically updated disposable refs with leases, including
non-fast-forward updates. GitHub rejected the workflow-file edit in the same test.
[Permission probe](https://github.com/manfredlift/spaceman/actions/runs/51017505414)

Do not grant a broad PAT. For an approved change, use a fork-only
GitHub App with Contents and Workflows write in a protected environment, review and
adjust the workflow-diff guard in `scripts/sync` for that exact change, and revalidate.
Keep inherited workflows disabled before using an App token, whose pushes can trigger CI.
A rewritten history or unexpected dev SHA also requires investigation. Reconcile against the
last tagged commit rather than deleting state or force-pushing through the guard.

## Local checkout and patch maintenance

Use a permanent, non-shallow clone. The updater worktree depends on it.

```sh
git clone https://github.com/manfredlift/spaceman.git "$HOME/spaceman"
cd "$HOME/spaceman"
git remote add upstream https://github.com/anomalyco/spaceman.git
git fetch upstream dev
git remote -v
git config remote.pushDefault origin
git config rerere.enabled true
git config rerere.autoupdate true
python3 scripts/test-sync
scripts/sync assemble ../candidate-packet --force
git fetch ../candidate-packet/source.bundle refs/heads/candidate
git worktree add --detach ../candidate-review FETCH_HEAD
(cd ../candidate-review && git rev-parse HEAD && scripts/check --no-web)
```

Use a new output directory each time. Assembly requires a clean, published automation
revision. The isolated replay ignores local rerere resolutions. Keep manual resolutions in
the topic branch. Guard your Git author address before pushing to this public fork.

```sh
git fetch upstream dev
git worktree add --no-track -b fix/example ../fix-example upstream/dev
cd ../fix-example
# Edit the implementation, tests, README and docs. Review the staged diff.
git add -p
git diff --cached
scripts/check --no-web
git commit -m 'fix: describe the change and reference the upstream issue'
git push -u origin fix/example
git rev-parse HEAD
cd "$HOME/spaceman"
```

Append a unique name, branch, full SHA and issue URL to `patches.json` in application order.
Commit and push to automation. Moving an existing branch never changes the pinned source.
To revise a patch without rewriting history, use a fresh `fix/` or `feat/` branch based on
upstream dev, cherry-pick the old pin, resolve and squash into one commit there. Only
replace the manifest entry once tests pass. Use the topic branch alone for an upstream
PR after approval. Never submit the assembled branch.

Conflict or empty pick? Open the failed run's summary. It includes the upstream comparison,
prior dev, failed pin, paths and replay commands. An agent can work in the temporary clone
with that report. Check `git status` and inspect each changed file and the upstream history.
Do not skip an empty pick automatically. Verify the corresponding upstream behavior and
regression tests, then remove the entry, push automation, and wait for a new passing tag
before retiring the branch. To undo a bad pin, revert the manifest change on automation.

## Mac preflight

Apple Silicon, macOS 14 or later for the app. Source builds require a Mac supporting full
Xcode 26 with its SDK and icon tooling, Git, Python 3 and rustup. Check work-device policy.
Keep all personal state, signing material and diagnostic logs out of Git.

```sh
cd "$HOME/spaceman"
git pull --ff-only origin automation
scripts/mac status
xcodebuild -version
xcrun --sdk macosx --show-sdk-version
rustup toolchain install 1.100.0 --component rustfmt,clippy
security find-identity -v -p codesigning
git fetch origin --tags
git tag -l 'mf-*' --sort=-creatordate | head
```

Review app paths, the CLI and all package managers first. Stop any existing local
updater and save the old app and state **before** removing any cask. Quit Spaceman normally
and verify parked windows have returned. Preserve the recovery journal. Quit AeroSpace
and all other window managers and prevent their automatic restart while testing.

```sh
scripts/mac pause
umask 077
backup=$(mktemp -d "$HOME/spaceman-private.XXXXXXXX")
echo "$backup"
support="$HOME/Library/Application Support/Spaceman"
if test -d "$support"; then ditto "$support" "$backup/support"; fi
if test -f "$support/config.toml"; then cp -L "$support/config.toml" "$backup/config.toml"; fi
if test -d /Applications/Spaceman.app; then ditto /Applications/Spaceman.app "$backup/Spaceman.app"; fi
```

Only if the corresponding cask manages the current app, use
`brew uninstall --cask anomalyco/tap/spaceman` or `brew uninstall --cask anomaly-spaceman`.
The bare `spaceman` cask can be an unrelated utility. Review any legacy Pane files because
the upstream installer removes them. Ensure no other installer is active.

## Installation and updates

```sh
cd "$HOME/spaceman"
scripts/mac install
scripts/mac status
codesign -dr - /Applications/Spaceman.app
"$HOME/.local/bin/spaceman" ctl status
```

The helper checks the latest dev against its recorded tag, pauses updates, takes a
private backup of the bundle and config, runs upstream `scripts/dev --once` in a detached
worktree, verifies installed signatures and binary equality, then records the installed SHA.
Manual installs leave updates disabled.
For the work Mac, select a specific tag and leave it pinned. To upgrade either Mac manually,
run `scripts/mac install` again or pass the chosen tag.

Before following automatically, grant Accessibility if prompted, record the designated
requirement and run two consecutive upgrades to different validated revisions. After
each, confirm no new grant is needed, verify `ctl status`, switch away and back, and
check parked windows restore. Compare the requirement and SHA each time. A signing
identity or team change can invalidate the grant. This must be verified on **each** Mac.

```sh
# Personal Mac only, after testing, from an install of the latest validated revision.
scripts/mac follow
cat ~/.local/share/spaceman/installed-rev
git ls-remote origin refs/heads/dev
tail -n 80 ~/.local/share/spaceman/updater.log
launchctl print "gui/$(id -u)/anomaly.spaceman.updater"
scripts/mac pause
# To resume after a pin, install the latest approved revision, then run scripts/mac follow.
```

The LaunchAgent at `~/Library/LaunchAgents/anomaly.spaceman.updater.plist` runs the upstream
script in `~/.local/share/spaceman/updater`. It polls origin/dev every 30 s, waits 180 s
of quiet (maximum 600 s), builds locally and waits for 120 s of idle with the display awake
and unlocked. The installer restores parked windows before the swap. A failed SHA goes to
`installed-rev.failed` and the process waits for dev to change. After fixing the cause,
run `scripts/mac retry` with the agent still loaded. Pausing uses both disable and bootout
so it survives logout. A server freeze alone does not stop a queued local installation.
The updater trusts all code on dev. Control write access to this fork.

## Rollback and return to official builds

```sh
cd "$HOME/spaceman"
scripts/mac pause
git fetch origin --tags
git show origin/mf-state:build.json
git tag --list 'mf-*' --sort=-creatordate | head
read -r -p 'Known-good mf tag: ' tag
scripts/mac install "$tag"
scripts/mac status
```

An explicit tag uses its own promotion record, so recovery still works if dev drifts
from the latest known-good revision. Use Bash for these commands. Before a downgrade,
restore a compatible scalar config and
workspace state from a private backup while the agent is stopped and windows are restored.
Preserve symlink targets. Never delete `parked-windows.json` to fix recovery. After rollback,
check Accessibility, workspace focus and window restoration. Keep the LaunchAgent paused
until the regression is fixed. Freeze server promotion separately if needed.

To return to official Spaceman, pause the updater, quit Spaceman with
`"$HOME/.local/bin/spaceman" ctl quit`, confirm all windows are restored and the agent exited,
and restore compatible config and workspace state. Move the personal bundle aside and only
move the CLI link if it points into that bundle. Use a fresh private backup directory.

```sh
backup=$(mktemp -d "$HOME/spaceman-personal.XXXXXXXX")
mv /Applications/Spaceman.app "$backup/"
if test "$(readlink "$HOME/.local/bin/spaceman")" = /Applications/Spaceman.app/Contents/MacOS/spaceman; then
  mv "$HOME/.local/bin/spaceman" "$backup/"
fi
brew install --cask anomalyco/tap/spaceman
open /Applications/Spaceman.app
```

Recheck Accessibility after changing signing teams. Leave the source updater disabled.

## Signing and distribution decision

Use a stable **Developer ID Application** identity on both machines if available and authorized.
Upstream discovers the first such identity or accepts the full certificate name through
`SPACEMAN_CODESIGN_IDENTITY`. The LaunchAgent does not inherit terminal exports. Confirm it
chooses the same identity before enabling it. The upstream build signs both binaries and
the bundle with a secure timestamp and hardened runtime. Local source builds clear the
release stamp, so the official updater is disabled in `src/updater.rs`.

| Option | Cost and maintenance | Compatibility and verification |
| --- | --- | --- |
| Existing Developer ID | No additional membership if already covered | Upstream installer and updater work by design. Test permissions on each Mac. |
| Personal Apple Developer Program | Recurring annual membership | Same workflow with a personal team. Keep keys in local Keychains. |
| Local certificate | No membership fee, separate trust setup on both Macs | Requires a signing patch and local trust. No public Gatekeeper assurance. Accessibility persistence unverified. |
| Ad hoc | Free, no durable signing identity | Requires bypassing the upstream identity selection. Rebuilds may lose Accessibility trust. Avoid for unattended updates. |
| Unsigned CI plus local signing | Saves compilation but still needs trusted provenance and a local identity | Requires a new updater, checksum and exact artifact verification, signing inside out and strict verification before installing. |

No binary distribution or personal tap initially. Neither removes the signing problem.
A cask replacement can bypass parked-window restoration and duplicate the updater. For
future distribution, isolate signing from builds, notarize, staple, verify with Gatekeeper
and strict codesign after extraction, include license, SHA256SUMS and build metadata and
retain rollback tags. Never use upstream release credentials or endpoints.

## Feature checks

Test the viewer bundle with `windows = "all"` as in the patched configuration guide.
Check route to B, parking, restoration, Dock activation, auxiliary panels and a 1×1
helper in a live seamless session. A separate Dock husk and missing AX windows are outside
the classification fix. Verify float and tile individually. On both desks, verify actual
display IDs with `spaceman displays`, inspect `spaceman workspaces list --json`, unplug and
reconnect, then move via the shortcut, Settings and CLI. Confirm other-desk entries survive
and fallback alone never rewrites TOML. Keep the default managed-display scope.
