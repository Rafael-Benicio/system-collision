use crate::collision::vector2d::Vector2D;
use sdl2::rect::Rect;
use crate::app::game_object::GameObject;
use crate::collision::collision_body::CollisionBody;
use sdl2::event::Event;

pub struct Entity {
    position: Vector2D<i32>,
    rect :Rect,
    fisic_body: CollisionBody,
}

impl Entity{
    pub fn new(size: (u32,u32)) -> Entity {
        let position_x: i32 = (size.0 ) as i32;
        let position_y: i32 = (size.1 ) as i32;

        let proportions_w: u32 = size.0;
        let proportions_h: u32 = size.1;


        Entity{
            position: Vector2D::new(position_x, position_y),
            rect: Rect::new(position_x, position_y, proportions_w, proportions_h),
            fisic_body: CollisionBody::new(position_x, position_y, proportions_w, proportions_h)
        }
    }
}

impl GameObject for Entity {
    fn render(&self) {}
    fn input(&self, _event_pump: &mut Event) {}
    fn update(&self) {}
}
