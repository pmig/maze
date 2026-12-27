//! The command registry: every `mazemail` command defined once (PLAN §4.11).
//!
//! Each [`CommandSpec`] holds the wire name, the CLI path, help text, examples, the
//! [`Permission`], the JSON Schemas of arguments and output, and how to print the
//! output for people. The same registry drives:
//!
//! - the server's dispatcher (permissions, argument parsing into [`Command`]),
//! - the CLI ([`cli::augment`] builds the clap tree, [`cli::CliCommand`] turns parsed
//!   arguments into a request, [`render::render_human`] prints tables),
//! - AGENTS.md and `mazemail help agents` ([`agents_md`]).

mod agents_md;
pub mod args;
pub mod cli;
mod command;
pub mod output;
pub mod render;
mod shape;

use schemars::{JsonSchema, Schema};

pub use agents_md::agents_md;
pub(crate) use command::parse_args as parse_wire_args;
pub use command::{ArgsError, Command};

use crate::permission::{Access, Permission, access};
use crate::token::Profile;
use args::*;
use output::*;

/// One command.
#[derive(Debug, Clone, Copy)]
pub struct CommandSpec {
    /// Wire name (`search`, `draft.create`).
    pub name: &'static str,
    /// Words after `mazemail` (`["draft", "create"]`).
    pub path: &'static [&'static str],
    /// One-line summary (clap `about`).
    pub summary: &'static str,
    /// Longer help (clap `long_about`, AGENTS.md).
    pub help: &'static str,
    /// Permission class.
    pub permission: Permission,
    /// Whether a token is needed. Only `help`, `status`, `login` and `token create`
    /// work without one.
    pub requires_token: bool,
    /// Whether the command reads or changes mail (and so needs at least one account in
    /// the token's effective scope).
    pub touches_mail: bool,
    /// Example invocations.
    pub examples: &'static [Example],
    /// JSON Schema of the wire arguments.
    pub args_schema: fn() -> Schema,
    /// JSON Schema of what `--json` prints.
    pub output_schema: fn() -> Schema,
    /// How the CLI prints the output without `--json`.
    pub human: Human,
}

/// An example invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Example {
    /// The shell command.
    pub command: &'static str,
    /// What it does.
    pub description: &'static str,
}

/// How the CLI prints a command's output for people.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Human {
    /// An array of objects as a table.
    Table(&'static [Column]),
    /// One string field of an object, verbatim.
    Field(&'static str),
    /// An object as `key: value` lines.
    Fields,
}

/// A table column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column {
    /// Header.
    pub header: &'static str,
    /// Field path in each row (`id`, `scope.accounts`).
    pub field: &'static str,
}

impl CommandSpec {
    /// The command as typed after `mazemail` (`draft create`).
    pub fn cli_name(&self) -> String {
        self.path.join(" ")
    }

    /// Whether the local API answers the command itself instead of `mazemail_core`.
    pub fn is_builtin(&self) -> bool {
        !Command::NAMES.contains(&self.name)
    }

    /// What a token with `profile` gets for this command.
    ///
    /// Tokenless commands are always allowed, except that `login` and `token create`
    /// always ask (tokens can't mint tokens). Revoking the caller's own token is
    /// always allowed (not reflected here).
    pub fn access(&self, profile: Profile, allow_send: bool) -> Access {
        if !self.requires_token {
            return if self.permission == Permission::Ask {
                Access::Ask
            } else {
                Access::Allow
            };
        }
        access(profile, self.permission, allow_send)
    }
}

fn schema<T: JsonSchema>() -> Schema {
    schemars::schema_for!(T)
}

const fn ex(command: &'static str, description: &'static str) -> Example {
    Example {
        command,
        description,
    }
}

const fn col(header: &'static str, field: &'static str) -> Column {
    Column { header, field }
}

const MUTATION_HELP_SUFFIX: &str = "Under the triage profile this becomes a proposal that you accept \
or reject in Maze's review UI; under the write profile it runs directly.";

