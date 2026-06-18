#import bevy_pbr::forward_io::VertexOutput

// Custom material bindings live in the material bind group. Its index changes
// between Bevy versions (group 3 in 0.18), so use the `MATERIAL_BIND_GROUP`
// shader def Bevy injects rather than a hardcoded group number.
//
// The province id is packed little-endian into the R (low byte) and G (high
// byte) channels of an Rg8Unorm texture (see `map::load_map`). `country_colors`
// is a runtime-sized storage array (there are ~19k provinces, too many for a
// uniform). The base colour for an uncontrolled pixel is just its raw colour
// from the province colour map.
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var province_id_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var province_id_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var<storage, read> country_colors: array<vec4<f32>>;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var province_color_map: texture_2d<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Base colour = the raw province-map colour. Used for uncontrolled
    // provinces, and for pixels whose colour isn't in the palette at all (open
    // sea, or provinces missing from `provinces.txt`).
    let base = textureSample(province_color_map, province_id_sampler, in.uv);

    // Decode the province id directly from the texel (nearest sampling => exact
    // bytes), then index the country palette — no per-pixel search.
    let encoded = textureSample(province_id_map, province_id_sampler, in.uv);
    let id = u32(encoded.r * 255.0 + 0.5) + u32(encoded.g * 255.0 + 0.5) * 256u;

    // Controlled provinces show their controller's colour (alpha set to 1.0 in
    // `update_province_owner`); everything else shows its base colour.
    if (id < arrayLength(&country_colors)) {
        let country = country_colors[id];
        if (country.a > 0.0) {
            return vec4<f32>(country.rgb, 1.0);
        }
    }
    return base;
}