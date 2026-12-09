use engine::Filling::OnlyBorder;
use engine::{Engine, import_png};
use image::RgbaImage;
use crate::functions::color_for_turn;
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
    win.create_tilemap(sprite_vec, 30, 94, 8, 64);
    win.create_rect(
        [0, 64],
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
    (30..542).contains(&end[0])
        && (94..606).contains(&end[1])
        && (30..542).contains(&piece[0])
        && (94..606).contains(&piece[1])
}
pub fn pix_to_chess_pos(click_pos: [usize; 2]) -> [usize; 2] {
    [(click_pos[0] - 30) / 64, (click_pos[1] - 94) / 64]
}
pub fn place_piece_sprite(win: &mut Engine, board: Board, sprites: &[RgbaImage; 12],first_click: Option<[usize; 2]>,turn:i32) {
    for col in 0..8 {
        for row in 0..8 {
            if let Some(piece) = board[col][row] {
                let color = if piece.color == Color::White { 1 } else { 2 };
                let ty = match piece.ty {
                    Type::Rook => 5,
                    Type::Knight => 4,
                    Type::Bishop => 3,
                    Type::Queen => 2,
                    Type::Pawn => 1,
                    Type::King => 0,
                };
                let check = check_first_click(first_click);
                let plus = if check[0]==row && check[1]==col && color_for_turn(turn)==piece.color { 20 } else { 0 };
                win.draw_sprite(
                    sprites[6 * color - ty - 1].clone(),
                    row as i32 * 64 + 30,
                    col as i32 * 64 + 30 - plus,
                );

            }
        }
    }
}
fn check_first_click(first_click: Option<[usize; 2]>) -> [usize; 2] {
    if let Some(first_click) = first_click {
        pix_to_chess_pos(first_click)
    }else { [8,8] }
}
