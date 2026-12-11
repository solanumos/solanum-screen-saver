mod print;

use crate::paint::Mark;
use crate::picture::Picture;

pub trait Effect {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool;
    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool;
}

pub fn make(picture: &Picture) -> Box<dyn Effect> {
    Box::new(print::Print::new(picture))
}
