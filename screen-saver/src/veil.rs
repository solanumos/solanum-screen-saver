use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use solanum_common::log;
use solanum_common::pixels::{
    self, Act, Canvas, Edge, Layer, Place, Program, Rect, Screen, Sender, Surface, Tone,
};
use solanum_common::theme::Colour;

use crate::control;
use crate::settings;

const STEP: Duration = Duration::from_millis(120);
const TONES: [u8; 4] = [3, 5, 7, 9];
const DOT: i32 = 1;

struct Veil {
    at: usize,
}

impl Program for Veil {
    type Message = ();

    fn draw(&mut self, _place: &Place, canvas: &mut Canvas<'_>) {
        canvas.clear();
        let whole = Rect {
            x: 0,
            y: 0,
            width: canvas.width(),
            height: canvas.height(),
        };
        canvas.dither(whole, Tone::Step(TONES[self.at]), DOT, Colour::BLACK);
    }

    fn start(&mut self, _sender: Sender<()>) -> Act {
        Act::REDRAW.after(STEP)
    }

    fn tick(&mut self) -> Act {
        if self.at + 1 == TONES.len() {
            return Act::NONE;
        }
        self.at += 1;
        Act::REDRAW.after(STEP)
    }

    fn surfaces(&mut self, _screen: &Screen, _screens: &[Screen]) -> Vec<Surface> {
        vec![
            Surface::new(Layer::Overlay)
                .edges(&Edge::ALL)
                .exclusive(-1)
                .click_through(),
        ]
    }
}

pub fn late(until: u128) -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.is_ok_and(|now| now.as_millis() > until)
}

pub fn run(until: &str) -> ExitCode {
    let _held = match control::hold(control::VEIL) {
        Ok(Some(held)) => held,
        Ok(None) => return ExitCode::SUCCESS,
        Err(error) => {
            log::error(format_args!("the veil can't hold its place: {error}"));
            return ExitCode::FAILURE;
        }
    };
    if late(until.parse().unwrap_or(0)) {
        return ExitCode::SUCCESS;
    }
    let at = match settings::still() {
        true => TONES.len() - 1,
        false => 0,
    };
    match pixels::layers("solanum-screen-saver", Veil { at }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error(format_args!("the screens can't be dimmed: {error}"));
            ExitCode::FAILURE
        }
    }
}
