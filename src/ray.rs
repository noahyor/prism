use crate::{
    color::Color,
    hit::Hittable,
    interval::Interval,
    math::lerp,
    vector::{Point3, Vector3},
    writer::Debugger,
};

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Point3,
    pub dir: Vector3,
    pub time: f64,
}

impl Ray {
    pub fn at(&self, t: f64) -> Point3 {
        self.origin + self.dir * t
    }

    pub fn color(&self, max_depth: usize, world: &dyn Hittable, debugger: Debugger) -> Color {
        if max_depth <= 0 {
            return Color::BLACK;
        }

        match world.hit(
            self,
            &Interval {
                min: 0.001,
                max: f64::INFINITY,
            },
        ) {
            Some(hit) => {
                if let Some((attenuation, new_dir)) =
                    hit.material.scatter(self, &hit, debugger.clone())
                {
                    attenuation * new_dir.color(max_depth - 1, world, debugger.clone())
                } else {
                    Color::BLACK
                }
            }
            None => {
                let unit_dir = self.dir.unit();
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
}
