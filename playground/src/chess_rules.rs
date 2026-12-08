use crate::functions::{color_for_turn, find_king, is_attacked_in_direction, is_enemy_piece_at};
use crate::piece::{Color, Figure, Type};
use std::io;

//generate all possible moves for given piece
pub fn is_pseudo_legal_move(
    board: &[[Option<Figure>; 8]; 8],
    start: [usize; 2],
    figure: Figure,
    castle: [bool; 4],
    en_passant: Option<[usize; 2]>,
) -> Vec<[usize; 2]> {
    let mut options: Vec<[usize; 2]> = Vec::new();
    //all pawn moves
    if figure.ty == Type::Pawn {
        let pawn_row = match figure.color {
            Color::White => start[1].checked_add(1),
            Color::Black => start[1].checked_sub(1),
        };
        if let Some(pawn_next_row) = pawn_row.filter(|&pawn_row| pawn_row < 8) {
            for dx in [-1isize, 1] {
                let pawn_next_col = start[0] as isize + dx;
                if (0..8).contains(&pawn_next_col) {
                    let target = [pawn_next_col as usize, pawn_next_row];
                    if let Some(piece) = board[pawn_next_row][pawn_next_col as usize] {
                        if piece.color != figure.color && piece.ty != Type::King {
                            options.push(target);
                        }
                    } else if en_passant == Some(target)
                        && board[start[1]][target[0]]
                            == Some(Figure {
                                color: match figure.color {
                                    Color::White => Color::Black,
                                    Color::Black => Color::White,
                                },
                                ty: Type::Pawn,
                            })
                    {
                        options.push(target);
                    }
                }
            }
            if board[pawn_next_row][start[0]].is_none() {
                options.push([start[0], pawn_next_row]);
                if start[1] == 1 && board[pawn_next_row + 1][start[0]].is_none() {
                    options.push([start[0], pawn_next_row + 1]);
                }
                if start[1] == 6 && board[pawn_next_row - 1][start[0]].is_none() {
                    options.push([start[0], pawn_next_row - 1]);
                }
            }
        }
    }
    //all knight moves
    if figure.ty == Type::Knight {
        let knight_offsets: [isize; 9] = [2, -1, -2, 1, -2, -1, 2, 1, 2];
        for i in 0..8 {
            let x = start[0] as isize + knight_offsets[i];
            let y = start[1] as isize + knight_offsets[i + 1];
            if (0..8).contains(&x) && (0..8).contains(&y) {
                let target = [x as usize, y as usize];
                if board[target[1]][target[0]].is_none() || is_enemy_piece_at(board, start, target)
                {
                    options.push([x as usize, y as usize]);
                }
            }
        }
    }
    //all bishop moves
    if figure.ty == Type::Bishop {
        let bishop_offsets: [[isize; 2]; 4] = [[-1, 1], [1, 1], [1, -1], [-1, -1]];
        for [dx, dy] in bishop_offsets {
            for distance in 1..8 {
                let x = start[0] as isize + distance as isize * dx;
                let y = start[1] as isize + distance as isize * dy;
                if (0..8).contains(&x) && (0..8).contains(&y) {
                    if board[y as usize][x as usize].is_none() {
                        options.push([x as usize, y as usize]);
                    } else {
                        if is_enemy_piece_at(board, start, [x as usize, y as usize]) {
                            options.push([x as usize, y as usize]);
                        }
                        break;
                    }
                } else {
                    break;
                }
            }
        }
    }
    //all rook moves
    if figure.ty == Type::Rook {
        let rook_offset: [[isize; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];
        {
            for [dx, dy] in rook_offset {
                for distance in 1..8 {
                    let x = start[0] as isize + distance as isize * dx;
                    let y = start[1] as isize + distance as isize * dy;
                    if (0..8).contains(&x) && (0..8).contains(&y) {
                        if board[y as usize][x as usize].is_none() {
                            options.push([x as usize, y as usize]);
                        } else {
                            if is_enemy_piece_at(board, start, [x as usize, y as usize]) {
                                options.push([x as usize, y as usize]);
                            }
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    }
    if figure.ty == Type::Queen {
        let queen_offset: [[isize; 2]; 8] = [
            [-1, 0],
            [1, 0],
            [0, -1],
            [0, 1],
            [-1, 1],
            [1, 1],
            [1, -1],
            [-1, -1],
        ];
        {
            for [dx, dy] in queen_offset {
                for distance in 1..8 {
                    let x = start[0] as isize + distance as isize * dx;
                    let y = start[1] as isize + distance as isize * dy;
                    if (0..8).contains(&x) && (0..8).contains(&y) {
                        if board[y as usize][x as usize].is_none() {
                            options.push([x as usize, y as usize]);
                        } else {
                            if is_enemy_piece_at(board, start, [x as usize, y as usize]) {
                                options.push([x as usize, y as usize]);
                            }
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    }
    if figure.ty == Type::King {
        let king_offset: [[isize; 2]; 8] = [
            [-1, 0],
            [1, 0],
            [0, -1],
            [0, 1],
            [-1, 1],
            [1, 1],
            [1, -1],
            [-1, -1],
        ];
        let home = if figure.color == Color::White { 0 } else { 7 };
        let rights = if figure.color == Color::White { 0 } else { 2 };
        if start == [4, home]
            && !is_king_in_check(board, if figure.color == Color::White { 0 } else { 1 })
        {
            if castle[rights]
                && board[home][5].is_none()
                && board[home][6].is_none()
                && board[home][7]
                    == Some(Figure {
                        color: figure.color,
                        ty: Type::Rook,
                    })
            {
                let mut transit = *board;
                transit[home][4] = None;
                transit[home][5] = Some(figure);
                let mut destination = *board;
                destination[home][4] = None;
                destination[home][6] = Some(figure);
                let side = if figure.color == Color::White { 0 } else { 1 };
                if !is_king_in_check(&transit, side) && !is_king_in_check(&destination, side) {
                    options.push([6, home]);
                }
            }
            if castle[rights + 1]
                && board[home][1].is_none()
                && board[home][2].is_none()
                && board[home][3].is_none()
                && board[home][0]
                    == Some(Figure {
                        color: figure.color,
                        ty: Type::Rook,
                    })
            {
                let mut transit = *board;
                transit[home][4] = None;
                transit[home][3] = Some(figure);
                let mut destination = *board;
                destination[home][4] = None;
                destination[home][2] = Some(figure);
                let side = if figure.color == Color::White { 0 } else { 1 };
                if !is_king_in_check(&transit, side) && !is_king_in_check(&destination, side) {
                    options.push([2, home]);
                }
            }
        }
        for [dx, dy] in king_offset {
            let x = start[0] as isize + dx;
            let y = start[1] as isize + dy;
            if (0..8).contains(&x) && (0..8).contains(&y) {
                let target = [x as usize, y as usize];
                if board[target[1]][target[0]].is_none() || is_enemy_piece_at(board, start, target)
                {
                    options.push([x as usize, y as usize]);
                }
            }
        }
    }
    options
}

//check if end position is on legal moves list
pub fn is_legal(options: Vec<[usize; 2]>, position: [usize; 2]) -> bool {
    if options.contains(&position) {
        return true;
    }
    false
}

//update castling rights
pub fn update_castling_rights(
    castle: &mut [bool; 4],
    piece: Figure,
    from: [usize; 2],
    to: [usize; 2],
) {
    if piece.ty == Type::King {
        let i = if piece.color == Color::White { 0 } else { 2 };
        castle[i] = false;
        castle[i + 1] = false;
    }
    if piece.ty == Type::Rook {
        match (piece.color, from) {
            (Color::White, [7, 0]) => castle[0] = false,
            (Color::White, [0, 0]) => castle[1] = false,
            (Color::Black, [7, 7]) => castle[2] = false,
            (Color::Black, [0, 7]) => castle[3] = false,
            _ => {}
        }
    }
    match to {
        [7, 0] => castle[0] = false,
        [0, 0] => castle[1] = false,
        [7, 7] => castle[2] = false,
        [0, 7] => castle[3] = false,
        _ => {}
    }
}

//check if king is in check
pub fn is_king_in_check(board: &[[Option<Figure>; 8]; 8], turn: i32) -> bool {
    let king_pos = find_king(board, turn);
    let mut blocked_directions: [bool; 8] = [false; 8];
    let king_color = color_for_turn(turn);
    for distance in 1..8 {
        let direction_offset: [isize; 9] = [-1, -1, 0, 1, 1, -1, 1, 0, -1];
        for i in 0..8 {
            if !blocked_directions[i]
                && is_attacked_in_direction(
                    board,
                    king_color,
                    (direction_offset[i], direction_offset[i + 1]),
                    distance,
                    king_pos,
                    &mut blocked_directions,
                    i,
                )
            {
                return true;
            }
        }
    } //all king/queen/bishop/rook moves
    let knight_offsets: [isize; 9] = [2, -1, -2, 1, -2, -1, 2, 1, 2];
    for i in 0..8 {
        let target_x = king_pos[0] as isize + knight_offsets[i];
        let target_y = king_pos[1] as isize + knight_offsets[i + 1];
        if (0..8).contains(&target_x) && (0..8).contains(&target_y) {
            let index = [target_y as usize, target_x as usize];
            if let Some(piece) = board[index[0]][index[1]]
                && piece.ty == Type::Knight
                && piece.color != king_color
            {
                return true;
            }
        }
    } //all knights moves
    let pawn_row = match king_color {
        Color::White => king_pos[1].checked_add(1),
        Color::Black => king_pos[1].checked_sub(1),
    };
    if let Some(row) = pawn_row.filter(|&row| row < 8) {
        for dx in [-1, 1] {
            let col = king_pos[0] as isize + dx;
            if (0..8).contains(&col)
                && let Some(piece) = board[row][col as usize]
                && piece.ty == Type::Pawn
                && piece.color != color_for_turn(turn)
            {
                return true;
            }
        }
    }
    false
}

//check if player have any moves
pub fn has_any_legal_moves(
    board: &[[Option<Figure>; 8]; 8],
    turn: i32,
    castle: [bool; 4],
    en_passant: Option<[usize; 2]>,
) -> bool {
    for y in 0..8 {
        for x in 0..8 {
            if let Some(piece) = board[y][x] {
                if piece.color != color_for_turn(turn) {
                    continue;
                }
                let start = [x, y];
                let moves = is_pseudo_legal_move(board, start, piece, castle, en_passant);

                for destination in moves {
                    let mut simulation = *board;
                    if piece.ty == Type::Pawn
                        && en_passant == Some(destination)
                        && start[0] != destination[0]
                        && board[destination[1]][destination[0]].is_none()
                    {
                        simulation[start[1]][destination[0]] = None;
                    }
                    simulation[destination[1]][destination[0]] = simulation[start[1]][start[0]];
                    simulation[start[1]][start[0]] = None;
                    if piece.ty == Type::King && start[0].abs_diff(destination[0]) == 2 {
                        let rook_from = if destination[0] == 6 { 7 } else { 0 };
                        let rook_to = if destination[0] == 6 { 5 } else { 3 };
                        simulation[destination[1]][rook_to] = simulation[destination[1]][rook_from];
                        simulation[destination[1]][rook_from] = None;
                    }
                    if !is_king_in_check(&simulation, turn) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

//promoting pawn if it reached end of the board
pub fn promotion(board: &mut [[Option<Figure>; 8]; 8], turn: i32) {
    let current_color = color_for_turn(turn);
    let promotion_row = match current_color {
        Color::White => 7,
        Color::Black => 0,
    };
    for col in 0..8 {
        if let Some(piece) = board[promotion_row][col]
            && piece.ty == Type::Pawn
        {
            println!(
                "Promote pawn at column {} (Knight, Bishop, Queen, Rook):",
                col + 1
            );
            loop {
                let mut promotion = String::new();
                io::stdin()
                    .read_line(&mut promotion)
                    .expect("something went wrong");
                let figure = match promotion.trim().to_lowercase().as_str() {
                    "knight" | "k" => Some(Type::Knight),
                    "queen" | "q" => Some(Type::Queen),
                    "rook" | "r" => Some(Type::Rook),
                    "bishop" | "b" => Some(Type::Bishop),
                    _ => None,
                };
                if let Some(ty) = figure {
                    board[promotion_row][col] = Some(Figure {
                        color: current_color,
                        ty,
                    });
                    break;
                } else {
                    println!("Wrong figure! Type: Knight, Bishop, Queen, or Rook")
                }
            }
        }
    }
}
