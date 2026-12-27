use crate::render::color::Pixel;
use std::fmt::Debug;
use std::{
    fs::File,
    io::{BufWriter, Write},
    sync::{Arc, Mutex},
};

pub struct ImgWriter {
    writer: BufWriter<File>,
    done: Vec<Pixel>,
}

impl ImgWriter {
    pub fn new(mut writer: BufWriter<File>, img_width: usize, img_height: usize) -> Self {
        writer
            .write_all(format!("P3\n{} {}\n255\n", img_width, img_height).as_bytes())
            .unwrap();
        ImgWriter {
            writer,
            done: Vec::new(),
        }
    }

    pub fn write_from_vec(
        mut writer: BufWriter<File>,
        vec: Vec<Pixel>,
        img_width: usize,
        img_height: usize,
    ) {
        writer
            .write_all(format!("P3\n{} {}\n255\n", img_width, img_height).as_bytes())
            .unwrap();
        for px in vec {
            px.color.write(&mut writer);
        }
    }

    pub fn write(&mut self, pixel: Pixel) {
        self.done.push(pixel);
    }

    pub fn flush(&mut self) {
        self.finish();
        self.writer.flush().unwrap()
    }

    fn finish(&mut self) {
        self.done.sort_by_key(|pixel| pixel.id);
        for pixel in &self.done {
            pixel.color.write(&mut self.writer);
        }
    }
}

#[allow(dead_code)]
pub struct DebugWriter {
    handle: BufWriter<File>,
}

#[allow(dead_code)]
impl DebugWriter {
    pub fn new(filename: &str) -> Self {
        Self {
            handle: BufWriter::new(File::create(filename).unwrap()),
        }
    }

    pub fn write<T: Debug>(&mut self, value: T) {
        self.handle
            .write_all(format!("{value:?}").as_bytes())
            .unwrap()
    }

    pub fn writeln<T: Debug>(&mut self, value: T) {
        let mut string = format!("{value:?}");
        string.push('\n');
        self.handle.write_all(string.as_bytes()).unwrap()
    }
}

#[allow(dead_code)]
#[derive(Clone)]
pub struct Debugger {
    writer: Arc<Mutex<DebugWriter>>,
}

#[allow(dead_code)]
impl Debugger {
    pub fn new(filename: &str) -> Self {
        Self {
            writer: Arc::new(Mutex::new(DebugWriter::new(filename))),
        }
    }

    pub fn write<T: Debug>(&mut self, value: T) {
        self.writer.lock().unwrap().write(value);
    }

    pub fn writeln<T: Debug>(&mut self, value: T) {
        self.writer.lock().unwrap().writeln(value);
    }
}
