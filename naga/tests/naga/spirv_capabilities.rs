/*!
Test SPIR-V backend capability checks.
*/

#![cfg(all(feature = "wgsl-in", spv_out))]

use spirv::Capability as Ca;

use rspirv::binary::Disassemble;

fn capabilities_used(source: &str) -> naga::FastIndexSet<Ca> {
    use naga::back::spv;
    use naga::valid;

    let module = naga::front::wgsl::parse_str(source).unwrap_or_else(|e| {
        panic!(
            "expected WGSL to parse successfully:\n{}",
            e.emit_to_string(source)
        );
    });

    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all())
        .validate(&module)
        .expect("validation failed");

    let mut words = vec![];
    let mut writer = spv::Writer::new(&spv::Options::default()).unwrap();
    writer
        .write(&module, &info, None, &None, &mut words)
        .unwrap();
    writer.get_capabilities_used().clone()
}

fn require(capabilities: &[Ca], source: &str) {
    require_and_forbid(capabilities, &[], source);
}

fn require_and_forbid(required: &[Ca], forbidden: &[Ca], source: &str) {
    let caps_used = capabilities_used(source);

    let missing_caps: Vec<_> = required
        .iter()
        .filter(|&cap| !caps_used.contains(cap))
        .cloned()
        .collect();
    if !missing_caps.is_empty() {
        panic!("shader code should have requested these caps: {missing_caps:?}\n\n{source}");
    }

    let forbidden_caps: Vec<_> = forbidden
        .iter()
        .filter(|&cap| caps_used.contains(cap))
        .cloned()
        .collect();
    if !forbidden_caps.is_empty() {
        panic!("shader code should not have requested these caps: {forbidden_caps:?}\n\n{source}");
    }
}

#[test]
fn sampler1d() {
    require(
        &[Ca::Sampled1D],
        r#"
        @group(0) @binding(0)
        var image_1d: texture_1d<f32>;
    "#,
    );
}

#[test]
fn storage1d() {
    require(
        &[Ca::Image1D],
        r#"
        @group(0) @binding(0)
        var image_1d: texture_storage_1d<rgba8unorm,write>;
    "#,
    );
}

#[test]
fn cube_array() {
    // ImageCubeArray is only for storage cube array images, which WGSL doesn't
    // support
    require_and_forbid(
        &[Ca::SampledCubeArray],
        &[Ca::ImageCubeArray],
        r#"
        @group(0) @binding(0)
        var image_cube: texture_cube_array<f32>;
    "#,
    );
}

#[test]
fn image_queries() {
    require(
        &[Ca::ImageQuery],
        r#"
        fn f(i: texture_2d<f32>) -> vec2<u32> {
            return textureDimensions(i);
        }
    "#,
    );
    require(
        &[Ca::ImageQuery],
        r#"
        fn f(i: texture_2d_array<f32>) -> u32 {
            return textureNumLayers(i);
        }
    "#,
    );
    require(
        &[Ca::ImageQuery],
        r#"
        fn f(i: texture_2d<f32>) -> u32 {
            return textureNumLevels(i);
        }
    "#,
    );
    require(
        &[Ca::ImageQuery],
        r#"
        fn f(i: texture_multisampled_2d<f32>) -> u32 {
            return textureNumSamples(i);
        }
    "#,
    );
}

#[test]
fn sample_rate_shading() {
    require(
        &[Ca::SampleRateShading],
        r#"
        @fragment
        fn f(@location(0) @interpolate(perspective, sample) x: f32) { }
    "#,
    );

    require(
        &[Ca::SampleRateShading],
        r#"
        @fragment
        fn f(@builtin(sample_index) x: u32) { }
    "#,
    );
}

#[test]
fn barycentrics() {
    require(
        &[Ca::FragmentBarycentricKHR],
        r#"
        @fragment
        fn f(@builtin(barycentric) x: vec3<f32>) { }
    "#,
    );
}

#[test]
fn geometry() {
    require(
        &[Ca::Geometry],
        r#"
        enable primitive_index;
        @fragment
        fn f(@builtin(primitive_index) x: u32) { }
    "#,
    );
}

#[test]
fn storage_image_formats() {
    require_and_forbid(
        &[Ca::Shader],
        &[Ca::StorageImageExtendedFormats],
        r#"
            @group(0) @binding(0)
            var image_rg32f: texture_storage_2d<rgba16uint, read>;
        "#,
    );

    require(
        &[Ca::StorageImageExtendedFormats],
        r#"
            @group(0) @binding(0)
            var image_rg32f: texture_storage_2d<rg32float, read>;
        "#,
    );
}

