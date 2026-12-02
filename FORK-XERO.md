# xerootg/redlib

This fork runs [Nachtalb/redlib](https://github.com/Nachtalb/redlib) with a
few changes carried on top. Nachtalb's fork is the base because it still
reaches Reddit without an account: since October 2026 Reddit answers
anonymous JSON API requests with 403, and Nachtalb's backend layer serves
the same data from the Android app's GraphQL API instead. Nachtalb's
[README](README.md), [CONFIGURATION.md](CONFIGURATION.md) and commit log
describe the base (it dropped its FORK.md); this file describes ours.

## Branches

| Branch | Based on | What it is |
|---|---|---|
| `nachtalb-base` | `Nachtalb/redlib` `main` | Untouched mirror of the base. |
| `deploy` | `nachtalb-base` | What runs in production: the base with every carried branch merged in. Pushing it builds the image. |
| `port-ci` | `nachtalb-base` | `.github/workflows/fork-container.yml`: gates on fmt, clippy and offline tests, then builds amd64 and arm64 images (plain build only, a trimmed copy of the base's `main-docker.yml`). |
| `port-oidc` | `nachtalb-base` | Native OIDC login (`src/oidc.rs`), with the auth bypass CIDRs and the `/mcp` bearer token. |
| `harden-oidc` | `port-oidc` | Fixes from a security review of the OIDC gate: redirect validation, fail-closed config parsing, X-Forwarded-For handling, ID-token checks, `__Host-` cookies, bearer token limited to `/mcp`, IdP timeouts. |
| `port-mcp` | `nachtalb-base` | Model Context Protocol server at `/mcp` (`src/mcp/`), reading Reddit through the backend layer; also lists a wiki's pages from GraphQL. |
| `port-feat-multireddit` | `nachtalb-base` | `/user/<name>/m/<multi>` pages. |
| `port-fix-video-playsinline` | `nachtalb-base` | `playsinline` on every `<video>`, so iOS doesn't force fullscreen. |
| `port-fix-gallery-redirect` | `nachtalb-base` | `/gallery/<id>` redirects to the post. |
| `port-fix-account-only-errors` | `nachtalb-base` | A clear message for saved, upvoted, downvoted, hidden, r/friends and r/mod, which need an account. |
| `port-fix-hidden-profile-notice` | `nachtalb-base` | Explains empty profiles of users who hide their history. |
| `port-fix-download-audio` | `nachtalb-base` | Labels video downloads that have no audio track. |
| `port-fix-missing-comment-notice` | `nachtalb-base` | Explains permalinks to removed or missing comments. |
| `port-fix-quarantine-access` | `nachtalb-base` | Explains why quarantined subreddits are empty without an account. |
| `gate-exact-paths` | `harden-oidc` | The gate exempts exactly `/oidc/login`, `/oidc/callback`, `/oidc/logout` and `/healthz`, not every `/oidc/` path. |
| `feat-read-token` | `gate-exact-paths` | `REDLIB_READ_TOKEN`: a bearer token for in-cluster readers (mcp-reddit), GET/HEAD only, never `/settings`, `/mcp` or `/oidc`. |
| `fix-oidc-observability` | `feat-read-token` | Logs gate denials (rate-limited) and first passes per client, keeps the query string across login, and normalises request paths until they stop changing. |
| `fix-compress-dos` | `nachtalb-base` | Digest cache keys for compressed bodies, brotli off the async worker at quality 5. |
| `fix-settings-bounds` | `nachtalb-base` | Settings codes with huge length prefixes are rejected instead of aborting the process. |
| `fix-pref-validation` | `nachtalb-base` | Allowlisted preference values and subreddit names, so cookies can't carry attributes or odd API paths. A new setting needs an entry in `is_valid_pref` (`src/pref_validation.rs`). |
| `fix-cookie-parse` | `nachtalb-base` | The Cookie header is parsed once per request, numbered subscription and filter cookies are capped at 64, and comments share one copy of the preferences. |
| `fix-proxy-hardening` | `nachtalb-base` | Outbound connect and read-idle timeouts, a redirect hop limit, an allowlist of upstream headers, and proxy errors that don't name the upstream URL. |
| `fix-info-allowlist` | `nachtalb-base` | `/info` and `/info.json` show an explicit allowlist of settings, so new fields stay private by default. |
| `fix-html-charset` | `nachtalb-base` | `charset=utf-8` on every HTML response, `<meta charset>` first. |
| `fix-robustness` | `nachtalb-base` | Byte-bounded fetch and comment caches with normalised keys, no `process::exit` on OAuth refresh failure, assorted panics and parsing fixes. |
| `fix-ci-supply-chain` | `port-ci` | Actions and base images pinned by digest, a Dependabot `docker` entry, `scripts/check-fork-ci.sh`, `deny.toml` and `cargo deny --all-features check advisories` in CI. |
| `fix-ci-network-tests` | `fix-ci-supply-chain` | `scripts/network-tests.txt` and `scripts/network-tests.sh`: the gating job skips tests that call Reddit, a non-gating `live` job runs them. |
| `fix-rustsec-2026-11` | `fix-ci-network-tests` | `deny.toml` accepts the unmaintained humantime and chrono advisories (url, cookie and pulldown-cmark are already patched in the base's lockfile). |
| `port-docs` | `nachtalb-base` | This file. |

Dropped, because the base now does the same:

| Branch | Dropped | Covered by |
|---|---|---|
| `fix-safe-redirects` | 2026-12 sync | The base's local-redirect check in `redirect()` and its cross-site settings check. The base is looser in two places: a `Sec-Fetch-Site: same-site` request counts as its own, and settings links act on a GET that isn't cross-site. |
| `fix-user-listing-allowlist` | 2026-12 sync | The base requests only overview, submitted and comments user listings, and only listing sorts. With a Reddit session cookie configured it would still pass `/r/mod`, `/r/friends` and `/user/me` to the session; this fork never sets one. |
| `port-gql-http1` | 2026-12 sync | Nachtalb a45c8b9 (GraphQL over HTTP/1.1), which that branch cherry-picked. |

Every carried branch is one or more pairs of commits: a test that fails
without the change, then the change. Keep it that way, so a branch can be
dropped, rebased or offered upstream on its own.

## Syncing with Nachtalb

Carried branches are rebuilt on the new base, not merged with it, so each
stays a short, reviewable diff against Nachtalb's code:

```bash
git fetch nachtalb main
git branch -f nachtalb-next nachtalb/main
# For each carried branch: rebase it onto nachtalb-next (or onto the carried
# branch it is based on), then run the checks below. First check whether the
# base now does the same thing: apply the branch's test commits to the base;
# if they pass, drop the branch and record it in the table above.
git switch -c deploy-next nachtalb-next
git merge <each carried branch>      # in the order of the table
```

`deploy` is protected against force-pushes, so join the rebuilt tree to it
with a merge commit that takes `deploy-next`'s tree unchanged:

```bash
git branch sync-YYYY-MM "$(git commit-tree deploy-next^{tree} -p deploy -p deploy-next -m 'Sync with Nachtalb/redlib ...')"
```

Open a pull request from that branch into `deploy`, get it reviewed, and
merge it. Then move `nachtalb-base` to the new base and force-push the
rebuilt carried branches, tagging the old tips `archive/YYYY-MM/<branch>`.

Between syncs, a fix that can't wait is a pull request into `deploy` from
a new carried branch (cherry-pick Nachtalb's commit with `-x` when the fix
is theirs).

Turn on `git config rerere.enabled true`: the same conflicts come back on
every sync, and rerere replays the earlier resolution.

Conventions that keep merges small:

- Put new tests for a carried change in their own `#[cfg(test)]` module
  (or at least not at the very end of an existing one). Appending to the
  end of the same test module from two branches is the most common
  conflict.
- Add new settings in their own block in `src/config.rs`, not between
  Nachtalb's.
- Don't reformat or refactor Nachtalb's code in a carried branch.

## Checks

The same gate CI runs before it builds an image:

```bash
scripts/check-fork-ci.sh
cargo deny --all-features check advisories
cargo +stable fmt --all -- --check
cargo +stable clippy --locked --all-targets -- -D warnings
scripts/network-tests.sh check
cargo +stable test --locked -- $(scripts/network-tests.sh skip)
```

Tests that call Reddit are listed in `scripts/network-tests.txt` and
skipped by the gating job, because Reddit captchas and rate-limits GitHub's
runners; a non-gating `live` job runs them. Run them locally after a sync:
`cargo +stable test --locked -- $(scripts/network-tests.sh only)`. When you
add a test that needs the network, add it to the list (running the suite
under `unshare -rn` with loopback up shows which tests need it; ignore the
`sealed_test` tests, which fail there for unrelated reasons).

`scripts/check-fork-ci.sh` fails on an unpinned action or base image in
this fork's own files. `deny.toml` lists the accepted RustSec advisories
with reasons; delete an entry when its crate leaves the tree (cargo-deny
reports "no crate matched advisory criteria").

Use the stable toolchain: `sealed_test` doesn't build on nightly.

## Deploying

1. Push `deploy`. The "Fork container build" workflow runs the checks and
   publishes `ghcr.io/xerootg/redlib:sha-<short>`.
2. Pin the image digest in the cluster's GitOps repo
   (`configs/redlib/deployment.yaml`); Argo CD rolls it out.
3. Check the instance: `/healthz` (process up) and `/healthz/reddit`
   (whether Reddit is still answering).

## Secrets

The OIDC client secret, the session secret and `REDLIB_MCP_TOKEN` come
from a Kubernetes Secret, never from the image or the repository. They
are never serialized: `/info.json` serializes the whole config, so every
credential field must carry `#[serde(skip_serializing)]` and a test that
checks it stays out of `/info.json`. An earlier build of this fork
published all three there; treat any new credential setting the same way.

## Outlook

Reddit has announced it is moving to logged-in-only access. The GraphQL
route depends on Reddit not enforcing app attestation for anonymous
tokens, and on the persisted query hashes Nachtalb tracks. When it stops
working, `/healthz/reddit` reports it before users do.
