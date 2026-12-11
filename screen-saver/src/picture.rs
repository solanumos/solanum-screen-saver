use solanum_common::{config, fs, log};

const MOST: u64 = 64 << 10;
const WIDEST: usize = 200;
const TALLEST: usize = 100;
const BURST: &str = include_str!("../../files/usr/share/solanum/screen-saver/text.txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub width: i32,
    pub height: i32,
    pub cells: Vec<Cell>,
}

impl Picture {
    pub fn load() -> Picture {
        let own = config::find("screen-saver", "text.txt").and_then(|path| {
            match fs::read_text(&path, MOST) {
                Ok(text) => Some(text),
                Err(error) => {
                    log::warn(format_args!("{} is left out: {error}", path.display()));
                    None
                }
            }
        });
        own.as_deref()
            .and_then(Picture::parse)
            .or_else(|| Picture::parse(BURST))
            .unwrap_or_default()
    }

    fn parse(text: &str) -> Option<Picture> {
        let mut cells = Vec::new();
        for (y, line) in (0..).zip(text.lines().take(TALLEST)) {
            for (x, glyph) in (0..).zip(line.chars().take(WIDEST)) {
                let pixel = |y| Cell { x, y };
                match glyph {
                    '▀' => cells.push(pixel(2 * y)),
                    '▄' => cells.push(pixel(2 * y + 1)),
                    '█' => cells.extend([pixel(2 * y), pixel(2 * y + 1)]),
                    _ if glyph.is_whitespace() => {}
                    _ => return None,
                }
            }
        }
        let left = cells.iter().map(|cell| cell.x).min()?;
        let top = cells.iter().map(|cell| cell.y).min()?;
        let right = cells.iter().map(|cell| cell.x).max()?;
        let bottom = cells.iter().map(|cell| cell.y).max()?;
        for cell in &mut cells {
            cell.x -= left;
            cell.y -= top;
        }
        Some(Picture {
            width: right - left + 1,
            height: bottom - top + 1,
            cells,
        })
    }
}
