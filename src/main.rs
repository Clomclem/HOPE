use std::{fs, path::PathBuf};

use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Startup, Update},
    asset::{AssetServer, Assets, io::file::FileAssetReader},
    camera::Camera3d,
    diagnostic::FrameTimeDiagnosticsPlugin,
    ecs::{
        entity::Entity,
        query::With,
        schedule::IntoScheduleConfigs,
        system::{Commands, Local, Query, Res, ResMut, Single},
        world::World,
    },
    image::Image,
    input::{ButtonInput, keyboard::KeyCode},
    input_focus::InputFocus,
    light::PointLight,
    log::error,
    math::Vec3,
    mesh::{Mesh, Mesh3d},
    pbr::{MaterialPlugin, MeshMaterial3d},
    platform::collections::HashSet,
    render::{
        error_handler::{ErrorType, RenderError, RenderErrorHandler, RenderErrorPolicy},
        storage::ShaderBuffer,
    },
    time::Time,
    transform::components::Transform,
    utils::default,
    window::{Monitor, MonitorSelection, PrimaryMonitor, PrimaryWindow, Window, WindowPosition},
};
use serde_json::Value;

use crate::{
    camera::StrategyCameraController, country::{ControlledBy, Controls, Country}, map::{IsMap, Map, MapNotLoaded}, material::{PoliticalMaterial, update_province_owner}, pops::{AgeCohort::{ADULT, CHILDREN, OLD}, Family, Gender, MemberOf, Pop, Religion}, province::Province, registry::{Registry, create_registry, optional}, simulation::{grow_population, monthly_tick, yearly_tick}, time::{
        DayTickMessage, GameClock, GameDate, MonthTickMessage, YearTickMessage, advance_game_time,
    }, tooltips::{
        HoveredOverOceanMessage, HoveredOverProvinceMessage, check_currently_hovered_province,
        create_province_tooltip,
    }, ui::{create_ui, update_button},
};

pub mod camera;
pub mod country;
pub mod map;
pub mod material;
pub mod pops;
pub mod province;
pub mod registry;
pub mod simulation;
pub mod text;
pub mod time;
pub mod tooltips;
pub mod ui;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            FrameTimeDiagnosticsPlugin::default(),
            MaterialPlugin::<PoliticalMaterial>::default(),
        ))
        // Keep the app alive when the window is minimized. See `render_error_handler`.
        .insert_resource(RenderErrorHandler(render_error_handler))
        .init_resource::<StrategyCameraController>()
        .init_resource::<GameDate>()
        .init_resource::<GameClock>()
        .init_resource::<InputFocus>()
        .add_systems(
            Startup,
            (create_ui, setup, add_provinces, add_countries).chain(),
        )
        .add_systems(
            Update,
            (
                toggle_fullscreen,
                transfer_provinces,
                camera::input_handler,
                load_map,
                advance_game_time,
                grow_population,
                monthly_tick,
                yearly_tick,
                check_currently_hovered_province,
                update_province_owner,
                text::fps_update,
                text::position_update,
                text::date_update,
                update_button,
                create_province_tooltip,
            ),
        )
        .add_message::<DayTickMessage>()
        .add_message::<MonthTickMessage>()
        .add_message::<YearTickMessage>()
        .add_message::<HoveredOverProvinceMessage>()
        .add_message::<HoveredOverOceanMessage>()
        .run();
}

/// Decides how the renderer responds to a wgpu error, replacing Bevy's default
/// handler (which quits the app on *any* render error).
///
/// On the dx12 backend the swapchain can't be reconfigured while the window is
/// minimized: `Surface::configure` fails with a Validation error ("Invalid
/// surface" / "window is in use"). With the default handler this killed the app
/// every time the window was fully hidden. Instead we:
///
/// * pause rendering while the window is minimized (zero physical size), so the
///   render schedule stops re-attempting (and re-failing) the surface configure
///   — and resume automatically once the window is restored;
/// * treat every other error (device lost, out-of-memory, internal) as fatal,
///   exactly like the default handler.
fn render_error_handler(
    error: &RenderError,
    main_world: &mut World,
    _render_world: &mut World,
) -> RenderErrorPolicy {
    if matches!(error.ty, ErrorType::Validation) {
        let mut window_query = main_world.query_filtered::<&Window, With<PrimaryWindow>>();
        let minimized = window_query
            .iter(main_world)
            .next()
            .map(|window| {
                window.resolution.physical_width() == 0 || window.resolution.physical_height() == 0
            })
            .unwrap_or(false);

        if minimized {
            // Stop rendering: `renderer_is_ready` gates the render schedule on the
            // renderer not being in an error state, so this prevents the failing
            // surface configure from running again while the window stays hidden.
            return RenderErrorPolicy::StopRendering;
        }

        // The window is visible (e.g. just restored from minimize). Resume
        // rendering, which reconfigures the surface at its real size next frame.
        return RenderErrorPolicy::Ignore;
    }

    error!("Quitting the application due to {:?} RenderError", error.ty);
    main_world.write_message(AppExit::error());
    RenderErrorPolicy::StopRendering
}