static REGISTRY: &[CommandSpec] = &[
    CommandSpec {
        name: "status",
        path: &["status"],
        summary: "Show whether Maze is running and whether you are signed in",
        help: "Shows Maze's version and protocol, and the current token's profile, scope and \
               expiry. Works without a token.",
        permission: Permission::Read,
        requires_token: false,
        touches_mail: false,
        examples: &[ex(
            "mazemail status --json | jq .signed_in",
            "Check the session",
        )],
        args_schema: schema::<StatusArgs>,
        output_schema: schema::<StatusOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "help",
        path: &["help"],
        summary: "List commands and what your token may do with them",
        help: "Without a topic, lists every command with its permission and what happens with \
               your token (allow, propose, ask or deny). `mazemail help <command>` shows a \
               command's help, `mazemail help agents` prints this AGENTS.md. Works without a \
               token.",
        permission: Permission::Read,
        requires_token: false,
        touches_mail: false,
        examples: &[
            ex("mazemail help draft create", "Help for one command"),
            ex("mazemail help agents > AGENTS.md", "Write the agent guide"),
        ],
        args_schema: schema::<HelpArgs>,
        output_schema: schema::<HelpOutput>,
        human: Human::Table(&[
            col("COMMAND", "command"),
            col("ACCESS", "access"),
            col("SUMMARY", "summary"),
        ]),
    },
    CommandSpec {
        name: "login",
        path: &["login"],
        summary: "Ask Maze for a session token",
        help: "Maze shows which program is asking, the profile, scope and lifetime, and waits \
               for your approval. Approved, it prints `export MAZEMAIL_SESSION=…` for the \
               current shell. A program that already holds a token still needs approval, and \
               the new token gets exactly what you approve.",
        permission: Permission::Ask,
        requires_token: false,
        touches_mail: false,
        examples: &[
            ex(
                "eval \"$(mazemail login --profile read --ttl 8h)\"",
                "Sign in the current shell",
            ),
            ex(
                "mazemail login --profile triage --account a_b --label claude",
                "A triage token for one account",
            ),
        ],
        args_schema: schema::<LoginArgs>,
        output_schema: schema::<LoginOutput>,
        human: Human::Field("export"),
    },
    CommandSpec {
        name: "open",
        path: &["open"],
        summary: "Open a mailto: link in Maze",
        help: "Opens a new message in the running Maze with the link's recipients, subject \
               and body filled in, as when you click a mailto: link in a browser. Nothing \
               is sent: you review and send the message yourself. Works without a token; \
               only mailto: links are accepted.",
        permission: Permission::Read,
        requires_token: false,
        touches_mail: false,
        examples: &[ex(
            "mazemail open 'mailto:anna@example.com?subject=Offsite'",
            "Write to Anna",
        )],
        args_schema: schema::<OpenArgs>,
        output_schema: schema::<OpenOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "token.create",
        path: &["token", "create"],
        summary: "Ask Maze for a session token (same as `mazemail login`)",
        help: "An alias of `mazemail login`.",
        permission: Permission::Ask,
        requires_token: false,
        touches_mail: false,
        examples: &[ex(
            "mazemail token create --profile read --ttl 1h --json | jq -r .token",
            "Print just the token",
        )],
        args_schema: schema::<LoginArgs>,
        output_schema: schema::<LoginOutput>,
        human: Human::Field("export"),
    },
    CommandSpec {
        name: "tokens",
        path: &["tokens"],
        summary: "List API tokens",
        help: "Lists every token with its profile, scope, expiry and creator. Secrets are never \
               shown; Maze only keeps hashes.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: false,
        examples: &[ex("mazemail tokens", "Show tokens")],
        args_schema: schema::<TokensArgs>,
        output_schema: schema::<Vec<crate::token::TokenInfo>>,
        human: Human::Table(&[
            col("ID", "id"),
            col("LABEL", "label"),
            col("PROFILE", "profile"),
            col("EXPIRES", "expires_at"),
            col("REVOKED", "revoked"),
        ]),
    },
    CommandSpec {
        name: "token.revoke",
        path: &["token", "revoke"],
        summary: "Revoke an API token",
        help: "Revoking your own token (the one in MAZEMAIL_SESSION) always works. Revoking \
               another token asks for approval in Maze.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: false,
        examples: &[ex(
            "mazemail token revoke tk_q3x7k2mz4b5ca",
            "Revoke a token",
        )],
        args_schema: schema::<TokenRevokeArgs>,
        output_schema: schema::<RevokeOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "search",
        path: &["search"],
        summary: "Search mail",
        help: "Searches every account and folder in your token's scope, newest first. The query \
               language is Thunderbird's quick filter plus Gmail-style operators. --saved runs \
               a saved search (`mazemail saved-searches`); a query given with it narrows \
               the results.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[
            ex(
                "mazemail search 'from:anna has:attachment after:2026-09-01' --json | jq -r '.[0].thread'",
                "Thread of the newest match",
            ),
            ex(
                "mazemail search 'is:unread' --limit 10",
                "Ten unread messages",
            ),
            ex(
                "mazemail search --saved Invoices 'after:2026-01-01'",
                "A saved search, narrowed to this year",
            ),
        ],
        args_schema: schema::<SearchArgs>,
        output_schema: schema::<Vec<SearchHit>>,
        human: Human::Table(&[
            col("ID", "id"),
            col("DATE", "date"),
            col("FROM", "from"),
            col("SUBJECT", "subject"),
        ]),
    },
    CommandSpec {
        name: "show",
        path: &["show"],
        summary: "Show a message or a whole thread",
        help: "Renders a message (`m_…`) or a thread (`t_…`, all messages oldest first) as \
               Markdown, plain text or the raw message. Remote content is never loaded.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[
            ex("mazemail show t_19bd --format md", "A thread as Markdown"),
            ex(
                "mazemail show m_8f3a2c --format raw > message.eml",
                "Save the raw message",
            ),
        ],
        args_schema: schema::<ShowArgs>,
        output_schema: schema::<ShowOutput>,
        human: Human::Field("content"),
    },
    CommandSpec {
        name: "folders",
        path: &["folders"],
        summary: "List folders",
        help: "Lists the folders in your token's scope with unread and total counts.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail folders --json | jq -r '.[] | select(.role == \"archive\") | .id'",
            "Find the archive folders",
        )],
        args_schema: schema::<FoldersArgs>,
        output_schema: schema::<Vec<FolderInfo>>,
        human: Human::Table(&[
            col("ID", "id"),
            col("ACCOUNT", "account"),
            col("PATH", "path"),
            col("UNREAD", "unread"),
            col("TOTAL", "total"),
        ]),
    },
    CommandSpec {
        name: "tags",
        path: &["tags"],
        summary: "List tags",
        help: "Lists tags (IMAP keywords) with their colors.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail tags", "Show tags")],
        args_schema: schema::<TagsArgs>,
        output_schema: schema::<Vec<TagInfo>>,
        human: Human::Table(&[col("ID", "id"), col("NAME", "name"), col("COLOR", "color")]),
    },
    CommandSpec {
        name: "contacts",
        path: &["contacts"],
        summary: "Find contacts",
        help: "Finds people you have exchanged mail with by name or address.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail contacts anna", "Find Anna's address")],
        args_schema: schema::<ContactsArgs>,
        output_schema: schema::<Vec<ContactInfo>>,
        human: Human::Table(&[col("NAME", "name"), col("EMAIL", "email")]),
    },
    CommandSpec {
        name: "identities",
        path: &["identities"],
        summary: "List your sending identities",
        help: "Lists the identities (From addresses) of the accounts in scope. `draft create` picks \
               one automatically when you don't pass --identity.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail identities", "Show identities")],
        args_schema: schema::<IdentitiesArgs>,
        output_schema: schema::<Vec<IdentityInfo>>,
        human: Human::Table(&[
            col("ID", "id"),
            col("NAME", "name"),
            col("EMAIL", "email"),
            col("DEFAULT", "default"),
        ]),
    },
    CommandSpec {
        name: "attachment.save",
        path: &["attachment", "save"],
        summary: "Save an attachment to a file",
        help: "Writes the attachment into --to (default: the current directory) under its \
               sanitized file name, never overwriting an existing file.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail attachment save m_8f3a2c.2 --to .",
            "Save into the current directory",
        )],
        args_schema: schema::<AttachmentSaveArgs>,
        output_schema: schema::<AttachmentSaved>,
        human: Human::Field("path"),
    },
    CommandSpec {
        name: "draft.create",
        path: &["draft", "create"],
        summary: "Write a new draft, reply or forward",
        help: "Creates a draft in Maze for you to review and send. Drafts are harmless: nothing \
               is sent. The identity is picked automatically from the recipients and the \
               replied-to message unless you pass --identity.",
        permission: Permission::Draft,
        requires_token: true,
        touches_mail: true,
        examples: &[
            ex(
                "mazemail draft create --reply m_8f3a2c --body-file reply.md",
                "Reply; identity picked automatically",
            ),
            ex(
                "echo 'See you then.' | mazemail draft create --to anna@example.com --subject Friday --body-file -",
                "New message with the body from stdin",
            ),
        ],
        args_schema: schema::<DraftCreateArgs>,
        output_schema: schema::<DraftOutput>,
        human: Human::Field("id"),
    },
    CommandSpec {
        name: "draft.edit",
        path: &["draft", "edit"],
        summary: "Change a draft",
        help: "Replaces the given fields of a draft; everything else stays as it is.",
        permission: Permission::Draft,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail draft edit d_42 --subject 'Re: Friday' --body-file reply.md",
            "Replace subject and body",
        )],
        args_schema: schema::<DraftEditArgs>,
        output_schema: schema::<DraftOutput>,
        human: Human::Field("id"),
    },
    CommandSpec {
        name: "archive",
        path: &["archive"],
        summary: "Archive messages or threads",
        help: MUTATION_HELP_SUFFIX,
        permission: Permission::Propose,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail archive $(mazemail search 'list:news older_than:7d' --ids)",
            "Archive old newsletters (a proposal under triage)",
        )],
        args_schema: schema::<ArchiveArgs>,
        output_schema: schema::<MutationOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "move",
        path: &["move"],
        summary: "Move messages or threads to a folder",
        help: MUTATION_HELP_SUFFIX,
        permission: Permission::Propose,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail move --to f_k2 m_8f3a2c t_19bd",
            "Move to a folder",
        )],
        args_schema: schema::<MoveArgs>,
        output_schema: schema::<MutationOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "tag",
        path: &["tag"],
        summary: "Add or remove tags",
        help: MUTATION_HELP_SUFFIX,
        permission: Permission::Propose,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail tag --add 'To Do' --remove Later m_8f3a2c",
            "Retag a message",
        )],
        args_schema: schema::<TagArgs>,
        output_schema: schema::<MutationOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "star",
        path: &["star"],
        summary: "Star or unstar messages",
        help: MUTATION_HELP_SUFFIX,
        permission: Permission::Propose,
        requires_token: true,
        touches_mail: true,
        examples: &[
            ex("mazemail star m_8f3a2c", "Star a message"),
            ex("mazemail star --unstar t_19bd", "Unstar a thread"),
        ],
        args_schema: schema::<StarArgs>,
        output_schema: schema::<MutationOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "read",
        path: &["read"],
        summary: "Mark messages read or unread",
        help: MUTATION_HELP_SUFFIX,
        permission: Permission::Propose,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail read --unread t_19bd", "Mark a thread unread")],
        args_schema: schema::<ReadArgs>,
        output_schema: schema::<MutationOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "propose",
        path: &["propose"],
        summary: "Propose a batch of actions for review",
        help: "Sends a list of actions (archive, move, tag, star, mark_read, unsubscribe) that \
               shows up grouped in Maze's review UI, where you accept or reject each item. \
               Nothing changes until you accept.",
        permission: Permission::Draft,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail propose --title 'Inbox triage' --file actions.json",
            "Propose actions from a file",
        )],
        args_schema: schema::<ProposeArgs>,
        output_schema: schema::<ProposalOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "rules",
        path: &["rules"],
        summary: "List message rules (filters)",
        help: "Lists the rules in the order they run, with their conditions, actions and \
               whether they are enabled. Rules imported from Thunderbird start disabled; \
               `problems` says what Maze can't run.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[
            ex("mazemail rules", "Show every rule"),
            ex(
                "mazemail rules --json | jq -r '.[] | select(.imported and .runnable and (.enabled | not)) | .id'",
                "Imported rules that can be enabled",
            ),
        ],
        args_schema: schema::<RulesArgs>,
        output_schema: schema::<Vec<RuleInfo>>,
        human: Human::Table(&[
            col("ID", "id"),
            col("NAME", "name"),
            col("ENABLED", "enabled"),
            col("CONDITIONS", "conditions"),
            col("ACTIONS", "actions"),
        ]),
    },
    CommandSpec {
        name: "rule.show",
        path: &["rule", "show"],
        summary: "Show one rule",
        help: "Shows a rule's conditions, actions, problems and, for an imported rule, the \
               import's note.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail rule show r_b", "Show a rule")],
        args_schema: schema::<RuleIdArgs>,
        output_schema: schema::<RuleInfo>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "rule.add",
        path: &["rule", "add"],
        summary: "Add a rule for new mail",
        help: "Adds an enabled rule that runs on new mail in the Inbox, after the existing \
               rules. --when takes from:, to:, cc:, subject:, list:, has:attachment and free \
               text (the message text), negated with `-`; terms must all match, or any with \
               OR. Always asks for approval in Maze.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail rule add --name Receipts --when 'from:receipts@shop.example' --then tag:Receipts --then archive",
            "Tag and archive receipts",
        )],
        args_schema: schema::<RuleAddArgs>,
        output_schema: schema::<RuleOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "rule.enable",
        path: &["rule", "enable"],
        summary: "Enable a rule",
        help: "The rule runs on new mail from now on (mail that arrived before isn't \
               filtered; use `mazemail rule run` for that). A rule with conditions Maze can't \
               evaluate can't be enabled. Always asks for approval in Maze.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail rule enable r_b", "Enable an imported rule")],
        args_schema: schema::<RuleIdArgs>,
        output_schema: schema::<RuleInfo>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "rule.disable",
        path: &["rule", "disable"],
        summary: "Disable a rule",
        help: "The rule stops running on new mail; it stays in the list. Always asks for \
               approval in Maze.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail rule disable r_b", "Disable a rule")],
        args_schema: schema::<RuleIdArgs>,
        output_schema: schema::<RuleInfo>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "rule.delete",
        path: &["rule", "delete"],
        summary: "Delete a rule",
        help: "Removes the rule; mail it already sorted stays where it is. Always asks for \
               approval in Maze.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail rule delete r_b", "Delete a rule")],
        args_schema: schema::<RuleIdArgs>,
        output_schema: schema::<RuleDeleted>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "rule.run",
        path: &["rule", "run"],
        summary: "Run rules on a folder now",
        help: "Runs the enabled rules of the folder's account over every message in the \
               folder, or only the rule you name (even a disabled one, to try it first). \
               Actions are logged in the audit log with the rule as their origin. Always asks \
               for approval in Maze.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: true,
        examples: &[
            ex(
                "mazemail rule run --folder f_k2",
                "Run the enabled rules on a folder",
            ),
            ex(
                "mazemail rule run --folder f_k2 r_b",
                "Try one rule on a folder",
            ),
        ],
        args_schema: schema::<RuleRunArgs>,
        output_schema: schema::<RuleRunOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "send",
        path: &["send"],
        summary: "Send a draft",
        help: "Disabled by default. A token approved with --allow-send may use it, and then \
               every send waits for your approval in Maze (\"waiting for approval in Maze…\") \
               and is never approved automatically.",
        permission: Permission::Disabled,
        requires_token: true,
        touches_mail: true,
        examples: &[ex("mazemail send d_42", "Send after approval")],
        args_schema: schema::<SendArgs>,
        output_schema: schema::<SendOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "export",
        path: &["export"],
        summary: "Export messages to mbox or Maildir",
        help: "Writes the matching messages as plaintext to --to. Always asks for approval in \
               Maze, because the export leaves encrypted storage.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: true,
        examples: &[ex(
            "mazemail export 'in:inbox after:2026-01-01' --to inbox.mbox",
            "Export this year's inbox",
        )],
        args_schema: schema::<ExportArgs>,
        output_schema: schema::<ExportOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "import",
        path: &["import"],
        summary: "Import an mbox file, a Maildir or a Thunderbird profile",
        help: "Uploads mbox and Maildir mail into a folder of an IMAP account (--account, \
               --folder; the folder is created if missing), queued and sent by the sync \
               engine; it shows up after the folder's next sync. Messages the folder already \
               has are skipped. A Thunderbird profile brings its IMAP accounts, identities, \
               tags, filters, saved searches and address books; POP3 accounts and Local \
               Folders are skipped (Maze is IMAP only). --only picks parts of the profile \
               (accounts, contacts, filters, saved-searches, tags); filters go to accounts \
               an earlier import of the profile created and are skipped without them. \
               Always asks for approval in Maze, which shows what is imported.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: true,
        examples: &[
            ex(
                "mazemail import ~/old-mail.mbox --account a_b --folder Archive/2019",
                "Upload an mbox file into a folder of your account",
            ),
            ex(
                "mazemail import ~/Library/Thunderbird/Profiles/abcd.default-release",
                "Import a Thunderbird profile",
            ),
            ex(
                "mazemail import ~/.thunderbird/abcd.default-release --only contacts,filters",
                "Import only the address books and filters of a profile",
            ),
        ],
        args_schema: schema::<ImportArgs>,
        output_schema: schema::<ImportOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "accounts",
        path: &["accounts"],
        summary: "List mail accounts and their sync state",
        help: "Lists the accounts in your token's scope with their server, sign-in method and \
               sync state (up to date, syncing, offline, sign-in required).",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: false,
        examples: &[ex(
            "mazemail accounts --json | jq -r '.[] | select(.state == \"auth_required\") | .id'",
            "Accounts that need a new sign-in",
        )],
        args_schema: schema::<AccountsArgs>,
        output_schema: schema::<Vec<AccountOutput>>,
        human: Human::Table(&[
            col("ID", "id"),
            col("NAME", "name"),
            col("KIND", "kind"),
            col("SERVER", "server"),
            col("STATUS", "status"),
        ]),
    },
    CommandSpec {
        name: "account.add",
        path: &["account", "add"],
        summary: "Add an IMAP, Gmail or Microsoft account",
        help: "Maze connects, logs in and lists the folders before it saves anything, then \
               keeps the password (or the sign-in) in its encrypted storage and starts syncing. \
               The password is read from the terminal without echo, or from stdin with \
               --password-stdin; it is never a command-line argument. With --oauth google or \
               --oauth microsoft, Maze opens the browser for the sign-in instead, with Maze's \
               own OAuth client or yours from auth.<provider>.client_id in settings.json. \
               Microsoft sign-ins use the \
               auth.microsoft.tenant setting (default common); --tenant overrides it for this \
               account, e.g. with your organization's tenant ID or domain when its app \
               registration only allows its own accounts. The IMAP host, port and security are detected \
               for well-known providers; so is the SMTP server for sending (override it with \
               --smtp-host, --smtp-port and --smtp-security; it logs in like IMAP). Needs a \
               write token, and you approve every account in Maze.",
        permission: Permission::Admin,
        requires_token: true,
        touches_mail: false,
        examples: &[
            ex(
                "mazemail account add alice@example.org --imap-host imap.example.org",
                "Add an account; asks for the password",
            ),
            ex(
                "printf '%s\\n' \"$PASSWORD\" | mazemail account add alice@example.org --password-stdin",
                "Password from stdin (scripts)",
            ),
            ex(
                "mazemail account add bob@gmail.com --oauth google",
                "Sign in with Google in the browser",
            ),
            ex(
                "mazemail account add dana@contoso.com --oauth microsoft --tenant contoso.com",
                "Sign in with Microsoft, for one organization (tenant)",
            ),
        ],
        args_schema: schema::<AccountAddArgs>,
        output_schema: schema::<AccountOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "account.remove",
        path: &["account", "remove"],
        summary: "Remove a mail account",
        help: "Stops syncing the account and deletes its local mail, folders, identities and \
               saved password or sign-in. Nothing changes on the server. Needs a write token, and you \
               approve it in Maze.",
        permission: Permission::Admin,
        requires_token: true,
        touches_mail: false,
        examples: &[ex("mazemail account remove a_b", "Remove an account")],
        args_schema: schema::<AccountRemoveArgs>,
        output_schema: schema::<AccountRemoved>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "account.set",
        path: &["account", "set"],
        summary: "Change an account's name, password or servers",
        help: "Changes what you pass and keeps the rest. A new --name moves the account's \
               settings in settings.json (accounts.<name>, favorite folders) \
               along with it. --password asks for a new password on the terminal \
               without echo (--password-stdin reads it from stdin); it is never a command-line \
               argument. Changing the IMAP server (--imap-host, --imap-port, \
               --imap-security), the login name (--username) or the SMTP server (--smtp-host, --smtp-port, --smtp-security) asks \
               for the password again: Maze only sends a saved password to the servers it was \
               saved for. Like adding, Maze connects, logs in and lists the folders before it \
               saves anything, then restarts the account's sync. Google and Microsoft accounts \
               sign in again in the browser with --sign-in (--tenant changes a Microsoft \
               account's tenant). Needs a write token, and you approve it in Maze.",
        permission: Permission::Admin,
        requires_token: true,
        touches_mail: false,
        examples: &[
            ex(
                "mazemail account set a_b --password",
                "The password changed: enter the new one",
            ),
            ex(
                "mazemail account set a_b --name Work",
                "Rename an account (its settings move along)",
            ),
            ex(
                "mazemail account set a_b --imap-host mail.example.org --smtp-host mail.example.org",
                "Move to other servers (asks for the password)",
            ),
            ex(
                "mazemail account set a_c --sign-in",
                "Sign a Google or Microsoft account in again",
            ),
        ],
        args_schema: schema::<AccountSetArgs>,
        output_schema: schema::<AccountOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "sync",
        path: &["sync"],
        summary: "Sync accounts now",
        help: "Asks every account in your token's scope (or --account) to look for new mail and \
               replay pending changes now, and retries at once when an account is offline. \
               Returns right away; `mazemail accounts` shows the progress.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: false,
        examples: &[
            ex("mazemail sync", "Sync every account"),
            ex("mazemail sync --account a_b", "Sync one account"),
        ],
        args_schema: schema::<SyncArgs>,
        output_schema: schema::<SyncOutput>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "saved-searches",
        path: &["saved-searches"],
        summary: "List saved searches",
        help: "Lists the saved searches that Maze's folder pane shows under Saved Searches, \
               with their queries. `mazemail search --saved <name>` runs one.",
        permission: Permission::Read,
        requires_token: true,
        touches_mail: false,
        examples: &[ex(
            "mazemail saved-searches --json | jq -r '.[].name'",
            "Names of the saved searches",
        )],
        args_schema: schema::<SavedSearchesArgs>,
        output_schema: schema::<Vec<SavedSearchInfo>>,
        human: Human::Table(&[col("ID", "id"), col("NAME", "name"), col("QUERY", "query")]),
    },
    CommandSpec {
        name: "saved-search.add",
        path: &["saved-search", "add"],
        summary: "Save a search under a name",
        help: "Adds a saved search: Maze's folder pane shows it under Saved Searches, and \
               selecting it lists the mail that matches the query, kept up to date as mail \
               arrives. Names are unique (ignoring case). Nothing about your mail changes.",
        permission: Permission::Draft,
        requires_token: true,
        touches_mail: false,
        examples: &[ex(
            "mazemail saved-search add Invoices 'invoice has:attachment'",
            "Save a search for invoices",
        )],
        args_schema: schema::<SavedSearchAddArgs>,
        output_schema: schema::<SavedSearchInfo>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "saved-search.rename",
        path: &["saved-search", "rename"],
        summary: "Rename a saved search",
        help: "Gives a saved search (named by its name or id) a new name.",
        permission: Permission::Draft,
        requires_token: true,
        touches_mail: false,
        examples: &[ex(
            "mazemail saved-search rename Invoices 'Bills'",
            "Rename a saved search",
        )],
        args_schema: schema::<SavedSearchRenameArgs>,
        output_schema: schema::<SavedSearchInfo>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "saved-search.edit",
        path: &["saved-search", "edit"],
        summary: "Change the query of a saved search",
        help: "Replaces the query of a saved search (named by its name or id). Its folder pane \
               entry shows the new results at once.",
        permission: Permission::Draft,
        requires_token: true,
        touches_mail: false,
        examples: &[ex(
            "mazemail saved-search edit Invoices 'invoice OR receipt has:attachment'",
            "Widen a saved search",
        )],
        args_schema: schema::<SavedSearchEditArgs>,
        output_schema: schema::<SavedSearchInfo>,
        human: Human::Fields,
    },
    CommandSpec {
        name: "saved-search.delete",
        path: &["saved-search", "delete"],
        summary: "Delete a saved search",
        help: "Removes a saved search (named by its name or id) from the folder pane. The mail \
               it found stays where it is. Always asks for approval in Maze.",
        permission: Permission::Ask,
        requires_token: true,
        touches_mail: false,
        examples: &[ex(
            "mazemail saved-search delete Invoices",
            "Delete a saved search",
        )],
        args_schema: schema::<SavedSearchDeleteArgs>,
        output_schema: schema::<SavedSearchDeleted>,
        human: Human::Fields,
    },
];

