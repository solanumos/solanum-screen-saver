mod print;
mod wipe;

use crate::paint::Mark;
use crate::picture::Picture;
use crate::random::Random;

const NAMES: [&str; 2] = ["print", "wipe"];

pub trait Effect {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool;
    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool;
}

pub fn make(picture: &Picture, random: &mut Random) -> Box<dyn Effect> {
    match NAMES[random.below(NAMES.len() as i32) as usize] {
        "wipe" => Box::new(wipe::Wipe::new(picture, random)),
        _ => Box::new(print::Print::new(picture)),
    }
}
