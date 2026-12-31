use web_sys::CanvasRenderingContext2d;

use crate::constants::{ALIVE_COLOR, CELL_SIZE, DEAD_COLOR, GRID_COLOR};
use crate::field::Field;

/// ライフゲームのCanvas描画機能
pub struct Renderer {
    cell_size: u32,
    grid_color: String,
    dead_color: String,
    alive_color: String,
}

impl Default for Renderer {
    fn default() -> Self {
        Self {
            cell_size: CELL_SIZE,
            grid_color: GRID_COLOR.to_string(),
            dead_color: DEAD_COLOR.to_string(),
            alive_color: ALIVE_COLOR.to_string(),
        }
    }
}

impl Renderer {
    /// デフォルト設定で新しいレンダラーを作成
    pub fn new() -> Self {
        Self::default()
    }

    /// ゲームフィールド全体を描画
    ///
    /// 後から描いたものが上に重なるため、背景 → グリッド線 → 生きたセルの順に描く。
    /// 色ごとにまとめて描画し、コストのある `set_fill_style_str` の呼び出しを3回に抑える。
    pub fn render(&self, ctx: &CanvasRenderingContext2d, field: &Field) {
        let canvas_width = (field.width() as u32 * self.cell_size) as f64;
        let canvas_height = (field.height() as u32 * self.cell_size) as f64;

        self.draw_background(ctx, canvas_width, canvas_height);
        self.draw_grid(ctx, field, canvas_width, canvas_height);
        self.draw_alive_cells(ctx, field);
    }

    /// 背景(死んだセル)を1回のfill_rectで描画
    fn draw_background(
        &self,
        ctx: &CanvasRenderingContext2d,
        canvas_width: f64,
        canvas_height: f64,
    ) {
        ctx.set_fill_style_str(&self.dead_color);
        ctx.fill_rect(0.0, 0.0, canvas_width, canvas_height);
    }

    /// グリッド線を描画
    ///
    /// 線は各セルの左端と上端の1px。整数座標に `stroke` すると線が隣のピクセルへ
    /// 半分ずつまたがり、薄い2pxの線になってセルの塗りとも重なるため、
    /// 幅1pxの `fill_rect` で描く。
    fn draw_grid(
        &self,
        ctx: &CanvasRenderingContext2d,
        field: &Field,
        canvas_width: f64,
        canvas_height: f64,
    ) {
        ctx.set_fill_style_str(&self.grid_color);

        // 垂直線
        for col in 0..field.width() {
            ctx.fill_rect(
                (col as u32 * self.cell_size) as f64,
                0.0,
                1.0,
                canvas_height,
            );
        }

        // 水平線
        for row in 0..field.height() {
            ctx.fill_rect(0.0, (row as u32 * self.cell_size) as f64, canvas_width, 1.0);
        }
    }

    /// 生きたセルのみを、グリッド線の1pxを避けて描画
    fn draw_alive_cells(&self, ctx: &CanvasRenderingContext2d, field: &Field) {
        let width = field.width();
        let height = field.height();
        let cells = field.cells();

        ctx.set_fill_style_str(&self.alive_color);
        for row in 0..height {
            for col in 0..width {
                let idx = row * width + col;
                if cells[idx] {
                    ctx.fill_rect(
                        (col as u32 * self.cell_size + 1) as f64,
                        (row as u32 * self.cell_size + 1) as f64,
                        (self.cell_size - 1) as f64,
                        (self.cell_size - 1) as f64,
                    );
                }
            }
        }
    }
}
