use solanum_common::{config, fs, log};
use unicode_bidi::BidiInfo;
use unicode_segmentation::UnicodeSegmentation;

const MOST: u64 = 64 << 10;
const WIDEST: usize = 200;
const TALLEST: usize = 100;
const TAB: usize = 8;
const BURST: &str = include_str!("../../files/usr/share/solanum/screen-saver/text.txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    pub text: &'static str,
    pub rtl: bool,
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

fn plain(cluster: &'static str, rtl: bool) -> Glyph {
    let blank = cluster
        .chars()
        .next()
        .is_none_or(|letter| letter.is_whitespace() || letter.is_control());
    Glyph {
        text: if blank { " " } else { cluster },
        rtl,
    }
}

fn untabbed(line: &'static str) -> &'static str {
    if !line.contains('\t') {
        return line;
    }
    let mut spread = String::new();
    let mut column = 0;
    for cluster in line.graphemes(true) {
        if cluster == "\t" {
            let gap = TAB - column % TAB;
            spread.extend(std::iter::repeat_n(' ', gap));
            column += gap;
        } else {
            spread.push_str(cluster);
            column += 1 + usize::from(wide(cluster));
        }
    }
    spread.leak()
}

fn wide(cluster: &str) -> bool {
    cluster.chars().next().is_some_and(|letter| {
        matches!(letter,
            '\u{1100}'..='\u{115f}' | '\u{2e80}'..='\u{303e}' | '\u{3041}'..='\u{a4cf}'
            | '\u{ac00}'..='\u{d7a3}' | '\u{f900}'..='\u{faff}' | '\u{fe30}'..='\u{fe6f}'
            | '\u{ff00}'..='\u{ff60}' | '\u{ffe0}'..='\u{ffe6}' | '\u{1f300}'..='\u{1f64f}'
            | '\u{1f680}'..='\u{1f6ff}' | '\u{1f900}'..='\u{1f9ff}' | '\u{1fa70}'..='\u{1faff}'
            | '\u{20000}'..='\u{3fffd}')
    })
}

fn row(line: &'static str) -> (bool, Vec<Glyph>) {
    let line = untabbed(line);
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
            for cluster in line[run].graphemes(true) {
                let glyph = plain(cluster, rtl);
                if !wide(cluster) {
                    glyphs.push(glyph);
                    continue;
                }
                let second = Glyph {
                    text: if glyph.text == " " { " " } else { "" },
                    rtl,
                };
                glyphs.extend(if rtl {
                    [second, glyph]
                } else {
                    [glyph, second]
                });
            }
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
                Ok(text) => Some(&*text.leak()),
                Err(error) => {
                    log::warn(format_args!("{} is left out: {error}", path.display()));
                    None
                }
            }
        });
        own.and_then(Picture::parse)
            .or_else(|| Picture::parse(BURST))
            .unwrap_or_default()
    }

    fn parse(text: &'static str) -> Option<Picture> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let rows: Vec<(bool, Vec<Glyph>)> = text.lines().take(TALLEST).map(row).collect();
        let pixels = rows
            .iter()
            .flat_map(|(_, glyphs)| glyphs)
            .all(|glyph| matches!(glyph.text, " " | "▀" | "▄" | "█"));
        let extent = |(rtl, glyphs): &(bool, Vec<Glyph>)| {
            let blank = |glyph: &&Glyph| glyph.text == " ";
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
                match glyph.text {
                    " " | "" => {}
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
        let right = cells
            .iter()
            .map(|cell| cell.x + i32::from(cell.glyph.is_some_and(|glyph| wide(glyph.text))))
            .max()?;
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
