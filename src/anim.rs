use crate::{
    aabb::Aabb,
    math::vector::Vector3,
    spline::{BoundedCurve, ConstantSpline, LinearSpline},
};

pub struct Animation {
    curve: Box<dyn BoundedCurve>,
    size: f64,
}

impl Animation {
    pub fn new(curve: Box<dyn BoundedCurve>, size: f64) -> Self {
        Animation { curve, size }
    }

    pub fn linear(controls: Vec<Vector3>, size: f64) -> Self {
        Animation::new(Box::new(LinearSpline::new(controls)), size)
    }

    pub fn constant(point: Vector3, size: f64) -> Self {
        Animation::new(Box::new(ConstantSpline::new(point)), size)
    }

    pub fn bound_all(&self) -> Aabb {
        self.curve.bound_radius(self.size)
    }

    pub fn sample(&self, t: f64) -> Vector3 {
        self.curve.sample(t)
    }
}
