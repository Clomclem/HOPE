use bevy::{asset::{Asset, Assets, Handle}, ecs::{query::Changed, relationship::RelationshipTarget, system::{Query, ResMut}}, image::Image, math::Vec4, pbr::Material, reflect::TypePath, render::{render_resource::AsBindGroup, storage::ShaderStorageBuffer}, shader::ShaderRef};

use crate::{country::{Controls, Country}, province::Province};

// Material for the political map mode.
//
// `country_colors` is a storage buffer, not a uniform: there are ~19k provinces
// and indexing them by id needs an array far larger than the 64 KB uniform
// binding limit. A province's *base* colour is just its raw pixel colour, so it
// is read straight from `province_color_map` rather than a second palette — this
// also gives sensible output for pixels whose colour isn't in the palette at all
// (open sea, or provinces missing from `provinces.txt`), which would otherwise
// render black.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct PoliticalMaterial {
    /// Province-id lookup texture (`Rg8Unorm`): each texel holds a province id
    /// packed little-endian across the R (low byte) and G (high byte) channels.
    #[texture(0)]
    #[sampler(1)]
    pub province_id_map: Handle<Image>,

    /// Per-province controller colour (`array<vec4<f32>>`), indexed by province
    /// id. Alpha 0 means "uncontrolled" — the shader then uses the base colour.
    #[storage(2, read_only)]
    pub country_colors: Handle<ShaderStorageBuffer>,

    /// The raw province colour map (`provinces.png`). Sampled (sharing the id
    /// map's nearest sampler) to provide the base colour for uncontrolled or
    /// unknown pixels.
    #[texture(3)]
    pub province_color_map: Handle<Image>,

    /// Length of the country palette (== highest province id + 1). Not a
    /// binding, so `AsBindGroup` ignores it.
    pub province_count: usize,
}

impl PoliticalMaterial {
    /// Create the material from the province-id map, the (zero-filled) country
    /// palette buffer, and the raw province colour map. The country palette is
    /// filled in by [`update_province_owner`].
    pub fn new(
        province_id_map: Handle<Image>,
        country_colors: Handle<ShaderStorageBuffer>,
        province_color_map: Handle<Image>,
        province_count: usize,
    ) -> Self {
        Self {
            province_id_map,
            country_colors,
            province_color_map,
            province_count,
        }
    }
}

impl Material for PoliticalMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/political_material.wgsl".into()
    }
}

/// Per-province controller colour, indexed by province id. Alpha 0 means
/// "uncontrolled" — the shader then falls back to the province base colour.
pub fn build_country_colors(
    country_query: &Query<(&Country, &Controls)>,
    prov_components: &Query<&Province>,
    count: usize,
) -> Vec<Vec4> {
    let mut colors = vec![Vec4::ZERO; count];
    for (country, controls) in country_query.iter() {
        for province_entity in controls.iter() {
            // Skip if the controlled entity isn't a province (shouldn't happen).
            let Ok(province) = prov_components.get(province_entity) else {
                continue;
            };
            let index = province.id() as usize;
            if index >= count {
                continue;
            }
            colors[index] = Vec4::from_array(country.color());
        }
    }
    colors
}

/// Repaint the country palette when province ownership changes. Base colours are
/// static (set once at material creation), so only `country_colors` is rebuilt.
pub fn update_province_owner(
    mut materials: ResMut<Assets<PoliticalMaterial>>,
    mut storage_buffers: ResMut<Assets<ShaderStorageBuffer>>,
    country_query: Query<(&Country, &Controls)>,
    changed_ownership: Query<(), Changed<Controls>>,
    prov_components: Query<&Province>,
) {
    // Nothing to do unless some country's controlled provinces changed.
    if changed_ownership.is_empty() {
        return;
    }

    // `iter_mut` marks each material modified so its bind group is rebuilt to
    // reference the freshly-uploaded buffer below. `set_data` allocates a new GPU
    // buffer, so without this touch the material would keep pointing at the old one.
    for (_id, material) in materials.iter_mut() {
        let country_colors = build_country_colors(&country_query, &prov_components, material.province_count);
        if let Some(buffer) = storage_buffers.get_mut(&material.country_colors) {
            buffer.set_data(country_colors);
        }
    }
}
