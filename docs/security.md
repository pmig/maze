# Security in Maze

Maze keeps a full copy of your mail on your computer, so it encrypts it. This page
explains what is protected and from whom, where the key lives, what stays in plaintext
on purpose, what to do when the key is lost, and how the CLI and agents get access.
The design is in [ADR-012](adr/0012-encryption-at-rest.md),
[ADR-017](adr/0017-account-secrets-in-the-vault.md),
[ADR-006](adr/0006-agent-interface.md) and [ADR-013](adr/0013-agent-sandbox.md).
To report a vulnerability, see [SECURITY.md](../SECURITY.md).

## What encryption at rest protects against

- **Copies of your data directory**: Time Machine and other backups, cloud sync, a
  stolen disk without FileVault. Without the key, they're unreadable.
- **Programs running as you that don't go through Maze**: scripts, agents started
  outside Maze, malware without keychain access. They can read the files, but not the
  mail in them, and the running app only answers requests with a token you approved.

It does **not** protect against root, a process that can debug Maze (signed release
builds use the hardened runtime, which blocks this), someone you allow into the
keychain item, and plaintext Maze hands out because you asked for it (below).

**Linux is weaker than macOS.** Any process running as you can read an unlocked
Secret Service collection, and with it the key. On Linux, encryption protects copies
and backups; it doesn't keep out local programs running as you.

## What is encrypted

Everything with mail content lives in `mail/` inside the data directory
(`~/Library/Application Support/mazemail` on macOS, `$XDG_DATA_HOME/mazemail` on
Linux), and all of it is encrypted:

| Data                                                 | Encryption                                                                   |
| ---------------------------------------------------- | ---------------------------------------------------------------------------- |
| Database `mazemail.db` (messages, folders, accounts, identities, account passwords and OAuth refresh tokens, API token hashes, audit log, your spelling dictionary, address books, contacts synced from Google and the addresses you wrote to, the domain index) | SQLCipher 4: AES-256 with an HMAC-SHA512 per page |
| Raw messages and attachments (`blobs/`), caches (`cache/`, also contact photos and favicons) | XChaCha20-Poly1305 in 64 KiB chunks, bound to the blob's id, after compression |
| Search index (`index/`)                              | Tantivy segments in 16 KiB XChaCha20-Poly1305 blocks                         |
| Pre-migration database backups (`backups/`)          | SQLCipher, same key                                                          |

Each part uses its own subkey, derived with HKDF-SHA256 from one 256-bit **master
key**. Encrypted files carry the id of the key that sealed them, so the key can be
rotated later.

Account passwords, SMTP passwords and OAuth refresh tokens are in the encrypted
database too, under the same master key as the mail they unlock
([ADR-017](adr/0017-account-secrets-in-the-vault.md)). Whoever can read the master key
can read all your mail anyway, so separate keychain items would add a system prompt
per account and secret but little protection. The master key is Maze's **only**
keychain item: a launch reads the keychain once. Secrets are wiped from memory after
use and never logged.

A saved account password only goes to the servers it was saved for. Changing an
account's user name or its IMAP or SMTP server (host, port or security) in Edit Account
or with `mazemail account set` needs the password again. Neither a typo nor a program
with a write token can redirect it somewhere else or onto an unencrypted connection.

API keys and tokens you paste into the agent column's sign-in card are stored the same
way (table `agent_secret`) and handed only to that agent, in its environment. Keys
written into `agent.env` in `settings.json` are plain text; the settings file says so.

## Where the key lives

- The master key is 32 random bytes, created on the first launch, read once on a
  background thread at startup and wiped from memory when Maze quits. It's the only
  thing Maze keeps in the keychain.
- **macOS**: a keychain item named "Maze storage key" (service
  `dev.mazemail.maze.storage`) in your login keychain. Signed release builds are meant
  to move it into the data protection keychain, restricted to apps signed by the Maze
  team; that needs the notarized build with its provisioning profile.
