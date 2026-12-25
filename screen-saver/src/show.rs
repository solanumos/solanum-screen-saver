use std::process::ExitCode;
use std::time::{Duration, Instant};

use solanum_common::log;
use solanum_common::pixels::{
    self, Act, Canvas, Edge, Input, Layer, Place, Program, Screen, Sender, Surface,
};

use crate::control;
use crate::effect::{self, Effect};
use crate::paint::{self, Colours, Ink, Mark};
use crate::picture::Picture;
use crate::random::Random;
use crate::session;
use crate::settings;

const SETTLE: Duration = Duration::from_millis(600);
const NUDGE: f64 = 4.0;
const STEP: Duration = Duration::from_millis(120);
const WATCH: Duration = Duration::from_secs(1);
const MOVE: Duration = Duration::from_secs(30);
const HOLD: i32 = 50;
const REST: i32 = 10;
const VEIL: [u8; 5] = [3, 6, 9, 12, 14];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Build,
    Hold,
    Clear,
    Rest,
}

struct Saver {
    colours: Colours,
    picture: Picture,
    random: Random,
    effect: Box<dyn Effect>,
    spot: (f64, f64),
    phase: Phase,
    step: i32,
    marks: Vec<Mark>,
    pointer: Option<(Place, f64, f64)>,
    veil: usize,
    started: Instant,
    watched: Instant,
    still: bool,
    placed: Instant,
}

impl Saver {
    fn switch(&mut self, phase: Phase) {
        self.phase = phase;
        self.step = 0;
    }

    fn place(&mut self) {
        let mut share = || 0.2 + 0.6 * self.random.share();
        self.spot = (share(), share());
        self.placed = Instant::now();
    }

    fn whole(&mut self) {
        let cells = self.picture.cells.iter();
        self.marks = cells
            .map(|&cell| Mark {
                cell,
                ink: Ink::Full,
            })
            .collect();
    }

    fn round(&mut self) {
        self.place();
        self.effect = effect::make(&settings::effect(), &self.picture, &mut self.random);
        self.switch(Phase::Build);
    }

    fn advance(&mut self) -> bool {
        match self.phase {
            Phase::Hold if self.step >= HOLD => self.switch(Phase::Clear),
            Phase::Rest if self.step >= REST => self.round(),
            Phase::Hold | Phase::Rest => {
                self.step += 1;
                return false;
            }
            Phase::Build | Phase::Clear => {}
        }
        self.marks.clear();
        let done = if self.phase == Phase::Build {
            self.effect.build(self.step, &mut self.marks)
        } else {
            self.effect.clear(self.step, &mut self.marks)
        };
        paint::settle(&mut self.marks);
        self.step += 1;
        if done && self.phase == Phase::Build {
            self.whole();
            self.switch(Phase::Hold);
        } else if done {
            self.marks.clear();
            self.switch(Phase::Rest);
        }
        true
    }

    fn moved(&mut self, place: &Place, x: f64, y: f64) -> Act {
        let settled = self.started.elapsed() >= SETTLE;
        match &self.pointer {
            Some((was, from_x, from_y)) if settled && was == place => {
                if (x - from_x).abs() + (y - from_y).abs() >= NUDGE {
                    return Act::QUIT;
                }
                return Act::NONE;
            }
            Some(_) if settled => return Act::QUIT,
            _ => {}
        }
        self.pointer = Some((place.clone(), x, y));
        Act::NONE
    }
}

impl Program for Saver {
    type Message = ();

    fn draw(&mut self, _place: &Place, canvas: &mut Canvas<'_>) {
        match VEIL.get(self.veil) {
            Some(&tone) => paint::veil(canvas, &self.colours, tone),
            None => paint::draw(canvas, &self.colours, &self.picture, self.spot, &self.marks),
        }
    }

    fn start(&mut self, _sender: Sender<()>) -> Act {
        Act::REDRAW.after(STEP)
    }

    fn tick(&mut self) -> Act {
        if self.veil < VEIL.len() {
            self.veil += 1;
            if self.veil == VEIL.len() {
                self.advance();
            }
            return Act::REDRAW.after(STEP);
        }
        if self.watched.elapsed() >= WATCH {
            self.watched = Instant::now();
            if session::locked() {
                return Act::QUIT;
            }
        }
        if self.still {
            let act = if self.placed.elapsed() >= MOVE {
                self.place();
                Act::REDRAW
            } else {
                Act::NONE
            };
            return act.after(WATCH);
        }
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
                .keyboard()
                .hide_pointer(),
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
    let _held = match control::hold(control::SAVER) {
        Ok(Some(held)) => held,
        Ok(None) => return ExitCode::SUCCESS,
        Err(error) => {
            log::error(format_args!(
                "the screensaver can't hold its place: {error}"
            ));
            return ExitCode::FAILURE;
        }
    };
    let picture = Picture::load();
    let mut random = Random::seeded();
    let mut saver = Saver {
        colours: Colours::current(),
        effect: effect::make("print", &picture, &mut random),
        picture,
        random,
        spot: (0.5, 0.5),
        phase: Phase::Build,
        step: 0,
        marks: Vec::new(),
        pointer: None,
        veil: 0,
        started: Instant::now(),
        watched: Instant::now(),
        still: settings::still(),
        placed: Instant::now(),
    };
    if saver.still {
        saver.veil = VEIL.len();
        saver.place();
        saver.whole();
    } else {
        saver.round();
    }
    match pixels::layers("solanum-screen-saver", saver) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error(format_args!("the screensaver can't be shown: {error}"));
            ExitCode::FAILURE
        }
    }
}
