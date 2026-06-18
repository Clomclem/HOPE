#import bevy_pbr::forward_io::VertexOutput

const MAX_PROVINCES: u32 = 4096u;

// Custom material bindings live in the material bind group. Its index changes
// between Bevy versions (group 3 in 0.18), so use the `MATERIAL_BIND_GROUP`
// shader def Bevy injects rather than a hardcoded group number.
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var province_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var province_map_sampler: sampler;

struct CountryColors {
    colors: array<vec4<f32>, MAX_PROVINCES>,
};
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var<uniform> country_colors: CountryColors;

struct ProvinceColors {
    colors: array<vec4<f32>, MAX_PROVINCES>,
};
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var<uniform> province_colors: ProvinceColors;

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