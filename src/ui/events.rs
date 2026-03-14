use crate::constants::ui::{CAMERA_ZOOM_SPEED, CUBE_PIECE_SIZE, DEFAULT_ROTATE_SPEED};
use crate::tree::Tree;
use bevy::prelude::*;
use rand::prelude::*;

#[derive(Event, Default)]
pub struct ScrambleEvent;

#[derive(Event, Default)]
pub struct ResetEvent;

#[derive(Event, Default)]
pub struct SolveEvent;

#[derive(Resource)]
pub struct CubeState(pub crate::cube::Cube);

#[derive(Resource)]
pub struct SolverTree(pub Tree);

impl Default for CubeState {
    fn default() -> Self {
        Self(crate::cube::Cube::solved())
    }
}

#[allow(dead_code)]
#[derive(Debug, Resource)]
pub struct CubeSettings {
    pub piece_size: f32,
    pub rotate_speed: f32,
    pub front_color: Color,
    pub back_color: Color,
    pub left_color: Color,
    pub right_color: Color,
    pub up_color: Color,
    pub down_color: Color,
    pub camera_zoom_speed: f32,
}

impl Default for CubeSettings {
    fn default() -> Self {
        Self {
            piece_size: CUBE_PIECE_SIZE,
            rotate_speed: DEFAULT_ROTATE_SPEED,
            front_color: Color::srgb(0.0, 1.0, 0.0), // Green
            back_color: Color::srgb(0.0, 0.0, 1.0),  // Blue
            left_color: Color::srgb(1.0, 0.5, 0.0),  // Orange
            right_color: Color::srgb(1.0, 0.0, 0.0), // Red
            up_color: Color::srgb(1.0, 1.0, 1.0),    // White
            down_color: Color::srgb(1.0, 1.0, 0.0),  // Yellow
            camera_zoom_speed: CAMERA_ZOOM_SPEED,
        }
    }
}

pub fn handle_scramble(
    mut events: EventReader<ScrambleEvent>,
    mut cube_state: ResMut<CubeState>,
    mut query: Query<&mut Transform, With<crate::ui::CubeRoot>>,
) {
    for _ in events.read() {
        let mut rng = thread_rng();
        let moves: [crate::moves::Move; 18] = [
            crate::moves::U,
            crate::moves::UP,
            crate::moves::U2,
            crate::moves::R,
            crate::moves::RP,
            crate::moves::R2,
            crate::moves::F,
            crate::moves::FP,
            crate::moves::F2,
            crate::moves::D,
            crate::moves::DP,
            crate::moves::D2,
            crate::moves::L,
            crate::moves::LP,
            crate::moves::L2,
            crate::moves::B,
            crate::moves::BP,
            crate::moves::B2,
        ];
        for _ in 0..20 {
            let mv = moves[rng.gen_range(0..moves.len())];
            cube_state.0.apply_move(mv);
        }

        if let Ok(mut transform) = query.get_single_mut() {
            // Rotate the whole cube randomly so you can see something change.
            transform.rotation = Quat::from_rotation_y(rng.gen_range(0.0..std::f32::consts::TAU))
                * Quat::from_rotation_x(rng.gen_range(0.0..std::f32::consts::TAU));
        }
    }
}

pub fn handle_reset(
    mut events: EventReader<ResetEvent>,
    mut cube_state: ResMut<CubeState>,
    mut query: Query<&mut Transform, With<crate::ui::CubeRoot>>,
) {
    for _ in events.read() {
        cube_state.0 = crate::cube::Cube::solved();
        if let Ok(mut transform) = query.get_single_mut() {
            transform.rotation = Quat::IDENTITY;
        }
    }
}

pub fn handle_solve(
    mut events: EventReader<SolveEvent>,
    mut cube_state: ResMut<CubeState>,
    tree: Res<SolverTree>,
) {
    for _ in events.read() {
        if let Some(solution) = crate::solver::solve_cube_from_state(cube_state.0, &tree.0) {
            for &mv in &solution {
                cube_state.0.apply_move(mv);
            }
        }
    }
}
