#![cfg(feature = "native")]

use slang_slim::{
    COMPILER_OPTION_EMIT_REFLECTION_JSON, COMPILER_OPTION_EMIT_SPIRV_DIRECTLY,
    COMPILER_OPTION_LANGUAGE, COMPILER_OPTION_VULKAN_USE_ENTRY_POINT_NAME, CompileTarget,
    CompilerOption, CompilerOptionName, DebugInfoFormat, DebugInfoLevel, FpDenormalMode,
    GlobalSessionDesc, K_DEFAULT_TARGET_FLAGS, K_SESSION_FLAGS_NONE, LanguageVersion,
    OptimizationLevel, ResourceShape, SLANG_API_VERSION, SLANG_E_INVALID_ARG, SLANG_E_NOT_FOUND,
    SLANG_FLOATING_POINT_MODE_PRECISE, SLANG_FP_DENORM_MODE_FTZ, SLANG_LANGUAGE_VERSION_2026,
    SLANG_LINE_DIRECTIVE_MODE_NONE, SLANG_MATRIX_LAYOUT_COLUMN_MAJOR, SLANG_PROFILE_UNKNOWN,
    SLANG_SPIRV, SLANG_TARGET_FLAG_GENERATE_WHOLE_PROGRAM, SLANG_WARNING_LEVEL_EXTRA, SessionDesc,
    SessionFlags, SlangResult, SourceLanguage, TargetDesc, TargetFlags, VirtualFileSystem,
    VulkanRegisterClass, WarningLevel,
};

