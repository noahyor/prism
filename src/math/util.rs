use std::f64::consts::{PI, TAU};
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
    let u: f64 = random();
    let v: f64 = random();
    let θ = TAU * u;
    let φ = (2.0 * v - 1.0).acos();
    let r = φ.sin();
    let x = r * θ.cos();
    let y = r * θ.sin();
    let z = φ.cos();
    DVec3 { x, y, z }
}
