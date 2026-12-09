pub mod chess_rules;
pub mod functions;
pub mod functions_for_engine;
mod main_chess;
pub mod piece;

use crate::functions_for_engine::{
    Board, check_if_within_board, create_engine_board, create_sprite_board, pix_to_chess_pos,
    place_piece_sprite,
};
use crate::main_chess::simulate_move;
use engine::{Engine, import_png};
use image::imageops::{FilterType, resize};
use pixels::{Pixels, SurfaceTexture};
use rodio::OutputStream;
use winit::event::{ElementState, MouseButton};
use winit::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //window
    let event_loop = EventLoop::new()?;
    let window = WindowBuilder::new()
        .with_title("Engine 2D")
        .with_inner_size(LogicalSize::new(572, 636))
        .build(&event_loop)?;
    let window_size = window.inner_size();
    let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, &window);
    let (stream, stream_handle) = OutputStream::try_default().expect("Sound card not found");

    //engine struct
    let mut win = Engine {
        pixels: Pixels::new(window_size.width, window_size.height, surface_texture)?,
        window_height: window_size.height as i32,
        window_width: window_size.width as i32,
        _audio_stream: stream,
        audio_handle: stream_handle,
    };

    //sprites
    let white_tile = &import_png("assets/white.png");
    let black_tile = &import_png("assets/black.png");
    let sprites = [
        resize(
            &import_png("assets/rook_white.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/knight_white.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/bishop_white.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/queen_white.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/pawn_white.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/king_white.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/rook_black.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/knight_black.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/bishop_black.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/queen_black.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/pawn_black.png"),
            64,
            128,
            FilterType::Nearest,
        ),
        resize(
            &import_png("assets/king_black.png"),
            64,
            128,
            FilterType::Nearest,
        ),
    ];

    //cursor position
    let mut cursor_pos: (f32, f32) = (0.0, 0.0);
    let mut first_click: Option<[usize; 2]> = None;
    let mut second_click: Option<[usize; 2]> = None;

    //board variables
    let mut board: Board = create_engine_board();
    let mut turn: i32 = 0;
    let mut castle = [true; 4];
    let mut en_passant: Option<[usize; 2]> = None;

    event_loop.run(move |event, elwt| {
        elwt.set_control_flow(ControlFlow::Poll);

        match event {
            Event::WindowEvent { window_id, event } => match event {
                WindowEvent::Resized(size) => {
                    let _ = win.pixels.resize_surface(size.width, size.height);
                }
                WindowEvent::CloseRequested => elwt.exit(),
                WindowEvent::CursorMoved { position, .. } => {
                    cursor_pos = (position.x as f32, position.y as f32);
                }
                WindowEvent::MouseInput {
                    state: ElementState::Pressed,
                    button: MouseButton::Left,
                    ..
                } => {
                    if let Ok((px, py)) = win.pixels.window_pos_to_pixel(cursor_pos) {
                        if first_click.is_none() {
                            first_click = Some([px, py]);
                            println!("first {:?}{:?}",first_click,second_click);
                        } else if second_click.is_none() {
                            second_click = Some([px, py]);
                            println!("second{:?}{:?}",first_click,second_click);
                            if let Some(first) = first_click
                                && let Some(second) = second_click
                            {
                                if check_if_within_board(first, second) {
                                    let first = pix_to_chess_pos(first);
                                    let second = pix_to_chess_pos(second);
                                    println!("{:?}{:?}", first, second);
                                    simulate_move(
                                        &mut win,
                                        &mut board,
                                        &mut turn,
                                        &mut castle,
                                        &mut en_passant,
                                        first,
                                        second,
                                    )
                                }
                                first_click = None;
                                second_click = None;
                            }
                        }
                    }
                }
                WindowEvent::RedrawRequested => {
                    win.pixels.frame_mut().fill(0);
                    create_sprite_board(&mut win, white_tile.clone(), black_tile.clone());
                    place_piece_sprite(&mut win, board.clone(), &sprites,first_click,turn);
                    win.pixels.render().unwrap();
                }

                _ => {}
            },
            Event::AboutToWait => {
                window.request_redraw();
            }
            _ => {}
        }
    })?;
    Ok(())
}
