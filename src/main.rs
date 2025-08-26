use crate::app::app::App;
use crate::vector::vector2d::Vector2D;
use entity::Entity;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::Duration;

mod app;
mod collision;
mod entity;
mod vector;

fn main() {
        let mut app = App::new("Meu ovo", 450, 450);
        let fps = 60;

        app.entitys.push(Box::new(Entity::new(50, 50, 50, 50)));
        app.entitys.push(Box::new(Entity::new(150, 50, 50, 50)));
        app.entitys.push(Box::new(Entity::new(250, 50, 50, 50)));
        app.entitys.push(Box::new(Entity::new(250, 150, 50, 50)));

        'running: loop {
                if !app.running {
                        break 'running;
                };

                app.input_itens();

                app.render_itens();

                app.collision_itens();

                app.update_itens();

                frame_hate!(fps);
        }
}
