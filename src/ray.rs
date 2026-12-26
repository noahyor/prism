use crate::math::vector::Vector3;

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Vector3,
    pub dir: Vector3,
    pub time: f64,
}

impl Ray {
    pub fn at(&self, t: f64) -> Vector3 {
        self.origin + self.dir * t
    }
}
