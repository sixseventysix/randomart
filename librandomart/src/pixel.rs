pub fn pixel_position(pixel: usize, size: u32) -> f32 {
    (pixel as f32 / (size - 1) as f32) * 2.0 - 1.0
}

pub fn positions(size: u32) -> Vec<f32> {
    (0..size as usize).map(|pixel| pixel_position(pixel, size)).collect()
}

pub fn to_byte(value: f32) -> u8 {
    ((value + 1.0) * 127.5).clamp(0.0, 255.0) as u8
}

/// A flat RGB image buffer. Each pixel is 3 consecutive bytes: R, G, B.
#[derive(PartialEq, Eq, Debug)]
pub struct PixelBuffer {
    pub width: u32,
    pub height: u32,
    /// Row-major RGB bytes, length == width * height * 3.
    pub data: Vec<u8>,
}

impl PixelBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0u8; width as usize * height as usize * 3],
        }
    }
}
