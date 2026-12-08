use crate::chess_rules::{
    has_any_legal_moves, is_king_in_check, is_legal, is_pseudo_legal_move, promotion,
    update_castling_rights,
};
use crate::functions::{color_for_turn, convert_pixels_to_usize_chess};
use crate::piece::{Figure, Type};

pub fn simulate_move(
    mut board: &mut [[Option<Figure>; 8]; 8],
    turn: &mut i32,
    mut castle: &mut [bool; 4],
    en_passant: &mut Option<[usize; 2]>,
    piece: [usize; 2],
    end: [usize; 2],
) {
    let piece = convert_pixels_to_usize_chess(piece);
    let end = convert_pixels_to_usize_chess(end);
    let figure = board[piece[1]][piece[0]];
    if let Some(figure) = figure {
        if figure.color == color_for_turn(*turn) {
            println!("{:?} {:?}", figure.color, figure.ty);
            if is_legal(
                is_pseudo_legal_move(&board, piece, figure, *castle, *en_passant),
                end,
            ) {
                let board_save = *board;
                let position = piece;
                let direction = end;

                let is_en_passant = figure.ty == Type::Pawn
                    && *en_passant == Some(direction)
                    && position[0] != direction[0]
                    && board[direction[1]][direction[0]].is_none();
                if is_en_passant {
                    board[position[1]][direction[0]] = None;
                }
                board[direction[1]][direction[0]] = board[position[1]][position[0]];
                board[position[1]][position[0]] = None;
                let is_castling = figure.ty == Type::King
                    && position[1] == direction[1]
                    && position[0].abs_diff(direction[0]) == 2;
                if is_castling {
                    let rook_from = if direction[0] == 6 { 7 } else { 0 };
                    let rook_to = if direction[0] == 6 { 5 } else { 3 };
                    board[direction[1]][rook_to] = board[direction[1]][rook_from];
                    board[direction[1]][rook_from] = None;
                }
                if is_king_in_check(&board, *turn) {
                    *board = board_save;
                    println!("Illegal move");
                } else {
                    *turn +=1;
                    promotion(&mut board, *turn);
                    update_castling_rights(&mut castle, figure, position, direction);
                    *en_passant =
                        if figure.ty == Type::Pawn && position[1].abs_diff(direction[1]) == 2 {
                            Some([position[0], (position[1] + direction[1]) / 2])
                        } else {
                            None
                        };
                    if is_king_in_check(&board, *turn)
                        && !has_any_legal_moves(&board, *turn, *castle, *en_passant)
                    {
                        println!("{:?} player wins", color_for_turn(*turn - 1));
                    } else if !is_king_in_check(&board, *turn)
                        && !has_any_legal_moves(&board, *turn, *castle, *en_passant)
                    {
                        println!("stalemate");
                    }
                    println!("{:?} moves to {:?}", piece, end);
                }
            } else {
                println!("Invalid move");
            }
        } else {
            println!("not your turn");
        }
    } else {
        println!("Figure not found");
    }
}
