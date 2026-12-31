use std::sync::Arc;

use either::Either;
use indextree::Arena;

use crate::{
    data::writer::Debugger,
    math::aabb::Aabb,
    math::{Ray, interval::Interval},
    object::hit::{Hit, Hittable},
};

pub struct BvhTree {
    tree: Arena<Either<Aabb, Box<dyn Hittable>>>,
    debugger: Debugger,
}

impl BvhTree {
    pub fn new(objects: Vec<Box<dyn Hittable>>, debugger: Debugger) -> Self {
        fn go(sub_objects: Vec<Box<dyn Hittable>>)
    }
}

pub struct BvhNode {
    left: Arc<Box<dyn Hittable>>,
    right: Option<Arc<Box<dyn Hittable>>>,
    bbox: Aabb,
    debugger: Debugger,
}

impl BvhNode {
    pub fn new(mut objects: Vec<Box<dyn Hittable>>, debugger: Debugger) -> Self {
        let mut bbox = Aabb::EMPTY;
        for object in &objects {
            bbox = Aabb::enclose(&bbox, object.bounding())
        }

        let axis = bbox.longest_axis();

        let compare = match axis {
            0 => |a: &dyn Hittable, b: &dyn Hittable| {
                let a_interval = a.bounding().x;
                let b_interval = b.bounding().x;
                a_interval.min.partial_cmp(&b_interval.min).unwrap()
            },
            1 => |a: &dyn Hittable, b: &dyn Hittable| {
                let a_interval = a.bounding().y;
                let b_interval = b.bounding().y;
                a_interval.min.partial_cmp(&b_interval.min).unwrap()
            },
            2 => |a: &dyn Hittable, b: &dyn Hittable| {
                let a_interval = a.bounding().z;
                let b_interval = b.bounding().z;
                a_interval.min.partial_cmp(&b_interval.min).unwrap()
            },
            _ => unreachable!(),
        };

        let len = objects.len();

        if len == 1 {
            let obj = objects.remove(0);
            let bbox = *obj.bounding();
            BvhNode {
                left: Arc::new(obj),
                right: None,
                bbox,
                debugger: debugger.clone(),
            }
        } else if len == 2 {
            let left = objects.remove(0);
            let right = objects.remove(0);
            let left_bound = *left.bounding();
            let right_bound = *right.bounding();
            BvhNode {
                left: Arc::new(left),
                right: Some(Arc::new(right)),
                bbox: Aabb::enclose(&left_bound, &right_bound),
                debugger: debugger.clone(),
            }
        } else {
            objects[..].sort_by(|a, b| compare(a.as_ref(), b.as_ref()));
            let mid = (len) / 2;
            let right_objects = objects.split_off(mid);
            let left: Arc<Box<dyn Hittable>> =
                Arc::new(Box::new(BvhNode::new(objects, debugger.clone())));
            let right: Arc<Box<dyn Hittable>> =
                Arc::new(Box::new(BvhNode::new(right_objects, debugger.clone())));
            BvhNode {
                left,
                right: Some(right),
                bbox,
                debugger: debugger.clone(),
            }
        }
    }
}

impl Hittable for BvhNode {
    fn hit(&self, ray: Ray, ray_t: Interval) -> Option<Hit> {
        self.bbox.test(&ray, &ray_t)?;
        if self.right.is_none() {
            return self.left.hit(ray, ray_t);
        };

        let right = self.right.clone().expect("Impossible!");

        let left_hit = self.left.hit(ray, ray_t);
        match left_hit {
            None => right.hit(ray, ray_t),
            Some(left_rec) => {
                let right_hit = right.hit(
                    ray,
                    Interval {
                        min: ray_t.min,
                        max: left_rec.t,
                    },
                );
                if right_hit.is_none() {
                    return Some(left_rec);
                };
                right_hit
            }
        }
    }

    fn debugger(&self) -> Debugger {
        self.debugger.clone()
    }

    fn bounding(&self) -> &Aabb {
        &self.bbox
    }
}