/// Debug/test helper: press `T` to flip ownership of a fixed province block
/// (ids 5000..5599, AZURIA's region) between AZURIA and ORANJ. Repaints via the
/// `ControlledBy` relationship -> `Changed<Controls>` -> `update_province_owner`
/// path, so the block toggles blue <-> orange each press.
fn transfer_provinces(
    input: Res<ButtonInput<KeyCode>>,
    mut to_oranj: Local<bool>,
    mut commands: Commands,
    countries: Query<(Entity, &Country)>,
    provinces: Query<(Entity, &Province)>,
) {
    if !input.just_pressed(KeyCode::KeyT) {
        return;
    }

    let mut azuria = None;
    let mut oranj = None;
    for (entity, country) in &countries {
        match country.tag() {
            "AZURIA" => azuria = Some(entity),
            "ORANJ" => oranj = Some(entity),
            _ => {}
        }
    }
    let (Some(azuria), Some(oranj)) = (azuria, oranj) else {
        return;
    };

    // First press hands the block to ORANJ; the next gives it back, and so on.
    let target = if *to_oranj { azuria } else { oranj };
    *to_oranj = !*to_oranj;

    let mut count = 0;
    for (entity, province) in &provinces {
        if (5000u64..5600).contains(&province.id()) {
            commands.entity(entity).insert(ControlledBy(target));
            count += 1;
        }
    }
    println!(
        "Transferred {count} provinces to {}",
        if target == oranj { "ORANJ" } else { "AZURIA" }
    );
}

/// Windowed size restored when leaving fake fullscreen.
const WINDOWED_SIZE: (u32, u32) = (1280, 720);