- **Linux**: an item in the Secret Service (GNOME Keyring, KWallet).
- **Development builds** use their own item (`dev.mazemail.maze-dev.storage`) and their
  own data directory, so they never touch your real store.
- `MAZEMAIL_INSECURE_DEV_KEYSTORE=1` keeps the key in a plain file next to the data,
  which protects nothing. It exists for demos and automated tests, is never the
  default, and Maze logs a warning on every start with it.

## What stays in plaintext, on purpose

- **CLI output**: whatever a token you approved asks for.
- **Exports**: the mbox or Maildir files `mazemail export` writes. Every export asks
  for your approval first.
- **The Thunderbird profile you imported from**: Maze doesn't change or delete it, and
  it still holds all your mail in plaintext.
- **Settings, keymaps and themes** in `~/.config/mazemail/`. They hold no mail content
  and no addresses; accounts and identities are in the encrypted database.
- **Logs**: Maze never logs message content, subjects or addresses.
- **Notifications**: the sender and subject of new mail, shown by your system. macOS
  keeps delivered notifications in its own database; Linux notification services may
  keep a history too. Set `notifications.content` to `"sender_only"` or `"none"` to
  leave the subject or everything out, or turn notifications off with
  `notifications.enabled`.

- **Attachments you open** in another app: a copy in a private folder
  (`$XDG_RUNTIME_DIR/mazemail/attachments` on Linux, a per-user temporary folder on
  macOS; mode 0700, refused if anyone else owns or can read it), read-only, deleted
  when Maze quits and after 24 hours if it didn't quit cleanly. Attachments you save go
  where you pick. Maze asks before opening programs and scripts.
- **Agent session folders** (`sessions/<id>/` in the data directory): the thread you
  attached to a conversation, as Markdown, because the agent has to read it. Only what
  that session was given; deleted when the session ends, leftovers at the next start.
- **Agent homes** (`agent-home/<id>/`): each agent's own configuration and login, as
  the agent writes them (Claude Code's subscription login is
  `.claude/.credentials.json` there, because the sandbox keeps it out of your keychain).
  Terminal login scripts (`agents/login/`) hold no keys.

