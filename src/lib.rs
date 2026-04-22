mod convert;
mod schema;

pub use schema::{
    ArgActionSchema, ArgGroupSchema, ArgKindSchema, ArgumentSchema, ChoiceSchema, CommandSchema,
    NumArgsSchema, ValueHintSchema,
};

/// Walk a **built** `clap::Command` tree and return a [`CommandSchema`].
///
/// You must call [`clap::Command::build`] (which takes `&mut self`) before
/// passing the command here, otherwise computed values such as auto-generated
/// help strings may be absent. Use [`command_to_schema_built`] if you want
/// the build step handled for you.
///
/// # Example
/// ```rust
/// let cmd = clap::Command::new("myapp")
///     .about("My application")
///     .arg(clap::Arg::new("verbose")
///         .short('v')
///         .long("verbose")
///         .action(clap::ArgAction::SetTrue));
///
/// let schema = clap_json::command_to_schema(&cmd);
/// let json   = serde_json::to_string_pretty(&schema).unwrap();
/// println!("{json}");
/// ```
pub fn command_to_schema(cmd: &clap::Command) -> CommandSchema {
    convert::command(cmd)
}

/// Build the command, then walk it. Convenience wrapper around
/// [`command_to_schema`] for cases where you hold a `mut` reference.
///
/// # Example
/// ```rust
/// let mut cmd = clap::Command::new("myapp").about("My application");
/// let schema  = clap_json::command_to_schema_built(&mut cmd);
/// ```
pub fn command_to_schema_built(cmd: &mut clap::Command) -> CommandSchema {
    cmd.build();
    convert::command(cmd)
}

/// Serialize a `clap::Command` tree to a pretty-printed JSON string.
///
/// Equivalent to `serde_json::to_string_pretty(&command_to_schema(cmd))`.
pub fn to_json(cmd: &clap::Command) -> String {
    serde_json::to_string_pretty(&convert::command(cmd))
        .expect("CommandSchema serialization is infallible")
}

/// Serialize a `clap::Command` tree to a [`serde_json::Value`].
pub fn to_value(cmd: &clap::Command) -> serde_json::Value {
    serde_json::to_value(convert::command(cmd))
        .expect("CommandSchema serialization is infallible")
}

/// Extension trait for ergonomic use directly on `clap::Command`.
///
/// # Example
/// ```rust
/// use clap_json::CommandExt;
///
/// let json = clap::Command::new("myapp")
///     .about("My application")
///     .to_json();
/// ```
pub trait CommandExt {
    fn to_command_schema(&self) -> CommandSchema;
    fn to_json(&self) -> String;
    fn to_json_value(&self) -> serde_json::Value;
}

impl CommandExt for clap::Command {
    fn to_command_schema(&self) -> CommandSchema {
        convert::command(self)
    }

    fn to_json(&self) -> String {
        crate::to_json(self)
    }

    fn to_json_value(&self) -> serde_json::Value {
        crate::to_value(self)
    }
}
