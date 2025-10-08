use winit::dpi::PhysicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::WindowBuilder;

/// Create a window and run a minimal event loop.
/// This exposes a single function the `main` can call:
/// `rusty_gui::run(title, width, height)`
pub fn run(title: &str, width: u32, height: u32) {
    env_logger::init();

    let event_loop = EventLoop::new();

    // We keep the Window handle alive for the lifetime of the event loop.
    // Prefix with underscore to silence the `unused_variables` warning when not used directly.
    let _window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(PhysicalSize::new(width, height))
        .build(&event_loop)
        .expect("Failed to create window");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            _ => {}
        }
    });
}
