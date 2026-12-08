use crate::piece::{Color, Figure, Type};

//returning color of current player
pub fn color_for_turn(turn: i32) -> Color {
    if turn % 2 == 0 {
        Color::White
    } else {
        Color::Black
    }
}
//checking chess format
pub fn is_valid_square_notation(a: &[&str]) -> bool {
    if ("a"..="h").contains(&a[0])
        && let Ok(n) = a[1].parse::<i32>()
        && (1..=8).contains(&n)
    {
        return true;
    }
    false
}
//replacing chess format with numerical format (e2 -> 5 2)
pub fn parse_square(code: &str) -> [usize; 2] {
    let letters: Vec<&str> = code.split("").filter(|s| !s.is_empty()).collect();
    let mut first: usize = 0;
    for i in 0..8 {
        let arr = ["a", "b", "c", "d", "e", "f", "g", "h"];
        if letters[0] == arr[i] {
            first = i;
        }
    }
    [first, letters[1].parse::<usize>().unwrap() - 1]
}
//
pub fn is_enemy_piece_at(
    board: &[[Option<Figure>; 8]; 8],
    position: [usize; 2],
    direction: [usize; 2],
) -> bool {
    let start = board[position[1]][position[0]].unwrap().color;
    let end = board[direction[1]][direction[0]];
    if let Some(fig) = end {
        return start != fig.color && fig.ty != Type::King;
    }
    false
}
//finding king position
pub fn find_king(board: &[[Option<Figure>; 8]; 8], turn: i32) -> [usize; 2] {
    let mut king_pos = None;
    let king_color = color_for_turn(turn);
    'outer: for row in 0..8 {
        for col in 0..8 {
            if let Some(piece) = board[row][col]
                && piece.ty == Type::King
                && piece.color == king_color
            {
                king_pos = Some([col, row]);
                break 'outer;
            }
        }
    }
    king_pos.expect("King not found on the board")
}
pub fn is_attacked_in_direction(
    board: &[[Option<Figure>; 8]; 8],
    king_color: Color,
    (direction_x, direction_y): (isize, isize),
    distance: usize,
    king_pos: [usize; 2],
    blocked_directions: &mut [bool; 8],
    direction_index: usize,
) -> bool {
    let xx = king_pos[0] as isize + direction_x * distance as isize;
    let yy = king_pos[1] as isize + direction_y * distance as isize;
    if !(0..8).contains(&xx) || !(0..8).contains(&yy) {
        blocked_directions[direction_index] = true;
        return false;
    }
    let index = [xx as usize, yy as usize];

    if let Some(piece) = board[index[1]][index[0]] {
        blocked_directions[direction_index] = true;
        if piece.color != king_color
            && (((direction_x != 0 && direction_y != 0)
                && (piece.ty == Type::Queen || piece.ty == Type::Bishop))
                || (((direction_x == 0 && direction_y != 0)
                    || (direction_x != 0 && direction_y == 0))
                    && (piece.ty == Type::Rook || piece.ty == Type::Queen))
                || (distance == 1 && piece.ty == Type::King))
        {
            return true;
        }
    }
    false
}
pub fn convert_pixels_to_usize_chess(con: [usize; 2]) -> [usize; 2] {
    [(con[0] - 30) / 64, (con[1] - 30) / 64]
}
