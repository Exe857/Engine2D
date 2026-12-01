use image::RgbaImage;
use pixels::Pixels;
use rodio::{Decoder, OutputStream, OutputStreamHandle};
use std::fs::File;
use std::io::BufReader;

pub struct Engine {
    pub pixels: Pixels,
    pub window_height: i32,
    pub window_width: i32,
    pub _audio_stream: OutputStream,
    pub audio_handle: OutputStreamHandle,
}
pub enum Filling {
    Filled,
    OnlyBorder { border: u32 },
}
impl Engine {
    pub fn draw_sprite(&mut self, sprite: RgbaImage, dest_x: i32, dest_y: i32) {
        for col in 0..sprite.height() {
            for row in 0..sprite.width() {
                let pixel_y = col as i32 + dest_y;
                let pixel_x = row as i32 + dest_x;
                if pixel_y >= 0
                    && pixel_y < self.window_height
                    && pixel_x >= 0
                    && pixel_x < self.window_width
                {
                    let sprite_id = ((col * sprite.width() + row) * 4) as usize;
                    let alpha = sprite.as_raw()[sprite_id + 3];
                    if alpha > 3 {
                        self.create_pixel(
                            pixel_x as u32,
                            pixel_y as u32,
                            sprite.as_raw()[sprite_id..sprite_id + 4]
                                .try_into()
                                .unwrap(),
                        )
                    }
                }
            }
        }
    }
    pub fn create_tilemap(
        &mut self,
        sprite: Vec<RgbaImage>,
        dest_x: i32,
        dest_y: i32,
        x_tiles_num: i32,
        format: i32,
    ) {
        for i in 0..sprite.len() {
            let row = dest_x + (i as i32 % x_tiles_num) * format;
            let col = dest_y + (i as i32 / x_tiles_num) * format;
            self.draw_sprite(sprite[i].clone(), row, col)
        }
    }
    pub fn play_sound(&mut self, path: &str) {
        if let Ok(file) = File::open(path) {
            let reader = BufReader::new(file);
            if let Ok(source) = Decoder::new(reader) {
                let _ = self
                    .audio_handle
                    .play_raw(rodio::Source::convert_samples(source));
            } else {
                eprintln!("Błąd dekodowania pliku audio: {}", path);
            }
        } else {
            eprintln!("Nie znaleziono pliku: {}", path);
        }
    }
    pub fn create_pixel(&mut self, pixel_x: u32, pixel_y: u32, color: [u8; 4]) {
        if pixel_x < self.window_width as u32 && pixel_y < self.window_height as u32
        {
            let screen_id = ((pixel_y * self.window_width as u32 + pixel_x) * 4) as usize;
            self.pixels.frame_mut()[screen_id..screen_id + 4].copy_from_slice(&color);
        }
    }
    pub fn create_rect(
        &mut self,
        start: [u32; 2],
        length: u32,
        height: u32,
        color: [u8; 4],
        filling: Filling,
    ) {
        for col in 0..height {
            for row in 0..length {
                let pixel_x = start[0] + row;
                let pixel_y = start[1] + col;
                if let Filling::OnlyBorder { border } = filling {
                    if col <= border
                        || col >= height - border
                        || row <= border
                        || row >= length - border
                    {
                            self.create_pixel(pixel_x, pixel_y, color)
                    }
                }else{
                    self.create_pixel(pixel_x,pixel_y,color)
                }
            }
        }
    }
}
pub fn import_png(png_name: &str) -> image::RgbaImage {
    let img = image::open(png_name).unwrap();
    img.to_rgba8()
}
