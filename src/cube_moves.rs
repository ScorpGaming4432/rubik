//! Move transformations for Rubik's cube.
//!
//! Each move is defined by how it permutes and orients the corner and edge pieces.
//! Corners: (from_index, to_index, orientation_add) - orientation mod 3
//! Edges: (from_index, to_index, orientation_add) - orientation mod 2

use crate::moves::Move;

/// Represents the transformation applied by a single move.
#[derive(Clone, Copy)]
pub struct MoveTransform {
    pub corners: [(usize, usize, u8); 4],
    pub edges: [(usize, usize, u8); 4],
}

/// Lookup table for move transformations.
/// Indexed by Move discriminant.
pub const MOVE_TRANSFORMS: &[MoveTransform] = &[
    // U
    MoveTransform {
        corners: [(0, 1, 1), (1, 2, 1), (2, 3, 1), (3, 0, 1)],
        edges: [(0, 3, 0), (3, 2, 1), (2, 1, 0), (1, 0, 1)],
    },
    // UP
    MoveTransform {
        corners: [(0, 3, 2), (3, 2, 2), (2, 1, 2), (1, 0, 2)],
        edges: [(0, 1, 1), (1, 2, 0), (2, 3, 1), (3, 0, 0)],
    },
    // U2
    MoveTransform {
        corners: [(0, 2, 2), (2, 0, 2), (1, 3, 2), (3, 1, 2)],
        edges: [(0, 2, 0), (2, 0, 0), (1, 3, 0), (3, 1, 0)],
    },
    // R
    MoveTransform {
        corners: [(1, 2, 1), (2, 6, 2), (6, 5, 1), (5, 1, 2)],
        edges: [(1, 6, 0), (6, 9, 1), (9, 5, 0), (5, 1, 1)],
    },
    // RP
    MoveTransform {
        corners: [(1, 5, 2), (5, 6, 1), (6, 2, 2), (2, 1, 1)],
        edges: [(1, 5, 1), (5, 9, 0), (9, 6, 1), (6, 1, 0)],
    },
    // R2
    MoveTransform {
        corners: [(1, 6, 2), (6, 1, 2), (2, 5, 2), (5, 2, 2)],
        edges: [(1, 9, 0), (9, 1, 0), (6, 5, 0), (5, 6, 0)],
    },
    // F
    MoveTransform {
        corners: [(0, 3, 1), (3, 7, 2), (7, 4, 1), (4, 0, 2)],
        edges: [(2, 7, 0), (7, 10, 1), (10, 4, 0), (4, 2, 1)],
    },
    // FP
    MoveTransform {
        corners: [(0, 4, 2), (4, 7, 1), (7, 3, 2), (3, 0, 1)],
        edges: [(2, 4, 1), (4, 10, 0), (10, 7, 1), (7, 2, 0)],
    },
    // F2
    MoveTransform {
        corners: [(0, 7, 0), (7, 0, 0), (3, 4, 0), (4, 3, 0)],
        edges: [(2, 10, 0), (10, 2, 0), (7, 4, 0), (4, 7, 0)],
    },
    // D
    MoveTransform {
        corners: [(4, 7, 1), (7, 6, 1), (6, 5, 1), (5, 4, 1)],
        edges: [(4, 10, 0), (10, 11, 1), (11, 8, 0), (8, 4, 1)],
    },
    // DP
    MoveTransform {
        corners: [(4, 5, 2), (5, 6, 2), (6, 7, 2), (7, 4, 2)],
        edges: [(4, 8, 1), (8, 11, 0), (11, 10, 1), (10, 4, 0)],
    },
    // D2
    MoveTransform {
        corners: [(4, 6, 2), (6, 4, 2), (5, 7, 2), (7, 5, 2)],
        edges: [(4, 11, 0), (11, 4, 0), (8, 10, 0), (10, 8, 0)],
    },
    // L
    MoveTransform {
        corners: [(0, 4, 2), (4, 5, 1), (5, 1, 2), (1, 0, 1)],
        edges: [(0, 4, 1), (4, 8, 0), (8, 3, 1), (3, 0, 0)],
    },
    // LP
    MoveTransform {
        corners: [(0, 1, 1), (1, 5, 2), (5, 4, 1), (4, 0, 2)],
        edges: [(0, 3, 1), (3, 8, 0), (8, 4, 1), (4, 0, 0)],
    },
    // L2
    MoveTransform {
        corners: [(0, 5, 0), (5, 0, 0), (1, 4, 0), (4, 1, 0)],
        edges: [(0, 8, 0), (8, 0, 0), (3, 4, 0), (4, 3, 0)],
    },
    // B
    MoveTransform {
        corners: [(2, 1, 1), (1, 4, 2), (4, 6, 1), (6, 2, 2)],
        edges: [(3, 1, 1), (1, 11, 0), (11, 9, 1), (9, 3, 0)],
    },
    // BP
    MoveTransform {
        corners: [(2, 6, 2), (6, 4, 1), (4, 1, 2), (1, 2, 1)],
        edges: [(3, 9, 1), (9, 11, 0), (11, 1, 1), (1, 3, 0)],
    },
    // B2
    MoveTransform {
        corners: [(2, 4, 0), (4, 2, 0), (1, 6, 0), (6, 1, 0)],
        edges: [(3, 11, 0), (11, 3, 0), (9, 1, 0), (1, 9, 0)],
    },
];

/// Get the transform for a given move.
pub fn get_move_transform(mv: Move) -> &'static MoveTransform {
    let face_idx = (mv.face() as usize).trailing_zeros() as usize;
    let rot_idx = mv.rotation() as usize;
    let index = face_idx * 3 + rot_idx;
    &MOVE_TRANSFORMS[index]
}
