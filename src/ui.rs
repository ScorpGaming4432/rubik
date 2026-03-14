// use crate::gui::cube::*;
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use rand::prelude::*;
#[derive(Event, Default)]
pub struct ScrambleEvent;

#[derive(Event, Default)]
pub struct ResetEvent;

#[derive(Resource)]
pub struct CubeState(pub crate::cube::Cube);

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
            piece_size: 1.0,
            rotate_speed: 1.0,
            front_color: Color::srgb(0.0, 1.0, 0.0), // Green
            back_color: Color::srgb(0.0, 0.0, 1.0),  // Blue
            left_color: Color::srgb(1.0, 0.5, 0.0),  // Orange
            right_color: Color::srgb(1.0, 0.0, 0.0), // Red
            up_color: Color::srgb(1.0, 1.0, 1.0),    // White
            down_color: Color::srgb(1.0, 1.0, 0.0),  // Yellow
            camera_zoom_speed: 1.01,
        }
    }
}

pub fn game_ui(
    mut egui_context: EguiContexts,
    mut cube_settings: ResMut<CubeSettings>,
    mut scramble_event: EventWriter<ScrambleEvent>,
    mut reset_event: EventWriter<ResetEvent>,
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
					// 这里可以发送一个事件，触发求解逻辑
					// solve_event.send_default();
				}

                ui.end_row();
            });
    });
}

fn setup(mut commands: Commands) {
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
}


fn handle_scramble(
    mut events: EventReader<ScrambleEvent>,
    mut cube_state: ResMut<CubeState>,
) {
    for _ in events.read() {
        let mut rng = thread_rng();
        let moves = [
            crate::moves::U, crate::moves::UP, crate::moves::U2,
            crate::moves::R, crate::moves::RP, crate::moves::R2,
            crate::moves::F, crate::moves::FP, crate::moves::F2,
            crate::moves::D, crate::moves::DP, crate::moves::D2,
            crate::moves::L, crate::moves::LP, crate::moves::L2,
            crate::moves::B, crate::moves::BP, crate::moves::B2,
        ];
        for _ in 0..20 {
            let mv = moves[rng.gen_range(0..moves.len())];
            cube_state.0.apply_move(mv);
        }
    }
}

fn handle_reset(
    mut events: EventReader<ResetEvent>,
    mut cube_state: ResMut<CubeState>,
) {
    for _ in events.read() {
        cube_state.0 = crate::cube::Cube::solved();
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
        .add_systems(Startup, setup)
        .add_systems(Update, game_ui)
        .add_systems(Update, handle_scramble)
        .add_systems(Update, handle_reset)
        .run();
}
