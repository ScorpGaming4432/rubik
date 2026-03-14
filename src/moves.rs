//! Move representation and parsing for Rubik's cube.
//!
//! Moves are encoded as a single byte with bitmasking:
//! - Top 2 bits: rotation type (0=CW, 1=CCW, 2=180°)
//! - Lower 6 bits: face identifier (U=1, R=2, F=4, D=8, L=16, B=32)
//!
//! Example: U = 0b00_000001 (CW on U face), U' = 0b01_000001 (CCW on U face)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move(pub u8);

// --- Rotation bits (top 2 bits) ---
const ROT_CW: u8 = 0b00 << 6; // 0x00
const ROT_CCW: u8 = 0b01 << 6; // 0x40
const ROT_HT: u8 = 0b10 << 6; // 0x80

// --- Face bits (lower 6 bits) ---
const FACE_U: u8 = 0b000001; // Up
const FACE_R: u8 = 0b000010; // Right
const FACE_F: u8 = 0b000100; // Front
const FACE_D: u8 = 0b001000; // Down
const FACE_L: u8 = 0b010000; // Left
const FACE_B: u8 = 0b100000; // Back

// --- Public move constants ---
pub const U: Move = Move(ROT_CW | FACE_U);
pub const UP: Move = Move(ROT_CCW | FACE_U);
pub const U2: Move = Move(ROT_HT | FACE_U);

pub const R: Move = Move(ROT_CW | FACE_R);
pub const RP: Move = Move(ROT_CCW | FACE_R);
pub const R2: Move = Move(ROT_HT | FACE_R);

pub const F: Move = Move(ROT_CW | FACE_F);
pub const FP: Move = Move(ROT_CCW | FACE_F);
pub const F2: Move = Move(ROT_HT | FACE_F);

pub const D: Move = Move(ROT_CW | FACE_D);
pub const DP: Move = Move(ROT_CCW | FACE_D);
pub const D2: Move = Move(ROT_HT | FACE_D);

pub const L: Move = Move(ROT_CW | FACE_L);
pub const LP: Move = Move(ROT_CCW | FACE_L);
pub const L2: Move = Move(ROT_HT | FACE_L);

pub const B: Move = Move(ROT_CW | FACE_B);
pub const BP: Move = Move(ROT_CCW | FACE_B);
pub const B2: Move = Move(ROT_HT | FACE_B);

// --- Methods for decoding ---
impl Move {
    pub fn rotation(self) -> u8 {
        self.0 >> 6
    }

    pub fn face(self) -> u8 {
        self.0 & 0b0011_1111
    }

    pub fn inverse(self) -> Move {
        // Flip the rotation: CW<->CCW, HT stays
        let rot = self.rotation();
        let new_rot = if rot == 0 {
            1
        } else if rot == 1 {
            0
        } else {
            2
        };
        Move((new_rot << 6) | self.face())
    }
}

// --- Optional: string parser ---
pub fn parse_move(s: &str) -> Option<Move> {
    Some(match s {
        "U" => U,
        "U'" => UP,
        "U2" => U2,

        "R" => R,
        "R'" => RP,
        "R2" => R2,

        "F" => F,
        "F'" => FP,
        "F2" => F2,

        "D" => D,
        "D'" => DP,
        "D2" => D2,

        "L" => L,
        "L'" => LP,
        "L2" => L2,

        "B" => B,
        "B'" => BP,
        "B2" => B2,

        _ => return None,
    })
}

pub fn parse_scramble(s: &str) -> Option<Vec<Move>> {
    s.split_whitespace().map(parse_move).collect()
}
