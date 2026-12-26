use rand::{random, Rng};

use crate::math::vector::Vector3;

pub struct Perlin {
    rand_float: [f64; 256],
    perm_x: [usize; 256],
    perm_y: [usize; 256],
    perm_z: [usize; 256],
}

impl Perlin {
    pub fn new() -> Self {
        let mut rand_float = [0.0; 256];

        for v in rand_float.iter_mut() {
            *v = random();
        }

        Self {
            rand_float,
            perm_x: Self::gen_perm(),
            perm_y: Self::gen_perm(),
            perm_z: Self::gen_perm(),
        }
    }

    pub fn noise(&self, p: &Vector3) -> f64 {
        let i = (4.0 * p.x()) as usize & 255;
        let j = (4.0 * p.y()) as usize & 255;
        let k = (4.0 * p.z()) as usize & 255;

        self.rand_float[self.perm_x[i] ^ self.perm_y[j] ^ self.perm_z[k]]
    }

    fn gen_perm() -> [usize; 256] {
        let mut array = std::array::from_fn(|i| i);
        for i in (0_usize..255).rev() {
            let target: usize = rand::rng().random_range(0..i);
            let tmp = array[i];
            array[i] = array[target];
            array[target] = tmp
        }
        array
    }
}
