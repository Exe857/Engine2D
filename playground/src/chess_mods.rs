use engine::Engine;
use engine::Filling::OnlyBorder;
use image::RgbaImage;

use crate::piece::{Color, Figure, Type};

pub type Board = [[Option<Figure>; 8]; 8];

pub fn create_sprite_board(win: &mut Engine, white_tile: RgbaImage, black_tile: RgbaImage) {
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
pub fn create_engine_board() -> Board {
    let mut board = [[None; 8]; 8];
    for i in 0..8 {
        let figures: [Type; 8] = [
            Type::Rook,
            Type::Knight,
            Type::Bishop,
            Type::Queen,
            Type::King,
            Type::Bishop,
            Type::Knight,
            Type::Rook,
        ];
        board[0][i] = Some(Figure {
            color: Color::White,
            ty: figures[i],
        });
        board[1][i] = Some(Figure {
            color: Color::White,
            ty: Type::Pawn,
        });
        board[6][i] = Some(Figure {
            color: Color::Black,
            ty: Type::Pawn,
        });
        board[7][i] = Some(Figure {
            color: Color::Black,
            ty: figures[i],
        });
    }
    board
}
pub fn check_if_within_board(piece: [usize; 2], end: [usize; 2]) -> bool {
    (30..542).contains(&end[0]) && (30..542).contains(&end[1]) && (30..542).contains(&piece[0]) && (30..542).contains(&piece[1])
}
