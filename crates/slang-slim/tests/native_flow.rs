#![cfg(feature = "native")]

use slang_slim::{
    CompilerOption, CompilerOptionName, DebugInfoLevel, FileSystem, FpDenormalMode, GlobalSession,
    OptimizationLevel, SLANG_E_NOT_FOUND, SLANG_LAYOUT_RULES_DEFAULT,
    SLANG_PARAMETER_CATEGORY_UNIFORM, SLANG_SPIRV, SLANG_STAGE_COMPUTE, SLANG_STAGE_FRAGMENT,
    SLANG_STAGE_VERTEX, SLANG_TYPE_KIND_STRUCT, SessionDesc, SourceLanguage, TargetDesc,
    VulkanRegisterClass, WarningLevel,
};
#[cfg(not(target_os = "android"))]
use slang_slim::{SLANG_HLSL, SLANG_METAL};

const SHARED_SOURCE: &[u8] = b"float4 shared_tint() { return float4(1.0, 0.75, 0.5, 1.0); }\n";

const SOURCE: &[u8] = br#"
#include "shared.hlsl"

struct VertexOutput
{
    float4 position : SV_Position;
    float2 uv : TEXCOORD0;
};

[shader("vertex")]
VertexOutput vertex_main(uint vertexId : SV_VertexID)
{
    VertexOutput output;
    output.position = float4(vertexId == 0 ? -1.0 : 1.0, 0.0, 0.0, 1.0);
    output.uv = float2(0.0, 0.0);
    return output;
}

[shader("fragment")]
float4 fragment_main(VertexOutput input) : SV_Target0
{
    return shared_tint() + float4(input.uv, 0.0, 0.0);
}

[shader("compute")]
[numthreads(1, 1, 1)]
void compute_main(uint3 dispatchThreadId : SV_DispatchThreadID)
{
}
"#;

#[test]
fn hlsl_path_selects_hlsl_dialect() -> Result<(), Box<dyn std::error::Error>> {
    const HLSL_SOURCE: &[u8] = br#"
bool has_value(bool value)
{
    if (bool selected = value)
        return selected;
    return false;
}
"#;

    let global = GlobalSession::new()?;
    let session = global.create_session(&SessionDesc::new())?;
    session.load_module_from_source("hlsl_dialect", "dialect.hlsl", HLSL_SOURCE)?;
    assert!(
        session
            .load_module_from_source("slang_dialect", "dialect.slang", HLSL_SOURCE)
            .is_err(),
        "a declaration in an if condition should require the HLSL dialect"
    );

    let mut force_hlsl = SessionDesc::new();
    force_hlsl.add_compiler_option(CompilerOption::language(SourceLanguage::HLSL));
    let hlsl_session = global.create_session(&force_hlsl)?;
    hlsl_session.load_module_from_source("forced_hlsl", "dialect.slang", HLSL_SOURCE)?;

    let mut force_slang = SessionDesc::new();
    force_slang.add_compiler_option(CompilerOption::language(SourceLanguage::SLANG));
    let slang_session = global.create_session(&force_slang)?;
    assert!(
        slang_session
            .load_module_from_source("forced_slang", "dialect.hlsl", HLSL_SOURCE)
            .is_err(),
        "explicit SourceLanguage::SLANG should override the .hlsl extension"
    );
    Ok(())
}

