use crate::effect::Effect;
use crate::paint::{Ink, Mark};
use crate::picture::{Cell, Picture};
use crate::random::Random;

const SPEED: i32 = 3;
const SPREAD: i32 = 12;
const TAIL: i32 = 4;

pub struct Beams {
    cells: Vec<Cell>,
    lines: Vec<(i32, bool)>,
    across: bool,
    length: i32,
    tall: i32,
    sweep: i32,
    end: i32,
}

impl Beams {
    pub fn new(picture: &Picture, random: &mut Random) -> Beams {
        let across = random.below(2) == 0;
        let (length, count) = if across {
            (picture.width, picture.height)
        } else {
            (picture.height, picture.width)
        };
        let lines = (0..count).map(|_| (random.below(SPREAD), random.below(2) == 0));
        let tall = if picture.pixels { 1 } else { 2 };
        let sweep = SPREAD + (length + TAIL) / SPEED + 1;
        Beams {
            cells: picture.cells.clone(),
            lines: lines.collect(),
            across,
            length,
            tall,
            sweep,
            end: sweep + (picture.width + picture.height * tall) / SPEED + 1,
        }
    }

    fn flip(&self, line: i32, along: i32) -> i32 {
        match self.lines.get(line as usize) {
            Some(&(_, true)) => self.length - 1 - along,
            _ => along,
        }
    }

    fn head(&self, line: i32, time: i32) -> i32 {
        self.lines
            .get(line as usize)
            .map_or(0, |&(wait, _)| (time - wait) * SPEED)
    }

    fn frame(&self, time: i32, marks: &mut Vec<Mark>) {
        for line in 0..self.lines.len() as i32 {
            let head = self.head(line, time);
            for along in (head - TAIL).max(0)..=head.min(self.length - 1) {
                let raw = self.flip(line, along);
                let (x, y) = if self.across {
                    (raw, line)
                } else {
                    (line, raw)
                };
                let ink = if along == head { Ink::Full } else { Ink::Faint };
                let cell = Cell { x, y, glyph: None };
                marks.push(Mark { cell, ink });
            }
        }
        let bright = (time - self.sweep) * SPEED;
        for &cell in &self.cells {
            let (line, raw) = if self.across {
                (cell.y, cell.x)
            } else {
                (cell.x, cell.y)
            };
            if self.flip(line, raw) < self.head(line, time) {
                let ink = if cell.x + cell.y * self.tall < bright {
                    Ink::Full
                } else {
                    Ink::Grey
                };
                marks.push(Mark { cell, ink });
            }
        }
    }
}

impl Effect for Beams {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        self.frame(step, marks);
        step >= self.end
    }

    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        self.frame(self.end - step, marks);
        step > self.end
    }
}
