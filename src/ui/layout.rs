use crate::core::{SIZE, Shape};
use macroquad::prelude::{Rect, Vec2, vec2};

/// Screen geometry, recomputed every frame so resizing / rotating just works.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub cell: f32,
    pub board: Vec2, // top-left of the board
    pub tray_h: f32,
    pub header_h: f32,
}

const TRAY_SCALE: f32 = 0.7;
/// Widest a tray piece may be, in board cells (a slot is 8/3).
const TRAY_MAX_CELLS: f32 = 2.5;

impl Layout {
    pub fn new(sw: f32, sh: f32) -> Self {
        let header_h = (sh * 0.11).clamp(72.0, 110.0);
        let board_size = (sw * 0.94).min((sh - header_h) * 0.66).clamp(80.0, 560.0);
        let cell = board_size / SIZE as f32;
        let tray_h = cell * 3.4;
        let top = ((sh - header_h - board_size - tray_h) / 2.0).max(0.0);
        Self {
            cell,
            board: vec2((sw - board_size) / 2.0, top + header_h),
            tray_h,
            header_h,
        }
    }

    /// Small header buttons: (menu, new game).
    pub fn header_buttons(&self) -> (Rect, Rect) {
        let (w, h) = (self.cell * 2.2, self.header_h * 0.4);
        let y = self.board.y - self.header_h + 4.0;
        (
            Rect::new(self.board.x, y, w, h),
            Rect::new(self.board.x + self.board_size() - w, y, w, h),
        )
    }

    pub fn board_size(&self) -> f32 {
        self.cell * SIZE as f32
    }

    pub fn cell_pos(&self, row: usize, col: usize) -> Vec2 {
        self.board + vec2(col as f32, row as f32) * self.cell
    }

    /// Cell size in the tray; long pieces shrink to stay inside their slot.
    pub fn tray_cell(&self, shape: Shape) -> f32 {
        let longest = shape.width().max(shape.height()) as f32;
        self.cell * TRAY_SCALE.min(TRAY_MAX_CELLS / longest)
    }

    /// Top-left of a shape drawn centered in tray slot `i`.
    pub fn tray_piece_pos(&self, i: usize, shape: Shape) -> Vec2 {
        let slot_w = self.board_size() / 3.0;
        let center = vec2(
            self.board.x + slot_w * (i as f32 + 0.5),
            self.board.y + self.board_size() + self.tray_h / 2.0,
        );
        let size = vec2(shape.width() as f32, shape.height() as f32) * self.tray_cell(shape);
        center - size / 2.0
    }

    /// Which tray slot is under `p` (the whole tray strip is clickable).
    pub fn pick_slot(&self, p: Vec2) -> Option<usize> {
        let top = self.board.y + self.board_size();
        let inside = p.y >= top
            && p.y <= top + self.tray_h
            && p.x >= self.board.x
            && p.x < self.board.x + self.board_size();
        inside.then(|| (((p.x - self.board.x) / (self.board_size() / 3.0)) as usize).min(2))
    }

    /// Board cell (top-left of the piece) for a piece of `shape` whose center is at `center`.
    pub fn drop_cell(&self, center: Vec2, shape: Shape) -> Option<(usize, usize)> {
        let size = vec2(shape.width() as f32, shape.height() as f32) * self.cell;
        let tl = (center - size / 2.0 - self.board) / self.cell;
        let (col, row) = (tl.x.round(), tl.y.round());
        (row >= 0.0 && col >= 0.0).then_some((row as usize, col as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_cell_snaps_and_rejects_negatives() {
        let l = Layout::new(800.0, 1000.0);
        // center of the single piece exactly on cell (2,3)
        let c = l.cell_pos(2, 3) + vec2(l.cell, l.cell) / 2.0;
        assert_eq!(l.drop_cell(c, Shape::SINGLE), Some((2, 3)));
        assert_eq!(
            l.drop_cell(l.board - vec2(l.cell, 0.0), Shape::SINGLE),
            None
        );
    }

    #[test]
    fn pick_slot_maps_thirds() {
        let l = Layout::new(800.0, 1000.0);
        let y = l.board.y + l.board_size() + 5.0;
        assert_eq!(l.pick_slot(vec2(l.board.x + 1.0, y)), Some(0));
        assert_eq!(
            l.pick_slot(vec2(l.board.x + l.board_size() - 1.0, y)),
            Some(2)
        );
        assert_eq!(l.pick_slot(vec2(l.board.x + 1.0, l.board.y)), None);
    }
}
