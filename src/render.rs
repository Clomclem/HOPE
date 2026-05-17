use bevy::{asset::RenderAssetUsages, image::Image, mesh::{Indices, Mesh, PrimitiveTopology}};

use crate::map;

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