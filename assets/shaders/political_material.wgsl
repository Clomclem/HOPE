#import bevy_sprite::mesh2d_vertex_output::VertexOutput

const MAX_PROVINCES: u32 = 4096u;

@group(2) @binding(0) var province_map: texture_2d<f32>;
@group(2) @binding(1) var province_map_sampler: sampler;

struct CountryColors {
    colors: array<vec4<f32>, MAX_PROVINCES>,
};
@group(2) @binding(3) var<uniform> country_colors: CountryColors;

struct ProvinceColors {
    colors: array<vec4<f32>, MAX_PROVINCES>,
};
@group(2) @binding(2) var<uniform> province_colors: ProvinceColors;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let province_color = textureSample(province_map, province_map_sampler, in.uv);

    for (var i = 0u; i < MAX_PROVINCES; i = i + 1u) {
        if (province_colors.colors[i].r == province_color.r && province_colors.colors[i].g == province_color.g && province_colors.colors[i].b == province_color.b) {
            return vec4<f32>(country_colors.colors[i].rgb, province_color.a);
        }
    }

    return vec4<f32>(province_color);
}