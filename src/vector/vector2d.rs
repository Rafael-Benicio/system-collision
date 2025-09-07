use std::default::Default;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug)]
pub struct Vector2D<T> {
        pub x: T,
        pub y: T,
}

impl Display for Vector2D<i32> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                write!(f, "Vector2D<{},{}>", self.x, self.y)
        }
}

impl Display for Vector2D<u32> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                write!(f, "Vector2D<{},{}>", self.x, self.y)
        }
}

impl<T> Vector2D<T> {
        pub fn new(x: T, y: T) -> Vector2D<T> {
                Vector2D { x, y }
        }
}

impl<
                T: Add<Output = T>
                        + Neg<Output = T>
                        + Mul<Output = T>
                        + Default
                        + Copy
                        + Sub<Output = T>
                        + Div<Output = T>,
        > Vector2D<T>
{
        #[allow(dead_code)]
        pub fn dot(&self, other: &Vector2D<T>) -> T {
                self.x * other.x + self.y * other.y
        }

        #[allow(dead_code)]
        pub fn scalar(&self, other: T) -> Vector2D<T> {
                Vector2D::new(self.x * other, self.y * other)
        }

        #[allow(dead_code)]
        pub fn div(&self, other: T) -> Vector2D<T> {
                Vector2D::new(self.x / other, self.y / other)
        }

        #[allow(dead_code)]
        pub fn perpendicular(&self) -> Vector2D<T> {
                Vector2D::new(-self.y, self.x)
        }
}

impl Vector2D<i32> {
        #[allow(dead_code)]
        pub fn normalize(&self) -> Vector2D<i32> {
                let length = (self.x * self.x + self.y * self.y).isqrt();

                if length == 0 {
                        return Vector2D::new(0, 0);
                }

                Vector2D::new(self.x / length, self.y / length)
        }
}

impl Sub for Vector2D<i32> {
        type Output = Vector2D<i32>;
        fn sub(self, other: Vector2D<i32>) -> Self::Output {
                Vector2D::new(&self.x - &other.x, &self.y - &other.y)
        }
}

impl Sub for Vector2D<f32> {
        type Output = Vector2D<f32>;
        fn sub(self, other: Vector2D<f32>) -> Self::Output {
                Vector2D::new(&self.x - &other.x, &self.y - &other.y)
        }
}

impl Add for Vector2D<i32> {
        type Output = Vector2D<i32>;
        fn add(self, other: Vector2D<i32>) -> Self::Output {
                Vector2D::new(&self.x + &other.x, &self.y + &other.y)
        }
}

impl Add for Vector2D<f32> {
        type Output = Vector2D<f32>;
        fn add(self, other: Vector2D<f32>) -> Self::Output {
                Vector2D::new(&self.x + &other.x, &self.y + &other.y)
        }
}


impl Neg for Vector2D<i32> {
        type Output = Vector2D<i32>;
        fn neg(self) -> Self::Output {
                Vector2D::new(-self.x, -self.y)
        }
}

impl Neg for Vector2D<f32> {
        type Output = Vector2D<f32>;
        fn neg(self) -> Self::Output {
                Vector2D::new(-self.x, -self.y)
        }
}


impl Vector2D<f32> {
        #[allow(dead_code)]
        pub fn normalize(&self) -> Vector2D<f32> {
                let length = (self.x * self.x + self.y * self.y).sqrt();

                if length == 0.0 {
                        return Vector2D::new(0.0, 0.0);
                }

                Vector2D::new(self.x / length, self.y / length)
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
