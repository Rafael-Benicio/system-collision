use crate::collision::collision_checker::Shapes;
use crate::vector::vector2d::Vector2D;


#[derive(Clone)]
pub struct CollisionBody {
        pub position: Vector2D<i32>,
        shape: Shapes,
        proportions: Vector2D<u32>,
        is_colliding: bool,
}

impl CollisionBody {
        #[allow(dead_code)]
        pub fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
                CollisionBody {
                        shape: Shapes::SQUARE,
                        position: Vector2D { x, y },
                        proportions: Vector2D {
                                x: width,
                                y: height,
                        },
                        is_colliding: false,
                }
        }

        #[allow(dead_code)]
        pub fn set_position(&mut self, x: i32, y: i32) {
                self.position.x = x;
                self.position.y = y;
        }

        #[allow(dead_code)]
        pub fn set_is_colliting(&mut self, new_state: bool) {
                self.is_colliding = new_state
        }

        #[allow(dead_code)]
        pub fn get_is_colliting(&self) -> bool {
                self.is_colliding
        }

        #[allow(dead_code)]
        pub fn check_is_colliding(&mut self, body: &mut CollisionBody) {
                match (self.shape, body.shape) {
                        (Shapes::SQUARE, Shapes::SQUARE) => {
                                if Shapes::aabb_collision(self, body) {
                                        self.set_is_colliting(true);
                                        body.set_is_colliting(true);
                                }
                        }
                        (_, _) => {
                                return;
                        }
                }
        }

        #[allow(dead_code)]
        pub fn is_colliding(&self) -> bool {
                self.is_colliding
        }

        #[allow(dead_code)]
        pub fn top_side(&self) -> i32 {
                self.position.y
        }

        #[allow(dead_code)]
        pub fn botton_side(&self) -> i32 {
                self.position.y + self.proportions.y as i32
        }

        #[allow(dead_code)]
        pub fn left_side(&self) -> i32 {
                self.position.x
        }

        #[allow(dead_code)]
        pub fn right_side(&self) -> i32 {
                self.position.x + self.proportions.x as i32
        }
}
