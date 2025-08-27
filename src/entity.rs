use crate::app::game_object::{CollisionArea, Control, Draw, GameObject, Update};
use crate::collision::collision_body::CollisionBody;
use crate::collision::collision_checker::Shapes;
use crate::vector::vector2d::Vector2D;
use crate::Event::KeyDown;
use crate::{keydown, Color};

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::rect::Rect;

const ACCEL: f32 = 3.0;

pub struct Entity {
        position: Vector2D<i32>,
        rect: Rect,
        aceleration_vector: Vector2D<f32>,
        pub fisic_body: CollisionBody,
        pub color: Color,
}

impl Entity {
        pub fn new(pos_x: i32, pos_y: i32, size_x: u32, size_y: u32) -> Entity {
                let position_x: i32 = pos_x;
                let position_y: i32 = pos_y;

                let proportions_w: u32 = size_x;
                let proportions_h: u32 = size_y;

                Entity {
                        color: Color::RGB(255, 255, 255),
                        aceleration_vector: Vector2D::default(),
                        position: Vector2D::new(position_x, position_y),
                        rect: Rect::new(position_x, position_y, proportions_w, proportions_h),
                        fisic_body: CollisionBody::new(
                                position_x,
                                position_y,
                                proportions_w,
                                proportions_h,
                        ),
                }
        }
}

impl GameObject<CollisionBody> for Entity {}

impl CollisionArea<CollisionBody> for Entity {
        fn get_collision_body(&mut self) -> Option<&mut CollisionBody> {
                Some(&mut self.fisic_body)
        }

        fn get_collision_body_ref(&self) -> Option<&CollisionBody> {
                Some(&self.fisic_body)
        }

        fn is_colliding(&mut self, rect: &mut CollisionBody) -> bool {
                Shapes::aabb_collision(&mut self.fisic_body, rect)
        }

        fn set_collision_status(&mut self, state:bool) {
            self.fisic_body.set_is_colliting(state);
        }
}

impl Update for Entity {
        fn update(&mut self) {
                let x = (self.position.x as f32 + self.aceleration_vector.x) as i32;
                let y = (self.position.y as f32 + self.aceleration_vector.y) as i32;
                self.set_position(x, y);

                self.aceleration_vector.x = self.aceleration_vector.x as f32 * 0.9;
                self.aceleration_vector.y = self.aceleration_vector.y as f32 * 0.9;

                if self.fisic_body.get_is_colliting() {
                        self.set_color(255, 0, 0);
                } else {
                        self.set_color(255, 255, 255);
                }
        }
}

impl Control for Entity {
        fn input(&mut self, event: &mut Event) {
                match event {
                        keydown!(Keycode::Left) | keydown!(Keycode::A) => {
                                self.aceleration_vector =
                                        Vector2D::new(-ACCEL, self.aceleration_vector.y)
                        }
                        keydown!(Keycode::Right) | keydown!(Keycode::D) => {
                                self.aceleration_vector =
                                        Vector2D::new(ACCEL, self.aceleration_vector.y)
                        }
                        keydown!(Keycode::Up) | keydown!(Keycode::W) => {
                                self.aceleration_vector =
                                        Vector2D::new(self.aceleration_vector.x, -ACCEL)
                        }
                        keydown!(Keycode::Down) | keydown!(Keycode::S) => {
                                self.aceleration_vector =
                                        Vector2D::new(self.aceleration_vector.x, ACCEL)
                        }
                        _ => {}
                };
        }

        fn set_position(&mut self, x: i32, y: i32) {
                self.position.x = x;
                self.position.y = y;
                self.rect.x = x;
                self.rect.y = y;
                self.fisic_body.set_position(x, y);
        }
}

impl Draw for Entity {
        fn set_color(&mut self, r: u8, g: u8, b: u8) {
                self.color = Color::RGB(r, g, b)
        }

        fn get_color(&self) -> Color {
                self.color
        }

        fn get_draw_rect(&self) -> &Rect {
                &self.rect
        }
}
