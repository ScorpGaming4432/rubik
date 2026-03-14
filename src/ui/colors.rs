//! Color mapping for cube faces based on position.

use crate::cube::Cube;

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const YELLOW: [f32; 4] = [1.0, 1.0, 0.0, 1.0];
const ORANGE: [f32; 4] = [1.0, 0.5, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const GRAY: [f32; 4] = [0.5, 0.5, 0.5, 1.0];

/// Home colors for each corner cubie (3 colors each, in order: U/R/F faces)
const CORNER_COLORS: [[&[f32; 4]; 3]; 8] = [
    [&WHITE, &ORANGE, &GREEN],  // UFL(0): U, L, F
    [&WHITE, &RED, &GREEN],     // URF(1): U, R, F
    [&WHITE, &RED, &BLUE],      // UBR(2): U, R, B
    [&WHITE, &ORANGE, &BLUE],   // ULB(3): U, L, B
    [&YELLOW, &ORANGE, &GREEN], // DFL(4): D, L, F
    [&YELLOW, &RED, &GREEN],    // DRF(5): D, R, F
    [&YELLOW, &RED, &BLUE],     // DBR(6): D, R, B
    [&YELLOW, &ORANGE, &BLUE],  // DLB(7): D, L, B
];

/// Home colors for each edge cubie (2 colors each)
const EDGE_COLORS: [[&[f32; 4]; 2]; 12] = [
    [&WHITE, &GREEN],   // UF(0): U, F
    [&WHITE, &RED],     // UR(1): U, R
    [&WHITE, &BLUE],    // UB(2): U, B
    [&WHITE, &ORANGE],  // UL(3): U, L
    [&YELLOW, &GREEN],  // DF(4): D, F
    [&YELLOW, &RED],    // DR(5): D, R
    [&YELLOW, &BLUE],   // DB(6): D, B
    [&YELLOW, &ORANGE], // DL(7): D, L
    [&RED, &GREEN],     // FR(8): R, F
    [&ORANGE, &GREEN],  // FL(9): L, F
    [&RED, &BLUE],      // BR(10): R, B
    [&ORANGE, &BLUE],   // BL(11): L, B
];

/// Center colors (fixed)
const CENTER_COLORS: [&[f32; 4]; 6] = [&WHITE, &YELLOW, &RED, &ORANGE, &GREEN, &BLUE]; // U, D, R, L, F, B

/// Returns the vertex colors for a cube piece at position (x, y, z).
/// Colors are assigned based on the solved Rubik's cube state.
pub fn get_cube_colors(x: i32, y: i32, z: i32) -> Vec<[f32; 4]> {
    let mut colors: Vec<[f32; 4]> = vec![];
    for _ in 0..24 {
        colors.push([0.5, 0.5, 0.5, 1.0]); // Default gray
    }

    // Assign colors based on face positions
    // +X face (right, red if x == 1)
    if x == 1 {
        for i in 0..4 {
            colors[i] = [1.0, 0.0, 0.0, 1.0]; // Red
        }
    }
    // -X face (left, orange if x == -1)
    if x == -1 {
        for i in 4..8 {
            colors[i] = [1.0, 0.5, 0.0, 1.0]; // Orange
        }
    }
    // +Y face (up, white if y == 1)
    if y == 1 {
        for i in 8..12 {
            colors[i] = [1.0, 1.0, 1.0, 1.0]; // White
        }
    }
    // -Y face (down, yellow if y == -1)
    if y == -1 {
        for i in 12..16 {
            colors[i] = [1.0, 1.0, 0.0, 1.0]; // Yellow
        }
    }
    // +Z face (front, green if z == 1)
    if z == 1 {
        for i in 16..20 {
            colors[i] = [0.0, 1.0, 0.0, 1.0]; // Green
        }
    }
    // -Z face (back, blue if z == -1)
    if z == -1 {
        for i in 20..24 {
            colors[i] = [0.0, 0.0, 1.0, 1.0]; // Blue
        }
    }

    colors
}

/// Returns the vertex colors for a cube piece at position (x, y, z) based on the cube state.
pub fn get_cube_colors_from_state(x: i8, y: i8, z: i8, cube: &Cube) -> Vec<[f32; 4]> {
    let mut colors: Vec<[f32; 4]> = vec![GRAY; 24];

    let abs_x = x.abs() as usize;
    let abs_y = y.abs() as usize;
    let abs_z = z.abs() as usize;
    let sum = abs_x + abs_y + abs_z;

    if sum == 0 {
        // Center of cube, no colors
        return colors;
    }

    if sum == 1 {
        // Center piece on a face
        let color = match (x, y, z) {
            (1, 0, 0) => RED,
            (-1, 0, 0) => ORANGE,
            (0, 1, 0) => WHITE,
            (0, -1, 0) => YELLOW,
            (0, 0, 1) => GREEN,
            (0, 0, -1) => BLUE,
            _ => GRAY,
        };
        assign_face_colors(&mut colors, x, y, z, &[color]);
    } else if sum == 2 {
        // Edge piece
        let edge_idx = get_edge_index(x, y, z);
        let actual_edge = cube.e_pos[edge_idx] as usize;
        let orient = cube.e_orient[edge_idx] as usize;
        let home_colors = EDGE_COLORS[actual_edge];
        let ordered = if y != 0 {
            if z != 0 {
                [home_colors[0], home_colors[1]]
            } else {
                [home_colors[1], home_colors[0]]
            }
        } else {
            [home_colors[0], home_colors[1]]
        };
        let rotated_colors = rotate_edge_colors(&ordered, orient);
        assign_face_colors(&mut colors, x, y, z, &rotated_colors);
    } else if sum == 3 {
        // Corner piece
        let corner_idx = get_corner_index(x, y, z);
        let actual_corner = cube.c_pos[corner_idx] as usize;
        let orient = cube.c_orient[corner_idx] as usize;
        let home_colors = CORNER_COLORS[actual_corner];
        let ordered = [home_colors[1], home_colors[0], home_colors[2]];
        let rotated_colors = rotate_corner_colors(&ordered, orient);
        assign_face_colors(&mut colors, x, y, z, &rotated_colors);
    }

    colors
}

fn get_corner_index(x: i8, y: i8, z: i8) -> usize {
    match (x, y, z) {
        (-1, 1, 1) => 0,   // UFL
        (1, 1, 1) => 1,    // URF
        (1, 1, -1) => 2,   // UBR
        (-1, 1, -1) => 3,  // ULB
        (-1, -1, 1) => 4,  // DFL
        (1, -1, 1) => 5,   // DRF
        (1, -1, -1) => 6,  // DBR
        (-1, -1, -1) => 7, // DLB
        _ => panic!("Invalid corner position"),
    }
}

fn get_edge_index(x: i8, y: i8, z: i8) -> usize {
    match (x, y, z) {
        (0, 1, 1) => 0,    // UF
        (1, 1, 0) => 1,    // UR
        (0, 1, -1) => 2,   // UB
        (-1, 1, 0) => 3,   // UL
        (0, -1, 1) => 4,   // DF
        (1, -1, 0) => 5,   // DR
        (0, -1, -1) => 6,  // DB
        (-1, -1, 0) => 7,  // DL
        (1, 0, 1) => 8,    // FR
        (-1, 0, 1) => 9,   // FL
        (1, 0, -1) => 10,  // BR
        (-1, 0, -1) => 11, // BL
        _ => panic!("Invalid edge position"),
    }
}

fn rotate_edge_colors(colors: &[&[f32; 4]; 2], orient: usize) -> Vec<[f32; 4]> {
    if orient == 0 {
        vec![*colors[0], *colors[1]]
    } else {
        vec![*colors[1], *colors[0]]
    }
}

fn rotate_corner_colors(colors: &[&[f32; 4]; 3], orient: usize) -> Vec<[f32; 4]> {
    match orient {
        0 => vec![*colors[0], *colors[1], *colors[2]],
        1 => vec![*colors[2], *colors[0], *colors[1]],
        2 => vec![*colors[1], *colors[2], *colors[0]],
        _ => panic!("Invalid orientation"),
    }
}

fn assign_face_colors(colors: &mut Vec<[f32; 4]>, x: i8, y: i8, z: i8, face_colors: &[[f32; 4]]) {
    // Assign colors based on directions
    // face_colors[0] for first non-zero direction, etc.
    let mut idx = 0;
    if x != 0 {
        let range = if x > 0 { 0..4 } else { 4..8 };
        let color = face_colors[idx];
        for i in range {
            colors[i] = color;
        }
        idx += 1;
    }
    if y != 0 {
        let range = if y > 0 { 8..12 } else { 12..16 };
        let color = face_colors[idx];
        for i in range {
            colors[i] = color;
        }
        idx += 1;
    }
    if z != 0 {
        let range = if z > 0 { 16..20 } else { 20..24 };
        let color = face_colors[idx];
        for i in range {
            colors[i] = color;
        }
        idx += 1;
    }
}
