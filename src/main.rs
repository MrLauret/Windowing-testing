pub mod window;

use std::time::Instant;
use window::App;
use winit::event_loop::EventLoop;

fn main() -> Result<(), winit::error::EventLoopError> {
    let event_loop = EventLoop::new()?;
    let mut app = App {
        window: None,
        title: "Nigga",
        surface: None,
        counter: true,
        last_frame: Instant::now(),
    };
    event_loop.run_app(&mut app)
}
