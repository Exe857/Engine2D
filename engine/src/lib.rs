use image::RgbaImage;
use std::fs::File;
use std::io::BufReader;
use pixels::Pixels;
use rodio::{Decoder, OutputStream, OutputStreamHandle};

pub struct Engine {
    pub pixels: Pixels,
    pub window_height: i32,
    pub window_width: i32,
    pub _audio_stream: OutputStream,
    pub audio_handle: OutputStreamHandle,
}

impl Engine {
    pub fn draw_sprite(&mut self, sprite: RgbaImage, dest_x: i32, dest_y: i32) {
        for col in 0..sprite.height() {
            for row in 0..sprite.width() {
                let pixel_y = col as i32 + dest_y; //pixel y position
                let pixel_x = row as i32 + dest_x; //pixel x position
                if pixel_y >= 0
                    && pixel_y < self.window_height
                    && pixel_x >= 0
                    && pixel_x < self.window_width
                {
                    let sprite_id = ((col * sprite.width() + row) * 4) as usize; //first sprite id (color)
                    let screen_id =
                        ((pixel_y as u32 * self.window_width as u32 + pixel_x as u32) * 4) as usize;

                    let alpha = sprite.as_raw()[sprite_id + 3];
                    if alpha > 3 {
                        self.pixels.frame_mut()[screen_id..screen_id + 4]
                            .copy_from_slice(&sprite.as_raw()[sprite_id..sprite_id + 4])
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
    pub fn play_sound(
        &mut self,
        path:&str,
    ){
        if let Ok(file) = File::open(path) {
            let reader = BufReader::new(file);
            if let Ok(source) = Decoder::new(reader) {
                let _ = self.audio_handle.play_raw(rodio::Source::convert_samples(source));
            } else {
                eprintln!("Błąd dekodowania pliku audio: {}", path);
            }
        } else {
            eprintln!("Nie znaleziono pliku: {}", path);
        }
    }
}
pub fn import_png(png_name: &str) -> image::RgbaImage {
    let img = image::open(png_name).unwrap();
    img.to_rgba8()
}
