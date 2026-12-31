use glam::{DAffine3, DVec3};

use crate::{
    math::{Ray, aabb::Aabb},
    object::hit::Hittable,
};

pub struct Transform {
    inner: Box<dyn Hittable>,
    transform: DAffine3,
    inverse: DAffine3,
    aabb: Aabb,
}

impl Transform {
    pub fn new(inner: Box<dyn Hittable>, transform: DAffine3) -> Self {
        let inverse = transform.inverse();
        let inner_aabb = inner.bounding();
        let x_min = inner_aabb.x.min;
        let y_min = inner_aabb.y.min;
        let z_min = inner_aabb.z.min;
        let x_max = inner_aabb.x.max;
        let y_max = inner_aabb.y.max;
        let z_max = inner_aabb.z.max;
        let a = DVec3::new(x_min, y_min, z_min);
        let b = DVec3::new(x_min, y_min, z_max);
        let c = DVec3::new(x_min, y_max, z_min);
        let d = DVec3::new(x_min, y_max, z_max);
        let e = DVec3::new(x_max, y_min, z_min);
        let f = DVec3::new(x_max, y_min, z_max);
        let g = DVec3::new(x_max, y_max, z_min);
        let h = DVec3::new(x_max, y_max, z_max);
        let a = transform.transform_point3(a);
        let b = transform.transform_point3(b);
        let c = transform.transform_point3(c);
        let d = transform.transform_point3(d);
        let e = transform.transform_point3(e);
        let f = transform.transform_point3(f);
        let g = transform.transform_point3(g);
        let h = transform.transform_point3(h);
        let x_min = [a.x, b.x, c.x, d.x, e.x, f.x, g.x, h.x]
            .iter()
            .fold(f64::INFINITY, |a, &b| a.min(b));
        let y_min = [a.y, b.y, c.y, d.y, e.y, f.y, g.y, h.y]
            .iter()
            .fold(f64::INFINITY, |a, &b| a.min(b));
        let z_min = [a.z, b.z, c.z, d.z, e.z, f.z, g.z, h.z]
            .iter()
            .fold(f64::INFINITY, |a, &b| a.min(b));
        let x_max = [a.x, b.x, c.x, d.x, e.x, f.x, g.x, h.x]
            .iter()
            .fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let y_max = [a.y, b.y, c.y, d.y, e.y, f.y, g.y, h.y]
            .iter()
            .fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let z_max = [a.z, b.z, c.z, d.z, e.z, f.z, g.z, h.z]
            .iter()
            .fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let min_point = DVec3::new(x_min, y_min, z_min);
        let max_point = DVec3::new(x_max, y_max, z_max);
        let aabb = Aabb::from(min_point, max_point);
        Self {
            inner,
            transform,
            inverse,
            aabb,
        }
    }
}

impl Hittable for Transform {
    fn debugger(&self) -> crate::data::writer::Debugger {
        self.inner.debugger()
    }

    fn hit(
        &self,
        ray: crate::math::Ray,
        ray_t: crate::math::interval::Interval,
    ) -> Option<super::hit::Hit> {
        let ray_point = self.inverse.transform_point3(ray.origin);
        let ray_dir = self.inverse.transform_vector3(ray.dir);
        let ray = Ray {
            origin: ray_point,
            dir: ray_dir,
            time: ray.time,
        };
        let hit = self.inner.hit(ray, ray_t)?;
        let p = self.transform.transform_point3(hit.p);
        let normal = self.transform.transform_vector3(hit.normal);
        Some(super::hit::Hit {
            p,
            normal,
            material: hit.material,
            t: hit.t,
            u: hit.u,
            v: hit.v,
            front_face: hit.front_face,
        })
    }

    fn bounding(&self) -> &crate::math::aabb::Aabb {
        &self.aabb
    }
}