/// Every command, in help order.
pub fn registry() -> &'static [CommandSpec] {
    REGISTRY
}

/// The command with wire name `name`.
pub fn find(name: &str) -> Option<&'static CommandSpec> {
    REGISTRY.iter().find(|spec| spec.name == name)
}

/// The command with CLI path `path` (`["draft", "create"]`).
pub fn find_by_path(path: &[&str]) -> Option<&'static CommandSpec> {
    REGISTRY.iter().find(|spec| spec.path == path)
}

/// Command groups with subcommands, and their summaries.
pub(crate) const GROUPS: &[(&str, &str)] = &[
    ("token", "Create, list and revoke API tokens"),
    ("account", "Add, list and remove mail accounts"),
    ("attachment", "Work with attachments"),
    ("draft", "Write and change drafts"),
    (
        "rule",
        "List, enable, run and manage message rules (filters)",
    ),
    (
        "saved-search",
        "List, add, rename, edit and delete saved searches",
    ),
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn names_and_paths_are_unique_and_consistent() {
        let mut names = HashSet::new();
        let mut paths = HashSet::new();
        for spec in registry() {
            assert!(names.insert(spec.name), "duplicate {}", spec.name);
            assert!(paths.insert(spec.path), "duplicate {:?}", spec.path);
            assert_eq!(spec.name, spec.path.join("."));
            assert!(!spec.examples.is_empty(), "{} has no examples", spec.name);
            for example in spec.examples {
                assert!(
                    example.command.starts_with("mazemail ")
                        || example.command.contains("mazemail ")
                );
            }
            // Schemas generate.
            let _ = (spec.args_schema)();
            let _ = (spec.output_schema)();
        }
        assert_eq!(find("draft.create").unwrap().cli_name(), "draft create");
        assert_eq!(find_by_path(&["tokens"]).unwrap().name, "tokens");
        assert_eq!(
            find_by_path(&["saved-searches"]).unwrap().name,
            "saved-searches"
        );
        assert!(find("delete").is_none());
    }

    #[test]
    fn concept_commands_are_present() {
        for name in [
            "status",
            "help",
            "login",
            "token.create",
            "tokens",
            "token.revoke",
            "search",
            "show",
            "folders",
            "tags",
            "contacts",
            "identities",
            "attachment.save",
            "draft.create",
            "draft.edit",
            "archive",
            "move",
            "tag",
            "star",
            "read",
            "propose",
            "rule.add",
            "rules",
            "rule.show",
            "rule.enable",
            "rule.disable",
            "rule.delete",
            "rule.run",
            "send",
            "export",
            "import",
            "accounts",
            "account.add",
            "account.remove",
            "account.set",
            "sync",
            "saved-searches",
            "saved-search.add",
            "saved-search.rename",
            "saved-search.edit",
            "saved-search.delete",
        ] {
            assert!(find(name).is_some(), "{name} missing");
        }
    }

    #[test]
    fn builtins_and_mail_commands_partition_the_registry() {
        for spec in registry() {
            let is_mail = Command::NAMES.contains(&spec.name);
            assert_eq!(spec.is_builtin(), !is_mail, "{}", spec.name);
            // Mail commands need a token; all but account management touch mail.
            if is_mail {
                assert!(spec.requires_token, "{}", spec.name);
                let manages_maze = spec.name.starts_with("account")
                    || spec.name.starts_with("saved-search")
                    || spec.name == "sync";
                assert_eq!(spec.touches_mail, !manages_maze, "{}", spec.name);
            }
        }
        for name in Command::NAMES {
            assert!(find(name).is_some(), "{name} not in the registry");
        }
    }

    #[test]
    fn only_help_status_login_and_open_are_tokenless() {
        let tokenless: Vec<_> = registry()
            .iter()
            .filter(|spec| !spec.requires_token)
            .map(|spec| spec.name)
            .collect();
        // `open` only shows a new message for a mailto: link: nothing is read or sent.
        assert_eq!(
            tokenless,
            ["status", "help", "login", "open", "token.create"]
        );
    }

    #[test]
    fn concept_triage_column() {
        use Access::*;
        let triage = |name: &str| find(name).unwrap().access(Profile::Triage, false);
        for name in [
            "search",
            "show",
            "folders",
            "tags",
            "contacts",
            "identities",
            "attachment.save",
        ] {
            assert_eq!(triage(name), Allow, "{name}");
        }
        for name in ["draft.create", "draft.edit", "propose"] {
            assert_eq!(triage(name), Allow, "{name}");
        }
        for name in ["archive", "move", "tag", "star", "read"] {
            assert_eq!(triage(name), Propose, "{name}");
        }
        for name in [
            "rule.add",
            "rule.enable",
            "rule.disable",
            "rule.delete",
            "rule.run",
        ] {
            assert_eq!(triage(name), Ask, "{name}");
        }
        assert_eq!(triage("rules"), Allow);
        // Saved searches change what Maze shows, never mail: a read, harmless additions
        // and changes and a delete that asks.
        assert_eq!(triage("saved-searches"), Allow);
        for name in [
            "saved-search.add",
            "saved-search.rename",
            "saved-search.edit",
        ] {
            assert_eq!(triage(name), Allow, "{name}");
        }
        assert_eq!(triage("saved-search.delete"), Ask);
        assert_eq!(triage("rule.show"), Allow);
        // Accounts: listing and syncing are reads; adding, removing and changing need a
        // write token and the user's approval.
        assert_eq!(triage("accounts"), Allow);
        assert_eq!(triage("sync"), Allow);
        for name in ["account.add", "account.remove", "account.set"] {
            assert_eq!(triage(name), Deny, "{name}");
            assert_eq!(find(name).unwrap().access(Profile::Write, true), Ask);
        }
        assert_eq!(triage("send"), Deny);
        assert_eq!(find("send").unwrap().access(Profile::Triage, true), Ask);
        assert_eq!(triage("login"), Ask);
        assert_eq!(find("login").unwrap().access(Profile::Write, false), Ask);
        assert_eq!(triage("status"), Allow);
        // Read tokens can only read.
        for spec in registry().iter().filter(|spec| spec.requires_token) {
            let expected = if spec.permission == Permission::Read {
                Allow
            } else {
                Deny
            };
            assert_eq!(spec.access(Profile::Read, true), expected, "{}", spec.name);
        }
    }
}
