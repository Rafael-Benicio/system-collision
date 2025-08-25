use sdl2::event::Event;
use std::u8;

use sdl2::pixels::Color;
use sdl2::rect::Rect;

pub trait GameObject: Update + Draw + Control {}

pub trait Control {
    fn input(&mut self, _event_pump: &mut Event) {}

    fn set_position(&mut self, _x: i32, _y: i32) {}
}

pub trait Update {
    fn update(&mut self) {}
}

pub trait Draw {
    fn set_color(&mut self, _r: u8, _g: u8, _b: u8) {}

    fn get_color(&self) -> Option<Color> {
        None
    }

    fn get_texture_name(&self) -> Option<&String> {
        None
    }

    fn get_draw_rect(&self) -> &Rect;
}
