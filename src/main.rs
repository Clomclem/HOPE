use std::{fs, path::PathBuf};

use bevy::{
    DefaultPlugins,
    app::{App, Startup, Update},
    asset::{AssetServer, Assets, io::file::FileAssetReader},
    camera::Camera3d,
    diagnostic::FrameTimeDiagnosticsPlugin,
    ecs::{
        message::MessageReader,
        query::With,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut, Single},
    },
    image::Image,
    input::{ButtonInput, keyboard::KeyCode, mouse::MouseMotion},
    light::PointLight,
    math::Vec3,
    mesh::{Mesh, Mesh3d},
    pbr::{MeshMaterial3d, StandardMaterial},
    time::Time,
    transform::components::Transform,
    utils::default,
    window::{MonitorSelection, Window, WindowMode},
};
use serde_json::Value;

use crate::{
    camera::StrategyCameraController, map::{IsMap, Map, MapNotLoaded}, material::update_province_owner, pops::{AgeCohort::MIDDLE_AGE, Class, Culture, Gender, MemberOf, Pop, Religion}, province::Province, registry::{Registry, create_registry, optional}, simulation::{daily_tick, monthly_tick, yearly_tick}, time::{DayTickMessage, GameClock, GameDate, MonthTickMessage, YearTickMessage, advance_game_time}
};

pub mod camera;
pub mod map;
pub mod pops;
pub mod province;
pub mod text;
pub mod registry;
pub mod time;
pub mod simulation;
pub mod material;
pub mod country;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, FrameTimeDiagnosticsPlugin::default()))
        .init_resource::<StrategyCameraController>()
        .init_resource::<GameDate>()
        .init_resource::<GameClock>()
        .add_systems(Startup, (setup, add_provinces).chain())
        .add_systems(
            Update,
            (
                toggle_fullscreen,
                camera::input_handler,

                load_map,

                advance_game_time,
                daily_tick,
                monthly_tick,
                yearly_tick,

                update_province_owner,

                text::fps_update,
                text::position_update,
            ),
        )
        .add_message::<DayTickMessage>()
        .add_message::<MonthTickMessage>()
        .add_message::<YearTickMessage>()
        .run();
}

fn toggle_fullscreen(input: Res<ButtonInput<KeyCode>>, mut window: Single<&mut Window>) {
    if input.just_pressed(KeyCode::F11) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
            _ => WindowMode::Windowed,
        };
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let map = map::init_map_assets(&asset_server);

    commands.insert_resource(MapNotLoaded);
    commands.insert_resource(map);

    let registry = create_registry();

    commands.insert_resource(registry);

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 25.0, 0.0).looking_at(Vec3::new(0.0, 0.0, 0.0), Vec3::Y),
    ));

    commands.spawn((
        PointLight {
            intensity: 1_500_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    text::spawn_text(&mut commands, &asset_server);
}

fn add_provinces(mut commands: Commands, mut registry: ResMut<Registry>) {
    let mut full_path: PathBuf = FileAssetReader::get_base_path();

    full_path.push("assets/map/data.json");

    let province_data_file = fs::read_to_string(full_path).expect("Failed to read map data.");

    let parsed: Value =
        serde_json::from_str(&province_data_file).expect("Failed to parse map data.");

    let provinces = parsed.get("provinces").expect("Failed to get provinces.");
    let mut index: usize = 0;
    while let Some(province) = provinces.get(index) {
        index += 1;
        let id = province.get("id").expect("Failed to get province id.")
            .as_u64().expect("Failed to get province id");
        let province_entity = commands.spawn((Province::new(
            id, 
            "Bomboclat".to_owned(),
            registry.rgo(optional(province.get("rgo"))),
            registry.terrain(optional(province.get("terrain")))
        ))).id();
        let pop_list = province.get("pops").expect("Failed to get pop list");
        let mut index_pops: usize = 0;
        while let Some(pop) = pop_list.get(index_pops) {
            index_pops+=1;
            let amount = pop.get("amount").expect("Failed to get pop amount.")
            .as_i64().expect("Failed to get pop amount");
            commands.spawn((Pop::new(
                amount as u64, 
                Gender::MALE, 
                registry.culture( optional(pop.get("culture"))), 
                registry.religion( optional(pop.get("religion"))), 
                registry.class( optional(pop.get("class"))), 
                MIDDLE_AGE
            ),
            MemberOf(province_entity)
        ));
        }
    }
}

fn load_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut map: ResMut<Map>,
    is_map_not_loaded: Option<Res<MapNotLoaded>>,
) {
    if !asset_server.is_loaded(map.provinces().id())
        || !asset_server.is_loaded(map.heightmap().id())
        || is_map_not_loaded.is_none()
    {
        return;
    }
    commands.remove_resource::<MapNotLoaded>();

    map::load_map(&mut map, &images).expect("Failed to load province index");

    let mut mesh = map::create_heightmap_terrain(
        &images
            .get(map.heightmap().id())
            .expect("Failed to get heightmap"),
        120.0,
        60.0,
        0.4,
        1024,
        512,
    ); // 512 = max resolution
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
