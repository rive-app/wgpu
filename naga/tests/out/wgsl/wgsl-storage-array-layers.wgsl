@group(0) @binding(0) 
var image_storage_2d_array: texture_storage_2d_array<rgba8unorm,write>;
@group(0) @binding(1) 
var image_2d_array: texture_2d_array<f32>;

@compute @workgroup_size(1, 1, 1) 
fn main() {
    let _e1 = textureNumLayers(image_storage_2d_array);
    let _e3 = textureNumLayers(image_2d_array);
    let layers = (_e1 + _e3);
    textureStore(image_storage_2d_array, vec2(0i), (layers - 1u), vec4(1f));
    return;
}
