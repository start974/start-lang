/// a command of a sandbox: `#` then its name, one token
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Eval,
    Check,
    Help,
}

impl Command {
    pub const ALL: [Command; 3] = [Command::Eval, Command::Check, Command::Help];

    /// its name, without the `#`
    pub fn name(self) -> &'static str {
        match self {
            Command::Eval => "eval",
            Command::Check => "check",
            Command::Help => "help",
        }
    }

    /// the command named `name`, without the `#`
    pub fn of(name: &str) -> Option<Self> {
        match name {
            "eval" => Some(Command::Eval),
            "check" => Some(Command::Check),
            "help" => Some(Command::Help),
            _ => None,
        }
    }
}

impl std::fmt::Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.name())
    }
}
