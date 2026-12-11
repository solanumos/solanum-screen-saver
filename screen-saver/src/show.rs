use std::process::ExitCode;
use std::time::{Duration, Instant};

use solanum_common::log;
use solanum_common::pixels::{
    self, Act, Canvas, Edge, Input, Layer, Place, Program, Screen, Surface,
};
use solanum_common::theme::{Colour, Theme};

const SETTLE: Duration = Duration::from_millis(600);

struct Saver {
    background: Colour,
    pointer: Option<(Place, f64, f64)>,
    started: Instant,
}

impl Saver {
    fn moved(&mut self, place: &Place, x: f64, y: f64) -> Act {
        if let Some((was, from_x, from_y)) = &self.pointer {
            let far = was != place || (x - from_x).abs() + (y - from_y).abs() >= 1.0;
            if far && self.started.elapsed() >= SETTLE {
                return Act::QUIT;
            }
        }
        self.pointer = Some((place.clone(), x, y));
        Act::NONE
    }
}

impl Program for Saver {
    type Message = ();

    fn draw(&mut self, _place: &Place, canvas: &mut Canvas<'_>) {
        canvas.fill(self.background);
    }

    fn surfaces(&mut self, _screen: &Screen, _screens: &[Screen]) -> Vec<Surface> {
        vec![
            Surface::new(Layer::Overlay)
                .edges(&Edge::ALL)
                .exclusive(-1)
                .keyboard(),
        ]
    }

    fn input(&mut self, input: &Input) -> Act {
        match input {
            Input::Key(_) | Input::Press { .. } | Input::Scroll { .. } => Act::QUIT,
            Input::Enter { place, x, y } | Input::Motion { place, x, y } => {
                self.moved(place, *x, *y)
            }
            _ => Act::NONE,
        }
    }
}

pub fn run() -> ExitCode {
    let saver = Saver {
        background: Theme::current().colour("bg"),
        pointer: None,
        started: Instant::now(),
    };
    match pixels::layers("solanum-screen-saver", saver) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error(format_args!("the screensaver can't be shown: {error}"));
            ExitCode::FAILURE
        }
    }
}
