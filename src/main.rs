use bevy::{DefaultPlugins, app::{App, Startup, Update}, asset::{AssetServer, Assets}, camera::Camera3d, diagnostic::FrameTimeDiagnosticsPlugin, ecs::{message::MessageReader, query::With, schedule::IntoScheduleConfigs, system::{Commands, Query, Res, ResMut}}, image::Image, input::{ButtonInput, keyboard::KeyCode, mouse::MouseMotion}, light::PointLight, math::Vec3, mesh::{Mesh, Mesh3d}, pbr::{MeshMaterial3d, StandardMaterial}, time::Time, transform::components::Transform, utils::default};

use crate::map::{IsMap, Map, MapNotLoaded};

pub mod pops;
pub mod province;
pub mod map;
pub mod text;

fn main() {
    App::new().add_plugins((DefaultPlugins, FrameTimeDiagnosticsPlugin::default())).add_systems(Startup, setup).add_systems(Update, (input_handler, load_map, update, text::fps_update, text::position_update).chain()).run();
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
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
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

fn input_handler(
    mut camera_query: Query<&mut Transform, With<Camera3d>>,
    input: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    time: Res<Time>,
) {
    let mut transform = camera_query.single_mut().unwrap();

    let speed = 25.0;           // reduced from 200 for better control
    let sensitivity = 0.002;

    // Keyboard movement
    if input.pressed(KeyCode::KeyW) {
        let direction = transform.forward();
        transform.translation += direction * speed * time.delta_secs();
    }
    if input.pressed(KeyCode::KeyS) {
        let direction = transform.back();
        transform.translation += direction * speed * time.delta_secs();
    }
    if input.pressed(KeyCode::KeyA) {
        let direction = transform.left();
        transform.translation += direction * speed * time.delta_secs();
    }
    if input.pressed(KeyCode::KeyD) {
        let direction = transform.right();
        transform.translation += direction * speed * time.delta_secs();
    }
    if input.pressed(KeyCode::Space) {
        let direction = transform.up();
        transform.translation += direction * speed * time.delta_secs();
    }
    if input.pressed(KeyCode::ShiftLeft) {
        let direction = transform.down();
        transform.translation += direction * speed * time.delta_secs();
    }

    // Rotation with Q/E
    if input.pressed(KeyCode::KeyE) {
        transform.rotate_local_z(-time.delta_secs() * sensitivity * 80.0);
    }
    if input.pressed(KeyCode::KeyQ) {
        transform.rotate_local_z(time.delta_secs() * sensitivity * 80.0);
    }

    // Mouse look (hold F to disable)
    if !input.pressed(KeyCode::KeyF) {
        for event in mouse_motion.read() {
            transform.rotate_local_x(-event.delta.y * sensitivity);
            transform.rotate_local_y(-event.delta.x * sensitivity);
        }
    }
}