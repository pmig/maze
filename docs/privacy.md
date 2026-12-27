# Privacy policy

**Last updated:** December 17, 2026 · **Effective:** December 17, 2026

Maze is a local-first email client. It keeps your mail, contacts and accounts encrypted
on your computer and talks to your mail providers directly. There is no Maze server in
between, no Maze account and no telemetry. This policy explains the little personal
data that reaches us, what Maze sends to others when you use its features and which
rights you have. It covers the Maze app, the website mazemail.dev and the update server
releases.mazemail.dev. "We" and "us" means Philip Miglinci, who develops Maze.

## 1. Data controller and contact information

The controller under the EU General Data Protection Regulation (GDPR) for the personal
data described in this policy is:

Philip Miglinci<br>
Pyrkergasse, 1190 Vienna, Austria<br>
Email: [philip@pmig.at](mailto:philip@pmig.at)

This covers the data that reaches us: email you send us and the requests your browser
and Maze make to mazemail.dev and releases.mazemail.dev. The mail, contacts and
accounts in Maze never reach us. Maze processes them only on your computer, for you,
and you decide what happens to them.

This policy is also the notice at collection under the California Consumer Privacy Act
(CCPA), where it applies.

## 2. Personal data we collect

Very little. Maze has no account with us, no payments, no telemetry, no crash reports
and no analytics.

### A. Information you provide

- **Email to us.** When you write to [philip@pmig.at](mailto:philip@pmig.at) for
  support, with feedback or to report a vulnerability ([SECURITY.md](../SECURITY.md)),
  we get your address, your name if you include it and what you write.
