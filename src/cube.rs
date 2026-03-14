// src/cube.rs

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
        let (c_changes, e_changes) = match mv {
            crate::moves::U => (
                vec![(0,1,1), (1,2,1), (2,3,1), (3,0,1)],
                vec![(0,3,0), (3,2,1), (2,1,0), (1,0,1)],
            ),
            crate::moves::UP => (
                vec![(0,3,2), (3,2,2), (2,1,2), (1,0,2)],
                vec![(0,1,1), (1,2,0), (2,3,1), (3,0,0)],
            ),
            crate::moves::U2 => (
                vec![(0,2,2), (2,0,2), (1,3,2), (3,1,2)],
                vec![(0,2,0), (2,0,0), (1,3,0), (3,1,0)],
            ),
            crate::moves::R => (
                vec![(1,2,1), (2,6,2), (6,5,1), (5,1,2)],
                vec![(1,6,0), (6,9,1), (9,5,0), (5,1,1)],
            ),
            crate::moves::RP => (
                vec![(1,5,2), (5,6,1), (6,2,2), (2,1,1)],
                vec![(1,5,1), (5,9,0), (9,6,1), (6,1,0)],
            ),
            crate::moves::R2 => (
                vec![(1,6,2), (6,1,2), (2,5,2), (5,2,2)],
                vec![(1,9,0), (9,1,0), (6,5,0), (5,6,0)],
            ),
            crate::moves::F => (
                vec![(0,3,1), (3,7,2), (7,4,1), (4,0,2)],
                vec![(2,7,0), (7,10,1), (10,4,0), (4,2,1)],
            ),
            crate::moves::FP => (
                vec![(0,4,2), (4,7,1), (7,3,2), (3,0,1)],
                vec![(2,4,1), (4,10,0), (10,7,1), (7,2,0)],
            ),
            crate::moves::F2 => (
                vec![(0,7,0), (7,0,0), (3,4,0), (4,3,0)],
                vec![(2,10,0), (10,2,0), (7,4,0), (4,7,0)],
            ),
            crate::moves::D => (
                vec![(4,7,1), (7,6,1), (6,5,1), (5,4,1)],
                vec![(4,10,0), (10,11,1), (11,8,0), (8,4,1)],
            ),
            crate::moves::DP => (
                vec![(4,5,2), (5,6,2), (6,7,2), (7,4,2)],
                vec![(4,8,1), (8,11,0), (11,10,1), (10,4,0)],
            ),
            crate::moves::D2 => (
                vec![(4,6,2), (6,4,2), (5,7,2), (7,5,2)],
                vec![(4,11,0), (11,4,0), (8,10,0), (10,8,0)],
            ),
            crate::moves::L => (
                vec![(0,4,2), (4,5,1), (5,1,2), (1,0,1)],
                vec![(0,4,1), (4,8,0), (8,3,1), (3,0,0)],
            ),
            crate::moves::LP => (
                vec![(0,1,1), (1,5,2), (5,4,1), (4,0,2)],
                vec![(0,3,1), (3,8,0), (8,4,1), (4,0,0)],
            ),
            crate::moves::L2 => (
                vec![(0,5,0), (5,0,0), (1,4,0), (4,1,0)],
                vec![(0,8,0), (8,0,0), (3,4,0), (4,3,0)],
            ),
            crate::moves::B => (
                vec![(2,1,1), (1,4,2), (4,6,1), (6,2,2)],
                vec![(3,1,1), (1,11,0), (11,9,1), (9,3,0)],
            ),
            crate::moves::BP => (
                vec![(2,6,2), (6,4,1), (4,1,2), (1,2,1)],
                vec![(3,9,1), (9,11,0), (11,1,1), (1,3,0)],
            ),
            crate::moves::B2 => (
                vec![(2,4,0), (4,2,0), (1,6,0), (6,1,0)],
                vec![(3,11,0), (11,3,0), (9,1,0), (1,9,0)],
            ),
            _ => (vec![], vec![]),
        };
        self.apply_changes(&c_changes, &e_changes);
    }

    fn apply_changes(&mut self, c_changes: &[(usize, usize, u8)], e_changes: &[(usize, usize, u8)]) {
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
