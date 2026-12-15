# ADR-034: Maze's own OAuth clients for Google and Microsoft

- **Status:** Accepted
- **Date:** 2026-12-15

## Context

Signing in with Google or Microsoft (OAuth2 with PKCE, PLAN §4.6) needs an OAuth client
registered with the provider. Until now Maze shipped none (CONCEPT §6): everybody
created a Google Cloud client or a Microsoft Entra app registration and put its ID into
`settings.json` (`auth.google.client_id`, `auth.microsoft.client_id`). That is fine for
developers, but most people can't do it. For Outlook.com and Microsoft 365, which don't
accept passwords over IMAP, the browser sign-in is the only way in. Thunderbird ships
clients of its own and they belong to Mozilla.

The settings never said which client an account had signed in with: renewals used
whatever the settings said at the time. A refresh token only works with the client it
was issued to, so changing the client broke every account signed in with the old one.

## Decision

Release builds sign in with **Maze's own clients**: a Google Cloud client of type
"Desktop app" and a multi-tenant Microsoft Entra app registration that also takes
personal accounts (a public client without a secret). `auth::builtin_credentials` reads
them at build time from `MAZEMAIL_BUILD_GOOGLE_CLIENT_ID`,
`MAZEMAIL_BUILD_GOOGLE_CLIENT_SECRET` and `MAZEMAIL_BUILD_MICROSOFT_CLIENT_ID`, which
`release-artifacts.yaml` fills from repository variables and a secret
(docs/releasing.md). They aren't in the repository: builds from source and forks have
none, so a fork doesn't sign in as Maze and nobody's push trips over secret scanning.

**Your own client still wins:** a client ID in the settings is used for new sign-ins
instead of Maze's.

**Accounts remember their client.** An OAuth account keeps the client ID it signed in
with (`oauth_client_id` in its config, next to `oauth_tenant`) and renews only with
that client, if it is still the configured or the built-in one
(`ProviderRegistry::client_for_account`). Otherwise the account asks to sign in again.
Accounts of earlier versions have no client ID stored and use the current client, as
before.

## Consequences

- Sign in with Google and Microsoft works out of the box in releases; the settings are
  only for people who want their own client.
- The Google client's "secret" ships in every copy, like every desktop app's. It
  protects nothing; PKCE and the loopback redirect do.
- Google treats `https://mail.google.com/` as a restricted scope. Until Maze's app is
  verified, Google warns on its sign-in page and caps the number of users. Verification
  takes weeks, has to be renewed every year and may require a third-party security
  assessment (CASA). It also needs a privacy policy on mazemail.dev and the domain
  verified with Google.
- Microsoft: without publisher verification (a Microsoft AI Cloud Partner Program ID),
  many organizations don't let their users consent to the app and an administrator
  has to.
- Switching between Maze's client and your own is safe: existing accounts keep theirs
  and **Sign in with … again** moves an account to the current one. Removing a client
  that accounts still use makes them sign in again; so does a release that drops
  Maze's client, which is why the clients are kept once they ship.
- Users of a build without clients (source builds) get the same message as before,
  naming the setting to fill in.
