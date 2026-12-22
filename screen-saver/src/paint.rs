use solanum_common::pixels::{Canvas, Face, Rect, Tone};
use solanum_common::theme::{Colour, Theme};

use crate::picture::{Cell, Picture};

const LARGEST: i32 = 16;
const UNIT: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Full,
    Grey,
    Half,
    Quarter,
    Faint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub cell: Cell,
    pub ink: Ink,
}

pub struct Colours {
    back: Colour,
    full: Colour,
    grey: Colour,
    faint: Colour,
}

impl Colours {
    pub fn current() -> Colours {
        let theme = Theme::current();
        Colours {
            back: theme.colour("bg"),
            full: theme.colour("fg"),
            grey: theme.colour("fg-2"),
            faint: theme.colour("line"),
        }
    }

    fn ink(&self, ink: Ink) -> Colour {
        match ink {
            Ink::Full => self.full,
            Ink::Grey | Ink::Half => self.grey,
            Ink::Quarter | Ink::Faint => self.faint,
        }
    }
}

fn block(canvas: &mut Canvas<'_>, colours: &Colours, area: Rect, ink: Ink) {
    let dot = (area.width.min(area.height) / 4).max(1);
    match ink {
        Ink::Half => canvas.dither(area, Tone::Half, dot, colours.full),
        Ink::Quarter => canvas.dither(area, Tone::Quarter, dot, colours.full),
        _ => canvas.rect(area, colours.ink(ink)),
    }
}

pub fn settle(marks: &mut Vec<Mark>) {
    marks.reverse();
    marks.sort_by_key(|mark| (mark.cell.y, mark.cell.x));
    marks.dedup_by_key(|mark| (mark.cell.x, mark.cell.y));
}

struct Grid {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    size: u32,
    whole: bool,
}

fn start(share: f64, room: i32, span: i32, snap: i32) -> i32 {
    if span >= room {
        return (room - span) / 2;
    }
    let start = (share * f64::from(room) - f64::from(span) / 2.0).round() as i32;
    let start = start.clamp(0, room - span);
    start - start % snap
}

fn grid(picture: &Picture, canvas: &Canvas<'_>, spot: (f64, f64)) -> Grid {
    let (wide, tall) = (canvas.width(), canvas.height());
    let (width, height, size) = if picture.pixels {
        let most = wide.min(tall) * 2 / 5;
        let mut unit = LARGEST;
        while unit > 1 && picture.width.max(picture.height) * unit > most {
            unit /= 2;
        }
        (unit, unit, 0)
    } else {
        let cell = |size: u32| {
            let (width, height) = canvas.measure(Face::Display, size, "M");
            (width.max(1), height.max(1), size)
        };
        (1..=8)
            .rev()
            .map(|times| cell(11 * times))
            .find(|&(width, height, _)| {
                picture.width * width <= wide * 4 / 5 && picture.height * height <= tall * 3 / 5
            })
            .unwrap_or_else(|| cell(11))
    };
    let snap = if picture.pixels { width } else { 1 };
    let whole = picture.pixels || {
        let line = "M".repeat(usize::try_from(picture.width).unwrap_or(0));
        canvas.measure(Face::Display, size, &line).0 == picture.width * width
    };
    Grid {
        left: start(spot.0, wide, picture.width * width, snap),
        top: start(spot.1, tall, picture.height * height, snap),
        width,
        height,
        size,
        whole,
    }
}

pub fn veil(canvas: &mut Canvas<'_>, colours: &Colours, tone: u8) {
    canvas.clear();
    let whole = Rect {
        x: 0,
        y: 0,
        width: canvas.width(),
        height: canvas.height(),
    };
    canvas.dither(whole, Tone::Step(tone), UNIT, colours.back);
}

pub fn draw(
    canvas: &mut Canvas<'_>,
    colours: &Colours,
    picture: &Picture,
    spot: (f64, f64),
    marks: &[Mark],
) {
    canvas.fill(colours.back);
    let grid = grid(picture, canvas, spot);
    let mut at = 0;
    while let Some(&Mark { cell, ink }) = marks.get(at) {
        let (x, y) = (
            grid.left + cell.x * grid.width,
            grid.top + cell.y * grid.height,
        );
        at += 1;
        let Some(glyph) = cell.glyph else {
            let area = Rect {
                x,
                y,
                width: grid.width,
                height: grid.height,
            };
            block(canvas, colours, area, ink);
            continue;
        };
        let mut run = vec![glyph.text()];
        let mut column = cell.x;
        while let Some(next) = marks.get(at).filter(|_| grid.whole || glyph.rtl) {
            match &next.cell.glyph {
                Some(more)
                    if next.ink == ink
                        && next.cell.y == cell.y
                        && next.cell.x == column + 1
                        && more.rtl == glyph.rtl =>
                {
                    run.push(more.text())
                }
                _ => break,
            }
            column += 1;
            at += 1;
        }
        if glyph.rtl {
            run.reverse();
        }
        let run = run.concat();
        canvas.text(Face::Display, grid.size, x, y, &run, colours.ink(ink));
    }
}
