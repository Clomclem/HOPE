use bevy::{asset::{AssetServer, Assets, Handle, RenderAssetUsages, io::file::FileAssetReader}, ecs::{component::Component, resource::Resource, system::{Commands, Res, ResMut}}, image::{Image, ImageLoaderSettings, ImageSampler}, mesh::{Indices, Mesh, PrimitiveTopology}, reflect::PartialReflect};
use bimap::{BiHashMap, BiMap};
use std::{collections::{HashMap, HashSet}, error::Error, fs, path::PathBuf};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::province::ProvinceId;

type RgbColor = [u8; 3];

#[derive(Resource)]
pub struct MapNotLoaded;

#[derive(Component)]
pub struct IsMap;

#[derive(Resource, Default)]
pub struct Map {
    province_image: Handle<Image>,
    heightmap_image: Handle<Image>,
    proximity_index: HashMap<ProvinceId, HashSet<ProvinceId>>,
    id_to_color: BiMap<ProvinceId, RgbColor>,
}

pub const OCEAN_COLOR: RgbColor = [163, 209, 240];

impl Map {
    pub fn provinces(&self) -> Handle<Image> {
        self.province_image.clone()
    }
    pub fn heightmap(&self) -> Handle<Image> {
        self.heightmap_image.clone()
    }
    pub fn proximity_index(&self) -> &HashMap<ProvinceId, HashSet<ProvinceId>> {
        &self.proximity_index
    }
    pub fn id_to_color(&self) -> &BiMap<ProvinceId, RgbColor> {
        &self.id_to_color
    }
}

// To cope with async asset loading, first we load the assets...
pub fn init_map_assets(asset_server: &Res<AssetServer>) -> Map {
    // The province map is an ID lookup, not a colour image: load it as linear
    // (no sRGB decode) with nearest sampling so the sampled bytes match the
    // raw `rgb / 255` palette values exactly in the shader.
    let province_image = asset_server.load_with_settings(
        "map/provinces.png",
        |settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            settings.sampler = ImageSampler::nearest();
        },
    ) as Handle<Image>;
    let heightmap_image = asset_server.load("map/heightmap.png") as Handle<Image>;
    Map {
        province_image, 
        heightmap_image,
        ..Default::default()
    }
}

// ..then we calculate the rest.
pub fn load_map(
    map: &mut ResMut<Map>,
    images: &Assets<Image>) -> Result<Image, Box<dyn Error>> {

    let image = images
        .get(map.province_image.id())
        .expect("Failed to get province image");
    let width = image.texture_descriptor.size.width;
    let height = image.texture_descriptor.size.height;

    // The province map is loaded as linear `Rgba8Unorm` (see `init_map_assets`),
    // so we can't go through `try_into_dynamic` — it only accepts a handful of
    // formats and rejects non-sRGB RGBA. Index the raw RGBA byte buffer directly
    // instead: 4 bytes per pixel, and we only need the RGB channels.
    let data = image
        .data
        .as_ref()
        .ok_or("Province image has no texture data")?;
    let pixel_rgb = |x: u32, y: u32| -> [u8; 3] {
        let i = ((y * width + x) * 4) as usize;
        [data[i], data[i + 1], data[i + 2]]
    };

    let mut proximity_index: HashMap<ProvinceId, HashSet<ProvinceId>> = HashMap::new();

    let mut color_index = BiHashMap::new();

    let mut full_path: PathBuf = FileAssetReader::get_base_path();
    
    full_path.push("assets/map/provinces.txt");
    
    let province_list_file = fs::read_to_string(full_path)?;

    for line in province_list_file.lines() {
        let line: Vec<&str> = line.split(" = ").collect();
        let rgb_value: Vec<&str> = line.get(0).unwrap().split(",").collect();
        let rgb_value: (u8, u8, u8) = (rgb_value.get(0).unwrap().parse().unwrap(), rgb_value.get(1).unwrap().parse().unwrap(), rgb_value.get(2).unwrap().parse().unwrap());
        color_index.insert(line.get(1).unwrap().parse().unwrap(), rgb_value.into());
    }

    for &id in color_index.left_values() {
        proximity_index.entry(id).or_default();
    }

    let directions = [(0i32, 1), (0, -1), (1, 0), (-1, 0)];

    let color_to_id: HashMap<[u8; 3], u64> = color_index
        .iter()
        .map(|(&id, &color)| (color, id))
        .collect();

    for y in 0..height {
        for x in 0..width {
            if x % 4 != 0 || y % 4 != 0 {
                continue;
            }

            let pixel = pixel_rgb(x, y);

            for (dx, dy) in directions {
                let nx: i32 = x as i32 + dx;
                let ny = y as i32 + dy;

                if nx < 0 || nx >= width as i32 || ny < 0 || ny >= height as i32 {
                    continue;
                }

                let pixel_neighbour = pixel_rgb(nx as u32, ny as u32);

                if pixel_neighbour == pixel {
                    continue;
                }

                if let (Some(&id), Some(&neighbor_id)) = (
                    color_to_id.get(&pixel),
                    color_to_id.get(&pixel_neighbour),
                ) {
                    // Update proximity for both IDs
                    proximity_index.entry(id).or_default().insert(neighbor_id);
                    proximity_index.entry(neighbor_id).or_default().insert(id);
                }
            }
        }
    }

    // Build a province-id lookup texture: one texel per source pixel, with the
    // province id packed little-endian into the R (low byte) and G (high byte)
    // channels of an Rg8Unorm image. The fragment shader decodes this id and
    // indexes the colour palettes directly, replacing the old per-pixel search.
    //
    // A dense RGB->id table (16M entries, ~32 MB) turns the per-pixel conversion
    // into a flat array index rather than a hash lookup, which matters across
    // the full-resolution province map.
    const NO_PROVINCE: u16 = u16::MAX;
    let mut rgb_to_id = vec![NO_PROVINCE; 1usize << 24];
    for (&color, &id) in &color_to_id {
        let packed = (color[0] as usize) | ((color[1] as usize) << 8) | ((color[2] as usize) << 16);
        rgb_to_id[packed] = if id <= NO_PROVINCE as u64 { id as u16 } else { NO_PROVINCE };
    }

    let mut id_bytes = vec![0u8; width as usize * height as usize * 2];
    for (px, out) in data.chunks_exact(4).zip(id_bytes.chunks_exact_mut(2)) {
        let packed = (px[0] as usize) | ((px[1] as usize) << 8) | ((px[2] as usize) << 16);
        let id = rgb_to_id[packed];
        out[0] = (id & 0xFF) as u8;
        out[1] = (id >> 8) as u8;
    }

    let mut id_image = Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        id_bytes,
        TextureFormat::Rg8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    // Nearest sampling so the shader reads exact id bytes (no interpolation).
    id_image.sampler = ImageSampler::nearest();

    map.id_to_color = color_index;
    map.proximity_index = proximity_index;

    Ok(id_image)
}

