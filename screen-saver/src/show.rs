use std::process::ExitCode;

use solanum_common::log;
use solanum_common::pixels::{
    self, Act, Canvas, Edge, Input, Layer, Place, Program, Screen, Surface,
};
use solanum_common::theme::{Colour, Theme};

struct Saver {
    background: Colour,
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
            Input::Key(_) => Act::QUIT,
            _ => Act::NONE,
        }
    }
}

pub fn run() -> ExitCode {
    let saver = Saver {
        background: Theme::current().colour("bg"),
    };
    match pixels::layers("solanum-screen-saver", saver) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error(format_args!("the screensaver can't be shown: {error}"));
            ExitCode::FAILURE
        }
    }
}