#[test]
fn float64() {
    require(
        &[Ca::Float64],
        r#"
            fn f(x: f64) -> f64 {
                return x;
            }
        "#,
    );
}

#[test]
fn int64() {
    require(
        &[Ca::Int64],
        r#"
            fn f(x: i64) -> i64 {
                return x;
            }
        "#,
    );
    require(
        &[Ca::Int64],
        r#"
            fn f(x: u64) -> u64 {
                return x;
            }
        "#,
    );
}

#[test]
fn float16() {
    require(&[Ca::Float16], "enable f16; fn f(x: f16) { }");
}

#[test]
fn f16_io_capabilities() {
    let source = r#"
        enable f16;
        
        struct VertexOutput {
            @location(0) color: vec3<f16>,
        }
        
        @fragment  
        fn main(input: VertexOutput) -> @location(0) vec4<f16> {
            return vec4<f16>(input.color, f16(1.0));
        }
    "#;

    use naga::back::spv;
    use naga::valid;

    let module = naga::front::wgsl::parse_str(source).unwrap();
    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all())
        .validate(&module)
        .unwrap();

    // Test native path: use_storage_input_output_16 = true
    let options_native = spv::Options {
        use_storage_input_output_16: true,
        ..Default::default()
    };

    let mut words_native = vec![];
    let mut writer_native = spv::Writer::new(&options_native).unwrap();
    writer_native
        .write(&module, &info, None, &None, &mut words_native)
        .unwrap();
    let caps_native = writer_native.get_capabilities_used();

    // Should include `StorageInputOutput16` for native `f16` I/O
    assert!(caps_native.contains(&Ca::StorageInputOutput16));

    // Test polyfill path: use_storage_input_output_16 = false
    let options_polyfill = spv::Options {
        use_storage_input_output_16: false,
        ..Default::default()
    };

    let mut words_polyfill = vec![];
    let mut writer_polyfill = spv::Writer::new(&options_polyfill).unwrap();
    writer_polyfill
        .write(&module, &info, None, &None, &mut words_polyfill)
        .unwrap();
    let caps_polyfill = writer_polyfill.get_capabilities_used();

    // Should not include `StorageInputOutput16` when polyfilled
    assert!(!caps_polyfill.contains(&Ca::StorageInputOutput16));

    // But should still include the basic `f16` capabilities
    assert!(caps_polyfill.contains(&Ca::Float16));
}

#[test]
fn f16_io_polyfill_codegen() {
    let source = r#"
        enable f16;

        struct F16IO {
            @location(0) scalar_f16: f16,
            @location(1) scalar_f32: f32,
            @location(2) vec2_f16: vec2<f16>,
            @location(3) vec2_f32: vec2<f32>,
        }

        @fragment
        fn main(input: F16IO) -> F16IO {
            var output = input;
            output.scalar_f16 = input.scalar_f16 + 1.0h;
            output.vec2_f16.x = input.vec2_f16.y;
            return output;
        }
    "#;

    use naga::{back::spv, valid};

    let module = naga::front::wgsl::parse_str(source).unwrap();
    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all())
        .validate(&module)
        .unwrap();

    // Test Native Path
    let options_native = spv::Options {
        use_storage_input_output_16: true,
        ..Default::default()
    };
    let mut words_native = vec![];
    let mut writer_native = spv::Writer::new(&options_native).unwrap();
    writer_native
        .write(&module, &info, None, &None, &mut words_native)
        .unwrap();
    let caps_native = writer_native.get_capabilities_used();
    let dis_native = rspirv::dr::load_words(words_native).unwrap().disassemble();

    // Native path must request the capability and must NOT have conversions.
    assert!(caps_native.contains(&Ca::StorageInputOutput16));
    assert!(!dis_native.contains("OpFConvert"));

    // Test Polyfill Path
    let options_polyfill = spv::Options {
        use_storage_input_output_16: false,
        ..Default::default()
    };
    let mut words_polyfill = vec![];
    let mut writer_polyfill = spv::Writer::new(&options_polyfill).unwrap();
    writer_polyfill
        .write(&module, &info, None, &None, &mut words_polyfill)
        .unwrap();
    let caps_polyfill = writer_polyfill.get_capabilities_used();
    let dis_polyfill = rspirv::dr::load_words(words_polyfill)
        .unwrap()
        .disassemble();

    // Polyfill path should request the capability but not have conversions.
    assert!(!caps_polyfill.contains(&Ca::StorageInputOutput16));
    assert!(dis_polyfill.contains("OpFConvert"));

    // Should have 2 input conversions, and 2 output conversions
    let fconvert_count = dis_polyfill.matches("OpFConvert").count();
    assert_eq!(
        fconvert_count, 4,
        "Expected 4 OpFConvert instructions for polyfilled I/O"
    );
}

