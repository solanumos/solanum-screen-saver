use solanum_common::pixels::{Canvas, Rect};
use solanum_common::theme::{Colour, Theme};

use crate::picture::Picture;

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
    let most = wide.min(tall) * 2 / 5;
    let mut unit = LARGEST;
    while unit > 1 && picture.width.max(picture.height) * unit > most {
        unit /= 2;
    }
    Grid {
        left: start(spot.0, wide, picture.width * unit, unit),
        top: start(spot.1, tall, picture.height * unit, unit),
        width: unit,
        height: unit,
    }
}

pub fn draw(canvas: &mut Canvas<'_>, colours: &Colours, picture: &Picture, spot: (f64, f64)) {
    canvas.fill(colours.back);
    let grid = grid(picture, canvas, spot);
    for cell in &picture.cells {
        let area = Rect {
            x: grid.left + cell.x * grid.width,
            y: grid.top + cell.y * grid.height,
            width: grid.width,
            height: grid.height,
        };
        canvas.rect(area, colours.full);
    }
}
