mod beams;
mod decrypt;
mod print;
mod rain;
mod wipe;

use crate::paint::Mark;
use crate::picture::Picture;
use crate::random::Random;

const NAMES: [&str; 5] = ["beams", "rain", "decrypt", "print", "wipe"];

pub trait Effect {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool;
    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool;
}

pub fn make(picture: &Picture, random: &mut Random) -> Box<dyn Effect> {
    match NAMES[random.below(NAMES.len() as i32) as usize] {
        "beams" => Box::new(beams::Beams::new(picture, random)),
        "rain" => Box::new(rain::Rain::new(picture, random)),
        "decrypt" => Box::new(decrypt::Decrypt::new(picture, random)),
        "wipe" => Box::new(wipe::Wipe::new(picture, random)),
        _ => Box::new(print::Print::new(picture)),
    }
}
