use super::primitives::{Color, Rect};
use super::renderer::Renderer;
use winit::event::WindowEvent;

pub trait Widget {
    fn draw(&self, renderer: &mut Renderer);
    fn handle_event(&mut self, event: &WindowEvent, mouse_pos: (f32, f32));

    fn bounds(&self) -> Rect;
}

pub struct Button {
    pub bounds: Rect,
    pub label: String,
    pub color: Color,
}

impl Button {
    pub fn new(bounds: Rect, label: &str) -> Self {
        Self {
            bounds,
            label: String::from(label),
            color: Color::new(0.2, 0.3, 0.7, 1.0),
        }
    }
    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }
}

impl Widget for Button {
    fn draw(&self, renderer: &mut Renderer) {
        renderer.draw_rect(self.bounds, self.color);
    }

    fn handle_event(&mut self, event: &WindowEvent, mouse_pos: (f32, f32)) {
        if let WindowEvent::MouseInput { state, button, .. } = event {
            if *state == winit::event::ElementState::Pressed
                && *button == winit::event::MouseButton::Left
            {
                if self.bounds.contains(mouse_pos.0, mouse_pos.1) {
                    println!("'{}' clicked bro", self.label);
                }
            }
        }
    }

    fn bounds(&self) -> Rect {
        self.bounds
    }
}
