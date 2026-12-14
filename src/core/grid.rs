use super::shape::Shape;

pub const SIZE: usize = 8;

/// 8x8 board. A cell holds the colour index of the piece that filled it.
#[derive(Clone, Debug, Default)]
pub struct Grid {
    cells: [[Option<u8>; SIZE]; SIZE],
}

impl Grid {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, row: usize, col: usize) -> Option<u8> {
        self.cells
            .get(row)
            .and_then(|r| r.get(col))
            .copied()
            .flatten()
    }

    /// `row`/`col` are the piece's top-left corner and may be out of range (-> false).
    pub fn can_place(&self, shape: Shape, row: usize, col: usize) -> bool {
        shape.cells().all(|(r, c)| {
            row + r < SIZE && col + c < SIZE && self.cells[row + r][col + c].is_none()
        })
    }

    /// Caller must have checked [`Grid::can_place`].
    pub fn place(&mut self, shape: Shape, row: usize, col: usize, color: u8) {
        for (r, c) in shape.cells() {
            self.cells[row + r][col + c] = Some(color);
        }
    }

    pub fn full_rows(&self) -> Vec<usize> {
        (0..SIZE)
            .filter(|&r| self.cells[r].iter().all(Option::is_some))
            .collect()
    }

    pub fn full_cols(&self) -> Vec<usize> {
        (0..SIZE)
            .filter(|&c| (0..SIZE).all(|r| self.cells[r][c].is_some()))
            .collect()
    }

    /// Empties the given lines (rows and columns at once, so crossings work).
    /// Returns the cleared cells `(row, col, color)` for particle effects.
    pub fn clear(&mut self, rows: &[usize], cols: &[usize]) -> Vec<(usize, usize, u8)> {
        let mut cleared = Vec::new();
        for (r, line) in self.cells.iter_mut().enumerate() {
            for (c, cell) in line.iter_mut().enumerate() {
                if let Some(color) = *cell
                    && (rows.contains(&r) || cols.contains(&c))
                {
                    cleared.push((r, c, color));
                    *cell = None;
                }
            }
        }
        cleared
    }

    pub fn can_fit_anywhere(&self, shape: Shape) -> bool {
        (0..SIZE).any(|r| (0..SIZE).any(|c| self.can_place(shape, r, c)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_and_collisions() {
        let mut g = Grid::new();
        assert!(g.can_place(Shape::Horizontal, 0, 5));
        assert!(!g.can_place(Shape::Horizontal, 0, 6)); // overflows right
        assert!(!g.can_place(Shape::Vertical, 6, 0)); // overflows bottom
        assert!(!g.can_place(Shape::Single, 8, 0));
        g.place(Shape::Single, 3, 3, 1);
        assert!(!g.can_place(Shape::Square, 2, 2)); // overlaps
        assert!(g.can_place(Shape::Square, 4, 4));
    }

    #[test]
    fn l_and_t_ignore_empty_matrix_cells() {
        let mut g = Grid::new();
        g.place(Shape::Single, 0, 1, 0); // sits in the empty corner of L
        assert!(g.can_place(Shape::L, 0, 0));
        assert!(!g.can_place(Shape::Horizontal, 0, 0));
        let mut g = Grid::new();
        g.place(Shape::Single, 1, 0, 0); // sits in the empty corner of T
        assert!(g.can_place(Shape::T, 0, 0));
    }

    #[test]
    fn rows_and_cols_clear_together() {
        let mut g = Grid::new();
        for i in 0..SIZE {
            g.place(Shape::Single, 2, i, 1); // row 2
            if i != 2 {
                g.place(Shape::Single, i, 5, 2); // col 5 (row 2 already filled at (2,5))
            }
        }
        assert_eq!((g.full_rows(), g.full_cols()), (vec![2], vec![5]));
        let cleared = g.clear(&[2], &[5]);
        assert_eq!(cleared.len(), 15); // 8 + 8 - 1 crossing
        assert!(g.full_rows().is_empty() && g.full_cols().is_empty());
        assert_eq!(g.get(0, 0), None);
    }

    #[test]
    fn fit_anywhere_on_full_board_is_false() {
        let mut g = Grid::new();
        for r in 0..SIZE {
            for c in 0..SIZE {
                g.place(Shape::Single, r, c, 0);
            }
        }
        assert!(!g.can_fit_anywhere(Shape::Single));
    }
}
