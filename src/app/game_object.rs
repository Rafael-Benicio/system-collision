use sdl2::event::Event;
use std::u8;

use sdl2::pixels::Color;
use sdl2::rect::Rect;


#[allow(dead_code)]
pub trait GameObject: Update + Draw + Control {}

pub trait Control {
    #[allow(dead_code)]
    fn input(&mut self, _event_pump: &mut Event) {}

    #[allow(dead_code)]
    fn set_position(&mut self, _x: i32, _y: i32) {}
}

pub trait Update {
    #[allow(dead_code)]
    fn update(&mut self) {}
}

pub trait Draw {
    #[allow(dead_code)]
    fn set_color(&mut self, _r: u8, _g: u8, _b: u8) {}

    #[allow(dead_code)]
    fn get_color(&self) -> Option<Color> {
        None
    }

    fn get_draw_rect(&self) -> &Rect;
}
