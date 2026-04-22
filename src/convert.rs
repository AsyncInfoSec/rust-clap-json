use clap::{ArgAction, ValueHint};

use crate::schema::{
    ArgActionSchema, ArgGroupSchema, ArgKindSchema, ArgumentSchema, ChoiceSchema, CommandSchema,
    NumArgsSchema, ValueHintSchema,
};

// ── Command ───────────────────────────────────────────────────────────────────

pub fn command(cmd: &clap::Command) -> CommandSchema {
    let visible_aliases: Vec<String> = cmd.get_visible_aliases().map(str::to_string).collect();

    // get_all_aliases includes both visible and hidden; subtract the visible set.
    let hidden_aliases: Vec<String> = cmd
        .get_all_aliases()
        .map(str::to_string)
        .filter(|a| !visible_aliases.contains(a))
        .collect();

    CommandSchema {
        name: cmd.get_name().to_string(),
        version: cmd.get_version().map(str::to_string),
        about: cmd.get_about().map(|s| s.to_string()),
        long_about: cmd.get_long_about().map(|s| s.to_string()),
        aliases: visible_aliases,
        hidden_aliases,
        hidden: cmd.is_hide_set(),
        deprecated: false, // clap 4 has no deprecated flag on Command
        args: cmd.get_arguments().filter_map(arg).collect(),
        groups: cmd.get_groups().map(group).collect(),
        subcommands: cmd.get_subcommands().map(command).collect(),
        subcommand_required: cmd.is_subcommand_required_set(),
        subcommand_value_name: cmd.get_subcommand_value_name().map(str::to_string),
        external_subcommand: cmd.is_allow_external_subcommands_set(),
        // clap 4 has no direct API to retrieve the external-subcommand value hint
        external_subcommand_value_hint: None,
    }
}

// ── Argument ──────────────────────────────────────────────────────────────────

fn arg(arg: &clap::Arg) -> Option<ArgumentSchema> {
    let action_schema = match arg.get_action() {
        ArgAction::Set => ArgActionSchema::Set,
        ArgAction::Append => ArgActionSchema::Append,
        ArgAction::Count => ArgActionSchema::Count,
        ArgAction::SetTrue => ArgActionSchema::SetTrue,
        ArgAction::SetFalse => ArgActionSchema::SetFalse,
        // Help and version flags are standard; include them as set_true flags so
        // completions still offer --help / --version.
        ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version => {
            ArgActionSchema::SetTrue
        }
        // clap::ArgAction is #[non_exhaustive]; treat unknowns as set_true.
        _ => ArgActionSchema::SetTrue,
    };

    let kind = if arg.is_positional() {
        ArgKindSchema::Positional
    } else {
        match arg.get_action() {
            ArgAction::SetTrue
            | ArgAction::SetFalse
            | ArgAction::Count
            | ArgAction::Help
            | ArgAction::HelpShort
            | ArgAction::HelpLong
            | ArgAction::Version => ArgKindSchema::Flag,
            _ => ArgKindSchema::Opt,
        }
    };

    // ── aliases ───────────────────────────────────────────────────────────────
    //
    // get_visible_aliases / get_all_aliases return Option<Vec<&str>> in clap 4.
    // If your version returns an iterator instead, remove the .unwrap_or_default()
    // and call .map(str::to_string).collect() directly.

    let visible_long: Vec<String> = arg
        .get_visible_aliases()
        .unwrap_or_default()
        .into_iter()
        .map(str::to_string)
        .collect();

    let hidden_long: Vec<String> = arg
        .get_all_aliases()
        .unwrap_or_default()
        .into_iter()
        .map(str::to_string)
        .filter(|a| !visible_long.contains(a))
        .collect();

    let visible_short: Vec<String> = arg
        .get_visible_short_aliases()
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.to_string())
        .collect();

    let hidden_short: Vec<String> = arg
        .get_all_short_aliases()
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.to_string())
        .filter(|c| !visible_short.contains(c))
        .collect();

    // ── num_args ──────────────────────────────────────────────────────────────

    let num_args = arg.get_num_args().map(|r| {
        let min = r.min_values() as u64;
        let max = r.max_values();
        if max == usize::MAX {
            NumArgsSchema::Range { min, max: None }
        } else {
            let max = max as u64;
            if min == max {
                NumArgsSchema::Exact(min)
            } else {
                NumArgsSchema::Range { min, max: Some(max) }
            }
        }
    });

    // ── value names ───────────────────────────────────────────────────────────

    // get_value_names returns Option<&[clap::builder::Str]>; take the first entry
    // as the display metavar (e.g. "FILE", "URL").
    let value_name = arg
        .get_value_names()
        .and_then(|names| names.first())
        .map(|s| s.to_string());

    // ── value hint ────────────────────────────────────────────────────────────

    let value_hint = match arg.get_value_hint() {
        ValueHint::Unknown => None,
        h => Some(value_hint_schema(h)),
    };

    // ── possible values ───────────────────────────────────────────────────────

    let choices: Vec<ChoiceSchema> = arg
        .get_possible_values()
        .into_iter()
        .map(|pv| {
            // PossibleValue has no public alias getter in clap 4.6; aliases are
            // omitted here. If a future version adds get_visible_aliases(), wire
            // it in at this point.
            ChoiceSchema {
                value: pv.get_name().to_string(),
                description: pv.get_help().map(|s| s.to_string()),
                aliases: vec![],
                hidden: pv.is_hide_set(),
            }
        })
        .collect();

    // ── defaults ──────────────────────────────────────────────────────────────

    let default_value = {
        let vals: Vec<String> = arg
            .get_default_values()
            .iter()
            .filter_map(|v| v.to_str())
            .map(str::to_string)
            .collect();
        if vals.is_empty() { None } else { Some(vals) }
    };

    // clap 4.6 has no public getter for default_missing_values or env.
    // These fields will be populated once clap exposes the getters.
    let default_missing_value: Option<String> = None; // TODO: Arg::get_default_missing_values()
    let env: Option<String> = None;                   // TODO: Arg::get_env()

    // ── constraints ───────────────────────────────────────────────────────────

    // clap 4.6 has no public getters for requires, conflicts_with, or
    // overrides_with on Arg. These will be populated once clap exposes them.
    let requires: Vec<String> = vec![];       // TODO: Arg::get_requires()
    let conflicts_with: Vec<String> = vec![]; // TODO: Arg::get_conflicts_with()
    let overrides_with: Vec<String> = vec![]; // TODO: Arg::get_overrides_with()

    Some(ArgumentSchema {
        id: arg.get_id().to_string(),
        kind,
        action: action_schema,
        short: arg.get_short().map(|c| c.to_string()),
        long: arg.get_long().map(str::to_string),
        aliases: visible_long,
        short_aliases: visible_short,
        hidden_aliases: hidden_long,
        hidden_short_aliases: hidden_short,
        description: arg.get_help().map(|s| s.to_string()),
        long_description: arg.get_long_help().map(|s| s.to_string()),
        required: arg.is_required_set(),
        global: arg.is_global_set(),
        hidden: arg.is_hide_set(),
        index: arg.get_index().map(|i| i as u64),
        num_args,
        value_name,
        value_hint,
        choices,
        default_value,
        default_missing_value,
        env,
        requires,
        conflicts_with,
        overrides_with,
        exclusive: arg.is_exclusive_set(),
        last: arg.is_last_set(),
        allow_hyphen_values: arg.is_allow_hyphen_values_set(),
    })
}

