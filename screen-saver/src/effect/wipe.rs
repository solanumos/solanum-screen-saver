use crate::effect::Effect;
use crate::paint::{Ink, Mark};
use crate::picture::{Cell, Picture};
use crate::random::Random;

const STEPS: i32 = 24;

pub struct Wipe {
    cells: Vec<(i32, Cell)>,
    band: Vec<(i32, Cell)>,
    end: i32,
    speed: i32,
}

impl Wipe {
    pub fn new(picture: &Picture, random: &mut Random) -> Wipe {
        let (across, down) = (random.below(2) == 0, random.below(2) == 0);
        let tall = if picture.pixels { 1 } else { 2 };
        let (width, height) = (picture.width, picture.height);
        let distance = |cell: &Cell| {
            let x = if across { cell.x } else { width - 1 - cell.x };
            let y = if down { cell.y } else { height - 1 - cell.y };
            x + y * tall
        };
        let every = (0..height).flat_map(|y| (0..width).map(move |x| Cell { x, y, glyph: None }));
        let end = width + (height - 1) * tall;
        Wipe {
            cells: picture
                .cells
                .iter()
                .map(|cell| (distance(cell), *cell))
                .collect(),
            band: every.map(|cell| (distance(&cell), cell)).collect(),
            end,
            speed: end / STEPS + 1,
        }
    }

    fn frame(&self, step: i32, erase: bool, marks: &mut Vec<Mark>) -> bool {
        let front = step * self.speed;
        let near = |distance: i32| {
            if erase {
                distance - front + 1
            } else {
                front - distance
            }
        };
        for &(distance, cell) in &self.band {
            if (1 - self.speed..=0).contains(&near(distance)) {
                marks.push(Mark {
                    cell,
                    ink: Ink::Faint,
                });
            }
        }
        for &(distance, cell) in &self.cells {
            let near = near(distance);
            if near > 0 {
                let ink = if near <= self.speed {
                    Ink::Grey
                } else {
                    Ink::Full
                };
                marks.push(Mark { cell, ink });
            }
        }
        front >= self.end + self.speed
    }
}

impl Effect for Wipe {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        self.frame(step, false, marks)
    }

    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        self.frame(step, true, marks)
    }
}
