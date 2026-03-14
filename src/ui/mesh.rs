use crate::ui::colors;
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

pub fn make_cube_mesh(x: i32, y: i32, z: i32) -> Mesh {
    let half = 0.45; // Slightly smaller than 0.5 to avoid overlap

    let positions: Vec<[f32; 3]> = vec![
        // +X
        [half, -half, -half],
        [half, half, -half],
        [half, half, half],
        [half, -half, half],
        // -X
        [-half, -half, half],
        [-half, half, half],
        [-half, half, -half],
        [-half, -half, -half],
        // +Y
        [-half, half, -half],
        [-half, half, half],
        [half, half, half],
        [half, half, -half],
        // -Y
        [-half, -half, half],
        [-half, -half, -half],
        [half, -half, -half],
        [half, -half, half],
        // +Z
        [-half, -half, half],
        [half, -half, half],
        [half, half, half],
        [-half, half, half],
        // -Z
        [half, -half, -half],
        [-half, -half, -half],
        [-half, half, -half],
        [half, half, -half],
    ];

    let normals: Vec<[f32; 3]> = vec![
        // +X
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        // -X
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        // +Y
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        // -Y
        [0.0, -1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, -1.0, 0.0],
        // +Z
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        // -Z
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
    ];

    let uvs: Vec<[f32; 2]> = vec![
        // +X
        [0.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
        // -X
        [0.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
        // +Y
        [0.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
        // -Y
        [0.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
        // +Z
        [0.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
        // -Z
        [0.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
    ];

    let colors = vec![[0.5, 0.5, 0.5, 1.0]; 24]; // Gray

    let indices: Vec<u32> = vec![
        0, 1, 2, 0, 2, 3, // +X
        4, 5, 6, 4, 6, 7, // -X
        8, 9, 10, 8, 10, 11, // +Y
        12, 13, 14, 12, 14, 15, // -Y
        16, 17, 18, 16, 18, 19, // +Z
        20, 21, 22, 20, 22, 23, // -Z
    ];

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
