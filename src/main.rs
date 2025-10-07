//rusty engine Day 1 
//Aljunun

use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::Window,
};

fn main(){

    let event_loop = EventLoop::new(); //  Create an event loop to handle events. like window events.
    
    
    //  Create a window with the specified title. wow amazinggggggg <3
    
    //also it can set size, position, and other properties. in window object. +_+

    let window = Window::new(&event_loop).unwrap();
    window.set_title("Rusty Window");
    env_logger::init(); //env logger log events and messages to the console.
    

    
    



    //  Start the event loop to listen for events and handle them accordingly.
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