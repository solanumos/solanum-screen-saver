mod effect;
mod paint;
mod picture;
mod random;
mod show;

use std::process::ExitCode;

use solanum_common::log;
use solanum_common::words::t;

fn usage() -> String {
    t("usage: solanum-screen-saver run", &[])
}

fn main() -> ExitCode {
    log::start("screen-saver");
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["run"] => show::run(),
        ["-h" | "--help"] => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{}", usage());
            ExitCode::from(2)
        }
    }
}
