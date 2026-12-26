use std::f64::consts::PI;
use std::ops::{Add, Mul};

use glam::DVec3;
use rand::random;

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

pub fn random_with(min: f64, max: f64) -> DVec3 {
    random_vec() * (max - min) + DVec3::splat(min)
}

pub fn random_vec() -> DVec3 {
    DVec3::new(random(), random(), random())
}

pub fn random_in_disc() -> DVec3 {
    loop {
        let p = random_vec() * -2.0 - DVec3::splat(-1.0);
        if p.length_squared() < 1.0 {
            return p;
        }
    }
}

pub fn random_unit() -> DVec3 {
    loop {
        let p = random_with(-1.0, 1.0);
        let len_sq = p.length_squared();
        if 1e-160 < len_sq && len_sq <= 1.0 {
            return p / len_sq.sqrt();
        }
    }
}
