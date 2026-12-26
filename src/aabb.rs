use crate::{
    math::{interval::Interval, vector::Vector3},
    ray::Ray,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub x: Interval,
    pub y: Interval,
    pub z: Interval,
}

impl Aabb {
    // pub fn new(x: Interval, y: Interval, z: Interval) -> Self {
    //     AABB { x, y, z }
    // }

    pub fn from(a: Vector3, b: Vector3) -> Self {
        let x = if a.x() <= b.x() {
            Interval {
                min: a.x(),
                max: b.x(),
            }
        } else {
            Interval {
                min: b.x(),
                max: a.x(),
            }
        };

        let y = if a.y() <= b.y() {
            Interval {
                min: a.y(),
                max: b.y(),
            }
        } else {
            Interval {
                min: b.y(),
                max: a.y(),
            }
        };

        let z = if a.z() <= b.z() {
            Interval {
                min: a.z(),
                max: b.z(),
            }
        } else {
            Interval {
                min: b.z(),
                max: a.z(),
            }
        };

        Aabb { x, y, z }
    }

    pub fn enclose(a: &Aabb, b: &Aabb) -> Self {
        Aabb {
            x: Interval::enclose(&a.x, &b.x),
            y: Interval::enclose(&a.y, &b.y),
            z: Interval::enclose(&a.z, &b.z),
        }
    }

    pub fn expand(&self, delta: f64) -> Self {
        Aabb {
            x: self.x.expand(delta),
            y: self.y.expand(delta),
            z: self.z.expand(delta),
        }
    }

    pub fn test(&self, ray: &Ray, ray_t: &Interval) -> Option<Interval> {
        let mut max = ray_t.max;
        let mut min = ray_t.min;

        let adinv = 1.0 / ray.dir.x();
        let t0 = (self.x.min - ray.origin.x()) * adinv;
        let t1 = (self.x.max - ray.origin.x()) * adinv;

        if t0 < t1 {
            if t0 > min {
                min = t0
            };
            if t1 < max {
                max = t1
            };
        } else {
            if t1 > min {
                min = t1
            };
            if t0 < max {
                max = t0
            };
        }

        if max <= min {
            return None;
        }

        let adinv = 1.0 / ray.dir.y();
        let t0 = (self.y.min - ray.origin.y()) * adinv;
        let t1 = (self.y.max - ray.origin.y()) * adinv;

        if t0 < t1 {
            if t0 > min {
                min = t0
            };
            if t1 < max {
                max = t1
            };
        } else {
            if t1 > min {
                min = t1
            };
            if t0 < max {
                max = t0
            };
        }

        if max <= min {
            return None;
        }

        let adinv = 1.0 / ray.dir.z();
        let t0 = (self.z.min - ray.origin.z()) * adinv;
        let t1 = (self.z.max - ray.origin.z()) * adinv;

        if t0 < t1 {
            if t0 > min {
                min = t0
            };
            if t1 < max {
                max = t1
            };
        } else {
            if t1 > min {
                min = t1
            };
            if t0 < max {
                max = t0
            };
        }

        if max <= min {
            return None;
        }

        Some(Interval { min, max })
    }

    pub fn longest_axis(&self) -> usize {
        if self.x.size() > self.z.size() {
            if self.x.size() > self.z.size() {
                0
            } else {
                2
            }
        } else {
            if self.y.size() > self.z.size() {
                1
            } else {
                2
            }
        }
    }

    pub fn is_norm(&self) -> bool {
        self.x.is_norm() && self.y.is_norm() && self.z.is_norm()
    }

    pub const EMPTY: Aabb = Aabb {
        x: Interval::EMPTY,
        y: Interval::EMPTY,
        z: Interval::EMPTY,
    };

    pub const UNIVERSE: Aabb = Aabb {
        x: Interval::UNIVERSE,
        y: Interval::UNIVERSE,
        z: Interval::UNIVERSE,
    };
}
