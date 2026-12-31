use crate::cli::Command;
use crate::cli::parse_command;
use crate::core::entry::{get_desktop_name, is_hidden};
use crate::core::manager::{hide_desktop, show_desktop};
use crate::core::scanner::{desktop_files, read_desktop_file};
use std::path::PathBuf;
use std::process::ExitCode;

pub(crate) fn run(args: &[String]) -> ExitCode {
    let cli = match parse_command(args) {
        Ok(cli) => cli,
        Err(error) => {
            eprintln!("xentry: {}", error);
            return ExitCode::from(2);
        }
    };

    match cli.command {
        Command::List => {
            let result = match desktop_files() {
                Ok(result) => result,
                Err(error) => {
                    eprintln!("xentry: cannot scan applications: {}", error);
                    return ExitCode::FAILURE;
                }
            };

            let mut success = result.errors.is_empty();

            for error in result.errors {
                eprintln!("xentry: {}: {}", error.path.display(), error.error);
            }

            if !print_apps(result.files, cli.options.all) {
                success = false;
            }

            if success {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }

        Command::Hide(app) => match hide_desktop(&app) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("xentry: cannot hide '{}': {}", app, error);
                ExitCode::FAILURE
            }
        },

        Command::Show(app) => match show_desktop(&app) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("xentry: cannot show '{}': {}", app, error);
                ExitCode::FAILURE
            }
        },

        Command::Help => {
            println!(
                "{}",
                concat!(
                    "Usage: xentry <COMMAND> [OPTIONS]\n",
                    "\n",
                    "Manage desktop application visibility.\n",
                    "\n",
                    "Commands:\n",
                    "  list              List applications\n",
                    "  hide ID           Hide an application\n",
                    "  show ID           Show an application\n",
                    "  --help            Display this help and exit\n",
                    "  --version         Output version information and exit\n",
                    "\n",
                    "Options:\n",
                    "  -a, --all         Include hidden applications\n",
                    "\n",
                    "Examples:\n",
                    "  xentry list\n",
                    "  xentry list --all\n",
                    "  xentry hide firefox.desktop\n",
                    "  xentry show firefox.desktop",
                )
            );

            ExitCode::SUCCESS
        }

        Command::Version => {
            println!("xentry {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
    }
}

fn print_apps(apps: Vec<PathBuf>, all: bool) -> bool {
    let mut success = true;

    if all {
        println!("{:<30}   {:<40}   {}", "NAME", "ID", "STATUS");
    } else {
        println!("{:<30}   {:<40}", "NAME", "ID");
    }

    for app in apps {
        let content = match read_desktop_file(&app) {
            Ok(content) => content,
            Err(error) => {
                eprintln!("xentry: {}: {}", app.display(), error);
                success = false;
                continue;
            }
        };

        let hidden = is_hidden(&content);

        if !all && hidden {
            continue;
        }

        let Some(name) = get_desktop_name(&content) else {
            continue;
        };

        let Some(file_name) = app.file_name() else {
            continue;
        };

        let desktop_id = file_name.to_string_lossy();

        if all {
            let status = if hidden { "hidden" } else { "visible" };
            println!("{:<30}   {:<40}   {}", name, desktop_id, status);
        } else {
            println!("{:<30}   {:<40}", name, desktop_id);
        }
    }

    success
}
