# Releasing Maze

The maintainer checklist for cutting a release, written for the first one
(`0.1.0-alpha.1`). The process is designed in PLAN §4.15 and §4.16 and
[ADR-011](adr/0011-release-process.md); [CONTRIBUTING.md](../CONTRIBUTING.md#releases)
has the short version.

```
PR (conventional title) ──squash──▶ main ──▶ ci.yaml (lint, test, build; nothing published)
                                       └──▶ release-please.yaml: opens/updates the release PR
                                            (version.txt + CHANGELOG.md)
release PR merged ──▶ tag 0.1.0-alpha.1 + GitHub Release (prerelease)
                  ──▶ release-please.yaml starts release-artifacts.yaml on the tag:
                      build, sign, notarize, upload to the release,
                      publish manifests to releases.mazemail.dev (Workers KV)
```

Build caches: only `main` saves them (`ci.yaml`'s checks); pull requests restore
them. After saving, a job keeps only the newest cache per OS, so the repository stays
within GitHub's 10 GB. Release builds use no cache: they build from scratch, which
takes a while longer but only happens for a release.

The `.dmg` and `.tar.zst` downloads live on the GitHub Release. Only the small signed
update manifests are served from `releases.mazemail.dev`, by the `releases`
Cloudflare Worker in [`releases/`](../releases) out of a Workers KV namespace
([ADR-025](adr/0025-update-manifests-on-cloudflare.md)).

Commits that only touch `website/` or `releases/` (`exclude-paths` in
`release-please-config.json`) don't appear in the changelog and don't trigger a
release; the site and the Worker deploy on their own (`website.yaml`,
`release-worker.yaml`).

## 1. One-time repository setup

### Settings

- **General → Pull Requests:** allow only **squash merging**, with *Default commit
  message* set to **Pull request title** (or *title and description*). release-please
  reads the squashed commits on `main`.
- **Branches → `main`:** require the `CI` checks and the `Semantic PR title` check.
- **Pages:** off. The manifests used to be served by GitHub Pages from a `gh-pages`
  branch; they now come from the Worker below. Keep `mazemail.dev` under your
  account's *Settings → Pages → Verified domains*, so nobody else can claim a
  subdomain on GitHub Pages.
- **Environments `manifests`, `releases` and `website`:** each holds its own Cloudflare
  token. `manifests` (release tags only) also holds `UPDATE_SIGNING_KEY` (see below).

### Secrets (Settings → Secrets and variables → Actions)

| Secret                       | What it is                                                                                     | Used by                    |
| ---------------------------- | ---------------------------------------------------------------------------------------------- | -------------------------- |
| `UPDATE_SIGNING_KEY`         | **environment** secret of `manifests`, so only `publish-manifests` on a release tag can read it: the content of `update-key.secret` (see step 2), verbatim | `publish-manifests`        |
| `CLOUDFLARE_API_TOKEN`       | one per **environment**: `manifests` (KV only), `releases` (deploys the Worker), `website` (the site); see below | `publish-manifests`, `release-worker.yaml` |
| `CLOUDFLARE_ACCOUNT_ID`      | **repository** secret (shared with the website): the Cloudflare account ID                     | `publish-manifests`, `release-worker.yaml` |
| `GOOGLE_OAUTH_CLIENT_SECRET` | the secret of Maze's Google OAuth client ("Desktop app"); see [Maze's OAuth clients](#mazes-oauth-clients). It ships in every copy of Maze, so it isn't really secret, but it stays out of the repository | release builds |
| `APPLE_CERTIFICATE_P12`      | base64 of the **Developer ID Application** certificate with its private key, exported as `.p12` | `sign-and-notarize-mac`    |
| `APPLE_CERTIFICATE_PASSWORD` | the password of that `.p12`                                                                    | `sign-and-notarize-mac`    |
| `APPLE_TEAM_ID`              | the 10-character Apple Team ID                                                                 | signing, entitlements      |
| `APPLE_NOTARY_KEY`           | the content of an App Store Connect API key (`AuthKey_….p8`) with the *Developer* role. It only lets `notarytool` submit builds to Apple's notary service; nothing is published on the App Store | `notarytool`               |
| `APPLE_NOTARY_KEY_ID`        | that key's ID                                                                                  | `notarytool`               |
| `APPLE_NOTARY_ISSUER`        | the issuer ID of your App Store Connect API keys                                               | `notarytool`               |
| `APPLE_PROVISIONING_PROFILE` | base64 of a **Developer ID** provisioning profile for the App ID `dev.mazemail.maze`. The App ID needs no capability: every profile grants `keychain-access-groups` `<TeamID>.*`, which covers our `<TeamID>.dev.mazemail.maze` | `bundle-mac --provisioning-profile` |

```sh
base64 -i DeveloperID.p12 | gh secret set APPLE_CERTIFICATE_P12
gh secret set APPLE_NOTARY_KEY < AuthKey_ABC123XYZ.p8
base64 -i Maze_Developer_ID.provisionprofile | gh secret set APPLE_PROVISIONING_PROFILE
gh secret set UPDATE_SIGNING_KEY --env manifests < update-key.secret
```

#### Creating the Developer ID certificate and profile

Only the team's Account Holder can create a Developer ID certificate. The current one
expires on 2027-12-20. The profile depends on it, so renewing means repeating all of
this.

Work in a folder only you can read, outside any git checkout. Use macOS's
`/usr/bin/openssl`:

```sh
mkdir -m 700 maze-signing && cd maze-signing
/usr/bin/openssl req -new -newkey rsa:2048 -nodes -keyout developer-id.key \
  -out developer-id.csr -subj "/emailAddress=<you>/CN=<your name>/C=<country>"
```

1. **Certificate:** on developer.apple.com, *Certificates → + → Developer ID
   Application*, profile type **G2 Sub-CA**, upload `developer-id.csr` and save
   `developerID_application.cer` into the folder.
2. **The `.p12`:** include Apple's intermediate certificate. Without it in a keychain,
   `security find-identity -v` can't build the chain and finds no valid identity. A
   runner may not have it installed. The password file has no trailing newline, so
   the secret matches it exactly.

   ```sh
   curl -fsSO https://www.apple.com/certificateauthority/DeveloperIDG2CA.cer
   /usr/bin/openssl x509 -inform DER -in developerID_application.cer -out developer-id.pem
   /usr/bin/openssl x509 -inform DER -in DeveloperIDG2CA.cer -out developer-id-ca.pem
   /usr/bin/openssl x509 -in developer-id.pem -noout -subject   # shows (<TeamID>)
   /usr/bin/openssl rand -base64 24 | tr -d '\n' > p12-password.txt
   /usr/bin/openssl pkcs12 -export -inkey developer-id.key -in developer-id.pem \
     -certfile developer-id-ca.pem -name "Developer ID Application" \
     -passout file:p12-password.txt -out DeveloperID.p12
   gh secret set APPLE_CERTIFICATE_PASSWORD < p12-password.txt
   ```

3. **App ID** (once): *Identifiers → + → App IDs → App*, explicit bundle ID
   `dev.mazemail.maze`, no capabilities.
4. **Profile:** *Profiles → + → Developer ID* (under Distribution), App ID
   `dev.mazemail.maze`, the new certificate, named `Maze Developer ID`. Check it with
   `security cms -D -i Maze_Developer_ID.provisionprofile`: `DeveloperCertificates`
   must be the new certificate and `Entitlements` must list `keychain-access-groups`
   `<TeamID>.*`.

Set the secrets as above, keep `DeveloperID.p12` and its password in a password
manager and delete the folder. Apple has no copy of the private key: if it's lost, you
need a new certificate and profile.

What happens when secrets are missing:

- Without **all seven** Apple secrets, the macOS bundles are built and uploaded
  **unsigned**, and **no macOS update manifest** is published (the updater rejects
  bundles that aren't signed by our Team ID). The workflow warns but doesn't fail.
- Without `UPDATE_SIGNING_KEY`, no manifests are published at all.
- Without `GOOGLE_OAUTH_CLIENT_SECRET` or the variables `GOOGLE_OAUTH_CLIENT_ID` and
  `MICROSOFT_OAUTH_CLIENT_ID`, the release has no OAuth client of its own for that
  provider and signing in with it needs one from the settings. The workflow warns but
  doesn't fail.
- Without the Cloudflare secrets (or with the placeholder KV namespace id still in
  `releases/wrangler.jsonc`), `publish-manifests` fails after the assets are uploaded;
  fix it and re-run the failed job.

### releases.mazemail.dev (the `releases` Worker)

Do this once, in this order. The zone `mazemail.dev` is already on Cloudflare (see
[website/README.md](../website/README.md#one-time-cloudflare-setup)). Between steps 5 and
6 `releases.mazemail.dev` doesn't resolve for a minute; the updater treats that as "no
update right now" and tries again later.

1. **Log in locally** (OAuth with your own account, enough for everything below):

   ```sh
   cd releases
   mise run install
   wrangler login
   ```

2. **The KV namespace** `manifests` exists (created 2026-10-30) and
   its id is in [`releases/wrangler.jsonc`](../releases/wrangler.jsonc). Only for a new
   Cloudflare account: create it again and replace the id there (copy the id; don't let
   wrangler edit the file, it would add a second binding):

   ```sh
   wrangler kv namespace create manifests
   # → "id": "0123456789abcdef0123456789abcdef"
   wrangler kv namespace list   # shows it again
   ```

   Commit that (`chore(releases): set the KV namespace id`).
3. **Copy existing manifests over**, only if GitHub Pages already served some (skip it
   before the first release):

   ```sh
   git clone --depth 1 --branch gh-pages https://github.com/pmig/maze.git /tmp/gh-pages
   for f in /tmp/gh-pages/{stable,preview}/*.json; do
     key=${f#/tmp/gh-pages/}
     wrangler kv key put --binding MANIFESTS --remote "$key" --path "$f"
   done
   wrangler kv key list --binding MANIFESTS --remote
   ```

4. **Turn GitHub Pages off:** *Settings → Pages*, remove the custom domain
   `releases.mazemail.dev`, then unpublish the site (or `gh api -X DELETE
   repos/pmig/maze/pages`). The `gh-pages` branch can be deleted afterwards
   (`git push origin --delete gh-pages`).
5. **Delete the DNS record** `releases.mazemail.dev CNAME pmig.github.io` in the
   Cloudflare dashboard (*mazemail.dev → DNS → Records*). A Workers custom domain can't
   be created over an existing CNAME.
6. **Deploy the Worker once** from your machine. This creates the Worker
   `releases`, the DNS record and the certificate for `releases.mazemail.dev`
   (`routes` → `custom_domain`):

   ```sh
   mise run deploy        # wrangler deploy
   curl -sI https://releases.mazemail.dev/preview/macos-aarch64.json   # 200 or 404
   curl -sI -X POST https://releases.mazemail.dev/preview/macos-aarch64.json   # 405
   ```

7. **Two API tokens for GitHub Actions** (*My Profile → API Tokens → Create Token →
   Custom token*, *Account resources* = your account), one per job, so each can only do
   its own work:
   - **"manifests (GitHub Actions)"**: **Account · Workers KV Storage · Edit** only
     (reads and writes the manifests).
   - **"releases (GitHub Actions)"**: **Account · Workers Scripts · Edit** and **Zone ·
     Workers Routes · Edit** with *Zone resources* = `mazemail.dev` only (deploys the
     Worker and its custom domain). The KV binding needs no KV permission to deploy.
8. **Two GitHub environments**, each with its own token (the account ID is a repository
   secret, shared with the website):
   - **`manifests`**: release **tags** only (`publish-manifests` runs on the tag).
   - **`releases`**: the **`main`** branch only (Worker deploys).

   ```sh
   for env in manifests releases; do
     gh api -X PUT repos/pmig/maze/environments/$env --input - <<'JSON'
   {"deployment_branch_policy": {"protected_branches": false, "custom_branch_policies": true}}
   JSON
   done
   gh api -X POST repos/pmig/maze/environments/manifests/deployment-branch-policies -f name='*' -f type=tag
   gh api -X POST repos/pmig/maze/environments/releases/deployment-branch-policies -f name=main -f type=branch
   gh secret set CLOUDFLARE_API_TOKEN --env manifests   # the KV-only token
   gh secret set CLOUDFLARE_API_TOKEN --env releases    # the deploy token
   ```

   Each environment has its own `CLOUDFLARE_API_TOKEN` (`website`: the site's token),
   so a job only gets the token of its environment. Once all three are set, delete a
   repository-level `CLOUDFLARE_API_TOKEN` (`gh secret delete CLOUDFLARE_API_TOKEN`):
   jobs without an environment then get no Cloudflare token at all.

   Don't add required reviewers: the release would wait for an approval before its
   manifests go out.

From then on a merge to `main` that touches `releases/` deploys the Worker
(`release-worker.yaml`), and every release writes its manifests to KV. The Worker
answers `GET`/`HEAD` for `/<stable|preview>/<macos|linux>-<aarch64|x86_64>.json` with
the KV value (`Content-Type: application/json`, `Cache-Control: public, max-age=60`),
`404` for everything else and `405` for other methods. It keeps no logs (observability
off) and has no `*.workers.dev` or preview URL.

### Maze's OAuth clients

Release builds compile in Maze's own OAuth clients, so **Sign in with Google** and
**Sign in with Microsoft** work without setup ([ADR-034](adr/0034-own-oauth-clients.md)).
They come from two repository **variables** and one secret, which `release-artifacts`
passes to the build as `MAZEMAIL_BUILD_GOOGLE_CLIENT_ID`,
`MAZEMAIL_BUILD_GOOGLE_CLIENT_SECRET` and `MAZEMAIL_BUILD_MICROSOFT_CLIENT_ID`
(`auth::builtin_credentials`). Builds from source and forks have none: their users
bring their own client ID and forks register their own clients.

```sh
gh variable set GOOGLE_OAUTH_CLIENT_ID --body '1234567890-abc.apps.googleusercontent.com'
gh secret set GOOGLE_OAUTH_CLIENT_SECRET          # GOCSPX-…, pasted at the prompt
gh variable set MICROSOFT_OAUTH_CLIENT_ID --body '00000000-0000-0000-0000-000000000000'
```

Both providers want a home page, a privacy policy and the domain they are on:
`https://mazemail.dev`, `https://mazemail.dev/privacy/` and `mazemail.dev`.

**Google** (in the [Google Cloud console](https://console.cloud.google.com/), a project
of its own, say "Maze"):

1. **Google Auth Platform → Branding:** app name **Maze**, a support address, the logo
   (120 × 120 px, from `assets/icons/maze.svg`), the home page and privacy policy
   above and `mazemail.dev` as an authorized domain. Verify the domain in
   [Google Search Console](https://search.google.com/search-console) with the same
   account.
2. **Audience:** user type *External*, publishing status **In production**. In
   *Testing*, only listed test users can sign in and their refresh tokens expire after
   seven days.
3. **APIs & Services → Library:** enable the **People API** (contacts).
4. **Data access:** add the scopes `https://mail.google.com/` (restricted),
   `https://www.googleapis.com/auth/contacts` and
   `https://www.googleapis.com/auth/contacts.other.readonly` (sensitive).
5. **Clients → Create client:** type **Desktop app**, name "Maze". Its client ID and
   secret go into the variable and secret above.
6. **Verification:** submit the app. Until Google has verified it, its sign-in page
   warns that the app is unverified and Google caps the number of users. The
   restricted mail scope needs Google's
   [restricted scope verification](https://developers.google.com/identity/protocols/oauth2/production-readiness/restricted-scope-verification),
   which takes weeks, has to be renewed every year and may include a security
   assessment (CASA) by a third party. Google ties the assessment to apps whose
   servers can access the data; Maze keeps mail on your computer, but ask Google
   whether agents count.

**Microsoft** (in the [Microsoft Entra admin center](https://entra.microsoft.com/),
signed in with a work account of an Entra tenant: apps registered with a personal
Microsoft account can never be publisher verified. A free tenant will do; add
`mazemail.dev` to it as a custom domain, verified with a DNS record):

1. **App registrations → New registration:** name **Maze**, supported account types
   *Accounts in any organizational directory and personal Microsoft accounts*.
2. **Redirect URI:** `http://127.0.0.1` for *Mobile and desktop applications* (Maze
   listens on a random port; Microsoft ignores the port for loopback addresses). The
   portal's redirect URI box refuses `http` with `127.0.0.1`, so set it in
   **Manifest**: `"publicClient": { "redirectUris": ["http://127.0.0.1"] }`, then
   **Save**. **Authentication** then lists it under *Mobile and desktop applications*.
   No client secret: it's a public client.
3. **API permissions** (delegated): `IMAP.AccessAsUser.All` and `SMTP.Send` of *Office
   365 Exchange Online*, `offline_access`, `Contacts.ReadWrite` and
   `Contacts.Read.Shared` of *Microsoft Graph*.
4. **Branding & properties:** the logo, the home page and privacy policy above and
   the publisher domain `mazemail.dev`.
5. **Publisher verification:** link a Microsoft AI Cloud Partner Program ID (free).
   The program verifies an organization (a legal business) and the email domain of
   its account has to be a verified domain of the tenant. Without it, the consent page says "unverified" and many organizations don't let
   their users consent to the app: an administrator has to.
6. The **Application (client) ID** from the overview page goes into the variable above.

Changing a client later only affects new sign-ins: every account keeps the client it
signed in with and renews only with that one. Accounts of a client that is gone (not
in the release and not in their settings) have to sign in again, so keep the clients.

## 2. The update signing key

Do this once, before the first release, because the public key is compiled into the
binary.

```sh
cargo xtask gen-update-key --out-dir ~/maze-update-key
# private key: ~/maze-update-key/update-key.secret  (mode 0600)
# public key:  ~/maze-update-key/update-key.pub
```

1. Store `update-key.secret` as the secret `UPDATE_SIGNING_KEY` of the `manifests`
   environment (`gh secret set UPDATE_SIGNING_KEY --env manifests < update-key.secret`)
   and keep an offline backup in a password manager. Then delete the local copy.
2. Add the line from `update-key.pub` to
   [`crates/auto_update/keys/update_public_keys.txt`](../crates/auto_update/keys/update_public_keys.txt)
   in a PR (`chore(auto_update): add the update signing key`) and merge it **before**
   the release PR. While that file is empty, release builds can't verify manifests and
   the updater stays disabled.
3. To rotate later: add the new key as a second line, ship a release signed with the old
   key, then switch the secret to the new key and remove the old line.

### Check the updater locally

`cargo xtask update-e2e` (macOS, a few minutes) runs the update end to end without real
signing: it generates a throwaway key, builds two bundles of Maze with it
(`0.0.1-e2e.1` and `0.0.1-e2e.2`, preview channel, in `target/update-e2e`), serves a
signed manifest and the newer `.app.tar.zst` from a local server, lets the older bundle
update itself (`mazemail --check-update-once`, debug builds only, code signature check
skipped) and checks the swap, the kept previous version and a rollback. `--keep` keeps
the work directory; debug builds of the app also take `MAZEMAIL_UPDATE_BASE_URL` and
`MAZEMAIL_UPDATE_SKIP_CODESIGN=1` to try the title bar flow against such a server.

## 3. Cut the release

1. **Check the version.** release-please keeps a PR named like
   `chore(main): release 0.1.0-alpha.1` open. With `bump-patch-for-minor-pre-major` and
   the starting version `0.0.0`, its first proposal may not be `0.1.0-alpha.1`. If it
   isn't, pin it: add `"release-as": "0.1.0-alpha.1"` to the `"."` package in
   `release-please-config.json` in a `chore:` PR, and remove it again after the
   release. (A `Release-As: 0.1.0-alpha.1` footer in a squashed commit's body works
   too.)
2. **Read the release PR.** `version.txt` must say `0.1.0-alpha.1`, and `CHANGELOG.md`
   should read well; edit the PR if needed. release-please opens it with the built-in
   `GITHUB_TOKEN`, and a PR opened that way starts no workflows, so the required `CI`
   and `Semantic PR title` checks don't run on their own: **close and reopen the PR**
   to start them.
3. **Merge the release PR.** release-please creates the tag `0.1.0-alpha.1` (no `v`)
   and a GitHub **prerelease**, which puts it on the `preview` channel, then starts
   `Release artifacts` on the tag (a tag created with `GITHUB_TOKEN` doesn't trigger
   it by itself). If that step ever fails, start it by hand:
   `gh workflow run release-artifacts.yaml --ref refs/tags/0.1.0-alpha.1`.
4. **Watch `Release artifacts`** (`gh run watch`):
   - `Determine channel`: the tag matches `version.txt`, the channel is `preview`, and
     the signing secrets are complete (check its warnings).
   - `Build`: macOS aarch64 and x86_64 (bundle, sign, notarize, staple, `.dmg` and
     `.app.tar.zst`) and Linux x86_64 and aarch64 (`.tar.zst`), each uploaded to the
     release.
   - `Publish update manifests`: reads the published manifests from KV, writes
     `preview/<os>-<arch>.json`, signed, and puts the changed ones into KV with one
     `wrangler kv bulk put`, last, so no manifest ever points at a missing file.
5. **If a job fails**, fix the cause and re-run the failed jobs (`gh run rerun --failed`).
   Uploads use `--clobber`, and manifests are only published when every build
   succeeded.

## 4. Smoke test

On a Mac that never had Maze (or after removing it and its keychain item):

- [ ] The release has eight assets: `Maze-0.1.0-alpha.1-macos-{aarch64,x86_64}.{dmg,app.tar.zst}`
      and `mazemail-0.1.0-alpha.1-linux-{x86_64,aarch64}.tar.zst`.
- [ ] `https://releases.mazemail.dev/preview/macos-aarch64.json` (and the other three)
      loads over HTTPS, says `"version": "0.1.0-alpha.1"`, and its `sha256` matches
      `shasum -a 256 Maze-0.1.0-alpha.1-macos-aarch64.app.tar.zst`.
- [ ] The `.dmg` opens with a window showing Maze and the Applications link; drag Maze
      to Applications.
- [ ] `spctl --assess --type execute -vv /Applications/Maze.app` says *accepted*,
      *source=Notarized Developer ID*; `codesign -dv /Applications/Maze.app` shows our
      Team ID; `xcrun stapler validate /Applications/Maze.app` succeeds.
- [ ] Maze opens without a Gatekeeper warning; the Dock shows the Maze icon and the menu
      bar says **Maze** (About Maze, Hide Maze, Quit Maze).
- [ ] `defaults read /Applications/Maze.app/Contents/Info.plist` shows
      `CFBundleIdentifier = dev.mazemail.maze`, `MazeVersion = 0.1.0-alpha.1` and the
      `mailto` URL scheme.
- [ ] First launch creates the keychain item "Maze storage key" and
      `~/Library/Application Support/mazemail/` with `mail/` inside. After adding an
      account and restarting, Keychain Access shows no other Maze item (service
      `mazemail`), and a start asks the keychain at most once (ADR-017).
- [ ] `/Applications/Maze.app/Contents/MacOS/mazemail --version` prints
      `mazemail 0.1.0-alpha.1`; `mazemail status` shows the app running.
- [ ] `eval "$(mazemail login --profile triage)"` shows the approval dialog; after
      *Allow once*, `mazemail import <some.mbox> --account <id>` (approve again)
      uploads it into a new folder of an IMAP test account, and after the next sync
      `mazemail search <word>` and `mazemail show <id>` find and render the mail.
- [ ] With no `auth` in `settings.json`, **Sign in with Google** and **Sign in with
      Microsoft** in **Add Account** open the providers' consent pages showing
      **Maze** and the accounts sync. `Determine channel` didn't warn about the OAuth
      clients.
- [ ] Importing a Thunderbird profile brings over its IMAP accounts (POP3 accounts and
      Local Folders are listed as skipped), and an IMAP account syncs.
- [ ] Quitting Maze (`cmd-q`) ends the process and removes `mazemail.sock`; the next
      start opens the same mail without asking for anything.
- [ ] Linux: `tar --zstd -xf mazemail-0.1.0-alpha.1-linux-x86_64.tar.zst` and
      `mazemail.app/install.sh`; Maze shows up in the app launcher with its icon,
      `mazemail --version` prints `mazemail 0.1.0-alpha.1`,
      `ldd ~/.local/mazemail.app/bin/mazemail` finds libxkbcommon in
      `~/.local/mazemail.app/lib`, and the app starts and stores its key in the Secret
      Service.

## 5. After the release

- Remove a temporary `release-as` from `release-please-config.json`.
- Edit the GitHub Release notes if the generated changelog needs context (what works,
  what doesn't, known issues).
- A broken release: mark the GitHub Release as such and put the previous release's
  manifests back into KV (below), so the updater stops offering it; fix forward with
  the next release.

## 6. Inspecting and rolling back manifests

The KV namespace is the only copy of the published manifests; KV keys are the URL paths
without the leading slash. From `releases/` after `wrangler login` (or with
`CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` set):

```sh
cd releases
wrangler kv key list --binding MANIFESTS --remote
wrangler kv key get --binding MANIFESTS --remote preview/macos-aarch64.json
curl -s https://releases.mazemail.dev/preview/macos-aarch64.json   # what clients get
```

To roll a channel back, put a manifest of an older release back for every platform.
Either keep a copy before each release (`wrangler kv key get … >
preview-macos-aarch64.json`), or regenerate the previous release's manifests from the
repository root with its assets and the signing key (from your password manager):

```sh
gh release download 0.1.0-alpha.1 --dir /tmp/assets --pattern '*.tar.zst'
TAG=0.1.0-alpha.1 CHANNEL=preview COMMIT=<its commit, 7 chars> \
  KEY_FILE=/path/to/update-key.secret ASSET_DIR=/tmp/assets MANIFEST_DIR=/tmp/manifests \
  script/generate-manifests
```

Then, from `releases/`:

```sh
wrangler kv key put --binding MANIFESTS --remote preview/macos-aarch64.json --path /tmp/manifests/preview/macos-aarch64.json
# or all at once: [{"key": "preview/macos-aarch64.json", "value": "<manifest JSON>"}, ...]
wrangler kv bulk put --binding MANIFESTS --remote manifests.json
```

Clients see the change within a couple of minutes (KV propagation plus the 60-second
`Cache-Control`). An installed newer version is never downgraded: the updater ignores a
manifest older than what's running, so a rollback only stops new installs of the bad
release. The next release's `publish-manifests` compares against what is in KV, so
after a rollback it publishes normally. `wrangler kv key delete --binding MANIFESTS
--remote <key>` withdraws a platform completely (the updater then gets a 404).

