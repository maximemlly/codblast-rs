/// A piece footprint in one orientation. Bit `c` of `rows[r]` is the cell `(r, c)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    rows: [u8; Shape::MAX],
    width: u8,
    height: u8,
}

impl Shape {
    /// Largest width or height of any piece.
    const MAX: usize = 5;

    pub const SINGLE: Shape = Shape::new(&["#"]);
    pub const BAR3: Shape = Shape::new(&["###"]);
    pub const BAR4: Shape = Shape::new(&["####"]);
    pub const BAR5: Shape = Shape::new(&["#####"]);
    pub const SQUARE2: Shape = Shape::new(&["##", "##"]);
    pub const SQUARE3: Shape = Shape::new(&["###", "###", "###"]);
    pub const RECT: Shape = Shape::new(&["###", "###"]);
    pub const T: Shape = Shape::new(&["###", ".#."]);
    pub const L: Shape = Shape::new(&["#.", "#.", "##"]);
    pub const J: Shape = Shape::new(&[".#", ".#", "##"]);
    pub const STAIR_S: Shape = Shape::new(&["#.", "##", ".#"]);
    pub const STAIR_Z: Shape = Shape::new(&[".#", "##", "#."]);
    pub const CORNER: Shape = Shape::new(&["#.", "##"]);
    pub const BIG_CORNER: Shape = Shape::new(&["#..", "#..", "###"]);
    pub const DIAGONAL: Shape = Shape::new(&["#..", ".#.", "..#"]);

    /// One base orientation per piece; see [`Shape::orientations`] for the others.
    pub const ALL: [Shape; 15] = [
        Shape::SINGLE,
        Shape::BAR3,
        Shape::BAR4,
        Shape::BAR5,
        Shape::SQUARE2,
        Shape::SQUARE3,
        Shape::RECT,
        Shape::T,
        Shape::L,
        Shape::J,
        Shape::STAIR_S,
        Shape::STAIR_Z,
        Shape::CORNER,
        Shape::BIG_CORNER,
        Shape::DIAGONAL,
    ];

    /// Builds from rows of `#` (filled) and `.` (empty).
    const fn new(pattern: &[&str]) -> Self {
        let mut rows = [0; Shape::MAX];
        let mut r = 0;
        while r < pattern.len() {
            let line = pattern[r].as_bytes();
            let mut c = 0;
            while c < line.len() {
                if line[c] == b'#' {
                    rows[r] |= 1 << c;
                }
                c += 1;
            }
            r += 1;
        }
        Self {
            rows,
            width: pattern[0].len() as u8,
            height: pattern.len() as u8,
        }
    }

    /// Turned 90° clockwise.
    pub fn rotated(self) -> Self {
        let mut rows = [0; Shape::MAX];
        for (r, c) in self.cells() {
            rows[c] |= 1 << (self.height() - 1 - r);
        }
        Self {
            rows,
            width: self.height,
            height: self.width,
        }
    }

    /// The distinct rotations of this piece (1, 2 or 4).
    pub fn orientations(self) -> Vec<Shape> {
        let mut all = vec![self];
        let mut next = self.rotated();
        while next != self {
            all.push(next);
            next = next.rotated();
        }
        all
    }

    pub fn height(self) -> usize {
        self.height.into()
    }

    pub fn width(self) -> usize {
        self.width.into()
    }

    /// Occupied `(row, col)` offsets from the piece's top-left corner.
    pub fn cells(self) -> impl Iterator<Item = (usize, usize)> {
        (0..self.height()).flat_map(move |r| {
            (0..self.width())
                .filter(move |&c| self.rows[r] & (1 << c) != 0)
                .map(move |c| (r, c))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_and_cell_counts() {
        // (orientations, cells) in `ALL` order
        let expected = [
            (1, 1),
            (2, 3),
            (2, 4),
            (2, 5),
            (1, 4),
            (1, 9),
            (2, 6),
            (4, 4),
            (4, 4),
            (4, 4),
            (2, 4),
            (2, 4),
            (4, 3),
            (4, 5),
            (2, 3),
        ];
        let mut seen: Vec<Shape> = Vec::new();
        for (base, (turns, cells)) in Shape::ALL.into_iter().zip(expected) {
            let all = base.orientations();
            assert_eq!(all.len(), turns, "{base:?}");
            for s in all {
                assert_eq!(s.cells().count(), cells, "{s:?}");
                assert!(!seen.contains(&s), "duplicate {s:?}");
                seen.push(s);
            }
        }
        assert_eq!(seen.len(), 37);
    }

    #[test]
    fn rotation_is_clockwise() {
        assert_eq!(Shape::L.rotated(), Shape::new(&["###", "#.."]));
        assert_eq!(Shape::BAR3.rotated(), Shape::new(&["#", "#", "#"]));
    }
}
