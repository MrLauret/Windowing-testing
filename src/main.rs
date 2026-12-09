pub mod window;

use window::App;
use winit::event_loop::EventLoop;

fn main() -> Result<(), winit::error::EventLoopError> {
    let event_loop = EventLoop::new()?;
    let mut app = App {
        window: None,
        surface: None,
        counter: true,
    };
    event_loop.run_app(&mut app)
}
