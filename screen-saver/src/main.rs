mod control;
mod effect;
mod paint;
mod picture;
mod random;
mod session;
mod settings;
mod show;
mod veil;

use std::process::ExitCode;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use solanum_common::words::t;
use solanum_common::{log, run};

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

const PATIENCE: Duration = Duration::from_secs(2);
const PAUSE: Duration = Duration::from_millis(20);

fn usage() -> String {
    t(
        "usage: solanum-screen-saver start [--idle] | dim | stop | toggle | effect [NAME] | list",
        &[],
    )
}

fn detach(words: &[&str]) -> ExitCode {
    let me = std::env::current_exe().map_or_else(
        |_| "solanum-screen-saver".to_string(),
        |path| path.to_string_lossy().into_owned(),
    );
    match run::detach(&me, words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", t("the screensaver can't start: %s", &[&error]));
            ExitCode::FAILURE
        }
    }
}

fn dim() -> ExitCode {
    if control::running(control::VEIL).is_some() {
        return ExitCode::SUCCESS;
    }
    if control::running(control::SAVER).is_some() || session::locked() {
        return ExitCode::FAILURE;
    }
    let until = SystemTime::now() + PATIENCE;
    let until = until.duration_since(UNIX_EPOCH).unwrap_or_default();
    let until = until.as_millis();
    if detach(&["veil", &until.to_string()]) != ExitCode::SUCCESS {
        return ExitCode::FAILURE;
    }
    loop {
        let late = veil::late(until);
        if control::running(control::VEIL).is_some() {
            return ExitCode::SUCCESS;
        }
        if late {
            return ExitCode::FAILURE;
        }
        thread::sleep(PAUSE);
    }
}

fn start(idle: bool) -> ExitCode {
    if control::running(control::SAVER).is_some() {
        return ExitCode::SUCCESS;
    }
    if session::locked() {
        log::info(t("the screen is locked, so the screensaver stays off", &[]));
        return ExitCode::SUCCESS;
    }
    if idle {
        match session::full_screen() {
            Ok(false) => {}
            Ok(true) => {
                log::info(t(
                    "a window is full screen, so the screensaver stays off",
                    &[],
                ));
                return ExitCode::SUCCESS;
            }
            Err(error) => {
                log::warn(t(
                    "Sway can't be read, so the screensaver stays off: %s",
                    &[&error],
                ));
                return ExitCode::SUCCESS;
            }
        }
    }
    detach(&["run"])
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
        ["veil", until] => veil::run(until),
        ["dim"] => dim(),
        ["start"] => start(false),
        ["start", "--idle"] => start(true),
        ["stop"] => {
            control::stop(control::SAVER);
            control::stop(control::VEIL);
            ExitCode::SUCCESS
        }
        ["toggle"] if control::stop(control::SAVER) => ExitCode::SUCCESS,
        ["toggle"] => start(false),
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