// ── ArgGroup ──────────────────────────────────────────────────────────────────

fn group(g: &clap::ArgGroup) -> ArgGroupSchema {
    // clap 4.6 does not expose public getters for `required`, `multiple`,
    // `requires`, or `conflicts_with` on ArgGroup. All default to false / empty.
    ArgGroupSchema {
        id: g.get_id().to_string(),
        // get_args() returns impl Iterator<Item = &Id>, not a slice
        args: g.get_args().map(|id| id.to_string()).collect(),
        required: false,   // TODO: ArgGroup::is_required_set()
        multiple: false,   // TODO: ArgGroup::is_multiple_set()
        requires: vec![],  // TODO: ArgGroup::get_requires()
        conflicts_with: vec![], // TODO: ArgGroup::get_conflicts_with()
    }
}

// ── ValueHint ─────────────────────────────────────────────────────────────────

fn value_hint_schema(hint: ValueHint) -> ValueHintSchema {
    match hint {
        ValueHint::Unknown => ValueHintSchema::Unknown,
        ValueHint::Other => ValueHintSchema::Other,
        ValueHint::AnyPath => ValueHintSchema::AnyPath,
        ValueHint::FilePath => ValueHintSchema::FilePath,
        ValueHint::DirPath => ValueHintSchema::DirPath,
        ValueHint::ExecutablePath => ValueHintSchema::ExecutablePath,
        ValueHint::CommandName => ValueHintSchema::CommandName,
        ValueHint::CommandString => ValueHintSchema::CommandString,
        ValueHint::CommandWithArguments => ValueHintSchema::CommandWithArguments,
        ValueHint::Username => ValueHintSchema::Username,
        ValueHint::Hostname => ValueHintSchema::Hostname,
        ValueHint::Url => ValueHintSchema::Url,
        ValueHint::EmailAddress => ValueHintSchema::EmailAddress,
        // ValueHint is #[non_exhaustive]
        _ => ValueHintSchema::Unknown,
    }
}
