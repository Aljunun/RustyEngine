use winit::dpi::PhysicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::{Window, WindowBuilder};

pub struct RustyWindow {
    pub window: Window,
    pub event_loop: EventLoop<()>,
}
impl RustyWindow {
  pub fn new(title: &str, width: u32, height: u32) -> Self {
      let event_loop = EventLoop::new();
      let window = WindowBuilder::new()
          .with_title(title)
          .with_inner_size(PhysicalSize::new(width, height))
          .build(&event_loop)
          .expect("Failed to create window");

      Self { window, event_loop }
  }


   pub fn run(self) {
        let event_loop = self.event_loop;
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

    
}