/// What the SPIR-V writer says of storing a zero `ty` to a workgroup variable
/// whole and of loading it back whole, with its default options.
fn copy_through_workgroup(declarations: &str, ty: &str) -> [Result<(), &'static str>; 2] {
    use naga::back::spv;
    use naga::valid;

    [format!("big = {ty}();"), String::from("let all = big;")].map(|body| {
        let source = format!(
            "{declarations}
            var<workgroup> big: {ty};
            @compute @workgroup_size(1)
            fn main() {{ {body} }}"
        );
        let module = naga::front::wgsl::parse_str(&source).unwrap();
        let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all())
            .validate(&module)
            .unwrap();
        let mut words = vec![];
        match spv::Writer::new(&spv::Options::default())
            .unwrap()
            .write(&module, &info, None, &None, &mut words)
        {
            Ok(()) => Ok(()),
            Err(spv::Error::FeatureNotImplemented(what)) => Err(what),
            Err(other) => panic!("{other}"),
        }
    })
}

/// Asserts what [`copy_through_workgroup`] says of each type, declarations
/// first: that both copies fit, or the text both refusals hold.
fn assert_copies(cases: &[(&str, &str, Option<&str>)]) {
    for &(declarations, ty, refusal) in cases {
        for said in copy_through_workgroup(declarations, ty) {
            match refusal {
                None => assert_eq!(said, Ok(()), "{ty}"),
                Some(text) => assert!(said.is_err_and(|what| what.contains(text)), "{ty}"),
            }
        }
    }
}

/// A whole copy to or from workgroup memory may write what an array of 65532
/// scalars does, and a value costs more the deeper it nests.
#[test]
fn workgroup_copy_has_a_most_size() {
    const TOO_BIG: Option<&str> = Some("65532 scalars");
    let pair = "struct Pair { a: u32, b: u32 }";
    assert_copies(&[
        ("", "array<u32, 65532>", None),
        ("", "array<u32, 65533>", TOO_BIG),
        ("", "array<array<u32, 2>, 21844>", None),
        ("", "array<array<u32, 2>, 21845>", TOO_BIG),
        (pair, "array<Pair, 21844>", None),
        (pair, "array<Pair, 21845>", TOO_BIG),
        ("", "array<array<array<u32, 1>, 1>, 24574>", None),
        ("", "array<array<array<u32, 1>, 1>, 24575>", TOO_BIG),
        ("", "array<array<u32, 16384>, 16384>", TOO_BIG),
        // The limit to the word, then one word over it.
        (
            "struct Wrap { a: array<u32, 56168>, b: u32, c: u32 }",
            "Wrap",
            None,
        ),
        (
            "struct Wrap { a: array<u32, 56164>, b: array<u32, 1>,
                c: u32, d: u32, e: u32, f: u32, g: u32 }",
            "Wrap",
            TOO_BIG,
        ),
        // Sizes that pass 32 bits as a product, as a sum and as a member's.
        ("", "array<bool, 715827883>", TOO_BIG),
        (
            "struct Sum { a: array<bool, 306783377>, b: array<bool, 306783378> }",
            "Sum",
            TOO_BIG,
        ),
        ("struct One { a: array<bool, 613566756> }", "One", TOO_BIG),
    ]);
}

/// A whole copy takes each scalar out with one `OpCompositeExtract`, which
/// takes 255 indices.
#[test]
fn workgroup_copy_has_a_deepest_nesting() {
    const TOO_DEEP: Option<&str> = Some("255 levels deep");
    // `T{n}` holds a `u32` n levels down, in arrays of one or structs of one.
    let chain = |structs: bool| {
        (1..=256).fold(String::from("alias T0 = u32;\n"), |chain, level| {
            let inner = level - 1;
            chain
                + &match structs {
                    true => format!("struct T{level} {{ m: T{inner} }}\n"),
                    false => format!("alias T{level} = array<T{inner}, 1>;\n"),
                }
        })
    };
    let (arrays, structs) = (chain(false), chain(true));
    let deep_first = format!("{arrays}struct Two {{ a: T255, b: u32 }}");
    let deep_last = format!("{arrays}struct Two {{ a: u32, b: T255 }}");
    assert_copies(&[
        (&arrays, "T255", None),
        (&arrays, "T256", TOO_DEEP),
        (&structs, "T255", None),
        (&structs, "T256", TOO_DEEP),
        (&deep_first, "Two", TOO_DEEP),
        (&deep_last, "Two", TOO_DEEP),
    ]);
}
