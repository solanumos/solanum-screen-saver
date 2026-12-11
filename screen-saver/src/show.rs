use std::process::ExitCode;
use std::time::{Duration, Instant};

use solanum_common::log;
use solanum_common::pixels::{
    self, Act, Canvas, Edge, Input, Layer, Place, Program, Screen, Sender, Surface,
};

use crate::paint::{self, Colours};
use crate::picture::{Cell, Picture};
use crate::random::Random;

const SETTLE: Duration = Duration::from_millis(600);
const STEP: Duration = Duration::from_millis(120);
const HOLD: u32 = 50;
const REST: u32 = 10;

enum Phase {
    Hold,
    Rest,
}

struct Saver {
    colours: Colours,
    picture: Picture,
    random: Random,
    spot: (f64, f64),
    phase: Phase,
    step: u32,
    shown: Vec<Cell>,
    pointer: Option<(Place, f64, f64)>,
    started: Instant,
}

impl Saver {
    fn round(&mut self) {
        let mut share = || 0.2 + 0.6 * self.random.share();
        self.spot = (share(), share());
        self.phase = Phase::Hold;
        self.step = 0;
        self.shown.clone_from(&self.picture.cells);
    }

    fn advance(&mut self) -> bool {
        self.step += 1;
        match self.phase {
            Phase::Hold if self.step >= HOLD => {
                self.phase = Phase::Rest;
                self.step = 0;
                self.shown.clear();
                true
            }
            Phase::Rest if self.step >= REST => {
                self.round();
                true
            }
            _ => false,
        }
    }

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
        paint::draw(canvas, &self.colours, &self.picture, self.spot, &self.shown);
    }

    fn start(&mut self, _sender: Sender<()>) -> Act {
        Act::REDRAW.after(STEP)
    }

    fn tick(&mut self) -> Act {
        let act = if self.advance() {
            Act::REDRAW
        } else {
            Act::NONE
        };
        act.after(STEP)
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
    let mut saver = Saver {
        colours: Colours::current(),
        picture: Picture::load(),
        random: Random::seeded(),
        spot: (0.5, 0.5),
        phase: Phase::Hold,
        step: 0,
        shown: Vec::new(),
        pointer: None,
        started: Instant::now(),
    };
    saver.round();
    match pixels::layers("solanum-screen-saver", saver) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error(format_args!("the screensaver can't be shown: {error}"));
            ExitCode::FAILURE
        }
    }
}
