use std::{fs::File, io::Write, io::Read};
use std::borrow::Cow;

#[derive(Clone, Copy)]
pub struct Frame {
    pub bitmap: [bool; 64],
    pub delay: u16,
}


impl Default for Frame{
    fn default() -> Self {
        Self {
            bitmap: [false; 64],
            delay: 1000,
        }
    }
}

impl Frame {
    pub fn at_mut(&mut self, row: usize, col: usize) -> &mut bool {
        &mut self.bitmap[row * 8 + col]
    }
}
pub struct Animation {
    pub frames: Vec<Frame>,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            frames: vec![Frame::default()],
        }
    }
}

impl Animation {
    pub fn add_frame(&mut self, at: usize) {
        self.frames.insert(at, self.frames.last().unwrap().clone());
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut res = Vec::new();

        for f in &self.frames {
            let delay_bytes = f.delay.to_be_bytes();
            let mut bitmap_bytes = [0u8; 8];

            for (i, bit) in f.bitmap.into_iter().enumerate() {
                if bit {
                    bitmap_bytes[i / 8] |= 1 << (i % 8);
                }
            }
            res.extend(delay_bytes);
            res.extend(bitmap_bytes);
        }

        return res;
    }

    pub fn deserialize(data: &[u8]) -> Option<Self> {
        const FRAME_SIZE: usize = 10;

        if data.len() % FRAME_SIZE != 0 {
            return None;
        }

        let frames = data
            .chunks_exact(FRAME_SIZE)
            .map(|chunk| {
                let delay = u16::from_be_bytes([chunk[0], chunk[1]]);
                let mut bitmap = [false; 64];

                for (i, bit) in bitmap.iter_mut().enumerate() {
                    *bit = (chunk[2 + i / 8] & (1 << (i % 8))) != 0;
                }

                Frame { bitmap, delay }
            })
            .collect();

        Some(Self { frames })
    }

    pub fn save(&self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Save the animation")
            .set_file_name("animation.bin")
            .save_file()
        else {
            return;
        };

        let mut file = File::create(path).unwrap();
        file.write_all(&self.serialize()).unwrap();
    }
    pub fn load() -> Option<Self> {
        let path = rfd::FileDialog::new()
            .set_title("Load an animation")
            .add_filter("Animation", &["bin"])
            .pick_file()?;

        let mut file = File::open(path).ok()?;
        let mut data = Vec::new();
        file.read_to_end(&mut data).ok()?;

        Self::deserialize(&data)
    }
}

impl Animation {
    pub fn save_gif(&self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Render as GIF")
            .set_file_name("animation.gif")
            .save_file()
        else {
            return Ok(());
        };

        let mut file = File::create(path)?;

        let palette = [
            0,   0,   0,   // black
            64, 64,  64,   // dark gray
            255, 150, 150, // light red
        ];

        let mut encoder = gif::Encoder::new(&mut file, 256, 256, &palette)?;
        encoder.set_repeat(gif::Repeat::Infinite)?;

        for frame in &self.frames {
            let mut pixels = vec![0u8; 256 * 256];

            for row in 0..8 {
                for col in 0..8 {
                    let color = if frame.bitmap[row * 8 + col] {2} else {1};

                    for y in row * 32..row * 32 + 31 {
                        for x in col * 32..col * 32 + 31 {
                            pixels[y * 256 + x] = color;
                        }
                    }
                }
            }

            let gif_frame = gif::Frame {
                width: 256,
                height: 256,
                delay: (frame.delay / 10).max(1),
                buffer: Cow::Owned(pixels),
                ..gif::Frame::default()
            };

            encoder.write_frame(&gif_frame)?;
        }

        Ok(())
    }
}
