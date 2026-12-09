#version 460
#extension GL_EXT_samplerless_texture_functions : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

layout(set = 0, binding = 0, rgba8) uniform writeonly image2DArray _6;
layout(set = 0, binding = 1) uniform texture2DArray _8;

void main()
{
    imageStore(_6, ivec3(ivec2(0), int((uvec3(imageSize(_6)).z + uvec3(textureSize(_8, int(0u))).z) - 1u)), vec4(1.0));
}

