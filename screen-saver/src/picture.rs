use solanum_common::{config, fs, log};

const MOST: u64 = 64 << 10;
const WIDEST: usize = 200;
const TALLEST: usize = 100;
const BURST: &str = include_str!("../../files/usr/share/solanum/screen-saver/text.txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
    pub glyph: Option<char>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub pixels: bool,
    pub width: i32,
    pub height: i32,
    pub cells: Vec<Cell>,
}

fn plain(glyph: char) -> char {
    if glyph.is_whitespace() || glyph.is_control() {
        ' '
    } else {
        glyph
    }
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
        let rows: Vec<Vec<char>> = text
            .lines()
            .take(TALLEST)
            .map(|line| line.chars().take(WIDEST).map(plain).collect())
            .collect();
        let pixels = rows
            .iter()
            .flatten()
            .all(|glyph| matches!(glyph, ' ' | '▀' | '▄' | '█'));
        let mut cells = Vec::new();
        for (y, row) in (0..).zip(&rows) {
            for (x, &glyph) in (0..).zip(row) {
                let pixel = |y| Cell { x, y, glyph: None };
                match glyph {
                    ' ' => {}
                    _ if !pixels => cells.push(Cell {
                        x,
                        y,
                        glyph: Some(glyph),
                    }),
                    '▀' => cells.push(pixel(2 * y)),
                    '▄' => cells.push(pixel(2 * y + 1)),
                    _ => cells.extend([pixel(2 * y), pixel(2 * y + 1)]),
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
            pixels,
            width: right - left + 1,
            height: bottom - top + 1,
            cells,
        })
    }
}