// These consumer-facing operations must work without importing the raw crate
// or its `sys` re-export.
#[test]
fn descriptors_can_be_configured_with_safe_crate_symbols() {
    let global = GlobalSessionDesc {
        api_version: SLANG_API_VERSION,
        min_language_version: SLANG_LANGUAGE_VERSION_2026,
        ..GlobalSessionDesc::default()
    };
    let mut target = TargetDesc::new(SLANG_SPIRV, SLANG_PROFILE_UNKNOWN);
    target.flags = K_DEFAULT_TARGET_FLAGS | SLANG_TARGET_FLAG_GENERATE_WHOLE_PROGRAM;
    target.floating_point_mode = SLANG_FLOATING_POINT_MODE_PRECISE;
    target.line_directive_mode = SLANG_LINE_DIRECTIVE_MODE_NONE;

    let option_name: CompilerOptionName = COMPILER_OPTION_EMIT_SPIRV_DIRECTLY;
    target.add_compiler_option(CompilerOption::int(option_name, 1));

    let flags: SessionFlags = K_SESSION_FLAGS_NONE;
    let mut session = SessionDesc::new();
    session.flags = flags;
    session.default_matrix_layout_mode = SLANG_MATRIX_LAYOUT_COLUMN_MAJOR;
    session.add_compiler_option(CompilerOption::string(
        COMPILER_OPTION_EMIT_REFLECTION_JSON,
        "reflection.json",
    ));
    session.add_compiler_option(CompilerOption::language(SourceLanguage::HLSL));
    session.add_target(target);

    assert_eq!(global.min_language_version, LanguageVersion::V2026);
    assert_eq!(global.min_language_version.as_raw(), 2026);
    assert_eq!(session.targets[0].format, CompileTarget::SPIRV);
    assert!(
        session.targets[0]
            .flags
            .contains(TargetFlags::GENERATE_WHOLE_PROGRAM)
    );
    assert_eq!(
        session.targets[0].compiler_options,
        [CompilerOption::int(COMPILER_OPTION_EMIT_SPIRV_DIRECTLY, 1)]
    );
    assert_eq!(
        session.compiler_options,
        [
            CompilerOption::string(COMPILER_OPTION_EMIT_REFLECTION_JSON, "reflection.json"),
            CompilerOption::int(COMPILER_OPTION_LANGUAGE, SourceLanguage::HLSL.as_raw()),
        ]
    );

    assert_eq!(
        CompilerOption::optimization(OptimizationLevel::HIGH),
        CompilerOption::int(CompilerOptionName::OPTIMIZATION, 2)
    );
    assert_eq!(
        CompilerOption::debug_information(DebugInfoLevel::STANDARD),
        CompilerOption::int(CompilerOptionName::DEBUG_INFORMATION, 2)
    );
    assert_eq!(
        CompilerOption::debug_information_format(DebugInfoFormat::DWARF),
        CompilerOption::int(CompilerOptionName::DEBUG_INFORMATION_FORMAT, 5)
    );
    assert_eq!(
        CompilerOption::capability("spirv_1_3"),
        CompilerOption::string(CompilerOptionName::CAPABILITY, "spirv_1_3")
    );
    assert_eq!(
        CompilerOption::denormal_mode_fp16(FpDenormalMode::PRESERVE),
        CompilerOption::int(CompilerOptionName::DENORMAL_MODE_FP16, 1)
    );
    assert_eq!(
        CompilerOption::denormal_mode_fp32(SLANG_FP_DENORM_MODE_FTZ),
        CompilerOption::int(CompilerOptionName::DENORMAL_MODE_FP32, 2)
    );
    assert_eq!(
        CompilerOption::denormal_mode_fp64(FpDenormalMode::ANY),
        CompilerOption::int(CompilerOptionName::DENORMAL_MODE_FP64, 0)
    );
    assert_eq!(
        CompilerOption::warning_level(SLANG_WARNING_LEVEL_EXTRA),
        CompilerOption::int(CompilerOptionName::WARNING_LEVEL, 2)
    );
    assert_eq!(
        CompilerOption::warning_level(WarningLevel::PEDANTIC),
        CompilerOption::int(CompilerOptionName::WARNING_LEVEL, 3)
    );
    assert_eq!(
        CompilerOption::warnings_as_errors("all"),
        CompilerOption::string(CompilerOptionName::WARNINGS_AS_ERRORS, "all")
    );
    assert_eq!(
        CompilerOption::disable_warnings("39001,41012"),
        CompilerOption::string(CompilerOptionName::DISABLE_WARNINGS, "39001,41012")
    );
    assert_eq!(
        CompilerOption::enable_warning("39001"),
        CompilerOption::string(CompilerOptionName::ENABLE_WARNING, "39001")
    );
    assert_eq!(
        CompilerOption::disable_warning("41012"),
        CompilerOption::string(CompilerOptionName::DISABLE_WARNING, "41012")
    );
    assert_eq!(
        CompilerOption::vulkan_bind_shift(VulkanRegisterClass::ConstantBuffer, 2, 10).unwrap(),
        CompilerOption::int_pair(CompilerOptionName::VULKAN_BIND_SHIFT, (3 << 24) | 2, 10)
    );
    assert_eq!(
        CompilerOption::vulkan_bind_shift_all(VulkanRegisterClass::ShaderResource, 4).unwrap(),
        CompilerOption::int_pair(CompilerOptionName::VULKAN_BIND_SHIFT_ALL, 2, 4)
    );
    assert_eq!(
        CompilerOption::vulkan_bind_globals(5, 1).unwrap(),
        CompilerOption::int_pair(CompilerOptionName::VULKAN_BIND_GLOBALS, 5, 1)
    );
    assert_eq!(
        CompilerOption::vulkan_bind_shift(VulkanRegisterClass::Sampler, 0x0100_0000, 0)
            .unwrap_err()
            .status(),
        SLANG_E_INVALID_ARG
    );
    assert_eq!(
        CompilerOption::vulkan_bind_shift(VulkanRegisterClass::UnorderedAccess, 0, i32::MIN)
            .unwrap_err()
            .status(),
        SLANG_E_INVALID_ARG
    );
    assert_eq!(
        CompilerOption::vulkan_bind_shift_all(VulkanRegisterClass::Sampler, i32::MIN)
            .unwrap_err()
            .status(),
        SLANG_E_INVALID_ARG
    );
    assert_eq!(
        CompilerOption::vulkan_bind_globals((i32::MAX as u32) + 1, 0)
            .unwrap_err()
            .status(),
        SLANG_E_INVALID_ARG
    );
    assert_eq!(
        COMPILER_OPTION_VULKAN_USE_ENTRY_POINT_NAME,
        CompilerOptionName::VULKAN_USE_ENTRY_POINT_NAME
    );

    assert_eq!(
        ResourceShape::TEXTURE_2D_ARRAY.base_shape(),
        ResourceShape::TEXTURE_2D
    );
    assert_ne!(
        ResourceShape::TEXTURE_3D.base_shape(),
        ResourceShape::TEXTURE_2D
    );
    assert!(ResourceShape::TEXTURE_2D_ARRAY.has_ext_flag(ResourceShape::TEXTURE_ARRAY_FLAG));
    assert!(!ResourceShape::TEXTURE_3D.has_ext_flag(ResourceShape::TEXTURE_2D));
}

#[test]
fn virtual_file_system_can_return_safe_crate_status_codes() {
    let file_system = |path: &str| -> Result<Vec<u8>, SlangResult> {
        match path {
            "shared.hlsl" => Ok(b"float value;".to_vec()),
            _ => Err(SLANG_E_NOT_FOUND),
        }
    };

    assert_eq!(
        file_system.load_file("shared.hlsl"),
        Ok(b"float value;".to_vec())
    );
    assert_eq!(
        file_system.load_file("missing.hlsl"),
        Err(SLANG_E_NOT_FOUND)
    );
}