#[test]
fn safe_wrapper_follows_slang_component_flow() -> Result<(), Box<dyn std::error::Error>> {
    let global = GlobalSession::new()?;
    #[cfg(not(target_os = "android"))]
    let hlsl_profile = global.find_profile("sm_6_0").expect("missing HLSL profile");
    let spirv_profile = global
        .find_profile("spirv_1_3")
        .expect("missing SPIR-V profile");

    #[cfg(not(target_os = "android"))]
    let metal_profile = global
        .find_profile("metallib_2_3")
        .expect("missing Metal profile");

    let file_system = FileSystem::new(|path: &str| {
        if path.ends_with("shared.hlsl") {
            Ok(SHARED_SOURCE.to_vec())
        } else {
            Err(SLANG_E_NOT_FOUND)
        }
    })?;

    let session = {
        let mut session_desc = SessionDesc::new();
        #[cfg(not(target_os = "android"))]
        session_desc.add_target(TargetDesc::new(SLANG_HLSL, hlsl_profile));

        let mut spirv_target = TargetDesc::new(SLANG_SPIRV, spirv_profile);
        spirv_target
            .add_compiler_option(CompilerOption::optimization(OptimizationLevel::HIGH))
            .add_compiler_option(CompilerOption::debug_information(DebugInfoLevel::NONE))
            .add_compiler_option(CompilerOption::denormal_mode_fp32(FpDenormalMode::FTZ))
            .add_compiler_option(CompilerOption::int(
                CompilerOptionName::VULKAN_USE_ENTRY_POINT_NAME,
                1,
            ));
        session_desc
            .add_compiler_option(CompilerOption::warning_level(WarningLevel::ALL))
            .add_target(spirv_target)
            .set_file_system(&file_system);

        #[cfg(not(target_os = "android"))]
        session_desc.add_target(TargetDesc::new(SLANG_METAL, metal_profile));
        assert!(!format!("{session_desc:?}").is_empty());
        global.create_session(&session_desc)?
    };

    // The descriptor's file system is retained by the session; this also
    // exercises the Rust callback-state keepalive in the safe wrapper.
    drop(file_system);

    let module = session
        .load_module_from_source("safe_flow", "safe_flow.hlsl", SOURCE)?
        .value;
    assert_eq!(module.name().as_deref(), Some("safe_flow"));
    assert!(module.file_path().is_some());

    let vertex = module.find_and_check_entry_point("vertex_main", SLANG_STAGE_VERTEX)?;
    let fragment = module.find_and_check_entry_point("fragment_main", SLANG_STAGE_FRAGMENT)?;
    let compute = module.find_and_check_entry_point("compute_main", SLANG_STAGE_COMPUTE)?;
    let composite = session.create_composite_component_type([
        &vertex.value,
        &fragment.value,
        &compute.value,
    ])?;
    let linked = composite.value.link()?;
    assert!(!format!("{global:?}{session:?}{module:?}{linked:?}").is_empty());

    #[cfg(target_os = "android")]
    let target_count = 1;
    #[cfg(not(target_os = "android"))]
    let target_count = 3;

    for target_index in 0..target_count {
        let code_blob = linked.value.get_target_code_blob(target_index)?;
        let code = linked.value.get_target_code(target_index)?;
        assert!(
            !code_blob.value.is_empty(),
            "target {target_index} returned no code"
        );
        assert_eq!(code_blob.value.as_bytes(), code.value.as_slice());

        let ep_blob = linked.value.get_entry_point_code_blob(0, target_index)?;
        assert!(!ep_blob.value.is_empty());

        let layout = linked.value.get_layout(target_index)?;
        let json_blob = layout.value.to_json_blob()?;
        let json = layout.value.to_json_string()?;
        assert!(!json.value.is_empty());
        assert_eq!(json_blob.value.as_str()?, json.value.as_str());

        // The safe view follows Slang's original ProgramLayout -> entry point
        // and type/layout reflection flow. Child views borrow the layout and
        // keep its owner alive through their internal reference count.
        assert_eq!(layout.value.get_entry_point_count(), 3);
        let reflected_entries: Vec<_> = layout
            .value
            .entry_points()
            .map(|entry| (entry.get_name(), entry.get_stage()))
            .collect();
        assert_eq!(
            reflected_entries,
            vec![
                (Some("vertex_main".to_owned()), SLANG_STAGE_VERTEX),
                (Some("fragment_main".to_owned()), SLANG_STAGE_FRAGMENT),
                (Some("compute_main".to_owned()), SLANG_STAGE_COMPUTE),
            ]
        );
        let expected_entries = [
            ("vertex_main", SLANG_STAGE_VERTEX),
            ("fragment_main", SLANG_STAGE_FRAGMENT),
            ("compute_main", SLANG_STAGE_COMPUTE),
        ];
        for (name, stage) in expected_entries {
            let entry = layout
                .value
                .find_entry_point_by_name(name)?
                .expect("entry point missing from reflection");
            assert_eq!(entry.get_name().as_deref(), Some(name));
            assert_eq!(entry.get_stage(), stage);
        }

        let compute = layout
            .value
            .find_entry_point_by_name("compute_main")?
            .expect("compute entry point missing from reflection");
        assert_eq!(compute.get_compute_thread_group_size(3)?, vec![1, 1, 1]);

        let output_type = layout
            .value
            .find_type_by_name("VertexOutput")?
            .expect("VertexOutput missing from reflection");
        assert_eq!(output_type.get_kind(), SLANG_TYPE_KIND_STRUCT);
        assert_eq!(output_type.get_field_count(), 2);
        let field_names: Vec<_> = output_type.fields().map(|field| field.get_name()).collect();
        assert_eq!(
            field_names,
            vec![Some("position".to_owned()), Some("uv".to_owned())]
        );

        let output_layout = layout
            .value
            .get_type_layout(&output_type, SLANG_LAYOUT_RULES_DEFAULT)?
            .expect("VertexOutput layout missing from reflection");
        assert_eq!(output_layout.get_kind(), SLANG_TYPE_KIND_STRUCT);
        assert_eq!(output_layout.get_field_count(), 2);
        assert_eq!(output_layout.fields().count(), 2);
        assert!(output_layout.get_size(SLANG_PARAMETER_CATEGORY_UNIFORM) > 0);
        assert!(!format!("{layout:?}{output_type:?}{output_layout:?}").is_empty());
        let position_layout = output_layout
            .get_field_by_index(0)
            .expect("position layout missing");
        assert_eq!(
            position_layout
                .get_variable()
                .and_then(|variable| variable.get_name()),
            Some("position".to_owned())
        );
        assert!(position_layout.get_type_layout().is_some());
    }
    for entry_point_index in 0..3 {
        let code = linked.value.get_entry_point_code(entry_point_index, 0)?;
        assert!(!code.value.is_empty());
    }

    Ok(())
}