pub fn create_heightmap_terrain(
    heightmap: &Image,
    terrain_width: f32,   // world size X
    terrain_depth: f32,   // world size Z
    height_scale: f32,
    max_width: u32,       // max vertices wide
    max_height: u32,      // max vertices tall
) -> Mesh {
    let src_width = heightmap.texture_descriptor.size.width;
    let src_height = heightmap.texture_descriptor.size.height;

    let step_x = ((src_width as f32) / max_width as f32).max(1.0).ceil() as u32;
    let step_z = ((src_height as f32) / max_height as f32).max(1.0).ceil() as u32;

    let width = (src_width / step_x) as usize;
    let height = (src_height / step_z) as usize;

    println!(
        "Heightmap {}x{} → {}x{} vertices | World: {:.1} x {:.1}",
        src_width, src_height, width, height, terrain_width, terrain_depth
    );

    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(width * height);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(width * height);
    let mut indices: Vec<u32> = Vec::with_capacity((width - 1) * (height - 1) * 6);

    let half_w = terrain_width / 2.0;
    let half_h = terrain_depth / 2.0;
    let step_world_x = terrain_width / (width - 1) as f32;
    let step_world_z = terrain_depth / (height - 1) as f32;

    for z in 0..height {
        for x in 0..width {
            let src_x = (x as u32 * step_x).min(src_width - 1);
            let src_z = (z as u32 * step_z).min(src_height - 1);

            let px = x as f32 * step_world_x - half_w;
            let pz = z as f32 * step_world_z - half_h;

            let height_value = sample_height(heightmap, src_x, src_z);
            let py = height_value * height_scale;

            positions.push([px, py, pz]);

            let u = x as f32 / (width - 1) as f32;
            let v = z as f32 / (height - 1) as f32;
            uvs.push([u, v]);
        }
    }

    // Indices (correct - do not change)
    for z in 0..height - 1 {
        for x in 0..width - 1 {
            let i0 = (z * width + x) as u32;
            let i1 = (z * width + x + 1) as u32;
            let i2 = ((z + 1) * width + x) as u32;
            let i3 = ((z + 1) * width + x + 1) as u32;

            indices.push(i0);
            indices.push(i2);
            indices.push(i1);
            indices.push(i1);
            indices.push(i2);
            indices.push(i3);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

fn sample_height(image: &Image, x: u32, y: u32) -> f32 {
    let width = image.texture_descriptor.size.width;
    let bytes_per_pixel = match image.texture_descriptor.format {
        bevy::render::render_resource::TextureFormat::R8Unorm
        | bevy::render::render_resource::TextureFormat::R8Snorm => 1,
        _ => 4,
    };

    let index = ((y * width + x) * bytes_per_pixel) as usize;

    if let Some(data) = &image.data {
        if index < data.len() {
            return data[index] as f32 / 255.0;
        }
    }
    0.0
}

/*
fn debug(map: &map::Map) {
    for (&id, neighbors) in map.proximity_index.iter().take(5) {
        if let Some(color) = map.color_index.get(&id) {
            println!(
                "Province {} (RGB: {},{},{}) has {} adjacent provinces",
                id, color[0], color[1], color[2], neighbors.len()
            );
        }
    }
}
*/