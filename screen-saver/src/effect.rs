mod beams;
mod decrypt;
mod life;
mod print;
mod rain;
mod wipe;

use crate::paint::Mark;
use crate::picture::Picture;
use crate::random::Random;

pub const NAMES: [&str; 6] = ["beams", "rain", "decrypt", "print", "wipe", "life"];

pub trait Effect {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool;
    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool;
}

pub fn make(name: &str, picture: &Picture, random: &mut Random) -> Box<dyn Effect> {
    let name = match NAMES.iter().find(|&&known| known == name) {
        Some(known) => known,
        None => NAMES[random.below(NAMES.len() as i32) as usize],
    };
    match name {
        "beams" => Box::new(beams::Beams::new(picture, random)),
        "rain" => Box::new(rain::Rain::new(picture, random)),
        "decrypt" => Box::new(decrypt::Decrypt::new(picture, random)),
        "wipe" => Box::new(wipe::Wipe::new(picture, random)),
        "life" => Box::new(life::Life::new(picture, random)),
        _ => Box::new(print::Print::new(picture)),
    }
}
