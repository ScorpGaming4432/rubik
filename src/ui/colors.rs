//! Color mapping for cube faces based on position.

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