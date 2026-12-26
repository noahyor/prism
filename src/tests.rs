use crate::{
    aabb::Aabb,
    math::util::lerp,
    spline::{ConstantSpline, Curve, LinearSpline},
};
use glam::DVec3;

#[test]
fn lerp_test() {
    assert_eq!(
        lerp(&DVec3::new(1.0, 1.0, 1.0), &DVec3::new(3.0, 3.0, 3.0), 0.5),
        DVec3::new(2.0, 2.0, 2.0)
    )
}

#[test]
fn constant_spline() {
    let point = DVec3::new(3.0, -1.0, 2.5);
    let spline = ConstantSpline::new(point);
    for _ in 0..100 {
        let u = rand::random_range(-100.0..=100.0);
        assert_eq!(spline.sample(u), point);
    }
    assert_eq!(spline.sample(0.0), point);
}

#[test]
fn linear_spline() {
    let point1 = DVec3::new(1.0, 1.0, 1.0);
    let point2 = DVec3::new(-1.0, -1.0, -1.0);
    let spline = LinearSpline::new(vec![point1, point2]);
    assert_eq!(spline.bound_segment(0), Aabb::from(point1, point2));
    assert_eq!(spline.sample(0.0), point1);
    assert_eq!(spline.sample(1.0), point2);
    assert_eq!(spline.sample(0.5), DVec3::ZERO)
}
