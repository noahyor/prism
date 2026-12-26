use std::sync::Arc;

use crate::{
    aabb::Aabb,
    color::Color,
    material::Material,
    math::{interval::Interval, util::lerp, vector::Vector3},
    ray::Ray,
    writer::Debugger,
};

pub struct Hit {
    pub p: Vector3,
    pub normal: Vector3,
    pub material: Arc<Box<dyn Material>>,
    pub t: f64,
    pub u: f64,
    pub v: f64,
    pub front_face: bool,
}

pub trait Hittable: Send + Sync {
    fn color(&self, max_depth: usize, ray: &Ray) -> Color {
        match self.hit(
            ray,
            &Interval {
                min: 0.001,
                max: f64::INFINITY,
            },
        ) {
            Some(hit) => {
                if let Some((attenuation, new_dir)) =
                    hit.material.scatter(ray, &hit, self.debugger())
                {
                    if max_depth == 0 {
                        attenuation * self.color(max_depth - 1, &new_dir)
                    } else {
                        Color::BLACK
                    }
                } else {
                    Color::BLACK
                }
            }
            None => {
                let unit_dir = ray.dir.unit();
                let a = 0.5 * (unit_dir.y() + 1.0);
                let white = Color {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                };
                let blue = Color {
                    r: 0.5,
                    g: 0.7,
                    b: 1.0,
                };
                lerp(&white, &blue, a)
            }
        }
    }

    fn hit(&self, ray: &Ray, ray_t: &Interval) -> Option<Hit>;

    fn debugger(&self) -> Debugger;

    fn bounding(&self) -> &Aabb;

    fn objects(&self) -> usize {
        1
    }
}

pub struct HittableList {
    vec: Vec<Box<dyn Hittable>>,
    bbox: Aabb,
    debugger: Debugger,
}

impl HittableList {
    pub fn new(debugger: Debugger) -> Self {
        HittableList {
            vec: Vec::new(),
            bbox: Aabb::EMPTY,
            debugger,
        }
    }

    pub fn add(&mut self, obj: Box<dyn Hittable>) {
        self.bbox = Aabb::enclose(&self.bbox, obj.bounding());
        self.vec.push(obj);
    }

    // pub fn clear(&mut self) {
    //     self.vec.clear();
    // }

    pub fn num_objects(&self) -> usize {
        self.vec.len()
    }

    pub fn objects(self) -> Vec<Box<dyn Hittable>> {
        self.vec
    }
}

impl Hittable for HittableList {
    fn hit(&self, ray: &Ray, ray_t: &Interval) -> Option<Hit> {
        self.vec.iter().fold(None, |accum, v| {
            let hit = match v.hit(ray, ray_t) {
                None => return accum,
                Some(hit) => hit,
            };
            match accum {
                None => Some(hit),
                Some(prev_hit) => {
                    if hit.t <= prev_hit.t {
                        Some(hit)
                    } else {
                        Some(prev_hit)
                    }
                }
            }
        })
    }

    fn bounding(&self) -> &Aabb {
        &self.bbox
    }

    fn objects(&self) -> usize {
        self.vec.len()
    }

    fn debugger(&self) -> Debugger {
        self.debugger.clone()
    }
}
