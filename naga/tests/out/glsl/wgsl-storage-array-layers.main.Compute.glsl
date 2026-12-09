#version 430 core
#extension GL_ARB_compute_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

layout(rgba8) writeonly uniform image2DArray _group_0_binding_0_cs;

uniform sampler2DArray _group_0_binding_1_cs;


void main() {
    uint layers = (uint(imageSize(_group_0_binding_0_cs).z) + uint(textureSize(_group_0_binding_1_cs, 0).z));
    imageStore(_group_0_binding_0_cs, ivec3(ivec2(0), (layers - 1u)), vec4(1.0));
    return;
}

