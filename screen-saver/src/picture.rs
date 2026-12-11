use solanum_common::{config, fs, log};
use unicode_bidi::BidiInfo;
use unicode_segmentation::UnicodeSegmentation;

const MOST: u64 = 64 << 10;
const WIDEST: usize = 200;
const TALLEST: usize = 100;
const LONGEST: usize = 15;
const BURST: &str = include_str!("../../files/usr/share/solanum/screen-saver/text.txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    bytes: [u8; LONGEST],
    length: u8,
    pub rtl: bool,
}

impl Glyph {
    pub fn new(text: &str, rtl: bool) -> Glyph {
        let length = text
            .char_indices()
            .map(|(at, letter)| at + letter.len_utf8())
            .take_while(|&end| end <= LONGEST)
            .last()
            .unwrap_or(0);
        let mut bytes = [0; LONGEST];
        bytes[..length].copy_from_slice(&text.as_bytes()[..length]);
        Glyph {
            bytes,
            length: length as u8,
            rtl,
        }
    }

    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.bytes[..usize::from(self.length)]).unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
    pub glyph: Option<Glyph>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub pixels: bool,
    pub width: i32,
    pub height: i32,
    pub cells: Vec<Cell>,
}

fn plain(cluster: &str, rtl: bool) -> Glyph {
    let blank = cluster
        .chars()
        .next()
        .is_none_or(|letter| letter.is_whitespace() || letter.is_control());
    Glyph::new(if blank { " " } else { cluster }, rtl)
}

fn row(line: &str) -> (bool, Vec<Glyph>) {
    let end = line
        .grapheme_indices(true)
        .nth(WIDEST)
        .map_or(line.len(), |(at, _)| at);
    let line = &line[..end];
    let info = BidiInfo::new(line, None);
    let mut glyphs = Vec::new();
    for paragraph in &info.paragraphs {
        let (levels, runs) = info.visual_runs(paragraph, paragraph.range.clone());
        for run in runs {
            let rtl = levels[run.start].is_rtl();
            let start = glyphs.len();
            glyphs.extend(line[run].graphemes(true).map(|cluster| plain(cluster, rtl)));
            if rtl {
                glyphs[start..].reverse();
            }
        }
    }
    let rtl = info
        .paragraphs
        .first()
        .is_some_and(|paragraph| paragraph.level.is_rtl());
    (rtl, glyphs)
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
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let rows: Vec<(bool, Vec<Glyph>)> = text.lines().take(TALLEST).map(row).collect();
        let pixels = rows
            .iter()
            .flat_map(|(_, glyphs)| glyphs)
            .all(|glyph| matches!(glyph.text(), " " | "▀" | "▄" | "█"));
        let extent = |(rtl, glyphs): &(bool, Vec<Glyph>)| {
            let blank = |glyph: &&Glyph| glyph.text() == " ";
            let after = if *rtl {
                glyphs.iter().take_while(blank).count()
            } else {
                glyphs.iter().rev().take_while(blank).count()
            };
            (glyphs.len() - after) as i32
        };
        let widest = rows.iter().map(extent).max().unwrap_or(0);
        let mut cells = Vec::new();
        for (y, (rtl, glyphs)) in (0..).zip(&rows) {
            let shift = if *rtl {
                widest - glyphs.len() as i32
            } else {
                0
            };
            for (x, &glyph) in (shift..).zip(glyphs) {
                let pixel = |y| Cell { x, y, glyph: None };
                match glyph.text() {
                    " " => {}
                    _ if !pixels => cells.push(Cell {
                        x,
                        y,
                        glyph: Some(glyph),
                    }),
                    "▀" => cells.push(pixel(2 * y)),
                    "▄" => cells.push(pixel(2 * y + 1)),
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
