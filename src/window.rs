use softbuffer::{Context, Surface};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

pub struct App {
    pub window: Option<Rc<Window>>,
    pub title: &'static str,
    pub surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    pub counter: bool,
    pub last_frame: Instant,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = Rc::new(
                event_loop
                    .create_window(
                        Window::default_attributes()
                            .with_title(self.title)
                            .with_inner_size(LogicalSize::new(600., 400.)),
                    )
                    .unwrap(),
            );
            let context = Context::new(window.clone()).unwrap();
            let surface = Surface::new(&context, window.clone()).unwrap();

            window.request_redraw();

            self.window = Some(window);
            self.surface = Some(surface);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                println!("NOOOOOOOOO");
                event_loop.exit()
            }
            WindowEvent::RedrawRequested => {
                let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
                    return;
                };

                let size = window.inner_size();
                let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                else {
                    return;
                };

                // 1. Resize the pixel buffer to match the current window size
                surface
                    .resize(width, height)
                    .expect("Failed to resize surface");

                // 2. Grab the mutable pixel slice (format: 0x00RRGGBB)
                let now = Instant::now();
                let dt = now.duration_since(self.last_frame);
                self.last_frame = now;
                let mut buffer = surface.buffer_mut().expect("Failed to get buffer");
                let w = width.get() as i32;
                let h = height.get() as i32;
                let center_x = w / 2;
                let center_y = h / 2;
                let radius_sq = 80 * 80;

                for y in 0..h {
                    for x in 0..w {
                        let dx = x - center_x;
                        let dy = y - center_y;

                        // Draw a white circle in the center over a colorful gradient
                        let color = if dx * dx + dy * dy <= radius_sq {
                            0x00_FF_FF_FF // White
                        } else {
                            let r = ((x * 255) / w.max(1)) as u32;
                            let g = ((y * 255) / h.max(1)) as u32;
                            let b = 140;
                            (r << 16) | (g << 8) | b
                        };
                        buffer[(y * w + x) as usize] = color;
                    }
                }
                buffer.present().unwrap();
                window.request_redraw();
            }
            WindowEvent::KeyboardInput {
                device_id,
                event,
                is_synthetic,
            } => {
                if let PhysicalKey::Code(key_code) = event.physical_key {
                    println!("{:?}", key_code)
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}
