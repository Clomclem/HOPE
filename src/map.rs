use bevy::{asset::{AssetServer, Assets, Handle}, ecs::{component::Component, resource::Resource, system::{Commands, Res, ResMut}}, image::Image, reflect::PartialReflect};
use std::{collections::{HashMap, HashSet}, error::Error};
use image::{GenericImageView};

type RgbColor = [u8; 3];
pub type ProvinceId = u32;

#[derive(Resource)]
pub struct MapNotLoaded;

#[derive(Component)]
pub struct IsMap;

#[derive(Resource, Default)]
pub struct Map {
    province_image: Handle<Image>,
    heightmap_image: Handle<Image>,
    proximity_index: HashMap<ProvinceId, HashSet<ProvinceId>>,
    color_index: HashMap<ProvinceId, RgbColor>,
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
    pub fn color_index(&self) -> &HashMap<ProvinceId, RgbColor> {
        &self.color_index
    }
}

pub fn init_map_assets(asset_server: &Res<AssetServer>) -> Map {
    let province_image = asset_server.load("map/provinces.png") as Handle<Image>;
    let heightmap_image = asset_server.load("map/heightmap.png") as Handle<Image>;
    Map {
        province_image, 
        heightmap_image,
        ..Default::default()
    }
}

pub fn load_map(
    map: &mut ResMut<Map>,
    images: &Res<Assets<Image>>)  -> Result<(), Box<dyn Error>> {

    let image = images.get(map.province_image.id()).expect("Failed to get province image").clone()
    .try_into_dynamic()?;
    let (width, height) = image.dimensions();

    let mut proximity_index: HashMap<ProvinceId, HashSet<ProvinceId>> = HashMap::new();

    let mut color_index = HashMap::new();

    let mut seen_colors: HashSet<RgbColor> = HashSet::new();

    let mut next_id: ProvinceId = 1;

    for pixel in image.pixels() {
        if pixel.0 % 4 != 0 || pixel.1 % 4 != 0 {
            continue;
        }
        let color = [pixel.2[0], pixel.2[1], pixel.2[2]];

        if seen_colors.insert(color) {
            color_index.insert(next_id, color);
            next_id += 1;
        }
    }

    for &id in color_index.keys() {
        proximity_index.entry(id).or_default();
    }

    let directions = [(0i32, 1), (0, -1), (1, 0), (-1, 0)];

    let color_to_id: HashMap<[u8; 3], u32> = color_index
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

    map.color_index = color_index;
    map.proximity_index = proximity_index;

    Ok(())
}