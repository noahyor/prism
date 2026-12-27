use rand::random;
use threadpool::ThreadPool;

use crate::{
    math::{Ray, util::degrees_to_radians},
    render::quality::QualityOptions,
};
use glam::DVec3;

#[derive(Clone)]
pub struct Camera {
    // "Public"
    pub img_width: usize,
    pub pos: DVec3,
    pub samples_per_pixel: usize,
    pub max_depth: usize,
    // lookat: DVec3,
    // vup: DVec3,
    defocus_angle: f64,
    // focus_dist: f64,

    // "Private"
    pub img_height: usize,
    pub pixel_samples_scale: f64,
    pub pixel00: DVec3,
    pixel_du: DVec3,
    pixel_dv: DVec3,
    // u: DVec3,
    // v: DVec3,
    // w: DVec3,
    defocus_u: DVec3,
    defocus_v: DVec3,

    // Other
    pub threadpool: ThreadPool,
}

impl Camera {
    pub fn get_ray(&self, i: usize, j: usize) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel00
            + self.pixel_du * (i as f64 + offset.x)
            + self.pixel_dv * (j as f64 + offset.y);

        let origin = if self.defocus_angle <= 0.0 {
            self.pos
        } else {
            self.defocus_sample()
        };
        let dir = pixel_sample - origin;
        let time = random();

        Ray { origin, dir, time }
    }

    fn sample_square(&self) -> DVec3 {
        DVec3::new(
            rand::random::<f64>() - 0.5,
            rand::random::<f64>() - 0.5,
            0.0,
        )
    }

    fn defocus_sample(&self) -> DVec3 {
        let p = crate::math::util::random_in_disc();
        self.pos + (self.defocus_u * p.x) + (self.defocus_v * p.y)
    }
}

pub struct CameraBuilder {
    quality: QualityOptions,
    img_aspect: f64,
    pos: DVec3,
    vert_fov: f64,
    look_at: DVec3,
    vup: DVec3,
    defocus_angle: f64,
    focus_dist: f64,
    num_threads: usize,
}

impl CameraBuilder {
    pub fn new() -> Self {
        Self {
            quality: QualityOptions::DEFAULT,
            img_aspect: 16.0 / 9.0,
            pos: DVec3::new(1.0, 0.0, 0.0),
            vert_fov: 20.0,
            look_at: DVec3::new(0.0, 0.0, 0.0),
            vup: DVec3::new(0.0, 1.0, 0.0),
            defocus_angle: 0.0,
            focus_dist: 10.0,
            num_threads: 8,
        }
    }

    pub fn build(self) -> Camera {
        let img_height: usize = (self.quality.img_width as f64 / self.img_aspect) as usize;

        assert!(img_height > 1);

        let pixel_samples_scale = 1.0 / self.quality.samples_per_pixel as f64;

        let theta = degrees_to_radians(self.vert_fov);
        let h = (theta / 2.0).tan();
        let view_height = 2.0 * h * self.focus_dist;
        let view_width = view_height * (self.quality.img_width as f64 / img_height as f64);

        let w = (self.pos - self.look_at).normalize();
        let u = self.vup.cross(w).normalize();
        let v = w.cross(u);

        let view_u = u * view_width;
        let view_v = -v * view_height;

        let pixel_du = view_u / self.quality.img_width as f64;
        let pixel_dv = view_v / img_height as f64;

        let view_upper_left = self.pos - (w * self.focus_dist) - view_u / 2.0 - view_v / 2.0;
        let pixel00 = view_upper_left + (pixel_du + pixel_dv) * 0.5;

        let defocus_radius = self.focus_dist * (degrees_to_radians(self.defocus_angle / 2.0)).tan();
        let defocus_u = u * defocus_radius;
        let defocus_v = v * defocus_radius;

        let threadpool = ThreadPool::new(self.num_threads);

        Camera {
            // "Public"
            img_width: self.quality.img_width,
            pos: self.pos,
            samples_per_pixel: self.quality.samples_per_pixel,
            max_depth: self.quality.max_depth,
            // lookat,
            // vup,
            defocus_angle: self.defocus_angle,
            // focus_dist,

            // "Private"
            img_height,
            pixel_samples_scale,
            pixel00,
            pixel_du,
            pixel_dv,
            // u, v, w,
            defocus_u,
            defocus_v,

            // Other
            threadpool,
        }
    }

    // pub fn quality(mut self, quality: QualityOptions) -> CameraBuilder {
    //     self.quality = quality;
    //     self
    // }

    // pub fn img_aspect(mut self, aspect: f64) -> CameraBuilder {
    //     self.img_aspect = aspect;
    //     self
    // }

    pub fn pos(mut self, pos: DVec3) -> CameraBuilder {
        self.pos = pos;
        self
    }

    // pub fn look_at(mut self, at: DVec3) -> CameraBuilder {
    //     self.look_at = at;
    //     self
    // }

    pub fn defocus_angle(mut self, angle: f64) -> CameraBuilder {
        self.defocus_angle = angle;
        self
    }
}
