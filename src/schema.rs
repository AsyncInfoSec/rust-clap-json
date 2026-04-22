use serde::Serialize;

fn is_false(b: &bool) -> bool {
    !b
}

// ── ValueHint ────────────────────────────────────────────────────────────────

/// Maps 1:1 to `clap::ValueHint`. Tells a completion generator what kind of
/// value the shell should offer for this argument.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueHintSchema {
    Unknown,
    Other,
    AnyPath,
    FilePath,
    DirPath,
    ExecutablePath,
    CommandName,
    CommandString,
    CommandWithArguments,
    Username,
    Hostname,
    Url,
    EmailAddress,
}

// ── ArgKind ──────────────────────────────────────────────────────────────────

/// Discriminates how an argument appears on the command line.
///
/// - `flag`       — boolean switch, never takes a value (`--verbose`, `-v`)
/// - `option`     — named argument that takes a value (`--output FILE`)
/// - `positional` — value identified by its position, not a flag name
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArgKindSchema {
    Flag,
    #[serde(rename = "option")]
    Opt,
    Positional,
}

// ── ArgAction ────────────────────────────────────────────────────────────────

/// Maps to `clap::ArgAction`. Controls how repeated occurrences are handled.
///
/// - `set`       — last value wins (default for options)
/// - `append`    — each occurrence adds to a list
/// - `count`     — each occurrence increments a counter (`-v -v -v` → 3)
/// - `set_true`  — presence sets a bool to true (default for flags)
/// - `set_false` — presence sets a bool to false (`--no-color`)
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArgActionSchema {
    Set,
    Append,
    Count,
    SetTrue,
    SetFalse,
}

// ── NumArgs ──────────────────────────────────────────────────────────────────

/// How many values an argument consumes. Maps to `clap::builder::ValueRange`.
///
/// `Exact(n)` — exactly n values.
/// `Range { min, max }` — between min and max values; `max: None` means unbounded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum NumArgsSchema {
    Exact(u64),
    Range {
        min: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        max: Option<u64>,
    },
}

// ── Choice ───────────────────────────────────────────────────────────────────

/// A single accepted value for an option or positional argument.
/// Maps to `clap::builder::PossibleValue`.
#[derive(Debug, Clone, Serialize)]
pub struct ChoiceSchema {
    /// The string the user types on the command line.
    pub value: String,

    /// Short help text shown by shells that support annotated completions (fish, zsh).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Visible aliases — accepted but not normally shown.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,

    /// If true, this value is valid but omitted from completion lists.
    #[serde(skip_serializing_if = "is_false")]
    pub hidden: bool,
}

// ── Argument ─────────────────────────────────────────────────────────────────

/// A single `clap::Arg`, fully described for completion tooling.
#[derive(Debug, Clone, Serialize)]
pub struct ArgumentSchema {
    /// Stable identifier. Used as the key in `requires` / `conflicts_with` /
    /// `overrides_with` lists.
    pub id: String,

    /// Whether this arg is a flag, named option, or positional.
    pub kind: ArgKindSchema,

    /// How the arg's values are collected across multiple occurrences.
    pub action: ArgActionSchema,

    /// Short flag character without the leading dash (e.g. `"v"` for `-v`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short: Option<String>,

    /// Long flag name without leading dashes (e.g. `"verbose"` for `--verbose`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long: Option<String>,

    /// Visible long aliases shown in help and completions.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,

    /// Visible short aliases shown in help and completions.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub short_aliases: Vec<String>,

    /// Hidden long aliases — accepted but not shown.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hidden_aliases: Vec<String>,

    /// Hidden short aliases — accepted but not shown.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hidden_short_aliases: Vec<String>,

    /// Short help string (shown in compact help output).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Full help string (shown with `--help`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_description: Option<String>,

    /// Whether the argument must be present.
    #[serde(skip_serializing_if = "is_false")]
    pub required: bool,

    /// Whether the argument is inherited by all subcommands.
    #[serde(skip_serializing_if = "is_false")]
    pub global: bool,

