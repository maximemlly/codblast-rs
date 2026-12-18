use super::{grid::Grid, rng::Rng, shape::Shape};

pub const TRAY: usize = 3;
pub const COLORS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub shape: Shape,
    pub color: u8,
}

/// What happened when a piece was placed (the UI uses it for effects).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub rows: Vec<usize>,
    pub cols: Vec<usize>,
    pub points: u32,
    /// Cleared cells `(row, col, color)` for particles.
    pub cleared: Vec<(usize, usize, u8)>,
}

#[derive(Clone, Debug)]
pub struct GameState {
    pub grid: Grid,
    pub tray: [Option<Piece>; TRAY],
    pub score: u32,
    pub streak: u32,
    pub game_over: bool,
    rng: Rng,
}

/// Points for `lines` cleared at once: 80 each, +50 per extra line.
pub fn line_points(lines: u32) -> u32 {
    match lines {
        0 => 0,
        n => 80 * n + 50 * (n - 1),
    }
}

impl GameState {
    pub fn new(seed: u64) -> Self {
        let mut s = Self {
            grid: Grid::new(),
            tray: [None; TRAY],
            score: 0,
            streak: 0,
            game_over: false,
            rng: Rng::new(seed),
        };
        s.refill();
        s
    }

    fn refill(&mut self) {
        for i in 0..TRAY {
            if self.tray[i].is_none() {
                // Piece first, then orientation: 4-way pieces are no more frequent.
                let turns = Shape::ALL[self.rng.below(Shape::ALL.len())].orientations();
                let shape = turns[self.rng.below(turns.len())];
                let color = self.rng.below(COLORS) as u8;
                self.tray[i] = Some(Piece { shape, color });
            }
        }
        // Never deal a hand where nothing fits: swap one piece for one that does.
        if !self
            .tray
            .iter()
            .flatten()
            .any(|p| self.grid.can_fit_anywhere(p.shape))
        {
            let fits: Vec<Shape> = Shape::ALL
                .iter()
                .flat_map(|s| s.orientations())
                .filter(|&s| self.grid.can_fit_anywhere(s))
                .collect();
            if !fits.is_empty() {
                let slot = self.rng.below(TRAY);
                let shape = fits[self.rng.below(fits.len())];
                if let Some(p) = &mut self.tray[slot] {
                    p.shape = shape;
                }
            }
        }
    }

    pub fn can_place(&self, slot: usize, row: usize, col: usize) -> bool {
        !self.game_over
            && self
                .tray
                .get(slot)
                .copied()
                .flatten()
                .is_some_and(|p| self.grid.can_place(p.shape, row, col))
    }