#[test]
fn vulkan_bind_shift_options_affect_spirv_reflection() -> Result<(), Box<dyn std::error::Error>> {
    const SHIFT_SOURCE: &[u8] = br#"
uniform float4 global_scale;

cbuffer Params : register(b0, space2)
{
    float4 tint;
};

Texture2D<float4> tex : register(t1, space0);
SamplerState samp : register(s0, space0);
RWStructuredBuffer<float4> out_buf : register(u2, space0);

[shader("compute")]
[numthreads(1, 1, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    out_buf[tid.x] = tex.SampleLevel(samp, float2(0.0, 0.0), 0.0) * global_scale + tint;
}
"#;

    let global = GlobalSession::new()?;
    let spirv_profile = global
        .find_profile("spirv_1_3")
        .expect("missing SPIR-V profile");

    let mut target = TargetDesc::new(SLANG_SPIRV, spirv_profile);
    target
        .add_compiler_option(CompilerOption::vulkan_bind_globals(5, 1)?)
        .add_compiler_option(CompilerOption::vulkan_bind_shift(
            VulkanRegisterClass::ConstantBuffer,
            2,
            10,
        )?)
        .add_compiler_option(CompilerOption::vulkan_bind_shift_all(
            VulkanRegisterClass::ShaderResource,
            20,
        )?)
        .add_compiler_option(CompilerOption::vulkan_bind_shift(
            VulkanRegisterClass::Sampler,
            0,
            30,
        )?)
        .add_compiler_option(CompilerOption::vulkan_bind_shift(
            VulkanRegisterClass::UnorderedAccess,
            0,
            40,
        )?);

    let mut session_desc = SessionDesc::new();
    session_desc.add_target(target);
    let session = global.create_session(&session_desc)?;
    let module = session
        .load_module_from_source("vk_shift", "vk_shift.hlsl", SHIFT_SOURCE)?
        .value;
    let entry = module.find_and_check_entry_point("main", SLANG_STAGE_COMPUTE)?;
    let composite = session.create_composite_component_type([&entry.value])?;
    let linked = composite.value.link()?;
    let layout = linked.value.get_layout(0)?.value;

    let mut bindings = std::collections::BTreeMap::new();
    for param in layout.parameters() {
        if let Some(name) = param.get_variable().and_then(|var| var.get_name()) {
            bindings.insert(name, (param.get_binding_space(), param.get_binding_index()));
        }
    }

    assert_eq!(bindings.get("Params"), Some(&(2, 10)));
    assert_eq!(bindings.get("tex"), Some(&(0, 21)));
    assert_eq!(bindings.get("samp"), Some(&(0, 30)));
    assert_eq!(bindings.get("out_buf"), Some(&(0, 42)));

    let globals = layout
        .get_global_params_var_layout()
        .expect("global params layout missing");
    assert_eq!(
        (globals.get_binding_space(), globals.get_binding_index()),
        (1, 5)
    );
    Ok(())
}
