// Import from the compiled library
use life_game_wasm::GameOfLife;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn test_game_creation() {
    let game = GameOfLife::new(10, 10);
    assert_eq!(game.width(), 10);
    assert_eq!(game.height(), 10);
    assert_eq!(game.generation(), 0);
}

#[wasm_bindgen_test]
fn test_game_tick() {
    let mut game = GameOfLife::new(10, 10);
    let initial_generation = game.generation();

    game.tick();
    assert_eq!(game.generation(), initial_generation + 1);

    game.tick();
    assert_eq!(game.generation(), initial_generation + 2);
}

#[wasm_bindgen_test]
fn test_game_clear() {
    let mut game = GameOfLife::new(10, 10);

    // Advance the game a few generations
    for _ in 0..5 {
        game.tick();
    }
    assert_eq!(game.generation(), 5);

    // Clear should reset generation to 0
    game.clear();
    assert_eq!(game.generation(), 0);
}

#[wasm_bindgen_test]
fn test_toggle_cell() {
    let mut game = GameOfLife::new(10, 10);

    // Toggle a cell (we can't directly test the state, but we can ensure it doesn't panic)
    game.toggle_cell(5, 5);
    game.toggle_cell(0, 0);
    game.toggle_cell(9, 9);

    // Toggle out of bounds should not panic
    game.toggle_cell(100, 100);
}

#[wasm_bindgen_test]
fn test_randomize() {
    let mut game = GameOfLife::new(10, 10);

    // Advance the game
    for _ in 0..3 {
        game.tick();
    }
    assert_eq!(game.generation(), 3);

    // Randomize should reset generation
    game.randomize();
    assert_eq!(game.generation(), 0);
}

const BLACK: [u8; 4] = [0x00, 0x00, 0x00, 0xff];
const GRID: [u8; 4] = [0x33, 0x33, 0x33, 0xff];
const WHITE: [u8; 4] = [0xff, 0xff, 0xff, 0xff];

/// Create a real canvas that fits a field of the given size (10px per cell).
fn create_context(cols: u32, rows: u32) -> CanvasRenderingContext2d {
    let document = web_sys::window().unwrap().document().unwrap();
    let canvas: HtmlCanvasElement = document
        .create_element("canvas")
        .unwrap()
        .dyn_into()
        .unwrap();
    canvas.set_width(cols * 10);
    canvas.set_height(rows * 10);
    canvas
        .get_context("2d")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap()
}

/// Assert the color of every pixel, given the expected color for each (x, y).
fn assert_pixels(
    ctx: &CanvasRenderingContext2d,
    width: u32,
    height: u32,
    expected: impl Fn(u32, u32) -> [u8; 4],
) {
    let data = ctx
        .get_image_data(0.0, 0.0, width as f64, height as f64)
        .unwrap()
        .data();
    for y in 0..height {
        for x in 0..width {
            let i = ((y * width + x) * 4) as usize;
            assert_eq!(data[i..i + 4], expected(x, y), "pixel at ({x}, {y})");
        }
    }
}

fn is_grid_line(x: u32, y: u32) -> bool {
    x.is_multiple_of(10) || y.is_multiple_of(10)
}

#[wasm_bindgen_test]
fn test_render_draws_grid_lines_over_background() {
    let ctx = create_context(4, 3);
    GameOfLife::new(4, 3).render(&ctx);

    // Lines are exactly 1px wide and not blurred into the neighboring pixels.
    assert_pixels(
        &ctx,
        40,
        30,
        |x, y| {
            if is_grid_line(x, y) { GRID } else { BLACK }
        },
    );
}

#[wasm_bindgen_test]
fn test_render_keeps_grid_lines_around_alive_cells() {
    let ctx = create_context(4, 3);
    let mut game = GameOfLife::new(4, 3);
    // Two adjacent cells, so that the line between them is also checked.
    game.toggle_cell(1, 1);
    game.toggle_cell(1, 2);
    game.render(&ctx);

    assert_pixels(&ctx, 40, 30, |x, y| {
        if is_grid_line(x, y) {
            GRID
        } else if y / 10 == 1 && (x / 10 == 1 || x / 10 == 2) {
            WHITE
        } else {
            BLACK
        }
    });
}

#[wasm_bindgen_test]
fn test_render_erases_cells_from_previous_frame() {
    let ctx = create_context(4, 3);
    let mut game = GameOfLife::new(4, 3);
    game.toggle_cell(1, 1);
    game.render(&ctx);
    game.clear();
    game.render(&ctx);

    assert_pixels(
        &ctx,
        40,
        30,
        |x, y| {
            if is_grid_line(x, y) { GRID } else { BLACK }
        },
    );
}
