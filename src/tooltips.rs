use bevy::{
    asset::RenderAssetUsages, color::palettes::css::BLACK, platform::collections::HashMap, prelude::*, ui::PositionType::Absolute, window::PrimaryWindow,
};

use crate::{
    map::{self, Map}, material::PoliticalMaterial, pops::{Family, Members, Pop}, province::{Province, ProvinceId},
};

// Checks if the mouse is over a province, and sends a message if so.
pub fn check_currently_hovered_province(
    windows: Single<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut raycast: MeshRayCast,
    // Queries to grab the material of the entity we hit
    material_handles: Query<&MeshMaterial3d<PoliticalMaterial>>,
    materials: Res<Assets<PoliticalMaterial>>,
    images: Res<Assets<Image>>,
    province_query: Query<(Entity, &Province)>,
    mut province_hovered_writer: MessageWriter<HoveredOverProvinceMessage>,
    mut ocean_hovered_writer: MessageWriter<HoveredOverOceanMessage>,
    map: Res<Map>,
) {
    let window = windows.into_inner();
    let Some(cursor_position) = window.cursor_position() else {
        return;
    };
    let (camera, camera_transform) = camera_q.single().unwrap();

    // 1. Generate the ray
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) else {
        return;
    };

    // 2. Cast the ray
    let hits = raycast.cast_ray(ray, &MeshRayCastSettings::default());

    if let Some((entity, hit)) = hits.first() {
        // 3. Ensure the raycast hit contains UV texture coordinates
        let Some(uv) = hit.uv else {
            return;
        };

        // 4. Look up the entity's StandardMaterial
        let Ok(mat_handle) = material_handles.get(*entity) else {
            return;
        };
        let Some(material) = materials.get(mat_handle) else {
            return;
        };

        // 5. Get the base color texture image
        let texture_handle = &material.province_color_map;

        let Some(image) = images.get(texture_handle) else {
            return;
        };

        // 6. Convert UV (0.0 to 1.0) into discrete pixel coordinates (X, Y)
        // Bevy texture coordinates have (0,0) at the top-left corner
        let texture_width = image.texture_descriptor.size.width as f32;
        let texture_height = image.texture_descriptor.size.height as f32;

        let pixel_x = ((uv.x * texture_width) as u32).clamp(0, texture_width as u32 - 1);
        let pixel_y = ((uv.y * texture_height) as u32).clamp(0, texture_height as u32 - 1);

        // 7. Extract the color byte values from the raw image data
        // Assuming your texture uses standard Rgba8Unorm or Srgba format (4 bytes per pixel)
        let pixel_bytes_per_row = texture_width as usize * 4;
        let pixel_index = (pixel_y as usize * pixel_bytes_per_row) + (pixel_x as usize * 4);

        let data = image.data.as_ref().unwrap();
        if pixel_index + 3 < data.len() {
            let r = data[pixel_index];
            let g = data[pixel_index + 1];
            let b = data[pixel_index + 2];

            //info!("Exact color at mouse point: {:?}", Color::srgb_u8(r, g, b));

            if [r, g, b] == map::OCEAN_COLOR {
                ocean_hovered_writer.write(HoveredOverOceanMessage {
                    cursor: cursor_position,
                });
                return;
            }

            if let Some(id) = map.id_to_color().get_by_right(&[r, g, b]) {
                if let Some(province) = province_query
                    .iter()
                    .find(|(_, province)| (*province).id() == *id)
                {
                    province_hovered_writer.write(HoveredOverProvinceMessage {
                        province_entity: province.0,
                        cursor: cursor_position,
                    });
                }
            } else {
                info!("Failed to find id for color: {r}, {g}, {b}");
            }
        }
    }
}

#[derive(Message, Debug, Clone, Copy)]
pub struct HoveredOverProvinceMessage {
    pub province_entity: Entity,
    /// Cursor position in screen/window coordinates, used to position the tooltip.
    pub cursor: Vec2,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct HoveredOverOceanMessage {
    pub cursor: Vec2,
}

#[derive(Component)]
pub struct ProvinceTooltipMarker;

// TODO: This constantly deletes and creates Text entities every frame, might be worth it to optimize and just move the preexisting tooltip 
// when moving the mouse within a province.
pub fn create_province_tooltip(
    mut commands: Commands,
    mut hover_event: MessageReader<HoveredOverProvinceMessage>,
    ocean_hover_event: MessageReader<HoveredOverOceanMessage>,
    province_query: Query<(&Province, &Members)>,
    family_query: Query<&Members, With<Family>>,
    tooltip_query: Query<Option<(Entity, &ProvinceTooltipMarker)>>,
    asset_server: Res<AssetServer>,
    pops_query: Query<&Pop>,
) {
    if !ocean_hover_event.is_empty() {
        for opt in tooltip_query {
            if let Some(tooltip) = opt {
                commands.entity(tooltip.0).despawn();
            }
        }
    }

    for message in hover_event.read() {
        let province_query_element = province_query.get(message.province_entity).unwrap();
        let province = province_query_element.0;
        let id = province.id();

        for opt in tooltip_query {
            if let Some(tooltip) = opt {
                commands.entity(tooltip.0).despawn();
            }
        }

        let mut pop_num: u64 = 0;

        // province Members are families; each family's Members are the pop cohorts.
        for family in province_query_element.1.iter() {
            if let Ok(members) = family_query.get(family) {
                for member in members.iter() {
                    if let Ok(pop) = pops_query.get(member) {
                        pop_num += pop.amount();
                    }
                }
            }
        }

        commands.spawn(create_tooltip(&asset_server, id.to_string(), "population:".to_owned() + pop_num.to_string().as_str(), message.cursor, ProvinceTooltipMarker));
    }
}

fn create_tooltip<T: Component>(asset_server: &Res<AssetServer>, name: String, content: String, cursor: Vec2, marker: T) -> impl Bundle {
    (
        marker,
        Node {
            position_type: Absolute,
            left: px(cursor.x),
            top: px(cursor.y),
            width: Val::Auto,
            height: Val::Auto,
            min_width: px(90),
            min_height: px(60),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceEvenly,
            flex_direction: FlexDirection::Column, 
            border: UiRect::all(px(4)),
            ..default()
        },
        BackgroundColor(Color::srgb_u8(180, 120, 60)),
        BorderColor::all(Color::BLACK),
        children![
            (
                // Title
                Text::new(name),
                TextFont {
                    // This font is loaded and will be used instead of the default font.
                    font: asset_server
                        .load("fonts/Roboto-VariableFont_wdth,wght.ttf")
                        .into(),
                    font_size: bevy::text::FontSize::Px(16.0),
                    ..default()
                },
                TextColor(BLACK.into()),
            ),
            (
                // Description
                Text::new(content),
                TextFont {
                    // This font is loaded and will be used instead of the default font.
                    font: asset_server
                        .load("fonts/Roboto-VariableFont_wdth,wght.ttf")
                        .into(),
                    font_size: bevy::text::FontSize::Px(12.0),
                    ..default()
                },
                TextColor(BLACK.into()),
            )
        ],
    )
}
