use std::io;

use solanum_common::config::Conf;
use solanum_common::run::Limit;

use crate::effect::NAMES;

const FILE: &str = "screen-saver.conf";
pub const RANDOM: &str = "random";

pub fn choices() -> Vec<&'static str> {
    std::iter::once(RANDOM).chain(NAMES).collect()
}

pub fn still() -> bool {
    let args = ["get", "org.gnome.desktop.interface", "enable-animations"];
    let said = Limit::secs(1).english().capture("gsettings", &args);
    said.is_ok_and(|output| output.ok() && output.text().trim() == "false")
}

pub fn effect() -> String {
    Conf::load("screen-saver", FILE)
        .word("effect", &choices())
        .unwrap_or_else(|| RANDOM.to_string())
}

pub fn choose(name: &str) -> io::Result<()> {
    Conf::load("screen-saver", FILE).set("effect", name)
}
