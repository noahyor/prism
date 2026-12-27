use std::sync::Arc;

use crate::{bvh::BVHNode, camera::Camera};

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

