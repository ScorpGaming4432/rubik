//! Global constants for the Rubik's cube solver.

// pub mod cube {
//     pub const NUM_CORNERS: usize = 8;
//     pub const NUM_EDGES: usize = 12;
//     pub const CORNER_ORIENTATIONS: u8 = 3;
//     pub const EDGE_ORIENTATIONS: u8 = 2;
// }

pub mod solver {
    pub const MAX_SEARCH_DEPTH: usize = 20;
}

pub mod ui {
    pub const CUBE_PIECE_SIZE: f32 = 1.0;
    pub const CUBE_PIECE_SPACING: f32 = 1.05;
    pub const DEFAULT_ROTATE_SPEED: f32 = 1.0;
    pub const CAMERA_ZOOM_SPEED: f32 = 1.01;
}
