use crate::{color::Color, texture::Texture, math::vector::Vector3, writer::Debugger};

pub struct DebugTexture {
    debug_type: DebugType,
}

pub enum DebugType {
    UV,
}

impl DebugTexture {
    pub fn new(debug_type: DebugType) -> Self {
        Self { debug_type }
    }

    pub fn to_dyn(self) -> Box<dyn Texture> {
        Box::new(self)
    }
}

impl Texture for DebugTexture {
    fn value(&self, u: f64, v: f64, _p: &Vector3, _debugger: Debugger) -> Color {
        Color { r: u, g: v, b: 0.0 }
    }
}