fn toggle_fullscreen(
    input: Res<ButtonInput<KeyCode>>,
    mut window: Single<&mut Window>,
    monitor: Option<Single<&Monitor, With<PrimaryMonitor>>>,
) {
    if !input.just_pressed(KeyCode::F11) {
        return;
    }

    let entering_fullscreen = window.decorations;
    if entering_fullscreen {
        let Some(monitor) = monitor else {
            return; // No monitor info yet; leave the window as-is.
        };
        window.decorations = false;
        window.position = WindowPosition::At(monitor.physical_position);
        window
            .resolution
            .set_physical_resolution(monitor.physical_width, monitor.physical_height);
    } else {
        window.decorations = true;
        window.position = WindowPosition::Centered(MonitorSelection::Current);
        window
            .resolution
            .set_physical_resolution(WINDOWED_SIZE.0, WINDOWED_SIZE.1);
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
            contact_shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    text::spawn_text(&mut commands, &asset_server);
}

fn add_countries(mut commands: Commands, query: Query<(Entity, &Province)>) {
    let mut full_path: PathBuf = FileAssetReader::get_base_path();

    full_path.push("assets/map/data.json");

    let province_data_file = fs::read_to_string(full_path).expect("Failed to read map data.");

    let parsed: Value =
        serde_json::from_str(&province_data_file).expect("Failed to parse map data.");

    let countries = parsed.get("countries").expect("Failed to get countries.");

    let mut index: usize = 0;
    while let Some(country) = countries.get(index) {
        index += 1;
        let tag = country
            .get("tag")
            .expect("Failed to get country tag")
            .as_str()
            .expect("Country tag is not string");
        let color_value = country.get("color").expect("Failed to get country color");
        let province_list_value = country
            .get("provinces")
            .expect("Failed to get country provinces");
        let color: (u8, u8, u8, u8) = (
            color_value.get(0).unwrap().as_u64().unwrap() as u8,
            color_value.get(1).unwrap().as_u64().unwrap() as u8,
            color_value.get(2).unwrap().as_u64().unwrap() as u8,
            255u8,
        );
        let country_entity = commands
            .spawn((
                Country::new(tag.to_owned(), "Bob".to_owned(), color.into()),
                Transform::default(),
            ))
            .id();
        let mut provinces_list: Vec<u64> = Vec::new();
        let mut prov_index: usize = 0;
        while let Some(prov) = province_list_value.get(prov_index) {
            prov_index += 1;
            provinces_list.push(prov.as_u64().unwrap());
        }
        // Mark each listed province as controlled by this country. The renderer
        // reads the `Controls` relationship target, so this must use
        // `ControlledBy` (not the parent/child hierarchy).
        for prov in query {
            if provinces_list.contains(&prov.1.id()) {
                commands.entity(prov.0).insert(ControlledBy(country_entity));
            }
        }
    }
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
        let id = province
            .get("id")
            .expect("Failed to get province id.")
            .as_u64()
            .expect("Failed to get province id");
        let province_entity = commands
            .spawn(
                (Province::new(
                    id,
                    "Bomboclat".to_owned(),
                    registry.rgo(optional(province.get("rgo"))),
                    registry.terrain(optional(province.get("terrain"))),
                )),
            )
            .id();
        let pop_list = province.get("pops").expect("Failed to get pop list");
        let mut index_pops: usize = 0;
        while let Some(pop) = pop_list.get(index_pops) {
            index_pops += 1;
            let amount = pop
                .get("amount")
                .expect("Failed to get pop amount.")
                .as_i64()
                .expect("Failed to get pop amount") as f64;
            // Group this pop-type's cohorts (same culture/religion/class, differing
            // gender/age) under a Family entity, itself a member of the province.
            let family_entity = commands
                .spawn((Family, MemberOf(province_entity)))
                .id();
            commands.spawn((
                Pop::new(
                    (amount * 0.55 / 2.0) as u64,
                    Gender::MALE,
                    registry.culture(optional(pop.get("culture"))),
                    registry.religion(optional(pop.get("religion"))),
                    registry.class(optional(pop.get("class"))),
                    ADULT,
                    0.0,
                ),
                MemberOf(family_entity),
            ));
            commands.spawn((
                Pop::new(
                    (amount * 0.55 / 2.0) as u64,
                    Gender::FEMALE,
                    registry.culture(optional(pop.get("culture"))),
                    registry.religion(optional(pop.get("religion"))),
                    registry.class(optional(pop.get("class"))),
                    ADULT,
                    6.0,
                ),
                MemberOf(family_entity),
            ));
            commands.spawn((
                Pop::new(
                    (amount * 0.41 / 2.0) as u64,
                    Gender::MALE,
                    registry.culture(optional(pop.get("culture"))),
                    registry.religion(optional(pop.get("religion"))),
                    registry.class(optional(pop.get("class"))),
                    CHILDREN,
                    0.0,
                ),
                MemberOf(family_entity),
            ));
            commands.spawn((
                Pop::new(
                    (amount * 0.41 / 2.0) as u64,
                    Gender::FEMALE,
                    registry.culture(optional(pop.get("culture"))),
                    registry.religion(optional(pop.get("religion"))),
                    registry.class(optional(pop.get("class"))),
                    CHILDREN,
                    6.0,
                ),
                MemberOf(family_entity),
            ));
            commands.spawn((
                Pop::new(
                    (amount * 0.04 / 2.0) as u64,
                    Gender::MALE,
                    registry.culture(optional(pop.get("culture"))),
                    registry.religion(optional(pop.get("religion"))),
                    registry.class(optional(pop.get("class"))),
                    OLD,
                    0.0,
                ),
                MemberOf(family_entity),
            ));
            commands.spawn((
                Pop::new(
                    (amount * 0.04 / 2.0) as u64,
                    Gender::FEMALE,
                    registry.culture(optional(pop.get("culture"))),
                    registry.religion(optional(pop.get("religion"))),
                    registry.class(optional(pop.get("class"))),
                    OLD,
                    6.0,
                ),
                MemberOf(family_entity),
            ));
        }
    }
}

fn load_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<PoliticalMaterial>>,
    mut storage_buffers: ResMut<Assets<ShaderBuffer>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut map: ResMut<Map>,
    country_query: Query<(&Country, &Controls)>,
    prov_components: Query<&Province>,
    is_map_not_loaded: Option<Res<MapNotLoaded>>,
) {
    if !asset_server.is_loaded(map.provinces().id())
        || !asset_server.is_loaded(map.heightmap().id())
        || is_map_not_loaded.is_none()
    {
        return;
    }
    commands.remove_resource::<MapNotLoaded>();

    let id_image = map::load_map(&mut map, &images).expect("Failed to load province index");
    let province_id_map = images.add(id_image);

    // Palette buffers are indexed by province id, so size them to the highest id.
    let province_count = map.id_to_color().left_values().copied().max().unwrap_or(0) as usize + 1;
    // Fill the country palette up front so the material's bind group is built
    // from a populated buffer; it's then only re-uploaded by
    // `update_province_owner` when ownership changes. Base colours come straight
    // from the province colour map in the shader, so they need no buffer.
    let country_colors = storage_buffers.add(ShaderBuffer::from(material::build_country_colors(
        &country_query,
        &prov_components,
        province_count,
    )));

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
        MeshMaterial3d(materials.add(PoliticalMaterial::new(
            province_id_map,
            country_colors,
            map.provinces(),
            province_count,
        ))),
        IsMap,
    ));
}
