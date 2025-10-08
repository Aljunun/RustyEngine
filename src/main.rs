//rusty engine Day 1 
//Aljunun
mod rusty_gui;
use rusty_gui::RustyWindow;

fn main() {
     let app = RustyWindow::new("Rusty Window", 800, 600);
     app.run();
}