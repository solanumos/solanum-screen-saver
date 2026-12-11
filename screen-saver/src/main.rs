mod effect;
mod paint;
mod picture;
mod random;
mod settings;
mod show;

use std::process::ExitCode;

use solanum_common::log;
use solanum_common::words::t;

const ABOUT: [(&str, &str); 7] = [
    ("random", "A different effect each round"),
    (
        "beams",
        "Beams sweep the rows or columns and leave the picture behind",
    ),
    (
        "rain",
        "The picture falls into place like rain, and falls away",
    ),
    ("decrypt", "Static settles into the picture"),
    ("print", "A print head lays the picture down line by line"),
    (
        "wipe",
        "A diagonal wipe brings the picture in and takes it out",
    ),
    ("life", "The picture comes alive in Conway's Game of Life"),
];

fn usage() -> String {
    t("usage: solanum-screen-saver effect [NAME] | list", &[])
}

fn effect(name: &str) -> ExitCode {
    if !settings::choices().contains(&name) {
        eprintln!(
            "{}",
            t(
                "there's no effect %s; solanum-screen-saver list shows them",
                &[&name]
            )
        );
        return ExitCode::from(2);
    }
    match settings::choose(name) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", t("the effect can't be saved: %s", &[&error]));
            ExitCode::FAILURE
        }
    }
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
        ["effect"] => {
            println!("{}", settings::effect());
            ExitCode::SUCCESS
        }
        ["effect", name] => effect(name),
        ["list"] => {
            for (name, about) in ABOUT {
                println!("{name}\t{}", t(about, &[]));
            }
            ExitCode::SUCCESS
        }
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
