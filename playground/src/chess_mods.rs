use engine::Filling::OnlyBorder;
use engine::{Engine, import_png};
use image::RgbaImage;

pub fn create_board(win: &mut Engine, white_tile: RgbaImage, black_tile: RgbaImage) {
    let mut sprite_vec: Vec<RgbaImage> = vec![];
    for _ in 0..4 {
        for ii in 0..8 {
            let chess_tile = if ii % 2 == 0 {
                white_tile.clone()
            } else {
                black_tile.clone()
            };
            sprite_vec.push(chess_tile.clone())
        }
        for ii in 0..8 {
            let chess_tile = if ii % 2 == 1 {
                white_tile.clone()
            } else {
                black_tile.clone()
            };
            sprite_vec.push(chess_tile.clone())
        }
    }
    win.create_tilemap(sprite_vec, 30, 30, 8, 64);
    win.create_rect(
        [0, 0],
        572,
        572,
        [84, 78, 51, 250],
        OnlyBorder { border: 30 },
    )
}
