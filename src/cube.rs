// src/cube.rs

//! Rubik's cube state representation.
//!
//! The cube state consists of:
//! - 8 corner pieces with position [0-7] and orientation [0-2]
//! - 12 edge pieces with position [0-11] and orientation [0-1]
//!
//! Standard corner numbering: UFL(0), URF(1), UBR(2), ULB(3), DFL(4), DRF(5), DBR(6), DLB(7)
//! Standard edge numbering: UF(0), UR(1), UB(2), UL(3), DF(4), DR(5), DB(6), DL(7), FR(8), FL(9), BR(10), BL(11)

use crate::cube_moves::get_move_transform;
use crate::moves::Move;
use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Pod, Zeroable)]
pub struct Cube {
    pub c_pos: [u8; 8],
    pub c_orient: [u8; 8],
    pub e_pos: [u8; 12],
    pub e_orient: [u8; 12],
}

impl Cube {
    pub fn solved() -> Self {
        Cube {
            c_pos: [0, 1, 2, 3, 4, 5, 6, 7],
            c_orient: [0; 8],
            e_pos: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            e_orient: [0; 12],
        }
    }

    pub fn apply_move(&mut self, mv: Move) {
        let transform = get_move_transform(mv);
        self.apply_changes(&transform.corners, &transform.edges);
    }

    fn apply_changes(
        &mut self,
        c_changes: &[(usize, usize, u8)],
        e_changes: &[(usize, usize, u8)],
    ) {
        let mut new_c_pos = self.c_pos;
        let mut new_c_orient = self.c_orient;
        for &(from, to, add) in c_changes {
            new_c_pos[to] = self.c_pos[from];
            new_c_orient[to] = (self.c_orient[from] + add) % 3;
        }
        self.c_pos = new_c_pos;
        self.c_orient = new_c_orient;

        let mut new_e_pos = self.e_pos;
        let mut new_e_orient = self.e_orient;
        for &(from, to, add) in e_changes {
            new_e_pos[to] = self.e_pos[from];
            new_e_orient[to] = (self.e_orient[from] + add) % 2;
        }
        self.e_pos = new_e_pos;
        self.e_orient = new_e_orient;
    }
}
