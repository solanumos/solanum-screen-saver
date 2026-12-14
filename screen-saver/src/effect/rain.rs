use crate::effect::Effect;
use crate::paint::{Ink, Mark};
use crate::picture::{Cell, Picture};
use crate::random::Random;

const SPEED: i32 = 2;
const SPREAD: i32 = 16;
const TAIL: i32 = 2;

struct Drop {
    cell: Cell,
    wait: i32,
    fall: i32,
}

pub struct Rain {
    drops: Vec<Drop>,
    height: i32,
}

fn falling(cell: Cell, y: i32, marks: &mut Vec<Mark>) {
    for above in 0..=TAIL {
        let ink = if above == 0 { Ink::Grey } else { Ink::Faint };
        let cell = Cell {
            y: y - above,
            ..cell
        };
        marks.push(Mark { cell, ink });
    }
}

impl Rain {
    pub fn new(picture: &Picture, random: &mut Random) -> Rain {
        let drops = picture.cells.iter().map(|&cell| Drop {
            cell,
            wait: random.below(SPREAD),
            fall: cell.y + 1 + random.below(6),
        });
        Rain {
            drops: drops.collect(),
            height: picture.height,
        }
    }
}

impl Effect for Rain {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        let mut landed = Vec::new();
        for drop in &self.drops {
            let moved = (step - drop.wait) * SPEED;
            if moved >= drop.fall {
                landed.push(drop.cell);
            } else if moved >= 0 {
                falling(drop.cell, drop.cell.y - drop.fall + moved, marks);
            }
        }
        let done = landed.len() == self.drops.len();
        marks.extend(landed.into_iter().map(|cell| Mark {
            cell,
            ink: Ink::Full,
        }));
        done
    }

    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        let mut resting = Vec::new();
        let mut done = true;
        for drop in &self.drops {
            let moved = (step - drop.wait) * SPEED;
            let y = drop.cell.y + moved;
            if moved <= 0 {
                resting.push(drop.cell);
            } else if y - TAIL <= self.height {
                falling(drop.cell, y, marks);
            } else {
                continue;
            }
            done = false;
        }
        marks.extend(resting.into_iter().map(|cell| Mark {
            cell,
            ink: Ink::Full,
        }));
        done
    }
}
