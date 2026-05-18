use bevy::{DefaultPlugins, app::{App, Startup, Update}, asset::{AssetServer, Assets}, camera::Camera3d, diagnostic::FrameTimeDiagnosticsPlugin, ecs::{message::MessageReader, query::With, schedule::IntoScheduleConfigs, system::{Commands, Query, Res, ResMut, Single}}, image::Image, input::{ButtonInput, keyboard::KeyCode, mouse::MouseMotion}, light::PointLight, math::Vec3, mesh::{Mesh, Mesh3d}, pbr::{MeshMaterial3d, StandardMaterial}, time::Time, transform::components::Transform, utils::default, window::{MonitorSelection, Window, WindowMode}};

use crate::{camera::StrategyCameraController, map::{IsMap, Map, MapNotLoaded}};

pub mod pops;
pub mod province;
pub mod map;
pub mod text;
pub mod camera;

fn main() {
    App::new()
    .add_plugins((DefaultPlugins, FrameTimeDiagnosticsPlugin::default()))
    .init_resource::<StrategyCameraController>()
    .add_systems(Startup, setup)
    .add_systems(Update, (toggle_fullscreen, camera::input_handler, load_map, update, text::fps_update, text::position_update).chain())
    .run();
}

fn toggle_fullscreen(
    input: Res<ButtonInput<KeyCode>>, 
    mut window: Single<&mut Window>,
) {
    if input.just_pressed(KeyCode::F11) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
            _ => WindowMode::Windowed,
        };
    }
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let map = map::init_map_assets(&asset_server);

    commands.insert_resource(MapNotLoaded);
    commands.insert_resource(map);

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 25.0, 0.0)
            .looking_at(Vec3::new(0.0, 0.0, 0.0), Vec3::Y),
    ));

    commands.spawn((PointLight {
        intensity: 1_500_000.0,
        shadows_enabled: true,
        ..default()
    },
    Transform::from_xyz(0.0, 0.0, 0.0),));

    text::spawn_text(&mut commands, &asset_server);
}

fn update(mut commands: Commands,
    asset_server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    map: Res<Map>,) {
        
}

fn load_map(mut commands: Commands,
    asset_server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut map: ResMut<Map>,
    is_map_not_loaded: Option<Res<MapNotLoaded>>,
) {
    if !asset_server.is_loaded(map.provinces().id()) || !asset_server.is_loaded(map.heightmap().id()) || is_map_not_loaded.is_none() {
        return;
    }
    commands.remove_resource::<MapNotLoaded>();
    
    map::load_map(&mut map, &images).expect("Failed to load province index");

    let mut mesh = map::create_heightmap_terrain(&images.get(map.heightmap().id()).expect("Failed to get heightmap"), 120.0, 60.0, 0.8, 1024, 512); // 512 = max resolution
    mesh.duplicate_vertices();

    let mesh_handle = meshes.add(mesh);

    commands.spawn((
        Mesh3d(mesh_handle),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(map.provinces()),
            perceptual_roughness: 0.9,
            ..default()
        })),
        IsMap,
    ));
}