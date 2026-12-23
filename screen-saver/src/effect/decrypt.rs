use std::collections::HashSet;

use crate::effect::Effect;
use crate::paint::{Ink, Mark};
use crate::picture::{Cell, Glyph, Picture};
use crate::random::Random;

const CIPHER: &str = "#$%&*+/0123456789<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^{|}~";
const WAKE: i32 = 8;
const SOLVE: i32 = 24;
const NOISE: [Option<Ink>; 4] = [Some(Ink::Half), Some(Ink::Quarter), Some(Ink::Faint), None];

struct Spot {
    cell: Cell,
    wake: i32,
    solve: i32,
    real: bool,
}

pub struct Decrypt {
    spots: Vec<Spot>,
    random: Random,
}

impl Decrypt {
    pub fn new(picture: &Picture, random: &mut Random) -> Decrypt {
        let real: HashSet<(i32, i32)> = picture.cells.iter().map(|cell| (cell.x, cell.y)).collect();
        let every = (0..picture.height)
            .flat_map(|y| (0..picture.width).map(move |x| Cell { x, y, glyph: None }));
        let cells: Vec<Cell> = if picture.pixels {
            every.collect()
        } else {
            picture.cells.clone()
        };
        let spots = cells.into_iter().map(|cell| Spot {
            cell,
            wake: random.below(WAKE),
            solve: WAKE + random.below(SOLVE),
            real: real.contains(&(cell.x, cell.y)),
        });
        Decrypt {
            spots: spots.collect(),
            random: random.fork(),
        }
    }

    fn frame(&mut self, time: i32, marks: &mut Vec<Mark>) {
        for spot in &self.spots {
            if time < spot.wake || (time >= spot.solve && !spot.real) {
                continue;
            }
            let mut cell = spot.cell;
            let ink = if time >= spot.solve {
                Some(Ink::Full)
            } else if let Some(glyph) = cell.glyph.as_mut() {
                let at = self.random.below(CIPHER.len() as i32) as usize;
                *glyph = Glyph {
                    text: &CIPHER[at..=at],
                    rtl: false,
                };
                Some(if self.random.below(2) == 0 {
                    Ink::Grey
                } else {
                    Ink::Faint
                })
            } else {
                NOISE[self.random.below(NOISE.len() as i32) as usize]
            };
            if let Some(ink) = ink {
                marks.push(Mark { cell, ink });
            }
        }
    }
}

impl Effect for Decrypt {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        self.frame(step, marks);
        step >= WAKE + SOLVE
    }

    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        self.frame(WAKE + SOLVE - step, marks);
        step > WAKE + SOLVE
    }
}
