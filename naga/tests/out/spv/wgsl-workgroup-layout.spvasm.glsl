#version 460
layout(local_size_x = 4, local_size_y = 1, local_size_z = 1) in;

struct _6
{
    vec2 _m0;
    uint _m1;
};

struct _7
{
    vec2 _m0;
    uint _m1;
};

struct _15
{
    float _m0;
    mat3 _m1;
    vec3 _m2[2];
    _6 _m3[2];
};

struct _16
{
    float _m0;
    mat3 _m1;
    vec3 _m2[2];
    _7 _m3[2];
};

layout(set = 0, binding = 0, std430) buffer _21_24
{
    _15 _m0;
    float _m1[4];
    float _m2[];
} _24;

shared _16 _26;
shared float _28[4];
shared uint _30[2];

uint _47(uint _49, uint _50)
{
    return _49 % ((_50 == 0u) ? 1u : _50);
}

float _34(_15 _33)
{
    return (_33._m0 + _33._m2[0].z) + float(_33._m3[1]._m1);
}

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _26 = _16(0.0, mat3(vec3(0.0), vec3(0.0), vec3(0.0)), vec3[](vec3(0.0), vec3(0.0)), _7[](_7(vec2(0.0), 0u), _7(vec2(0.0), 0u)));
        _28 = float[](0.0, 0.0, 0.0, 0.0);
        _30 = uint[](0u, 0u);
    }
    barrier();
    if (gl_LocalInvocationIndex == 0u)
    {
        _26 = _16(_24._m0._m0, _24._m0._m1, vec3[](_24._m0._m2[0], _24._m0._m2[1]), _7[](_7(_24._m0._m3[0]._m0, _24._m0._m3[0]._m1), _7(_24._m0._m3[1]._m0, _24._m0._m3[1]._m1)));
        _28 = float[](_24._m1[0], _24._m1[1], _24._m1[2], _24._m1[3]);
    }
    uint _102 = atomicAdd(_30[_47(gl_LocalInvocationIndex, 2u)], 1u);
    barrier();
    _28[gl_LocalInvocationIndex] = _26._m1[1u].y + _26._m3[_47(gl_LocalInvocationIndex, 2u)]._m0.x;
    _16 _120 = _26;
    barrier();
    _7 _135 = _26._m3[1u];
    barrier();
    uint _146 = atomicAdd(_30[0u], 0u);
    _24._m2[gl_LocalInvocationIndex] = (_34(_15(_120._m0, _120._m1, vec3[](_120._m2[0], _120._m2[1]), _6[](_6(_120._m3[0]._m0, _120._m3[0]._m1), _6(_120._m3[1]._m0, _120._m3[1]._m1)))) + _6(_135._m0, _135._m1)._m0.y) + float(_146);
    if (gl_LocalInvocationIndex == 1u)
    {
        _24._m1 = float[](_28[0], _28[1], _28[2], _28[3]);
        _24._m0 = _15(_26._m0, _26._m1, vec3[](_26._m2[0], _26._m2[1]), _6[](_6(_26._m3[0]._m0, _26._m3[0]._m1), _6(_26._m3[1]._m0, _26._m3[1]._m1)));
        return;
    }
    else
    {
        return;
    }
}

