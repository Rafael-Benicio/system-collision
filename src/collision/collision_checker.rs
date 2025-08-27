use crate::collision::collision_body::CollisionBody;
use crate::Vector2D;

#[derive(Clone)]
pub enum Shapes {
        TRINANGLE,
        SQUARE,
        CIRCLE
}

impl Shapes {
        #[allow(dead_code)]
        pub fn aabb_collision(fisic_body: &mut CollisionBody, rect: &mut CollisionBody) {
                if rect.right_side() > fisic_body.left_side()
                        && fisic_body.right_side() > rect.left_side()
                        && fisic_body.botton_side() > rect.top_side()
                        && fisic_body.top_side() < rect.botton_side()
                {
                        fisic_body.set_is_colliting(true);
                        rect.set_is_colliting(true);
                }
        }

        #[allow(dead_code)]
        pub fn polygon_collision(
                fisic_body: &mut CollisionBody,
                polygon1: Vec<Vector2D<f32>>,
                polygon2: Vec<Vector2D<f32>>,
        ) {
                let axes_1 = Shapes::get_axes(&polygon1);

                for axis in axes_1 {
                        let (proj1_min, proj1_max) = Shapes::project(&axis, &polygon1);
                        let (proj2_min, proj2_max) = Shapes::project(&axis, &polygon2);
                        if !Shapes::check_overlap(proj1_min, proj1_max, proj2_min, proj2_max) {
                                fisic_body.set_is_colliting(false);
                        }
                }

                let axes_2 = Shapes::get_axes(&polygon2);

                for axis in axes_2 {
                        let (proj1_min, proj1_max) = Shapes::project(&axis, &polygon1);
                        let (proj2_min, proj2_max) = Shapes::project(&axis, &polygon2);
                        if !Shapes::check_overlap(proj1_min, proj1_max, proj2_min, proj2_max) {
                                fisic_body.set_is_colliting(false);
                        }
                }
                fisic_body.set_is_colliting(true);
        }

        #[allow(dead_code)]
        fn collision_box(fisic_body: &CollisionBody) -> CollisionBody {
                fisic_body.clone()
        }

        #[allow(dead_code)]
        fn get_axes(polygon: &Vec<Vector2D<f32>>) -> Vec<Vector2D<f32>> {
                let mut axes = vec![];

                for i in 0..polygon.len() {
                        let p1 = polygon[i];
                        let p2 = polygon[(i + 1) % polygon.len()];
                        let edge = p2 - p1;
                        let normal = edge.perpendicular().normalize();

                        println!("{:?}", normal);
                        axes.push(normal)
                }

                axes
        }

        #[allow(dead_code)]
        fn project(axis: &Vector2D<f32>, polygon: &Vec<Vector2D<f32>>) -> (f32, f32) {
                let mut min_proj = axis.dot(polygon.first().unwrap());
                let mut max_proj = min_proj;

                for i in 1..polygon.len() {
                        let projection = axis.dot(&polygon[i]);
                        min_proj = if min_proj < projection {
                                min_proj
                        } else {
                                projection
                        };
                        max_proj = if min_proj > projection {
                                max_proj
                        } else {
                                projection
                        };
                }
                return (min_proj, max_proj);
        }

        #[allow(dead_code)]
        fn check_overlap(min1: f32, max1: f32, min2: f32, max2: f32) -> bool {
                max1 >= min2 && max2 >= min1
        }
}
