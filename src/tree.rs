//! Precomputed heuristic tree for IDA* search.
//!
//! The tree maps cube states to their minimum solve depth, used as an admissible heuristic
//! to prune the search space in the solver.

use crate::cube::Cube;
use crate::moves::*;
use bincode;
use std::collections::{HashMap, VecDeque};
use zstd;

pub type Tree = HashMap<Cube, u8>;

pub fn generate_tree(max_depth: usize) -> Tree {
    let mut tree: Tree = HashMap::new();
    let mut queue: VecDeque<(Cube, Option<Move>, Option<Move>)> = VecDeque::new();

    let solved = Cube::solved();
    tree.insert(solved, 0);
    queue.push_back((solved, None, None));

    let moves = [
        U, UP, U2, R, RP, R2, F, FP, F2, D, DP, D2, L, LP, L2, B, BP, B2,
    ];

    while let Some((current, last1, last2)) = queue.pop_front() {
        let depth = *tree.get(&current).unwrap();
        if depth as usize >= max_depth {
            continue;
        }

        for &mv in &moves {
            // Inverse pruning
            if let Some(l1) = last1 {
                if mv == l1.inverse() {
                    continue;
                }
            }
            // Redundancy pruning: no three moves on same face
            if let (Some(l1), Some(l2)) = (last1, last2) {
                if l1.face() == l2.face() && mv.face() == l1.face() {
                    continue;
                }
            }

            let mut next = current;
            next.apply_move(mv);
            if !tree.contains_key(&next) {
                tree.insert(next, depth + 1);
                if tree.len() % 10usize.pow(depth as u32) == 0 {
                    println!("Generated {} states, depth {}", tree.len(), depth + 1);
                }
                queue.push_back((next, Some(mv), last1));
            }
        }
    }

    tree
}

pub fn save_tree(tree: &Tree) {
    let data = bincode::serialize(tree).unwrap();
    let compressed = zstd::encode_all(&data[..], 0).unwrap();
    std::fs::write("cube_tree.bin.zst", compressed).unwrap();
}

pub fn load_tree() -> Option<Tree> {
    let compressed = std::fs::read("cube_tree.bin.zst").ok()?;
    let data = zstd::decode_all(&compressed[..]).ok()?;
    bincode::deserialize(&data).ok()
}
