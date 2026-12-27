pub mod color;
pub mod material;
pub mod quality;
pub mod texture;

use std::{
    fs::File,
    io::BufWriter,
    sync::{Arc, Mutex},
};

use indicatif::{ProgressBar, ProgressStyle};
use itertools::Itertools;
use rayon::prelude::*;

use crate::{
    FILE_OUT,
    math::{Ray, interval::Interval},
    object::hit::Hittable,
    render::color::{Color, Pixel},
    scene::Scene,
    scene::bvh::BVHNode,
    data::writer::ImgWriter,
};

pub trait Renderer {
    fn render(&self, scene: Scene);
}

pub struct DefaultRenderer;

impl DefaultRenderer {
    pub fn new_dyn() -> Box<dyn Renderer> {
        Box::new(Self {})
    }
}

impl Renderer for DefaultRenderer {
    fn render(&self, scene: Scene) {
        // let debugger = Debugger::new("debug.txt");
        let progress = ProgressBar::new((scene.camera.img_height * scene.camera.img_width) as u64);
        let progress_arc = Arc::new(Mutex::new(progress));
        let scene = Arc::new(scene);

        struct ThreadData {
            pub i: usize,
            pub j: usize,
            pub id: usize,
            pub scene: Arc<Scene>,
            pub progress: Arc<Mutex<ProgressBar>>,
            // pub debugger: Debugger,
        }

        let mut img: Vec<Pixel> = (0..(scene.camera.img_height))
            .cartesian_product(0..(scene.camera.img_width))
            .enumerate()
            .map(|(id, (j, i))| ThreadData {
                i,
                j,
                id,
                scene: scene.clone(),
                progress: progress_arc.clone(),
                // debugger: debugger.clone(),
            })
            .par_bridge()
            .map(|td| {
                let mut color = Color::BLACK;
                for _ in 0..(td.scene.camera.samples_per_pixel) {
                    let ray = td.scene.camera.get_ray(td.i, td.j);
                    color += td.scene.root.color(td.scene.camera.max_depth, &ray);
                }
                let color = color * td.scene.camera.pixel_samples_scale;

                td.progress.lock().unwrap().inc(1);
                Pixel { color, id: td.id }
            })
            .collect();
        img.sort_unstable_by_key(|pixel| pixel.id);
        ImgWriter::write_from_vec(
            BufWriter::new(File::create(FILE_OUT).unwrap()),
            img,
            scene.camera.img_width,
            scene.camera.img_height,
        );
    }
}

pub struct ScreenUV;

impl ScreenUV {
    pub fn new_dyn() -> Box<dyn Renderer> {
        Box::new(Self {})
    }
}

impl Renderer for ScreenUV {
    fn render(&self, scene: Scene) {
        // let debugger = Arc::new(Mutex::new(Debugger::new("debug.txt")));
        let file = File::create(FILE_OUT).unwrap();
        let writer = Arc::new(Mutex::new(ImgWriter::new(
            BufWriter::new(file),
            scene.camera.img_width,
            scene.camera.img_height,
        )));
        for j in 0..(scene.camera.img_height) {
            for i in 0..(scene.camera.img_width) {
                writer.lock().unwrap().write(Pixel {
                    color: Color {
                        r: i as f64 / scene.camera.img_width as f64,
                        g: j as f64 / scene.camera.img_height as f64,
                        b: 0.0,
                    },
                    id: i + j * scene.camera.img_width,
                });
            }
        }
        writer.lock().unwrap().flush();
    }
}

pub struct UV;

impl UV {
    pub fn new_dyn() -> Box<dyn Renderer> {
        Box::new(Self {})
    }

    fn color(ray: &Ray, root: Arc<BVHNode> /*, debugger: Arc<Mutex<Debugger>>*/) -> Color {
        match root.hit(
            ray,
            &Interval {
                min: 0.001,
                max: f64::INFINITY,
            },
        ) {
            Some(hit) => Color {
                r: hit.u,
                g: hit.v,
                b: 0.0,
            },
            None => Color {
                r: 0.0,
                g: 0.0,
                b: 1.0,
            },
        }
    }
}

impl Renderer for UV {
    fn render(&self, scene: Scene) {
        // let debugger = Arc::new(Mutex::new(Debugger::new("debug.txt")));
        let file = File::create(FILE_OUT).unwrap();
        let writer = Arc::new(Mutex::new(ImgWriter::new(
            BufWriter::new(file),
            scene.camera.img_width,
            scene.camera.img_height,
        )));
        let pixel_progress = Arc::new(Mutex::new(
            ProgressBar::new((scene.camera.img_height * scene.camera.img_width) as u64).with_style(
                ProgressStyle::with_template("{human_pos}/{len} {wide_bar:.green} {elapsed}")
                    .unwrap(),
            ),
        ));

        for j in 0..(scene.camera.img_height) {
            for i in 0..(scene.camera.img_width) {
                assert_eq!(scene.camera.threadpool.panic_count(), 0);
                let this = scene.camera.clone();
                let progress = pixel_progress.clone();
                let writer = writer.clone();
                let root = scene.root.clone();
                // let debugger = debugger.clone();
                scene.camera.threadpool.execute(move || {
                    let mut color = Color::BLACK;
                    for _ in 0..(this.samples_per_pixel) {
                        let ray = this.get_ray(i, j);
                        color += Self::color(&ray, root.clone() /*, debugger.clone()*/);
                    }
                    let color = color * this.pixel_samples_scale;
                    let pixel = Pixel {
                        color,
                        id: i + j * this.img_width,
                    };
                    writer.lock().unwrap().write(pixel);

                    progress.lock().unwrap().inc(1);
                });
            }
            scene.camera.threadpool.join();
        }
        pixel_progress.lock().unwrap().finish();
        writer.lock().unwrap().flush();
    }
}
