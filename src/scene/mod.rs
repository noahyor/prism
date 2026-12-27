pub mod anim;
pub mod bvh;
pub mod camera;

use std::sync::Arc;

use crate::{scene::bvh::BVHNode, scene::camera::Camera};

pub struct Scene {
    pub camera: Arc<Camera>,
    pub root: Arc<BVHNode>,
}

impl Scene {
    pub fn new(camera: Camera, root: BVHNode) -> Self {
        Scene {
            camera: Arc::new(camera),
            root: Arc::new(root),
        }
    }
}
