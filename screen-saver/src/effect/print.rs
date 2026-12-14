use crate::effect::Effect;
use crate::paint::{Ink, Mark};
use crate::picture::{Cell, Picture};

const STEPS: i32 = 30;

pub struct Print {
    cells: Vec<(i32, Cell)>,
    width: i32,
    end: i32,
    rate: i32,
}

impl Print {
    pub fn new(picture: &Picture) -> Print {
        let width = picture.width.max(1);
        let end = width * picture.height;
        Print {
            cells: picture
                .cells
                .iter()
                .map(|&cell| (cell.y * width + cell.x, cell))
                .collect(),
            width,
            end,
            rate: end / STEPS + 1,
        }
    }

    fn frame(&self, head: i32, marks: &mut Vec<Mark>) {
        for &(at, cell) in &self.cells {
            if at < head {
                let ink = if at >= head - self.rate {
                    Ink::Grey
                } else {
                    Ink::Full
                };
                marks.push(Mark { cell, ink });
            }
        }
        if head >= self.end {
            return;
        }
        let (row, caret) = (head / self.width, head % self.width);
        for x in caret..self.width {
            let cell = Cell {
                x,
                y: row,
                glyph: None,
            };
            let ink = if x == caret { Ink::Grey } else { Ink::Faint };
            marks.push(Mark { cell, ink });
        }
    }
}

impl Effect for Print {
    fn build(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        let head = step * self.rate;
        self.frame(head, marks);
        head >= self.end + self.rate
    }

    fn clear(&mut self, step: i32, marks: &mut Vec<Mark>) -> bool {
        let head = self.end - step * self.rate;
        if head <= 0 {
            return true;
        }
        self.frame(head, marks);
        false
    }
}