As the features arrive, these join the list: pages you open in a browser. The
original HTML view writes nothing (see [HTML mail](#html-mail)). Maze
doesn't donate mail to Spotlight.

## HTML mail

Every HTML message goes through the same pipeline before anything shows it: Maze
parses it and runs it through a strict sanitizer (an allowlist built on `ammonia`) that
removes scripts, frames, objects and embeds, forms, `meta refresh`, `base`, every `on…`
event attribute and `javascript:` URLs, and drops known tracking pixels.

**Reader mode** draws the sanitized text natively and loads nothing remote.

**Original mode** (ADR-033) hands the sanitized page to an embedded Blitz engine, an
HTML and CSS renderer with no JavaScript engine at all, rendered offscreen into an
image inside the Maze window. The engine is locked down in layers, each of which holds
on its own:

- **No scripts.** Blitz can't run any: it has no script engine to run them with. The
  page also carries a Content-Security-Policy (`default-src 'none';
  img-src <message origin> data:; style-src 'unsafe-inline'; base-uri 'none';
  form-action 'none'`). Maze's tests load a page with a script and an `onload`
  handler into the real engine and check that neither ran.
- **Nothing reaches the network or the disk from the engine.** Blitz gets no network
  of its own: the page lives at `https://message.mazemail.localhost/m<n>/` and every
  load it asks for (the page, its images, stylesheets, frames, anything) goes to Maze.
  Maze answers the page and the message's inline (`cid:`) images from memory and
  refuses everything else; loads of a message the view has moved on from are refused
  too. Remote images are fetched by Maze, never by the engine, only when allowed.
  Form submissions never leave the page.
- **No storage.** Blitz keeps nothing: no profile directory, no cache, no cookies, no
  web storage or other web APIs. The message is never written to a file: no temporary
  HTML, no cache.
- **What Maze adds is inert.** Before the engine sees the page, Maze turns legacy
  layout attributes (`<font color>`, `cellpadding`, `valign`, …) into a style sheet of
  its own, because Blitz doesn't read them. Their values are reduced to what each CSS
  property takes (colors, font names, whole numbers, Maze's own resource URLs), so a
  message can't use them to inject CSS; the rules rank below any CSS the message
  has.
- **Links leave Maze.** A click on a link doesn't navigate the page: the engine
  reports it and Maze applies the reader's link policy (normalized targets, web links
  to your browser, `mailto:` to a new draft, every other scheme refused, a
  confirmation first for deceptive links whose text shows another domain). Hovering a
  link shows its real target, as in the reader.
- **It's an image in the window.** The engine never gets a native view: it paints
  into an offscreen buffer that Maze draws like any picture, so it can't cover dialogs
  or menus, and keyboard focus and shortcuts stay with Maze.

**Remote images** follow `reader.remote_content` (per account): `"ask"` blocks them
until you choose **Load images** (this message, once) or **Always for this sender**
(kept in the encrypted database, table `remote_content_sender`); `"never"` blocks them
even for remembered senders; `"always"` loads them. Maze fetches them with its own HTTP
client: only URLs the sanitized message references, only images, at most 5 MB each,
8 seconds at most, no cookies, no `Referer` and a generic `User-Agent`. What a sender
can still learn when you load images: that the message was opened, when, and from
which IP address (and roughly where, from that address); which images you loaded if
their URLs are unique to you. Tracking pixels Maze recognizes are dropped even then.

## Signing in with Google and Microsoft

**Sign in with Google** and **Sign in with Microsoft** use OAuth2 with PKCE in your
browser. Releases sign in with Maze's own OAuth clients: a Google Cloud client of type
"Desktop app" and a Microsoft Entra app registration, a public client without a
secret. The Google client's "secret" ships in every copy of Maze, as with every desktop
app, so it doesn't protect anything; PKCE and the loopback redirect to `127.0.0.1` do.
The sign-in and every token renewal go straight from your computer to Google or
Microsoft: Maze has no server in between and the providers' consent pages show what
Maze may access. Refresh tokens are kept in the encrypted database (above).

With your own client (`auth.google.client_id`, `auth.microsoft.client_id`), sign-ins
use that instead. Each account remembers which client it signed in with and renews only
with that one.

## Contacts from Google and Microsoft

When you connect an account's Google or Microsoft contacts
([ADR-024](adr/0024-server-owned-contacts.md), getting started:
[Google](getting-started.md#google-contacts),
[Microsoft](getting-started.md#microsoft-contacts)), Maze stores other people's data
it didn't have before: names, email and postal addresses, phone numbers,
organizations, notes and photos. All of it is encrypted like mail: the contacts in the
database (tables `contact`, `contact_person`, `contact_source`), their photos in the
blob cache. Nothing of it is logged. Disconnecting the contacts or removing the account
deletes the copy.

What leaves your computer, and to whom:

- **To Google** (`people.googleapis.com`, with the account's OAuth token): requests for
  your contacts and their changes, and the contacts you create or edit in Maze, which
  are sent there when you save them. Nothing else, and nothing from other accounts.
- **To Google's photo servers** (`lh3.googleusercontent.com` or what the photo URL
  names): one request per contact photo, about once a week, without your token,
  cookies or `Referer`, with a generic `User-Agent`. Google learns your IP address and
  which of your contacts' photos Maze loads.
- **To Microsoft** (`graph.microsoft.com`, with the account's Graph token for
  `Contacts.ReadWrite`, separate from its mail token): requests for the contacts of the
  account's Contacts folder and their changes, the contacts you create or edit in
  Maze, and one request per contact photo, about once a week. Nothing else, and
  nothing from other accounts.
- **To Microsoft for shared mailboxes** (`graph.microsoft.com`, with a third token for
  `Contacts.Read.Shared`, only when the account's `shared_contacts` setting lists
  mailboxes): read-only requests for the Contacts folder of each listed mailbox and its
  changes. Maze sends no edits and loads no photos for them.

The contacts scopes are opt-in per account and asked for with a separate consent; an
account that never connected them sends nothing of this. Restricted local API tokens
don't see more than before.

## Favicons

Maze shows a small icon for the domains in your mail and address books (the Domains
list, badges on contacts). It fetches each icon **from that domain's own website**,
never from a third-party icon service (no Google, DuckDuckGo or icon CDN learns which
domains you correspond with):

- **What leaves your computer:** for a domain such as `northwind.example`, a request to
  `https://northwind.example/` (or `https://www.northwind.example/` if that doesn't
  answer), then one or a few requests for the icon it links to on the same domain, or
  for `/favicon.ico`. The website learns that someone at your IP address looked at its
  home page and icon, nothing else: no cookies (none are kept), no `Referer`, no
  credentials, a generic `User-Agent` (`Mozilla/5.0`), nothing about you or your mail.
- **How often:** once per domain, then again after 30 days at the earliest; a domain
  without an icon is remembered as such for as long. One domain at a time, in the
  background, a few seconds apart.
- **Which domains** (`"favicons"` in `settings.json`): `"contacts"` (the default) only
  for domains of your contacts, meaning address book entries and addresses you wrote
  to; `"all"` also for domains you only received mail from (so every sender's website
  can see that Maze fetched its icon, much like a remote image would tell it you read
  its mail); `"off"` for none, and stored icons aren't shown then. Free-mail domains
  (`gmail.com`, `outlook.com`, `web.de`, …) are never fetched.
- **Hardening:** HTTPS only (also for redirects, at most three, to host names, never
  IP addresses); host names that resolve to private, loopback or link-local addresses
  are refused, as are domains outside the public suffix list (`.local`, `.internal`),
  so a sender can't point Maze at your router or intranet. Icons on other domains
  (CDNs) aren't loaded. Pages are read up to 512 KB and icons up to 256 KB, with 5 s to
  connect and 10 s per request. The icon's format is checked from its bytes; PNG, ICO,
  JPEG, GIF and WebP are decoded with size limits, SVG is rendered without scripts,
  external files or fonts. Maze keeps only a 64×64 PNG, encrypted in its cache under a
  random id; the domain index (which domains you correspond with) is in the encrypted
  database.

## Gravatar

Maze can show the picture someone registered at [Gravatar](https://gravatar.com) for
contacts without a photo of their own. It's **off by default** (`"contacts": {
"gravatar": "off" }`), because unlike favicons this asks a third party
([ADR-032](adr/0032-gravatar.md)):

- **What leaves your computer:** with `"gravatar": "contacts"`, for an address such as
  `anna@example.com`, one request to `https://gravatar.com/avatar/<hash>?s=96&d=404`,
  where `<hash>` is the SHA-256 of the trimmed, lowercase address. Gravatar (Automattic)
  learns that someone at your IP address looked up that hash. A hash of a known address
  is easy to match, so treat it as Gravatar learning which of the addresses it knows you
  correspond with. No cookies, no `Referer`, no credentials, a generic `User-Agent`
  (`Mozilla/5.0`), nothing else about you or your mail.
- **Which addresses:** only your contacts without a photo from Google or Microsoft:
  address book entries and addresses you wrote to. Never addresses you only received
  mail from, so a sender can't make Maze ask about an address.
- **How often:** when a contact's picture is first shown, then again after a week at
  the earliest; a missing picture (Gravatar answers 404) is remembered as long. Pictures
  are kept encrypted in Maze's cache, up to 1 MB each.
- **Turning it off** stops all requests at once, and pictures Gravatar gave aren't shown
  any more.

## Lost key and recovery

Maze keeps all mail in server accounts ([ADR-019](adr/0019-imap-only.md)), so `mail/` is
a copy of what's on your servers and a lost key means syncing again. What only exists
locally would be lost: uploads from an import that haven't reached the server yet, tags
and saved searches that aren't on a server, API tokens and the audit log.

If Maze finds encrypted mail but no key (a new Mac, a reset keychain, a restored
backup), it opens a dialog that can't be dismissed, with two ways out:

- **Enter recovery key**: the recovery key is the master key written as 64 characters
  in 16 groups of four (`7K2Q-…-M4XA`). Case, spaces and hyphens don't matter, and the
  last group is a checksum, so a typo is caught. The key is checked against your data
  before Maze stores it; a wrong key keeps the dialog open.
- **Start fresh and re-sync**: after a confirmation, Maze moves the unreadable data
  aside to `mail-unreadable-<time>/` in the data directory (it never deletes it) and
  creates a new, empty store.

Maze can't show you the recovery key yet (it's planned under Settings → Privacy, behind
Touch ID or your password). Until then the keychain item is the only copy of the key,
so keep the originals of anything you import until the upload has reached your server.

## Local API tokens

The CLI never opens the store; it asks the running app over a Unix socket in the data
directory (mode 0600, outside `mail/`). Details are in [cli.md](cli.md); the security
rules are:

- **Every request that touches mail needs a token.** There is no tokenless access.
  Without one, only `help`, `status`, `login` and `open` work. `open` takes only a
  `mailto:` link and shows a new message filled from it in the window: it reads no
  mail and sends nothing ([ADR-027](adr/0027-mailto-handler.md)). A program running as
  you could use it to put a prefilled message in front of you, the same as a
  `mailto:` link on a web page can.
- **You approve every token** in a dialog that shows the requesting program (path and
  parent process, from the socket's peer credentials), the profile, the scope and the
  lifetime. Tokens can't mint tokens: a program that already holds one still goes
  through the dialog.
- Tokens are 256-bit random secrets with the prefix `mazemail_s_`, stored only as a
  BLAKE3 hash, with a profile (read, triage or write), a scope (accounts,
  folders), an expiry (at most 30 days) and a label. `mazemail token revoke` revokes
  one.
- The server rejects connections from other user ids, and records every request (the
  program's pid and path, the outcome, the affected ids, never content) in the
  encrypted audit log.
- Commands that leave the store or change a lot (`import`, `export`, sending, and
  adding, enabling, disabling, deleting and running rules) ask again for each request,
  and permanent delete isn't available to tokens at all. A rule keeps acting on new
  mail after the token that asked for it is gone, which is why turning one on always
  needs your approval; rules never delete mail for good, and everything they do is in
  the audit log with the origin `rule:<id>`. A token sees only the rules of the
  accounts in its scope (and the rules for every account), and only a token for every
  account may add a rule for every account.
- A token covers every account or only the ones it was created for
  (`mazemail login --account …`).

## Agents

Agents you start yourself, outside Maze, are not sandboxed by Maze. Encryption keeps
them out of the store, and they see only what the token you gave them allows. Prefer
`read` or `triage` tokens with a short lifetime and a label.

Agents that Maze starts itself (the agent column) run in an operating system sandbox:
Seatbelt on macOS, bubblewrap on Linux (the seccomp filter against new Unix sockets is
not implemented yet). The policy hides your home directory except the agent's own home
and its session folder, never lets an agent read `mail/`, other sessions, `~/.ssh` or
the Thunderbird profile, lets it write only to its session and its own home, and allows
no Unix socket except Maze's. Agents start with an empty environment plus what Maze
sets. Each session gets its own token, revoked when it ends. Network access stays on,
because agents have to reach their model provider. No mail reaches an agent until you
start one, and an agent you start can read every account. Details in
[agents.md](agents.md).

Maze Magic (`cmd-m` in a draft) sends your draft and the conversation it replies to
to the agent you chose, which passes them to its model provider. The run gets no token, can't use tools or run commands
and isn't stored ([agents.md](agents.md#maze-magic)).

## Updates

The built-in updater only installs releases whose update manifest is signed with Maze's
Ed25519 key, checks the SHA-256 of every download against it, and on macOS requires the
new bundle to be signed by the same Apple team as the running app. It sends nothing but
a plain request with `User-Agent: mazemail/<version>`: for the manifest to
`releases.mazemail.dev` (a Cloudflare Worker that keeps no request logs) and for the
download to GitHub Releases.
