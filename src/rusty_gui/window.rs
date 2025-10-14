use super::primitives::Color;
use super::renderer::Renderer;
use super::widget::Widget;
use winit::dpi::PhysicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::{Window, WindowBuilder};

pub struct RustyWindow {
    window: Window,
    event_loop: EventLoop<()>,
    widgets: Vec<Box<dyn Widget>>,
    renderer: Renderer,
    mouse_pos: (f32, f32),
    background_color: Color,
}

impl RustyWindow {
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        let event_loop = EventLoop::new();
        let window = WindowBuilder::new()
            .with_title(title)
            .with_inner_size(PhysicalSize::new(width, height))
            .build(&event_loop)
            .expect("Failed to create window");
        let renderer = pollster::block_on(Renderer::new(&window));
        Self {
            window,
            event_loop,
            widgets: Vec::new(),
            renderer,
            mouse_pos: (0.0, 0.0),
            background_color: Color::new(0.1, 0.2, 0.3, 1.0),
        }
    }
    // for uses like this -> RustyWindow::new(...).with_background_color(...)
    pub fn with_background_color(mut self, color: Color) -> Self {
        self.background_color = color;
        self
    }
    // for uses like this -> app.set_background_color(Color::new(0.0, 0.0, 0.0, 1.0));
    pub fn set_background_color(&mut self, color: Color) {
        self.background_color = color;
    }

    pub fn add_widget(&mut self, widget: impl Widget + 'static) {
        self.widgets.push(Box::new(widget));
    }

    pub fn run(self) {
        let mut widgets = self.widgets;
        let window = self.window;
        let mut renderer = self.renderer;
        let mut mouse_pos = self.mouse_pos;
        let background_color = self.background_color;

        self.event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;

            match event {
                Event::RedrawRequested(window_id) if window_id == window.id() => {
                    for widget in &widgets {
                        widget.draw(&mut renderer);
                    }

                    match renderer.render(background_color) {
                        Ok(_) => {}
                        Err(wgpu::SurfaceError::Lost) => renderer.resize(window.inner_size()),
                        Err(wgpu::SurfaceError::OutOfMemory) => *control_flow = ControlFlow::Exit,
                        Err(e) => eprintln!("Render Hatası: {:?}", e),
                    }
                }
                Event::MainEventsCleared => {
                    window.request_redraw();
                }
                Event::WindowEvent { window_id, event } if window_id == window.id() => {
                    match event {
                        WindowEvent::CursorMoved { position, .. } => {
                            mouse_pos = (position.x as f32, position.y as f32);
                        }
                        WindowEvent::Resized(physical_size) => {
                            renderer.resize(physical_size);
                        }
                        WindowEvent::CloseRequested => {
                            *control_flow = ControlFlow::Exit;
                        }
                        _ => {
                            for widget in widgets.iter_mut() {
                                widget.handle_event(&event, mouse_pos);
                            }
                        }
                    }
                }
                _ => {}
            }
        });
    }
}