- **GitHub.** Issues, discussions and pull requests on
  [github.com/pmig/maze](https://github.com/pmig/maze) are public. GitHub handles them
  under the
  [GitHub General Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

### B. Information collected automatically

- **The website.** mazemail.dev is a static site hosted by Cloudflare. To deliver a
  page, Cloudflare processes your IP address, the address of the page, your browser's
  user agent and similar request data. We have turned off request logs and analytics
  for the site. Cloudflare may still process request data to protect the site from
  attacks, under the [Cloudflare Privacy Policy](https://www.cloudflare.com/privacypolicy/).
  The site sets no cookies and loads nothing from other websites. Your choice of a
  light or dark theme is kept in your browser's local storage and never sent anywhere.
- **Update checks.** Maze checks for a new version every hour and after your computer
  wakes from sleep (`"update": { "auto": false }` checks only when you ask). It asks
  releases.mazemail.dev for the update manifest with an ordinary HTTPS request whose
  only detail about Maze is the header `User-Agent: mazemail/<version>`.
  releases.mazemail.dev runs on Cloudflare and keeps no request logs; Cloudflare sees
  your IP address and your Maze version. Maze and its updates are downloaded from
  GitHub Releases, which sees your IP address.
- **Nothing else.** Maze sends us no usage data, no crash reports and nothing about
  your mail. If opt-in crash reports come (they are on the roadmap), they will be off
  until you turn them on, and this policy will say so before they ship.

### C. Information from third parties

- **Sign in with Google and Sign in with Microsoft.** Release builds of Maze sign in
  with Maze's own OAuth clients, registered with Google and Microsoft. You sign in with
  the provider in your browser, and the provider hands the tokens to Maze on your
  computer, where they are stored encrypted. We never receive your tokens, your mail or
  your contacts. The providers' consoles show us at most aggregate figures about the
  clients, such as the number of users.

### D. Data that stays on your computer

Everything you use Maze for is processed on your computer only: your mail and
attachments, the search index, your contacts and their photos, your accounts with
their passwords and sign-in tokens, rules, settings and the agent conversations you
start. Mail data is encrypted at rest with a key kept in your system's keychain
([what is encrypted](security.md#what-is-encrypted)). Maze never logs message content,
subjects or addresses.

## 3. Legal basis for processing (GDPR)

| Purpose                                                                 | Data                                    | Legal basis                                                                               |
| ----------------------------------------------------------------------- | --------------------------------------- | ----------------------------------------------------------------------------------------- |
| Delivering the website and the update manifests, protecting them from abuse | IP address, request data, Maze version  | Legitimate interest (Art. 6(1)(f)): neither can be delivered without this data             |
| Answering your email, support requests and vulnerability reports        | Your address, your name and your message | Legitimate interest (Art. 6(1)(f)) in answering you and fixing what you report             |
| Complying with the law                                                  | What the law requires                   | Legal obligation (Art. 6(1)(c))                                                            |

We send no marketing and no newsletter, so there is nothing to consent to. We make no
automated decisions about you.

## 4. Your rights (GDPR and CCPA)

To use any of these rights, write to [philip@pmig.at](mailto:philip@pmig.at). We answer
within a month.

### Under GDPR

- **Access** to the personal data we hold about you, **rectification** and **erasure**
  (Art. 15 to 17).
- **Restriction** of processing (Art. 18) and **objection** to it (Art. 21).
- **Data portability** (Art. 20).
- **Withdrawing consent** at any time, where processing is based on consent.
- **A complaint** to a data protection authority, in particular in the EU country where
  you live or work or where you think the problem happened (Art. 77).

For the data on your computer you don't need us. Removing an account in Maze deletes
its local mail, its contacts and its saved password or sign-in (nothing changes on the
server), and deleting Maze's data directory removes everything. To withdraw Maze's
access to a Google or Microsoft account, remove the account in Maze and revoke the
access with the provider: in your
[Google Account](https://myaccount.google.com/connections), in your
[Microsoft account](https://account.live.com/consent/Manage) for personal accounts or
in [My Apps](https://myapps.microsoft.com) for work and school accounts.

### Under CCPA

- **Know** what personal information we collect, use and disclose.
- **Delete** it.
- **Opt out of its sale or sharing.** We don't sell or share personal information, for
  cross-context behavioral advertising or otherwise.
- **Non-discrimination** for using these rights.

## 5. Cookies and tracking

- **mazemail.dev** sets no cookies and uses no analytics, no tracking pixels, no fonts
  from other sites and no other third-party content. Its Content Security Policy
  blocks requests to other websites. Local storage holds only your theme choice.
- **Maze** has no telemetry. It also keeps senders from tracking you: remote images in
  mail are blocked until you allow them (`reader.remote_content`), recognized tracking
  pixels are removed even then, site icons are fetched from the domains themselves
  instead of an icon service and Gravatar is off by default. The details are in
  [HTML mail](security.md#html-mail), [Favicons](security.md#favicons) and
  [Gravatar](security.md#gravatar).

## 6. How we use your data

We use the little data that reaches us to:

- answer your email, support requests and vulnerability reports and fix what you
  report;
- deliver the website and updates and keep them secure;
- comply with legal obligations.

We don't use it for advertising, we don't profile you, we don't sell it and we don't
use it to train AI models.

### Google user data

When you sign in with Google, Maze asks for these scopes:

- `https://mail.google.com/`, to download, show, search, organize, send and delete
  your Gmail messages in Maze over IMAP and SMTP.
- `https://www.googleapis.com/auth/contacts` and
  `https://www.googleapis.com/auth/contacts.other.readonly`, only when you connect the
  account's Google contacts: to show your contacts in Maze, suggest them as recipients
  and save the contacts you create or edit in Maze to your Google account.

Data from Google APIs is stored encrypted on your computer only and used only for the
Maze features you see. It is never sent to us. It goes to others only when you send it
yourself, for example by sending a message, exporting mail or starting an AI agent in
Maze (see [section 7](#what-maze-sends-to-others-for-you)). Nobody working on Maze can
read it, because we have no access to it. Maze doesn't use it for advertising and
doesn't use it to develop, improve or train generalized AI or machine learning models.

Maze's use and transfer to any other app of information received from Google APIs will
adhere to the
[Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy),
including the Limited Use requirements.

### Microsoft user data

When you sign in with Microsoft, Maze asks for `IMAP.AccessAsUser.All` and `SMTP.Send`
(to read and send your mail), `offline_access` (to stay signed in) and, only when you
connect the account's contacts, `Contacts.ReadWrite` of Microsoft Graph, plus
`Contacts.Read.Shared` for shared mailboxes you list. The same rules apply as for
Google: the data stays encrypted on your computer and is used only for the Maze
features you see.

## 7. Sharing and disclosure

**We don't sell your personal information**, and we don't share it with anyone for
advertising.

What reaches us is handled by these providers:

- **Cloudflare, Inc.** hosts mazemail.dev and releases.mazemail.dev and processes the
  requests to them on our behalf, under its data processing terms.
- **GitHub, Inc.** hosts the source code, the issues and the downloads. What you post
  there or download from there is also governed by GitHub's privacy statement.
- **Uberspace** ([uberspace.de](https://uberspace.de), Mainz, Germany) hosts our email
  and stores the email you send to philip@pmig.at on our behalf, under the
  [Uberspace privacy policy](https://uberspace.de/en/about/privacy/).

We disclose personal data to authorities only when the law requires it.

### What Maze sends to others for you

Maze connects to these services directly from your computer, when you use the
feature. We are not involved and don't see the data; each service handles it under its
own privacy policy. Maze sends nothing to an AI provider on its own.

| Who                                                                       | When                                                                                                      | What they get                                                                                     |
| ------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Your mail providers                                                       | For every account you add                                                                                 | Your login, your mail and the messages you send, as with any mail client                           |
| Google and Microsoft                                                      | When you sign in, when Maze renews the sign-in and, if you connect them, when it syncs your contacts      | The sign-in, requests for your contacts and their photos, the contacts you create or edit in Maze   |
| The websites of domains in your mail                                      | To show their icons, by default only for your contacts' domains (`"favicons": "off"` stops it)             | Your IP address and a request for their home page and icon                                          |
| Gravatar (Automattic)                                                     | Only if you turn it on                                                                                    | Your IP address and a hash of a contact's email address                                             |
| Senders' image servers                                                    | Only for remote images you allow                                                                          | Your IP address and that you opened the message                                                     |
| The AI provider of an agent you start (such as Anthropic, OpenAI, Google or Cursor) | Only when you start an agent in Maze or use Maze Magic                                         | What the agent reads from your mail to do what you asked, under your account with that provider     |
| npm, nodejs.org, the ACP registry and Cursor                              | When Maze installs or updates an agent                                                                    | Your IP address and which agents you install                                                        |
| releases.mazemail.dev and GitHub                                          | When Maze checks for and downloads updates                                                                | Your IP address and your Maze version                                                               |

More on each of them is in [Security in Maze](security.md).

## 8. Data retention

- **Email to us** is kept as long as we need it to answer you and follow up, and
  deleted when you ask, unless the law requires us to keep it.
- **The website and the update server** keep no request logs. Cloudflare keeps request
  data only as long as its own policies require.
- **GitHub** keeps what you post until you or GitHub delete it.
- **On your computer**, your data stays as long as you keep it. Section 4 says how to
  delete it.

## 9. Data transfers

Email you send us is stored by Uberspace, a provider in Germany.

Cloudflare and GitHub are US companies with servers around the world, so data that
reaches them can be processed outside your country, including in the United States.
For transfers out of the EU and the EEA they rely on the EU-U.S. Data Privacy Framework
and on Standard Contractual Clauses. All connections to mazemail.dev,
releases.mazemail.dev and GitHub are encrypted (HTTPS). The services Maze connects to
for you (section 7) transfer data under their own terms.

## 10. Security

- Maze encrypts all mail data on disk (the database, messages, attachments, the search
  index and caches) with a key kept in your system's keychain.
- Updates are signed with Maze's Ed25519 key and checked before they are installed;
  macOS builds are signed and notarized by Apple.
- Agents that Maze starts run in an operating system sandbox that can't read the mail
  store.
- The website and the update server are HTTPS only and store nothing about you.

Please report vulnerabilities privately to [philip@pmig.at](mailto:philip@pmig.at)
([SECURITY.md](../SECURITY.md)). If you think someone got into your mail through Maze,
also change your passwords and revoke Maze's access with Google or Microsoft
(section 4).

## 11. Children's data

Maze isn't directed at children under 16, and we don't knowingly collect personal data
from them. If you think a child has sent us personal data, write to us and we will
delete it.

## 12. Changes to this policy

We update this policy when Maze changes what it sends or to whom, and change the "Last
updated" date at the top. Significant changes are announced in the release notes. Every
earlier version is in the
[history of this file on GitHub](https://github.com/pmig/maze/commits/main/docs/privacy.md).
The current version is always at [mazemail.dev/privacy](https://mazemail.dev/privacy/).

## 13. Contact us

For questions about privacy or this policy, and to use your rights:

Philip Miglinci<br>
Pyrkergasse, 1190 Vienna, Austria<br>
Email: [philip@pmig.at](mailto:philip@pmig.at)

## 14. CCPA summary table

| Category               | Examples                                            | Purpose                                                            | Sold or shared |
| ---------------------- | --------------------------------------------------- | ------------------------------------------------------------------ | -------------- |
| Identifiers            | Email address, name, IP address                     | Answering you, delivering the website and updates                  | No             |
| Internet activity      | Requests to mazemail.dev and releases.mazemail.dev  | Delivering them and keeping them secure; we don't log them          | No             |
| Device information     | Your Maze version, your browser's user agent        | Delivering the right update and page; we don't log them             | No             |
| Geolocation            | None: we don't determine where you are              | None                                                               | No             |
| Commercial information | None: Maze is free                                  | None                                                               | No             |
| Inferences             | None: we don't profile anyone                       | None                                                               | No             |
| Mail and contacts      | None: they stay on your computer                    | None                                                               | No             |
