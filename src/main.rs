mod app;
mod cli;
mod core;

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    app::run(&args)
}
