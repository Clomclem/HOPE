use std::any::Any;

use bevy::{asset::{Asset, Assets, Handle}, ecs::{relationship::RelationshipTarget, system::{Query, Res, ResMut}}, image::Image, log::tracing::instrument::WithSubscriber, math::Vec4, reflect::TypePath, render::render_resource::{AsBindGroup, ShaderType}, shader::ShaderRef, sprite_render::Material2d};

use crate::{country::{Controls, Country}, map::Map, province::Province};

const MAX_PROVINCES: usize = 4096;

#[derive(Clone, Copy, ShaderType)]
pub struct ProvinceColors {
    pub colors: [Vec4; MAX_PROVINCES],
}

#[derive(Clone, Copy, ShaderType)]
pub struct CountryColors {
    pub colors: [Vec4; MAX_PROVINCES],
}

// Material for the political map mode
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct PoliticalMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub province_map: Handle<Image>,

    #[uniform(2)]
    pub province_colors: ProvinceColors,

    #[uniform(3)]
    pub country_colors: CountryColors,
}

impl Material2d for PoliticalMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/political_material.wgsl".into()
    }
}

pub fn update_province_owner(
    mut materials: ResMut<Assets<PoliticalMaterial>>,
    country_query: Query<(&Country, &Controls)>,
    prov_components: Query<&Province>,
    map: Res<Map>,
) {
    for (id, material) in materials.iter_mut() {
        // For every country, walk the provinces it controls and paint them.
        for (country, controls) in &country_query {
            for province_entity in controls.iter() {
                // Skip if the controlled entity isn't a province (shouldn't happen).
                let Ok(province) = prov_components.get(province_entity) else {
                    continue;
                };

                let province_id = province.id();
                let index = province_id as usize;
                if index >= MAX_PROVINCES {
                    continue;
                }

                // Province colour = the province's unique RGB key in the map palette.
                if let Some(rgb) = map.id_to_color().get_by_left(&province_id) {
                    material.province_colors.colors[index] = Vec4::new(
                        rgb[0] as f32 / 255.0,
                        rgb[1] as f32 / 255.0,
                        rgb[2] as f32 / 255.0,
                        1.0,
                    );
                }

                // Country colour = the colour of the country controlling this province.
                material.country_colors.colors[index] = Vec4::from_array(country.color());
            }
        }
    }
}