use macroquad::prelude::Color;

// Rust-inspired palette (orange and variants).
pub const BG: Color = Color::from_hex(0x0d0907);
pub const CELL_EMPTY: Color = Color::from_hex(0x1c130e);
pub const BOARD_BG: Color = Color::from_hex(0x140d09);
pub const ACCENT: Color = Color::from_hex(0xF74C00);
pub const TEXT: Color = Color::from_hex(0xFFF1E6);
pub const TEXT_DIM: Color = Color::from_hex(0xDEA584);
pub const GHOST_OK: Color = Color::from_hex(0xFFF1E6);

pub const PIECE_COLORS: [Color; 4] = [
    Color::from_hex(0xCE422B), // rust red-orange
    Color::from_hex(0xF74C00), // rust orange
    Color::from_hex(0xDEA584), // ferris sand
    Color::from_hex(0xFFB347), // amber
];

pub fn piece_color(idx: u8) -> Color {
    PIECE_COLORS[idx as usize % PIECE_COLORS.len()]
}
