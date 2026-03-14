//! Rubik's Cube Solver
//!
//! A command-line tool for solving Rubik's cube using IDA* search with precomputed heuristics.
//!
//! Usage:
//! - `cargo run -- solve "R U R' U'"` - Solve a scramble
//! - `cargo run -- solve-state '{"c_pos":[...],...}'` - Solve from JSON state
//! - `cargo run -- gui` - Launch 3D GUI
//! - `cargo run -- 6` - Generate heuristic tree to depth 6

mod constants;
mod cube;
mod cube_moves;
mod moves;
mod solver;
mod tree;
mod ui;

use crate::cube::Cube;
use tree::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // if args.iter().any(|a| a == "--gpu-test") {
    //     gpu::run_gpu_test();
    //     return;
    // }

    if args.len() > 2 && args[1] == "solve" {
        let scramble = &args[2];
        let tree = load_tree().unwrap_or_else(|| {
            println!("No tree found, generating with default depth 4...");
            let t = generate_tree(4);
            save_tree(&t);
            t
        });
        match solver::solve_cube(scramble, &tree) {
            Some(solution) => {
                println!(
                    "Solution: {}",
                    solution
                        .iter()
                        .map(|m| format!("{:?}", m))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
            None => {
                println!("No solution found within depth limit.");
            }
        }
        return;
    }

    if args.len() > 2 && args[1] == "solve-state" {
        let state_json = &args[2];
        let scrambled: Cube = match serde_json::from_str(state_json) {
            Ok(cube) => cube,
            Err(e) => {
                eprintln!("Failed to parse cube state JSON: {}", e);
                return;
            }
        };
        let tree = load_tree().unwrap_or_else(|| {
            println!("No tree found, generating with default depth 4...");
            let t = generate_tree(4);
            save_tree(&t);
            t
        });
        match solver::solve_cube_from_state(scrambled, &tree) {
            Some(solution) => {
                println!(
                    "Solution: {}",
                    solution
                        .iter()
                        .map(|m| format!("{:?}", m))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
            None => {
                println!("No solution found within depth limit.");
            }
        }
        return;
    }

    if args.len() == 2 && args[1] == "gui" {
        ui::run_gui();
        return;
    }

    let max_depth: usize = args.iter().nth(1).and_then(|s| s.parse().ok()).unwrap_or(4);

    let tree = load_tree().unwrap_or_else(|| {
        println!("Generating tree with max depth {}...", max_depth);
        let t = generate_tree(max_depth);
        println!("Saving tree...");
        save_tree(&t);
        t
    });

    println!("Tree has {} states", tree.len());
}
