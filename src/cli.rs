pub(crate) enum Command {
    List,
    Hide(String),
    Show(String),
    Help,
    Version,
}

pub(crate) struct Options {
    pub(crate) all: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { all: false }
    }
}

pub(crate) struct Cli {
    pub(crate) command: Command,
    pub(crate) options: Options,
}

pub(crate) fn validate_args(args: &[String]) -> Result<(), &'static str> {
    if args.is_empty() {
        return Err("missing command");
    }

    match args[0].as_str() {
        "--help" | "--version" if args.len() == 1 => {}
        "list" => {}
        "hide" | "show" if args.len() == 2 => {}
        "hide" | "show" => {
            return Err("requires exactly one argument");
        }
        _ => return Err("unknown command"),
    }

    Ok(())
}

pub(crate) fn parse_options(args: &[String]) -> Result<Options, &'static str> {
    let mut options = Options::default();

    for arg in args {
        match arg.as_str() {
            "-a" | "--all" => options.all = true,
            _ => return Err("unrecognized option"),
        }
    }

    Ok(options)
}

pub(crate) fn parse_command(args: &[String]) -> Result<Cli, &'static str> {
    validate_args(args)?;

    let command = match args[0].as_str() {
        "list" => Command::List,
        "hide" => Command::Hide(args[1].clone()),
        "show" => Command::Show(args[1].clone()),
        "--help" => Command::Help,
        "--version" => Command::Version,
        _ => unreachable!(),
    };

    let options = if matches!(command, Command::List) {
        parse_options(&args[1..])?
    } else {
        Options::default()
    };

    Ok(Cli { command, options })
}
