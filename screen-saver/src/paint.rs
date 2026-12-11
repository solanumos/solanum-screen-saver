use solanum_common::pixels::{Canvas, Face, Rect};
use solanum_common::theme::{Colour, Theme};

use crate::picture::{Cell, Picture};

const LARGEST: i32 = 16;

pub struct Colours {
    back: Colour,
    full: Colour,
}

impl Colours {
    pub fn current() -> Colours {
        let theme = Theme::current();
        Colours {
            back: theme.colour("bg"),
            full: theme.colour("fg"),
        }
    }
}

struct Grid {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    size: u32,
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
    Grid {
        left: start(spot.0, wide, picture.width * width, snap),
        top: start(spot.1, tall, picture.height * height, snap),
        width,
        height,
        size,
    }
}

pub fn draw(
    canvas: &mut Canvas<'_>,
    colours: &Colours,
    picture: &Picture,
    spot: (f64, f64),
    cells: &[Cell],
) {
    canvas.fill(colours.back);
    let grid = grid(picture, canvas, spot);
    let mut at = 0;
    while let Some(cell) = cells.get(at) {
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
            canvas.rect(area, colours.full);
            continue;
        };
        let mut run = String::from(glyph);
        let mut column = cell.x;
        while let Some(next) = cells.get(at) {
            match next.glyph {
                Some(more) if next.y == cell.y && next.x == column + 1 => run.push(more),
                _ => break,
            }
            column += 1;
            at += 1;
        }
        canvas.text(Face::Display, grid.size, x, y, &run, colours.full);
    }
}