    /// Valid but not shown in help or completions.
    #[serde(skip_serializing_if = "is_false")]
    pub hidden: bool,

    /// 1-based position index for positional arguments. Always absent for flags/options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<u64>,

    /// How many values this argument consumes. Absent means 1 for options/positionals,
    /// 0 for flags — matching clap's own defaults.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_args: Option<NumArgsSchema>,

    /// Metavar shown in usage/help (e.g. `FILE`, `URL`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_name: Option<String>,

    /// Completion hint for the value type. Absent when `unknown`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_hint: Option<ValueHintSchema>,

    /// Exhaustive list of accepted values. Empty means no restriction.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<ChoiceSchema>,

    /// Value(s) used when the argument is absent. Array to support multi-value args.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<Vec<String>>,

    /// Value used when the flag/option is present but no value follows.
    /// Enables optional-value semantics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_missing_value: Option<String>,

    /// Environment variable that seeds this argument's value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<String>,

    /// IDs of arguments that must also be present when this argument is used.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,

    /// IDs of arguments that must NOT be present when this argument is used.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conflicts_with: Vec<String>,

    /// IDs of arguments whose values are superseded by this argument.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub overrides_with: Vec<String>,

    /// May not appear alongside any other argument.
    #[serde(skip_serializing_if = "is_false")]
    pub exclusive: bool,

    /// Positionals only: must appear after a `--` separator.
    #[serde(skip_serializing_if = "is_false")]
    pub last: bool,

    /// Allow values that start with a dash.
    #[serde(skip_serializing_if = "is_false")]
    pub allow_hyphen_values: bool,
}

// ── ArgGroup ─────────────────────────────────────────────────────────────────

/// A named group of arguments with collective constraints.
/// Maps to `clap::ArgGroup`.
#[derive(Debug, Clone, Serialize)]
pub struct ArgGroupSchema {
    /// Unique group identifier.
    pub id: String,

    /// IDs of arguments (or other groups) that are members.
    pub args: Vec<String>,

    /// At least one member must be provided.
    #[serde(skip_serializing_if = "is_false")]
    pub required: bool,

    /// More than one member may be provided. `false` means mutually exclusive.
    #[serde(skip_serializing_if = "is_false")]
    pub multiple: bool,

    /// Arg/group IDs required when any member of this group is used.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,

    /// Arg/group IDs that conflict with this group.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conflicts_with: Vec<String>,
}

// ── Command ───────────────────────────────────────────────────────────────────

/// A `clap::Command` node. The root and every subcommand use the same type.
#[derive(Debug, Clone, Serialize)]
pub struct CommandSchema {
    /// Command name as typed on the command line.
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    /// Short description shown in compact help.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,

    /// Extended description shown with `--help`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_about: Option<String>,

    /// Visible aliases shown in help and completions.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,

    /// Hidden aliases — accepted but not shown.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hidden_aliases: Vec<String>,

    /// Valid but not shown in help or completion lists.
    #[serde(skip_serializing_if = "is_false")]
    pub hidden: bool,

    /// Informational deprecation marker. No clap 4 equivalent; always false.
    #[serde(skip_serializing_if = "is_false")]
    pub deprecated: bool,

    /// Arguments belonging directly to this command.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<ArgumentSchema>,

    /// Argument groups for this command.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<ArgGroupSchema>,

    /// Child subcommands. Recursive.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subcommands: Vec<CommandSchema>,

    /// A subcommand must be provided.
    #[serde(skip_serializing_if = "is_false")]
    pub subcommand_required: bool,

    /// Metavar for the subcommand slot in usage strings (e.g. `"COMMAND"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subcommand_value_name: Option<String>,

    /// Unrecognised subcommand names are passed through as-is.
    /// Completion generators should add a catch-all rule.
    #[serde(skip_serializing_if = "is_false")]
    pub external_subcommand: bool,

    /// Completion hint for arguments passed to an external subcommand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_subcommand_value_hint: Option<ValueHintSchema>,
}
