use bevy::{asset::{AssetServer, Assets, Handle, RenderAssetUsages, io::file::FileAssetReader}, ecs::{component::Component, resource::Resource, system::{Commands, Res, ResMut}}, image::Image, mesh::{Indices, Mesh, PrimitiveTopology}, reflect::PartialReflect};
use bimap::{BiHashMap, BiMap};
use std::{collections::{HashMap, HashSet}, error::Error, fs, path::PathBuf};
use image::{GenericImageView};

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
    let province_image = asset_server.load("map/provinces.png") as Handle<Image>;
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
    images: &Res<Assets<Image>>)  -> Result<(), Box<dyn Error>> {

    let image = images.get(map.province_image.id()).expect("Failed to get province image").clone()
    .try_into_dynamic()?;
    let (width, height) = image.dimensions();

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

    for (x, y, pixel) in image.to_rgb8().enumerate_pixels() {
        if x % 4 != 0 || y % 4 != 0 {
            continue;
        }

        for (dx, dy) in directions {
            let nx: i32 = x as i32 + dx;
            let ny = y as i32 + dy;

            if nx < 0 || nx >= width as i32 || ny < 0 || ny >= height as i32 {
                continue;
            }

            let pixel_neighbour_alpha = image.get_pixel(nx as u32, ny as u32);
            let pixel_neighbour: image::Rgb<u8> = image::Rgb([
                pixel_neighbour_alpha[0],
                pixel_neighbour_alpha[1],
                pixel_neighbour_alpha[2],
            ]);

            if pixel_neighbour == *pixel {
                continue;
            }

            if let (Some(&id), Some(&neighbor_id)) = (
                color_to_id.get(&pixel.0),
                color_to_id.get(&pixel_neighbour.0),
            ) {
                // Update proximity for both IDs
                proximity_index.entry(id).or_default().insert(neighbor_id);
                proximity_index.entry(neighbor_id).or_default().insert(id);
            }
        }
    }

    map.id_to_color = color_index;
    map.proximity_index = proximity_index;

    Ok(())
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