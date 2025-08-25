#[derive(Clone)]
pub struct Vector2D<T> {
    pub x: T,
    pub y: T,
}

impl<T> Vector2D<T> {
    pub fn new(x: T, y: T) -> Vector2D<T> {
        Vector2D { x, y }
    }
}

impl Default for Vector2D<i32> {
    fn default() -> Self {
        Vector2D { x: 0, y: 0 }
    }
}

impl Default for Vector2D<f32> {
    fn default() -> Self {
        Vector2D { x: 0.0, y: 0.0 }
    }
}
