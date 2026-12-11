use crate::effect::Effect;
use crate::paint::{Ink, Mark};
use crate::picture::{Cell, Glyph, Picture};
use crate::random::Random;

const MARGIN: i32 = 8;
const REVEAL: i32 = 20;
const LONGEST: i32 = 96;

pub struct Life {
    order: Vec<Cell>,
    rate: i32,
    width: i32,
    height: i32,
    alive: Vec<bool>,
    before: Vec<bool>,
    glyphs: Vec<Option<Glyph>>,
    spare: Vec<Glyph>,
    random: Random,
    fading: i32,
}

impl Life {
    pub fn new(picture: &Picture, random: &mut Random) -> Life {
        let (width, height) = (picture.width + 2 * MARGIN, picture.height + 2 * MARGIN);
        let mut alive = vec![false; (width * height) as usize];
        let mut glyphs = vec![None; alive.len()];
        for cell in &picture.cells {
            let at = ((cell.y + MARGIN) * width + cell.x + MARGIN) as usize;
            alive[at] = true;
            glyphs[at] = cell.glyph;
        }
        let mut order = picture.cells.clone();
        random.shuffle(&mut order);
        Life {
            rate: order.len() as i32 / REVEAL + 1,
            order,
            width,
            height,
            before: vec![false; alive.len()],
            alive,
            glyphs,
            spare: picture.cells.iter().filter_map(|cell| cell.glyph).collect(),
            random: random.fork(),
            fading: 0,
        }
    }

    fn lives(&self, x: i32, y: i32) -> bool {
        (0..self.width).contains(&x)
            && (0..self.height).contains(&y)
            && self.alive[(y * self.width + x) as usize]
    }

    fn next(&self) -> Vec<bool> {
        let mut next = self.alive.clone();
        for (at, cell) in next.iter_mut().enumerate() {
            let (x, y) = (at as i32 % self.width, at as i32 / self.width);
            let around = (-1..=1)
                .flat_map(|down| (-1..=1).map(move |right| (right, down)))
                .filter(|&(right, down)| (right, down) != (0, 0) && self.lives(x + right, y + down))
                .count();
            *cell = around == 3 || (around == 2 && *cell);
        }
        next
    }

    fn generation(&mut self, step: i32) {
        let next = self.next();
        if step >= LONGEST || next == self.alive || next == self.before || !next.contains(&true) {
            self.fading = 1;
            return;
        }
        for (at, &born) in next.iter().enumerate() {
            if born && self.glyphs[at].is_none() && !self.spare.is_empty() {
                let pick = self.random.below(self.spare.len() as i32) as usize;
                self.glyphs[at] = Some(self.spare[pick]);
            }
        }
        self.before = std::mem::replace(&mut self.alive, next);
    }
}

impl Effect for Life {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        let shown = (step * self.rate).min(self.order.len() as i32);
        for (at, &cell) in (0..).zip(self.order.iter().take(shown as usize)) {
            let ink = if at >= shown - self.rate {
                Ink::Grey
            } else {
                Ink::Full
            };
            marks.push(Mark { cell, ink });
        }
        step * self.rate >= self.order.len() as i32 + self.rate
    }

    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        match self.fading {
            0 if step > 0 => self.generation(step),
            0 => {}
            1 => self.fading = 2,
            _ => return true,
        }
        for (at, (&alive, &before)) in (0..).zip(self.alive.iter().zip(&self.before)) {
            let ink = match (alive, before, self.fading) {
                (true, _, 1) => Ink::Grey,
                (true, _, 2) => Ink::Faint,
                (true, false, _) if step > 0 => Ink::Grey,
                (true, _, _) => Ink::Full,
                (false, true, 0) => Ink::Faint,
                _ => continue,
            };
            let cell = Cell {
                x: at % self.width - MARGIN,
                y: at / self.width - MARGIN,
                glyph: self.glyphs[at as usize],
            };
            marks.push(Mark { cell, ink });
        }
        false
    }
}
