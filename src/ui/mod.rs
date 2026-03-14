pub mod mesh;
pub mod colors;
pub mod events;

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use events::{ScrambleEvent, ResetEvent, SolveEvent, CubeState, SolverTree, CubeSettings};
use crate::constants::ui::CUBE_PIECE_SPACING;

#[derive(Component)]
pub struct CubeRoot;

pub fn game_ui(
    mut egui_context: EguiContexts,
    mut cube_settings: ResMut<CubeSettings>,
    mut scramble_event: EventWriter<ScrambleEvent>,
    mut reset_event: EventWriter<ResetEvent>,
    mut solve_event: EventWriter<SolveEvent>,
) {
    egui::Window::new("Game UI").show(egui_context.ctx_mut(), |ui| {
        egui::Grid::new("ui_grid")
            .num_columns(2)
            .spacing([10.0, 20.0])
            .striped(true)
            .show(ui, |ui| {
                ui.add(egui::Label::new("Rotate Speed"));
                ui.add(egui::Slider::new(
                    &mut cube_settings.rotate_speed,
                    0.1..=10.0,
                ));
                ui.end_row();


                if ui
                    .add_sized([100.0, 30.0], egui::Button::new("Scramble"))
                    .clicked()
                {
                    scramble_event.send_default();
                }

                if ui
                    .add_sized([100.0, 30.0], egui::Button::new("Reset"))
                    .clicked()
                {
                    reset_event.send_default();
                }

				if ui
					.add_sized([100.0, 30.0], egui::Button::new("Solve"))
					.clicked()
				{
					solve_event.send_default();
				}
                ui.end_row();
            });
    });
}

fn load_tree(mut commands: Commands) {
    if let Some(tree) = crate::tree::load_tree() {
        commands.insert_resource(SolverTree(tree));
    } else {
        eprintln!("Failed to load solver tree");
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(5.0, 5.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
        GlobalTransform::default(),
    ));

    // Light
    commands.spawn((
        PointLight {
            intensity: 1500.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
        GlobalTransform::default(),
    ));

    // Create a simple 3x3x3 cube assembly
    let cube_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        ..default()
    });

    let root = commands
        .spawn((
            CubeRoot,
            Transform::default(),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
        ))
        .id();

    let spacing = CUBE_PIECE_SPACING;
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                let cube_mesh = meshes.add(mesh::make_cube_mesh(x, y, z));
                commands.entity(root).with_children(|parent| {
                    parent.spawn((
                        Mesh3d(cube_mesh),
                        MeshMaterial3d(cube_mat.clone()),
                        Transform::from_xyz(
                            x as f32 * spacing,
                            y as f32 * spacing,
                            z as f32 * spacing,
                        ),
                        GlobalTransform::default(),
                    ));
                });
            }
        }
    }
}

pub fn run_gui() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(bevy_egui::EguiPlugin)
        .init_resource::<CubeSettings>()
        .init_resource::<CubeState>()
        .add_event::<ScrambleEvent>()
        .add_event::<ResetEvent>()
        .add_event::<SolveEvent>()
        .add_systems(Startup, load_tree)
        .add_systems(Startup, setup)
        .add_systems(Update, game_ui)
        .add_systems(Update, events::handle_scramble)
        .add_systems(Update, events::handle_reset)
        .add_systems(Update, events::handle_solve)
        .run();
}