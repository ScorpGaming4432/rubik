// src/solver.rs

use crate::cube::Cube;
use crate::moves::{
    parse_scramble, Move, B, B2, BP, D, D2, DP, F, F2, FP, L, L2, LP, R, R2, RP, U, U2, UP,
};
use crate::tree::Tree;
use std::collections::HashSet;

use crate::constants::solver::MAX_SEARCH_DEPTH;

pub fn solve_cube(scramble_str: &str, tree: &Tree) -> Option<Vec<Move>> {
    let scramble = parse_scramble(scramble_str)?;
    let mut scrambled = Cube::solved();
    for &mv in &scramble {
        scrambled.apply_move(mv);
    }

    solve_cube_from_state(scrambled, tree)
}

pub fn solve_cube_from_state(scrambled: Cube, tree: &Tree) -> Option<Vec<Move>> {
    ida_star(scrambled, tree)
}

fn ida_star(start: Cube, tree: &Tree) -> Option<Vec<Move>> {
    let solved = Cube::solved();
    if start == solved {
        return Some(vec![]);
    }

    for depth in 1..=MAX_SEARCH_DEPTH {
        // In IDA*, we reset the visited set for each depth level to allow
        // revisiting states at different depths while preventing cycles within a single search path.
        let mut visited = HashSet::new();
        if let Some(path) = dfs(&start, &solved, depth, &mut visited, tree, &mut vec![]) {
            return Some(path);
        }
    }
    None
}

fn dfs(
    current: &Cube,
    goal: &Cube,
    depth: usize,
    visited: &mut HashSet<Cube>,
    tree: &Tree,
    path: &mut Vec<Move>,
) -> Option<Vec<Move>> {
    if *current == *goal {
        return Some(path.clone());
    }
    if depth == 0 {
        return None;
    }

    // Heuristic: use tree depth if available, else assume max
    let h = tree.get(current).copied().unwrap_or(MAX_SEARCH_DEPTH as u8) as usize;
    if h > depth {
        return None; // Prune if heuristic exceeds remaining depth
    }

    visited.insert(*current);

    let moves = [
        U, UP, U2, R, RP, R2, F, FP, F2, D, DP, D2, L, LP, L2, B, BP, B2,
    ];

    for &mv in &moves {
        if !is_valid_next_move(mv, path) {
            continue;
        }

        let mut next = *current;
        next.apply_move(mv);
        if !visited.contains(&next) {
            path.push(mv);
            if let Some(result) = dfs(&next, goal, depth - 1, visited, tree, path) {
                return Some(result);
            }
            path.pop();
        }
    }

    visited.remove(current);
    None
}

/// Check if a move is valid as the next move in the path.
/// Pruning rules: avoid inverse of last move, avoid same face three times in a row.
fn is_valid_next_move(next_move: Move, path: &[Move]) -> bool {
    // Skip inverse of last move
    if let Some(&prev_move) = path.last() {
        if next_move == prev_move.inverse() {
            return false;
        }
    }

    // Skip same face three times in a row
    if path.len() >= 2 {
        let prev_move = path[path.len() - 1];
        let prev_prev_move = path[path.len() - 2];
        if prev_move.face() == prev_prev_move.face() && next_move.face() == prev_move.face() {
            return false;
        }
    }

    true
}