    /// Places tray piece `slot` with its top-left at `(row, col)`. `None` if illegal.
    pub fn place(&mut self, slot: usize, row: usize, col: usize) -> Option<Outcome> {
        if !self.can_place(slot, row, col) {
            return None;
        }
        let piece = self.tray[slot].take()?;
        self.grid.place(piece.shape, row, col, piece.color);

        let rows = self.grid.full_rows();
        let cols = self.grid.full_cols();
        let lines = (rows.len() + cols.len()) as u32;
        let cleared = self.grid.clear(&rows, &cols);

        let mut points = line_points(lines);
        if lines > 0 {
            self.streak += 1;
            if self.streak > 1 {
                points *= self.streak;
            }
        } else {
            self.streak = 0;
        }
        self.score += points;

        if self.tray.iter().all(Option::is_none) {
            self.refill();
        }
        self.game_over = !self
            .tray
            .iter()
            .flatten()
            .any(|p| self.grid.can_fit_anywhere(p.shape));

        Some(Outcome {
            rows,
            cols,
            points,
            cleared,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::SIZE;

    #[test]
    fn line_points_table() {
        assert_eq!([0, 1, 2, 3].map(line_points), [0, 80, 210, 340]);
    }

    #[test]
    fn new_game_has_full_tray() {
        let g = GameState::new(42);
        assert!(g.tray.iter().all(Option::is_some) && g.score == 0 && !g.game_over);
    }

    #[test]
    fn new_hand_always_has_a_placeable_piece() {
        for seed in 1..300 {
            let mut g = GameState::new(seed);
            for r in 0..SIZE {
                for c in 0..SIZE {
                    if (r, c) != (3, 3) {
                        g.grid.place(Shape::SINGLE, r, c, 0);
                    }
                }
            }
            g.tray = [None; TRAY];
            g.refill();
            assert!(
                g.tray
                    .iter()
                    .flatten()
                    .any(|p| g.grid.can_fit_anywhere(p.shape)),
                "seed {seed}"
            );
        }
    }

    #[test]
    fn every_orientation_can_be_drawn() {
        let mut seen: Vec<Shape> = Vec::new();
        for seed in 1..2000 {
            for p in GameState::new(seed).tray.into_iter().flatten() {
                if !seen.contains(&p.shape) {
                    seen.push(p.shape);
                }
            }
        }
        assert_eq!(seen.len(), 37);
    }

    /// Fills row 0 except col 0..shape width, then drops a Horizontal to complete it.
    fn almost_full_row(g: &mut GameState) {
        for c in 3..SIZE {
            g.grid.place(Shape::SINGLE, 0, c, 0);
        }
        g.tray = [Some(Piece {
            shape: Shape::BAR3,
            color: 1,
        }); TRAY];
    }

    #[test]
    fn clearing_scores_and_streak_multiplies() {
        let mut g = GameState::new(1);
        almost_full_row(&mut g);
        let o = g.place(0, 0, 0).unwrap();
        assert_eq!(
            (o.rows.clone(), o.points, g.score, g.streak),
            (vec![0], 80, 80, 1)
        );
        assert_eq!(o.cleared.len(), SIZE);
        assert_eq!(g.grid.get(0, 0), None);

        // second consecutive clear: 80 * streak(2)
        almost_full_row(&mut g);
        g.tray[1] = Some(Piece {
            shape: Shape::BAR3,
            color: 1,
        });
        let o = g.place(1, 0, 0).unwrap();
        assert_eq!((o.points, g.streak, g.score), (160, 2, 240));
    }

    #[test]
    fn no_clear_resets_streak() {
        let mut g = GameState::new(1);
        g.streak = 3;
        g.tray = [Some(Piece {
            shape: Shape::SINGLE,
            color: 0,
        }); TRAY];
        g.place(0, 4, 4).unwrap();
        assert_eq!((g.streak, g.score), (0, 0));
    }

    #[test]
    fn tray_refills_only_when_empty() {
        let mut g = GameState::new(7);
        g.tray = [Some(Piece {
            shape: Shape::SINGLE,
            color: 0,
        }); TRAY];
        g.place(0, 0, 0).unwrap();
        g.place(1, 0, 1).unwrap();
        assert!(g.tray[0].is_none() && g.tray[1].is_none() && g.tray[2].is_some());
        g.place(2, 0, 2).unwrap();
        assert!(g.tray.iter().all(Option::is_some));
    }

    #[test]
    fn illegal_placement_is_rejected() {
        let mut g = GameState::new(7);
        g.tray = [
            Some(Piece {
                shape: Shape::SQUARE2,
                color: 0,
            }),
            None,
            None,
        ];
        assert!(g.place(0, 7, 7).is_none());
        assert!(g.place(1, 0, 0).is_none()); // empty slot
        assert!(g.place(9, 0, 0).is_none()); // no such slot
        assert!(g.tray[0].is_some());
    }

    #[test]
    fn game_over_when_nothing_fits() {
        let mut g = GameState::new(1);
        // checkerboard: no 2-cell piece fits, leave a single hole for the last single
        for r in 0..SIZE {
            for c in 0..SIZE {
                if (r + c) % 2 == 0 && !(r == 7 && c == 7) {
                    g.grid.place(Shape::SINGLE, r, c, 0);
                }
            }
        }
        g.tray = [
            Some(Piece {
                shape: Shape::SINGLE,
                color: 0,
            }),
            Some(Piece {
                shape: Shape::BAR3,
                color: 0,
            }),
            None,
        ];
        // (7,7) is even-parity and free; placing the single there leaves only Horizontal, which can't fit
        let _ = g.place(0, 7, 7).unwrap();
        assert!(g.game_over);
        assert!(g.place(1, 0, 1).is_none()); // frozen after game over
    }
}
