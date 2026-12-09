@group(0) @binding(0)
var image_storage_2d_array: texture_storage_2d_array<rgba8unorm, write>;
@group(0) @binding(1)
var image_2d_array: texture_2d_array<f32>;

@compute @workgroup_size(1)
fn main() {
    let layers = textureNumLayers(image_storage_2d_array) + textureNumLayers(image_2d_array);
    textureStore(image_storage_2d_array, vec2<i32>(0), layers - 1, vec4<f32>(1.0));
}
