// Arrays and structs a buffer and workgroup memory share. SPIR-V declares each
// twice: with layout decorations for the buffer, and without them for the
// workgroup variables, where Vulkan forbids them.
struct Inner { p: vec2f, q: u32 }
struct S { a: f32, m: mat3x3f, v: array<vec3f, 2>, n: array<Inner, 2> }
struct Buf { s: S, fixed: array<f32, 4>, tail: array<f32> }
@group(0) @binding(0) var<storage, read_write> data: Buf;

var<workgroup> whole: S;
var<workgroup> values: array<f32, 4>;
var<workgroup> counts: array<atomic<u32>, 2>;

fn total(s: S) -> f32 {
    return s.a + s.v[0].z + f32(s.n[1].q);
}

@compute @workgroup_size(4)
fn main(@builtin(local_invocation_index) i: u32) {
    if i == 0u {
        whole = data.s;
        values = data.fixed;
    }
    atomicAdd(&counts[i % 2u], 1u);
    workgroupBarrier();
    values[i] = whole.m[1].y + whole.n[i % 2u].p.x;
    let copy = whole;
    let one = workgroupUniformLoad(&whole.n[1]);
    data.tail[i] = total(copy) + one.p.y + f32(atomicLoad(&counts[0]));
    if i == 1u {
        data.fixed = values;
        data.s = whole;
    }
}
