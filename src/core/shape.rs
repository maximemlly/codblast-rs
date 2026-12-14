/// The six pieces of the original game. No rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Horizontal,
    Vertical,
    Single,
    Square,
    T,
    L,
}

impl Shape {
    pub const ALL: [Shape; 6] = [
        Shape::Horizontal,
        Shape::Vertical,
        Shape::Single,
        Shape::Square,
        Shape::T,
        Shape::L,
    ];

    /// Occupancy matrix, `matrix()[row][col]`.
    pub fn matrix(self) -> &'static [&'static [bool]] {
        const X: bool = true;
        const O: bool = false;
        match self {
            Shape::Horizontal => &[&[X, X, X]],
            Shape::Vertical => &[&[X], &[X], &[X]],
            Shape::Single => &[&[X]],
            Shape::Square => &[&[X, X], &[X, X]],
            Shape::T => &[&[X, X, X], &[O, X, O]],
            Shape::L => &[&[X, O], &[X, O], &[X, X]],
        }
    }

    pub fn height(self) -> usize {
        self.matrix().len()
    }

    pub fn width(self) -> usize {
        self.matrix()[0].len()
    }

    /// Occupied `(row, col)` offsets from the piece's top-left corner.
    pub fn cells(self) -> impl Iterator<Item = (usize, usize)> {
        self.matrix().iter().enumerate().flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, on)| **on)
                .map(move |(c, _)| (r, c))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimensions_and_cell_counts() {
        let expected = [
            (1, 3, 3),
            (3, 1, 3),
            (1, 1, 1),
            (2, 2, 4),
            (2, 3, 4),
            (3, 2, 4),
        ];
        for (s, (h, w, n)) in Shape::ALL.iter().zip(expected) {
            assert_eq!(
                (s.height(), s.width(), s.cells().count()),
                (h, w, n),
                "{s:?}"
            );
        }
    }
}
