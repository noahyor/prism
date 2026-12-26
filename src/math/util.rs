use std::f64::consts::PI;
use std::ops::{Add, Mul};

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

pub fn lerp<T>(a: &T, b: &T, t: f64) -> <<T as Mul<f64>>::Output as Add>::Output
where
    T: Mul<f64> + Clone,
    <T as Mul<f64>>::Output: Add,
{
    let a = a.clone();
    let b = b.clone();
    a * (1.0 - t) + b * t
}
