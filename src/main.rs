mod rusty_gui;
use rusty_gui::{Button, Rect, RustyWindow};
//  Wow, baba şarkı yaptı, ülkeyi salladı
use crate::rusty_gui::Color;

fn main() {
    let mut app = RustyWindow::new("Rusty Window", 800, 600);
    app.set_background_color(Color::new(0.1, 0.5, 0.6, 1.0)); // Whether you use the 0-1 system or the 0-255 system (for 0-255 system use Color::rgb(r, g, b))
    let button = Button::new(Rect::new(50.0, 50.0, 150.0, 100.0), "default buton");
    let button2 = Button::new(Rect::new(250.0, 200.0, 50.0, 200.0), "color buton")
        .with_color(Color::rgb(64, 10, 122));

    let mut button3 = Button::new(Rect::new(450.0, 200.0, 100.0, 100.0), "aaaaAAAAAAAAAAAAA!");
    button3.set_color(Color::rgba(210, 102, 103, 150)); // for channel alpha, use Color::rgba(r, g, b, a)
    app.add_widget(button);
    app.add_widget(button2);
    app.add_widget(button3);
    app.run();
}
