// language: metal1.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;


kernel void main_(
  metal::texture2d_array<float, metal::access::write> image_storage_2d_array [[user(fake0)]]
, metal::texture2d_array<float, metal::access::sample> image_2d_array [[user(fake0)]]
) {
    uint layers = image_storage_2d_array.get_array_size() + image_2d_array.get_array_size();
    image_storage_2d_array.write(metal::float4(1.0), metal::uint2(metal::int2(0)), layers - 1u);
    return;
}
