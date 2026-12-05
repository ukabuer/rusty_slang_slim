use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign};

use slang_slim_sys as sys;

macro_rules! define_typed_scalar {
    (
        $(#[$meta:meta])*
        pub struct $name:ident($raw:ty);
    ) => {
        $(#[$meta])*
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        pub struct $name($raw);

        impl $name {
            /// Wraps a raw upstream Slang scalar value.
            pub const fn from_raw(raw: $raw) -> Self {
                Self(raw)
            }

            /// Returns the underlying raw Slang scalar value.
            pub const fn as_raw(self) -> $raw {
                self.0
            }
        }

        impl From<$name> for $raw {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

macro_rules! impl_bitflag_ops {
    ($name:ident, $raw:ty) => {
        impl $name {
            /// Returns whether all bits in `other` are set in `self`.
            pub const fn contains(self, other: Self) -> bool {
                (self.0 & other.0) == other.0
            }

            /// Returns whether no flag bits are set.
            pub const fn is_empty(self) -> bool {
                self.0 == 0
            }
        }

        impl BitOr for $name {
            type Output = Self;

            fn bitor(self, rhs: Self) -> Self::Output {
                Self(self.0 | rhs.0)
            }
        }

        impl BitOrAssign for $name {
            fn bitor_assign(&mut self, rhs: Self) {
                self.0 |= rhs.0;
            }
        }

        impl BitAnd for $name {
            type Output = Self;

            fn bitand(self, rhs: Self) -> Self::Output {
                Self(self.0 & rhs.0)
            }
        }

        impl BitAndAssign for $name {
            fn bitand_assign(&mut self, rhs: Self) {
                self.0 &= rhs.0;
            }
        }
    };
}

define_typed_scalar! {
    /// A Slang language version identifier.
    pub struct LanguageVersion(u32);
}

impl LanguageVersion {
    pub const UNKNOWN: Self = Self(sys::SLANG_LANGUAGE_VERSION_UNKNOWN);
    pub const LEGACY: Self = Self(sys::SLANG_LANGUAGE_VERSION_LEGACY);
    pub const V202A: Self = Self(sys::SLANG_LANGUAGE_VERSION_202A);
    pub const V2025: Self = Self(sys::SLANG_LANGUAGE_VERSION_2025);
    pub const V202B: Self = Self(sys::SLANG_LANGUAGE_VERSION_202B);
    pub const V2026: Self = Self(sys::SLANG_LANGUAGE_VERSION_2026);
    pub const V202C: Self = Self(sys::SLANG_LANGUAGE_VERSION_202C);
    pub const DEFAULT: Self = Self(sys::SLANG_LANGUAGE_VERSION_DEFAULT);
    pub const LATEST: Self = Self(sys::SLANG_LANGUAGE_VERSION_LATEST);
    pub const NEXT: Self = Self(sys::SLANG_LANGUAGE_VERSION_NEXT);
}

impl Default for LanguageVersion {
    fn default() -> Self {
        Self::DEFAULT
    }
}

define_typed_scalar! {
    /// A target profile identifier returned by [`crate::GlobalSession::find_profile`].
    pub struct ProfileId(sys::SlangProfileID);
}

impl ProfileId {
    pub const UNKNOWN: Self = Self(sys::SLANG_PROFILE_UNKNOWN);
}

impl Default for ProfileId {
    fn default() -> Self {
        Self::UNKNOWN
    }
}

define_typed_scalar! {
    /// A Slang code-generation target format.
    pub struct CompileTarget(sys::SlangCompileTarget);
}

impl CompileTarget {
    pub const UNKNOWN: Self = Self(sys::SLANG_TARGET_UNKNOWN);
    pub const NONE: Self = Self(sys::SLANG_TARGET_NONE);
    pub const GLSL: Self = Self(sys::SLANG_GLSL);
    pub const GLSL_VULKAN_DEPRECATED: Self = Self(sys::SLANG_GLSL_VULKAN_DEPRECATED);
    pub const GLSL_VULKAN_ONE_DESC_DEPRECATED: Self =
        Self(sys::SLANG_GLSL_VULKAN_ONE_DESC_DEPRECATED);
    pub const HLSL: Self = Self(sys::SLANG_HLSL);
    pub const SPIRV: Self = Self(sys::SLANG_SPIRV);
    pub const SPIRV_ASM: Self = Self(sys::SLANG_SPIRV_ASM);
    pub const DXBC: Self = Self(sys::SLANG_DXBC);
    pub const DXBC_ASM: Self = Self(sys::SLANG_DXBC_ASM);
    pub const DXIL: Self = Self(sys::SLANG_DXIL);
    pub const DXIL_ASM: Self = Self(sys::SLANG_DXIL_ASM);
    pub const C_SOURCE: Self = Self(sys::SLANG_C_SOURCE);
    pub const CPP_SOURCE: Self = Self(sys::SLANG_CPP_SOURCE);
    pub const HOST_EXECUTABLE: Self = Self(sys::SLANG_HOST_EXECUTABLE);
    pub const SHADER_SHARED_LIBRARY: Self = Self(sys::SLANG_SHADER_SHARED_LIBRARY);
    pub const SHADER_HOST_CALLABLE: Self = Self(sys::SLANG_SHADER_HOST_CALLABLE);
    pub const CUDA_SOURCE: Self = Self(sys::SLANG_CUDA_SOURCE);
    pub const PTX: Self = Self(sys::SLANG_PTX);
    pub const CUDA_OBJECT_CODE: Self = Self(sys::SLANG_CUDA_OBJECT_CODE);
    pub const OBJECT_CODE: Self = Self(sys::SLANG_OBJECT_CODE);
    pub const HOST_CPP_SOURCE: Self = Self(sys::SLANG_HOST_CPP_SOURCE);
    pub const HOST_HOST_CALLABLE: Self = Self(sys::SLANG_HOST_HOST_CALLABLE);
    pub const CPP_PYTORCH_BINDING: Self = Self(sys::SLANG_CPP_PYTORCH_BINDING);
    pub const METAL: Self = Self(sys::SLANG_METAL);
    pub const METAL_LIB: Self = Self(sys::SLANG_METAL_LIB);
    pub const METAL_LIB_ASM: Self = Self(sys::SLANG_METAL_LIB_ASM);
    pub const HOST_SHARED_LIBRARY: Self = Self(sys::SLANG_HOST_SHARED_LIBRARY);
    pub const WGSL: Self = Self(sys::SLANG_WGSL);
    pub const WGSL_SPIRV_ASM: Self = Self(sys::SLANG_WGSL_SPIRV_ASM);
    pub const WGSL_SPIRV: Self = Self(sys::SLANG_WGSL_SPIRV);
    pub const HOST_VM: Self = Self(sys::SLANG_HOST_VM);
    pub const CPP_HEADER: Self = Self(sys::SLANG_CPP_HEADER);
    pub const CUDA_HEADER: Self = Self(sys::SLANG_CUDA_HEADER);
    pub const HOST_OBJECT_CODE: Self = Self(sys::SLANG_HOST_OBJECT_CODE);
    pub const HOST_LLVM_IR: Self = Self(sys::SLANG_HOST_LLVM_IR);
    pub const SHADER_LLVM_IR: Self = Self(sys::SLANG_SHADER_LLVM_IR);
}

define_typed_scalar! {
    /// Bitmask of target-specific Slang compilation flags.
    pub struct TargetFlags(sys::SlangTargetFlags);
}

impl TargetFlags {
    pub const NONE: Self = Self(0);
    pub const PARAMETER_BLOCKS_USE_REGISTER_SPACES: Self =
        Self(sys::SLANG_TARGET_FLAG_PARAMETER_BLOCKS_USE_REGISTER_SPACES);
    pub const GENERATE_WHOLE_PROGRAM: Self = Self(sys::SLANG_TARGET_FLAG_GENERATE_WHOLE_PROGRAM);
    pub const DUMP_IR: Self = Self(sys::SLANG_TARGET_FLAG_DUMP_IR);
    pub const GENERATE_SPIRV_DIRECTLY: Self = Self(sys::SLANG_TARGET_FLAG_GENERATE_SPIRV_DIRECTLY);
    pub const DEFAULT: Self = Self(sys::K_DEFAULT_TARGET_FLAGS);
}

impl Default for TargetFlags {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl_bitflag_ops!(TargetFlags, sys::SlangTargetFlags);

define_typed_scalar! {
    /// Floating-point code-generation mode for a target.
    pub struct FloatingPointMode(sys::SlangFloatingPointMode);
}

impl FloatingPointMode {
    pub const DEFAULT: Self = Self(sys::SLANG_FLOATING_POINT_MODE_DEFAULT);
    pub const FAST: Self = Self(sys::SLANG_FLOATING_POINT_MODE_FAST);
    pub const PRECISE: Self = Self(sys::SLANG_FLOATING_POINT_MODE_PRECISE);
}

impl Default for FloatingPointMode {
    fn default() -> Self {
        Self::DEFAULT
    }
}

define_typed_scalar! {
    /// Floating-point denormal handling mode for a target.
    pub struct FpDenormalMode(sys::SlangFpDenormalMode);
}

impl FpDenormalMode {
    pub const ANY: Self = Self(sys::SLANG_FP_DENORM_MODE_ANY);
    pub const PRESERVE: Self = Self(sys::SLANG_FP_DENORM_MODE_PRESERVE);
    pub const FTZ: Self = Self(sys::SLANG_FP_DENORM_MODE_FTZ);
}

impl Default for FpDenormalMode {
    fn default() -> Self {
        Self::ANY
    }
}

define_typed_scalar! {
    /// Line-directive mode for emitted source targets.
    pub struct LineDirectiveMode(sys::SlangLineDirectiveMode);
}

impl LineDirectiveMode {
    pub const DEFAULT: Self = Self(sys::SLANG_LINE_DIRECTIVE_MODE_DEFAULT);
    pub const NONE: Self = Self(sys::SLANG_LINE_DIRECTIVE_MODE_NONE);
    pub const STANDARD: Self = Self(sys::SLANG_LINE_DIRECTIVE_MODE_STANDARD);
    pub const GLSL: Self = Self(sys::SLANG_LINE_DIRECTIVE_MODE_GLSL);
    pub const SOURCE_MAP: Self = Self(sys::SLANG_LINE_DIRECTIVE_MODE_SOURCE_MAP);
}

impl Default for LineDirectiveMode {
    fn default() -> Self {
        Self::DEFAULT
    }
}

define_typed_scalar! {
    /// Matrix storage layout mode.
    pub struct MatrixLayoutMode(sys::SlangMatrixLayoutMode);
}

impl MatrixLayoutMode {
    pub const UNKNOWN: Self = Self(sys::SLANG_MATRIX_LAYOUT_MODE_UNKNOWN);
    pub const ROW_MAJOR: Self = Self(sys::SLANG_MATRIX_LAYOUT_ROW_MAJOR);
    pub const COLUMN_MAJOR: Self = Self(sys::SLANG_MATRIX_LAYOUT_COLUMN_MAJOR);
}

impl Default for MatrixLayoutMode {
    fn default() -> Self {
        Self::ROW_MAJOR
    }
}

define_typed_scalar! {
    /// Debug information verbosity emitted for a target.
    pub struct DebugInfoLevel(sys::SlangDebugInfoLevel);
}

impl DebugInfoLevel {
    pub const NONE: Self = Self(sys::SLANG_DEBUG_INFO_LEVEL_NONE);
    pub const MINIMAL: Self = Self(sys::SLANG_DEBUG_INFO_LEVEL_MINIMAL);
    pub const STANDARD: Self = Self(sys::SLANG_DEBUG_INFO_LEVEL_STANDARD);
    pub const MAXIMAL: Self = Self(sys::SLANG_DEBUG_INFO_LEVEL_MAXIMAL);
}

impl Default for DebugInfoLevel {
    fn default() -> Self {
        Self::NONE
    }
}

define_typed_scalar! {
    /// Debug information container format emitted for a target.
    pub struct DebugInfoFormat(sys::SlangDebugInfoFormat);
}

impl DebugInfoFormat {
    pub const DEFAULT: Self = Self(sys::SLANG_DEBUG_INFO_FORMAT_DEFAULT);
    pub const C7: Self = Self(sys::SLANG_DEBUG_INFO_FORMAT_C7);
    pub const PDB: Self = Self(sys::SLANG_DEBUG_INFO_FORMAT_PDB);
    pub const STABS: Self = Self(sys::SLANG_DEBUG_INFO_FORMAT_STABS);
    pub const COFF: Self = Self(sys::SLANG_DEBUG_INFO_FORMAT_COFF);
    pub const DWARF: Self = Self(sys::SLANG_DEBUG_INFO_FORMAT_DWARF);
}

impl Default for DebugInfoFormat {
    fn default() -> Self {
        Self::DEFAULT
    }
}

define_typed_scalar! {
    /// Shader compiler optimization level.
    pub struct OptimizationLevel(sys::SlangOptimizationLevel);
}

impl OptimizationLevel {
    pub const NONE: Self = Self(sys::SLANG_OPTIMIZATION_LEVEL_NONE);
    pub const DEFAULT: Self = Self(sys::SLANG_OPTIMIZATION_LEVEL_DEFAULT);
    pub const HIGH: Self = Self(sys::SLANG_OPTIMIZATION_LEVEL_HIGH);
    pub const MAXIMAL: Self = Self(sys::SLANG_OPTIMIZATION_LEVEL_MAXIMAL);
}

impl Default for OptimizationLevel {
    fn default() -> Self {
        Self::DEFAULT
    }
}

define_typed_scalar! {
    /// Independent compiler warning group enabled via [`crate::CompilerOption::warning_level`].
    pub struct WarningLevel(sys::SlangWarningLevel);
}

impl WarningLevel {
    pub const DEFAULT: Self = Self(sys::SLANG_WARNING_LEVEL_DEFAULT);
    pub const ALL: Self = Self(sys::SLANG_WARNING_LEVEL_ALL);
    pub const EXTRA: Self = Self(sys::SLANG_WARNING_LEVEL_EXTRA);
    pub const PEDANTIC: Self = Self(sys::SLANG_WARNING_LEVEL_PEDANTIC);
}

impl Default for WarningLevel {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// HLSL register class used by Vulkan binding-shift compiler options
/// (`-fvk-{u|s|t|b}-shift`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum VulkanRegisterClass {
    /// Unordered access view (`u` register).
    UnorderedAccess = 0,
    /// Sampler (`s` register).
    Sampler = 1,
    /// Shader resource (`t` register).
    ShaderResource = 2,
    /// Constant buffer (`b` register).
    ConstantBuffer = 3,
}

impl VulkanRegisterClass {
    /// Returns the raw Slang `HLSLToVulkanLayoutOptions::Kind` discriminant.
    pub const fn as_raw(self) -> u8 {
        self as u8
    }
}

define_typed_scalar! {
    /// Bitmask of session creation flags.
    pub struct SessionFlags(sys::SessionFlags);
}

impl SessionFlags {
    pub const NONE: Self = Self(sys::K_SESSION_FLAGS_NONE);
}

impl Default for SessionFlags {
    fn default() -> Self {
        Self::NONE
    }
}

impl_bitflag_ops!(SessionFlags, sys::SessionFlags);

define_typed_scalar! {
    /// A shader pipeline stage.
    pub struct Stage(sys::SlangStage);
}

impl Stage {
    pub const NONE: Self = Self(sys::SLANG_STAGE_NONE);
    pub const VERTEX: Self = Self(sys::SLANG_STAGE_VERTEX);
    pub const HULL: Self = Self(sys::SLANG_STAGE_HULL);
    pub const DOMAIN: Self = Self(sys::SLANG_STAGE_DOMAIN);
    pub const GEOMETRY: Self = Self(sys::SLANG_STAGE_GEOMETRY);
    pub const FRAGMENT: Self = Self(sys::SLANG_STAGE_FRAGMENT);
    pub const PIXEL: Self = Self(sys::SLANG_STAGE_PIXEL);
    pub const COMPUTE: Self = Self(sys::SLANG_STAGE_COMPUTE);
    pub const RAY_GENERATION: Self = Self(sys::SLANG_STAGE_RAY_GENERATION);
    pub const INTERSECTION: Self = Self(sys::SLANG_STAGE_INTERSECTION);
    pub const ANY_HIT: Self = Self(sys::SLANG_STAGE_ANY_HIT);
    pub const CLOSEST_HIT: Self = Self(sys::SLANG_STAGE_CLOSEST_HIT);
    pub const MISS: Self = Self(sys::SLANG_STAGE_MISS);
    pub const CALLABLE: Self = Self(sys::SLANG_STAGE_CALLABLE);
    pub const MESH: Self = Self(sys::SLANG_STAGE_MESH);
    pub const AMPLIFICATION: Self = Self(sys::SLANG_STAGE_AMPLIFICATION);
    pub const DISPATCH: Self = Self(sys::SLANG_STAGE_DISPATCH);
    pub const NODE: Self = Self(sys::SLANG_STAGE_NODE);
}

define_typed_scalar! {
    /// A shader input source language dialect.
    pub struct SourceLanguage(sys::SlangSourceLanguage);
}

impl SourceLanguage {
    pub const UNKNOWN: Self = Self(sys::SLANG_SOURCE_LANGUAGE_UNKNOWN);
    pub const SLANG: Self = Self(sys::SLANG_SOURCE_LANGUAGE_SLANG);
    pub const HLSL: Self = Self(sys::SLANG_SOURCE_LANGUAGE_HLSL);
    pub const GLSL: Self = Self(sys::SLANG_SOURCE_LANGUAGE_GLSL);
    pub const C: Self = Self(sys::SLANG_SOURCE_LANGUAGE_C);
    pub const CPP: Self = Self(sys::SLANG_SOURCE_LANGUAGE_CPP);
    pub const CUDA: Self = Self(sys::SLANG_SOURCE_LANGUAGE_CUDA);
    pub const SPIRV: Self = Self(sys::SLANG_SOURCE_LANGUAGE_SPIRV);
    pub const METAL: Self = Self(sys::SLANG_SOURCE_LANGUAGE_METAL);
    pub const WGSL: Self = Self(sys::SLANG_SOURCE_LANGUAGE_WGSL);
    pub const LLVM: Self = Self(sys::SLANG_SOURCE_LANGUAGE_LLVM);
}

define_typed_scalar! {
    /// A Slang compiler option identifier.
    ///
    /// Use the predefined constants or [`CompilerOptionName::from_raw`] to pass
    /// any upstream `slang::CompilerOptionName` numeric identifier.
    pub struct CompilerOptionName(sys::CompilerOptionName);
}

impl CompilerOptionName {
    pub const LANGUAGE: Self = Self(sys::COMPILER_OPTION_LANGUAGE);
    pub const MATRIX_LAYOUT_COLUMN: Self = Self(sys::COMPILER_OPTION_MATRIX_LAYOUT_COLUMN);
    pub const MATRIX_LAYOUT_ROW: Self = Self(sys::COMPILER_OPTION_MATRIX_LAYOUT_ROW);
    /// Boolean option. Note that some Slang paths check option presence rather
    /// than its integer value; omit this option when zero-initialization is not desired.
    pub const ZERO_INITIALIZE: Self = Self(sys::COMPILER_OPTION_ZERO_INITIALIZE);
    /// String option (`stringValue0`): comma-separated warning names/IDs or `"all"`.
    pub const WARNINGS_AS_ERRORS: Self = Self(sys::COMPILER_OPTION_WARNINGS_AS_ERRORS);
    /// String option (`stringValue0`): comma-separated warning names or numeric ID strings.
    pub const DISABLE_WARNINGS: Self = Self(sys::COMPILER_OPTION_DISABLE_WARNINGS);
    /// String option (`stringValue0`): single warning name or numeric ID string.
    pub const ENABLE_WARNING: Self = Self(sys::COMPILER_OPTION_ENABLE_WARNING);
    /// String option (`stringValue0`): single warning name or numeric ID string.
    pub const DISABLE_WARNING: Self = Self(sys::COMPILER_OPTION_DISABLE_WARNING);
    pub const SKIP_SPIRV_VALIDATION: Self = Self(sys::COMPILER_OPTION_SKIP_SPIRV_VALIDATION);
    pub const MINIMUM_SLANG_OPTIMIZATION: Self =
        Self(sys::COMPILER_OPTION_MINIMUM_SLANG_OPTIMIZATION);
    pub const PRESERVE_PARAMETERS: Self = Self(sys::COMPILER_OPTION_PRESERVE_PARAMETERS);
    pub const CAPABILITY: Self = Self(sys::COMPILER_OPTION_CAPABILITY);
    pub const DEFAULT_IMAGE_FORMAT_UNKNOWN: Self =
        Self(sys::COMPILER_OPTION_DEFAULT_IMAGE_FORMAT_UNKNOWN);
    pub const FLOATING_POINT_MODE: Self = Self(sys::COMPILER_OPTION_FLOATING_POINT_MODE);
    pub const DEBUG_INFORMATION: Self = Self(sys::COMPILER_OPTION_DEBUG_INFORMATION);
    pub const LINE_DIRECTIVE_MODE: Self = Self(sys::COMPILER_OPTION_LINE_DIRECTIVE_MODE);
    pub const OPTIMIZATION: Self = Self(sys::COMPILER_OPTION_OPTIMIZATION);
    pub const OBFUSCATE: Self = Self(sys::COMPILER_OPTION_OBFUSCATE);
    pub const VULKAN_BIND_SHIFT: Self = Self(sys::COMPILER_OPTION_VULKAN_BIND_SHIFT);
    pub const VULKAN_BIND_GLOBALS: Self = Self(sys::COMPILER_OPTION_VULKAN_BIND_GLOBALS);
    pub const VULKAN_INVERT_Y: Self = Self(sys::COMPILER_OPTION_VULKAN_INVERT_Y);
    pub const VULKAN_USE_DX_POSITION_W: Self = Self(sys::COMPILER_OPTION_VULKAN_USE_DX_POSITION_W);
    pub const VULKAN_USE_ENTRY_POINT_NAME: Self =
        Self(sys::COMPILER_OPTION_VULKAN_USE_ENTRY_POINT_NAME);
    pub const VULKAN_USE_GL_LAYOUT: Self = Self(sys::COMPILER_OPTION_VULKAN_USE_GL_LAYOUT);
    pub const VULKAN_EMIT_REFLECTION: Self = Self(sys::COMPILER_OPTION_VULKAN_EMIT_REFLECTION);
    pub const GLSL_FORCE_SCALAR_LAYOUT: Self = Self(sys::COMPILER_OPTION_GLSL_FORCE_SCALAR_LAYOUT);
    pub const ENABLE_EFFECT_ANNOTATIONS: Self =
        Self(sys::COMPILER_OPTION_ENABLE_EFFECT_ANNOTATIONS);
    /// Boolean option. Setting this to `0` selects the glslang SPIR-V path,
    /// which is not enabled in the slim build; keep the default (`1`). Note
    /// that a session-level value can be overridden by [`TargetFlags::GENERATE_SPIRV_DIRECTLY`]
    /// in [`crate::TargetDesc::flags`].
    pub const EMIT_SPIRV_DIRECTLY: Self = Self(sys::COMPILER_OPTION_EMIT_SPIRV_DIRECTLY);
    pub const NO_MANGLE: Self = Self(sys::COMPILER_OPTION_NO_MANGLE);
    pub const ALLOW_GLSL: Self = Self(sys::COMPILER_OPTION_ALLOW_GLSL);
    pub const BINDLESS_SPACE_INDEX: Self = Self(sys::COMPILER_OPTION_BINDLESS_SPACE_INDEX);
    pub const LANGUAGE_VERSION: Self = Self(sys::COMPILER_OPTION_LANGUAGE_VERSION);
    /// String option (`stringValue0`): output file path for Slang's legacy
    /// end-to-end compile request. Prefer [`crate::ProgramLayout::to_json_string`]
    /// or [`crate::ProgramLayout::to_json_blob`] with this wrapper.
    pub const EMIT_REFLECTION_JSON: Self = Self(sys::COMPILER_OPTION_EMIT_REFLECTION_JSON);
    pub const DEBUG_INFORMATION_FORMAT: Self = Self(sys::COMPILER_OPTION_DEBUG_INFORMATION_FORMAT);
    pub const VULKAN_BIND_SHIFT_ALL: Self = Self(sys::COMPILER_OPTION_VULKAN_BIND_SHIFT_ALL);
    pub const GENERATE_WHOLE_PROGRAM: Self = Self(sys::COMPILER_OPTION_GENERATE_WHOLE_PROGRAM);
    pub const FORCE_DX_LAYOUT: Self = Self(sys::COMPILER_OPTION_FORCE_DX_LAYOUT);
    pub const DENORMAL_MODE_FP16: Self = Self(sys::COMPILER_OPTION_DENORMAL_MODE_FP16);
    pub const DENORMAL_MODE_FP32: Self = Self(sys::COMPILER_OPTION_DENORMAL_MODE_FP32);
    pub const DENORMAL_MODE_FP64: Self = Self(sys::COMPILER_OPTION_DENORMAL_MODE_FP64);
    pub const FORCE_C_LAYOUT: Self = Self(sys::COMPILER_OPTION_FORCE_C_LAYOUT);
    pub const WARNING_LEVEL: Self = Self(sys::COMPILER_OPTION_WARNING_LEVEL);
    /// Boolean option. Requires a non-[`DebugInfoLevel::NONE`] debug information level;
    /// for [`DebugInfoLevel::MINIMAL`] SPIR-V source embedding, set this on
    /// [`crate::SessionDesc`] so Slang's IR lowering retains source text.
    pub const DEBUG_INFO_INCLUDE_SOURCE: Self =
        Self(sys::COMPILER_OPTION_DEBUG_INFO_INCLUDE_SOURCE);
    pub const ENABLE_EXTENDED_HLSL_BACKWARDS_COMPATIBILITY: Self =
        Self(sys::COMPILER_OPTION_ENABLE_EXTENDED_HLSL_BACKWARDS_COMPATIBILITY);
    pub const HLSL_METHODS_MUTATING_BY_DEFAULT: Self =
        Self(sys::COMPILER_OPTION_HLSL_METHODS_MUTATING_BY_DEFAULT);
}

define_typed_scalar! {
    /// Kind of a reflected Slang type.
    pub struct TypeKind(sys::SlangTypeKind);
}

impl TypeKind {
    pub const NONE: Self = Self(sys::SLANG_TYPE_KIND_NONE);
    pub const STRUCT: Self = Self(sys::SLANG_TYPE_KIND_STRUCT);
    pub const ARRAY: Self = Self(sys::SLANG_TYPE_KIND_ARRAY);
    pub const MATRIX: Self = Self(sys::SLANG_TYPE_KIND_MATRIX);
    pub const VECTOR: Self = Self(sys::SLANG_TYPE_KIND_VECTOR);
    pub const SCALAR: Self = Self(sys::SLANG_TYPE_KIND_SCALAR);
    pub const CONSTANT_BUFFER: Self = Self(sys::SLANG_TYPE_KIND_CONSTANT_BUFFER);
    pub const RESOURCE: Self = Self(sys::SLANG_TYPE_KIND_RESOURCE);
    pub const SAMPLER_STATE: Self = Self(sys::SLANG_TYPE_KIND_SAMPLER_STATE);
    pub const TEXTURE_BUFFER: Self = Self(sys::SLANG_TYPE_KIND_TEXTURE_BUFFER);
    pub const SHADER_STORAGE_BUFFER: Self = Self(sys::SLANG_TYPE_KIND_SHADER_STORAGE_BUFFER);
    pub const PARAMETER_BLOCK: Self = Self(sys::SLANG_TYPE_KIND_PARAMETER_BLOCK);
    pub const GENERIC_TYPE_PARAMETER: Self = Self(sys::SLANG_TYPE_KIND_GENERIC_TYPE_PARAMETER);
    pub const INTERFACE: Self = Self(sys::SLANG_TYPE_KIND_INTERFACE);
    pub const OUTPUT_STREAM: Self = Self(sys::SLANG_TYPE_KIND_OUTPUT_STREAM);
    pub const MESH_OUTPUT: Self = Self(sys::SLANG_TYPE_KIND_MESH_OUTPUT);
    pub const SPECIALIZED: Self = Self(sys::SLANG_TYPE_KIND_SPECIALIZED);
    pub const FEEDBACK: Self = Self(sys::SLANG_TYPE_KIND_FEEDBACK);
    pub const POINTER: Self = Self(sys::SLANG_TYPE_KIND_POINTER);
    pub const DYNAMIC_RESOURCE: Self = Self(sys::SLANG_TYPE_KIND_DYNAMIC_RESOURCE);
    pub const ENUM: Self = Self(sys::SLANG_TYPE_KIND_ENUM);
}

define_typed_scalar! {
    /// Scalar element type of a reflected Slang type.
    pub struct ScalarType(sys::SlangScalarType);
}

impl ScalarType {
    pub const NONE: Self = Self(sys::SLANG_SCALAR_TYPE_NONE);
    pub const VOID: Self = Self(sys::SLANG_SCALAR_TYPE_VOID);
    pub const BOOL: Self = Self(sys::SLANG_SCALAR_TYPE_BOOL);
    pub const INT32: Self = Self(sys::SLANG_SCALAR_TYPE_INT32);
    pub const UINT32: Self = Self(sys::SLANG_SCALAR_TYPE_UINT32);
    pub const INT64: Self = Self(sys::SLANG_SCALAR_TYPE_INT64);
    pub const UINT64: Self = Self(sys::SLANG_SCALAR_TYPE_UINT64);
    pub const FLOAT16: Self = Self(sys::SLANG_SCALAR_TYPE_FLOAT16);
    pub const FLOAT32: Self = Self(sys::SLANG_SCALAR_TYPE_FLOAT32);
    pub const FLOAT64: Self = Self(sys::SLANG_SCALAR_TYPE_FLOAT64);
    pub const INT8: Self = Self(sys::SLANG_SCALAR_TYPE_INT8);
    pub const UINT8: Self = Self(sys::SLANG_SCALAR_TYPE_UINT8);
    pub const INT16: Self = Self(sys::SLANG_SCALAR_TYPE_INT16);
    pub const UINT16: Self = Self(sys::SLANG_SCALAR_TYPE_UINT16);
    pub const INTPTR: Self = Self(sys::SLANG_SCALAR_TYPE_INTPTR);
    pub const UINTPTR: Self = Self(sys::SLANG_SCALAR_TYPE_UINTPTR);
    pub const BFLOAT16: Self = Self(sys::SLANG_SCALAR_TYPE_BFLOAT16);
    pub const FLOAT_E4M3: Self = Self(sys::SLANG_SCALAR_TYPE_FLOAT_E4M3);
    pub const FLOAT_E5M2: Self = Self(sys::SLANG_SCALAR_TYPE_FLOAT_E5M2);
}

define_typed_scalar! {
    /// Shape and modifier flags of a reflected resource type.
    pub struct ResourceShape(sys::SlangResourceShape);
}

impl ResourceShape {
    pub const BASE_SHAPE_MASK: Self = Self(sys::SLANG_RESOURCE_BASE_SHAPE_MASK);
    pub const NONE: Self = Self(sys::SLANG_RESOURCE_NONE);
    pub const TEXTURE_1D: Self = Self(sys::SLANG_TEXTURE_1D);
    pub const TEXTURE_2D: Self = Self(sys::SLANG_TEXTURE_2D);
    pub const TEXTURE_3D: Self = Self(sys::SLANG_TEXTURE_3D);
    pub const TEXTURE_CUBE: Self = Self(sys::SLANG_TEXTURE_CUBE);
    pub const TEXTURE_BUFFER: Self = Self(sys::SLANG_TEXTURE_BUFFER);
    pub const STRUCTURED_BUFFER: Self = Self(sys::SLANG_STRUCTURED_BUFFER);
    pub const BYTE_ADDRESS_BUFFER: Self = Self(sys::SLANG_BYTE_ADDRESS_BUFFER);
    pub const UNKNOWN: Self = Self(sys::SLANG_RESOURCE_UNKNOWN);
    pub const ACCELERATION_STRUCTURE: Self = Self(sys::SLANG_ACCELERATION_STRUCTURE);
    pub const TEXTURE_SUBPASS: Self = Self(sys::SLANG_TEXTURE_SUBPASS);
    pub const EXT_SHAPE_MASK: Self = Self(sys::SLANG_RESOURCE_EXT_SHAPE_MASK);
    pub const TEXTURE_FEEDBACK_FLAG: Self = Self(sys::SLANG_TEXTURE_FEEDBACK_FLAG);
    pub const TEXTURE_SHADOW_FLAG: Self = Self(sys::SLANG_TEXTURE_SHADOW_FLAG);
    pub const TEXTURE_ARRAY_FLAG: Self = Self(sys::SLANG_TEXTURE_ARRAY_FLAG);
    pub const TEXTURE_MULTISAMPLE_FLAG: Self = Self(sys::SLANG_TEXTURE_MULTISAMPLE_FLAG);
    pub const TEXTURE_COMBINED_FLAG: Self = Self(sys::SLANG_TEXTURE_COMBINED_FLAG);
    pub const TEXTURE_1D_ARRAY: Self = Self(sys::SLANG_TEXTURE_1D_ARRAY);
    pub const TEXTURE_2D_ARRAY: Self = Self(sys::SLANG_TEXTURE_2D_ARRAY);
    pub const TEXTURE_CUBE_ARRAY: Self = Self(sys::SLANG_TEXTURE_CUBE_ARRAY);
    pub const TEXTURE_2D_MULTISAMPLE: Self = Self(sys::SLANG_TEXTURE_2D_MULTISAMPLE);
    pub const TEXTURE_2D_MULTISAMPLE_ARRAY: Self = Self(sys::SLANG_TEXTURE_2D_MULTISAMPLE_ARRAY);
    pub const TEXTURE_SUBPASS_MULTISAMPLE: Self = Self(sys::SLANG_TEXTURE_SUBPASS_MULTISAMPLE);

    /// Returns only the base resource shape bits.
    pub const fn base_shape(self) -> Self {
        Self(self.0 & sys::SLANG_RESOURCE_BASE_SHAPE_MASK)
    }

    /// Returns only the extended resource modifier flags.
    pub const fn ext_shape(self) -> Self {
        Self(self.0 & sys::SLANG_RESOURCE_EXT_SHAPE_MASK)
    }

    /// Returns whether all extended modifier flags in `flag` are set.
    pub const fn has_ext_flag(self, flag: Self) -> bool {
        (self.0 & sys::SLANG_RESOURCE_EXT_SHAPE_MASK & flag.0) == flag.0
    }
}

define_typed_scalar! {
    /// Access mode of a reflected resource type.
    pub struct ResourceAccess(sys::SlangResourceAccess);
}

impl ResourceAccess {
    pub const NONE: Self = Self(sys::SLANG_RESOURCE_ACCESS_NONE);
    pub const READ: Self = Self(sys::SLANG_RESOURCE_ACCESS_READ);
    pub const READ_WRITE: Self = Self(sys::SLANG_RESOURCE_ACCESS_READ_WRITE);
    pub const RASTER_ORDERED: Self = Self(sys::SLANG_RESOURCE_ACCESS_RASTER_ORDERED);
    pub const APPEND: Self = Self(sys::SLANG_RESOURCE_ACCESS_APPEND);
    pub const CONSUME: Self = Self(sys::SLANG_RESOURCE_ACCESS_CONSUME);
    pub const WRITE: Self = Self(sys::SLANG_RESOURCE_ACCESS_WRITE);
    pub const FEEDBACK: Self = Self(sys::SLANG_RESOURCE_ACCESS_FEEDBACK);
    pub const UNKNOWN: Self = Self(sys::SLANG_RESOURCE_ACCESS_UNKNOWN);
}

define_typed_scalar! {
    /// Binding/layout category for a reflected shader parameter or field.
    pub struct ParameterCategory(sys::SlangParameterCategory);
}

impl ParameterCategory {
    pub const NONE: Self = Self(sys::SLANG_PARAMETER_CATEGORY_NONE);
    pub const MIXED: Self = Self(sys::SLANG_PARAMETER_CATEGORY_MIXED);
    pub const CONSTANT_BUFFER: Self = Self(sys::SLANG_PARAMETER_CATEGORY_CONSTANT_BUFFER);
    pub const SHADER_RESOURCE: Self = Self(sys::SLANG_PARAMETER_CATEGORY_SHADER_RESOURCE);
    pub const UNORDERED_ACCESS: Self = Self(sys::SLANG_PARAMETER_CATEGORY_UNORDERED_ACCESS);
    pub const VARYING_INPUT: Self = Self(sys::SLANG_PARAMETER_CATEGORY_VARYING_INPUT);
    pub const VARYING_OUTPUT: Self = Self(sys::SLANG_PARAMETER_CATEGORY_VARYING_OUTPUT);
    pub const SAMPLER_STATE: Self = Self(sys::SLANG_PARAMETER_CATEGORY_SAMPLER_STATE);
    pub const UNIFORM: Self = Self(sys::SLANG_PARAMETER_CATEGORY_UNIFORM);
    pub const DESCRIPTOR_TABLE_SLOT: Self =
        Self(sys::SLANG_PARAMETER_CATEGORY_DESCRIPTOR_TABLE_SLOT);
    pub const SPECIALIZATION_CONSTANT: Self =
        Self(sys::SLANG_PARAMETER_CATEGORY_SPECIALIZATION_CONSTANT);
    pub const PUSH_CONSTANT_BUFFER: Self = Self(sys::SLANG_PARAMETER_CATEGORY_PUSH_CONSTANT_BUFFER);
    pub const REGISTER_SPACE: Self = Self(sys::SLANG_PARAMETER_CATEGORY_REGISTER_SPACE);
    pub const GENERIC: Self = Self(sys::SLANG_PARAMETER_CATEGORY_GENERIC);
    pub const RAY_PAYLOAD: Self = Self(sys::SLANG_PARAMETER_CATEGORY_RAY_PAYLOAD);
    pub const HIT_ATTRIBUTES: Self = Self(sys::SLANG_PARAMETER_CATEGORY_HIT_ATTRIBUTES);
    pub const CALLABLE_PAYLOAD: Self = Self(sys::SLANG_PARAMETER_CATEGORY_CALLABLE_PAYLOAD);
    pub const SHADER_RECORD: Self = Self(sys::SLANG_PARAMETER_CATEGORY_SHADER_RECORD);
    pub const EXISTENTIAL_TYPE_PARAM: Self =
        Self(sys::SLANG_PARAMETER_CATEGORY_EXISTENTIAL_TYPE_PARAM);
    pub const EXISTENTIAL_OBJECT_PARAM: Self =
        Self(sys::SLANG_PARAMETER_CATEGORY_EXISTENTIAL_OBJECT_PARAM);
    pub const SUB_ELEMENT_REGISTER_SPACE: Self =
        Self(sys::SLANG_PARAMETER_CATEGORY_SUB_ELEMENT_REGISTER_SPACE);
    pub const SUBPASS: Self = Self(sys::SLANG_PARAMETER_CATEGORY_SUBPASS);
    pub const METAL_ARGUMENT_BUFFER_ELEMENT: Self =
        Self(sys::SLANG_PARAMETER_CATEGORY_METAL_ARGUMENT_BUFFER_ELEMENT);
    pub const METAL_ATTRIBUTE: Self = Self(sys::SLANG_PARAMETER_CATEGORY_METAL_ATTRIBUTE);
    pub const METAL_PAYLOAD: Self = Self(sys::SLANG_PARAMETER_CATEGORY_METAL_PAYLOAD);
    pub const METAL_BUFFER: Self = Self(sys::SLANG_PARAMETER_CATEGORY_METAL_BUFFER);
    pub const METAL_TEXTURE: Self = Self(sys::SLANG_PARAMETER_CATEGORY_METAL_TEXTURE);
    pub const METAL_SAMPLER: Self = Self(sys::SLANG_PARAMETER_CATEGORY_METAL_SAMPLER);
    pub const VERTEX_INPUT: Self = Self(sys::SLANG_PARAMETER_CATEGORY_VERTEX_INPUT);
    pub const FRAGMENT_OUTPUT: Self = Self(sys::SLANG_PARAMETER_CATEGORY_FRAGMENT_OUTPUT);
}

define_typed_scalar! {
    /// Layout calculation rules for [`crate::ProgramLayout::get_type_layout`].
    pub struct LayoutRules(sys::SlangLayoutRules);
}

impl LayoutRules {
    pub const DEFAULT: Self = Self(sys::SLANG_LAYOUT_RULES_DEFAULT);
    pub const METAL_ARGUMENT_BUFFER_TIER_2: Self =
        Self(sys::SLANG_LAYOUT_RULES_METAL_ARGUMENT_BUFFER_TIER_2);
    pub const DEFAULT_STRUCTURED_BUFFER: Self =
        Self(sys::SLANG_LAYOUT_RULES_DEFAULT_STRUCTURED_BUFFER);
    pub const DEFAULT_CONSTANT_BUFFER: Self = Self(sys::SLANG_LAYOUT_RULES_DEFAULT_CONSTANT_BUFFER);
}

impl Default for LayoutRules {
    fn default() -> Self {
        Self::DEFAULT
    }
}

// Strongly-typed Slang-named constants for callers migrating from raw constants
// or mirroring upstream Slang spelling.
pub const SLANG_LANGUAGE_VERSION_UNKNOWN: LanguageVersion = LanguageVersion::UNKNOWN;
pub const SLANG_LANGUAGE_VERSION_LEGACY: LanguageVersion = LanguageVersion::LEGACY;
pub const SLANG_LANGUAGE_VERSION_202A: LanguageVersion = LanguageVersion::V202A;
pub const SLANG_LANGUAGE_VERSION_2025: LanguageVersion = LanguageVersion::V2025;
pub const SLANG_LANGUAGE_VERSION_202B: LanguageVersion = LanguageVersion::V202B;
pub const SLANG_LANGUAGE_VERSION_2026: LanguageVersion = LanguageVersion::V2026;
pub const SLANG_LANGUAGE_VERSION_202C: LanguageVersion = LanguageVersion::V202C;
pub const SLANG_LANGUAGE_VERSION_DEFAULT: LanguageVersion = LanguageVersion::DEFAULT;
pub const SLANG_LANGUAGE_VERSION_LATEST: LanguageVersion = LanguageVersion::LATEST;
pub const SLANG_LANGUAGE_VERSION_NEXT: LanguageVersion = LanguageVersion::NEXT;

pub const SLANG_PROFILE_UNKNOWN: ProfileId = ProfileId::UNKNOWN;

pub const SLANG_TARGET_UNKNOWN: CompileTarget = CompileTarget::UNKNOWN;
pub const SLANG_TARGET_NONE: CompileTarget = CompileTarget::NONE;
pub const SLANG_GLSL: CompileTarget = CompileTarget::GLSL;
pub const SLANG_GLSL_VULKAN_DEPRECATED: CompileTarget = CompileTarget::GLSL_VULKAN_DEPRECATED;
pub const SLANG_GLSL_VULKAN_ONE_DESC_DEPRECATED: CompileTarget =
    CompileTarget::GLSL_VULKAN_ONE_DESC_DEPRECATED;
pub const SLANG_HLSL: CompileTarget = CompileTarget::HLSL;
pub const SLANG_SPIRV: CompileTarget = CompileTarget::SPIRV;
pub const SLANG_SPIRV_ASM: CompileTarget = CompileTarget::SPIRV_ASM;
pub const SLANG_DXBC: CompileTarget = CompileTarget::DXBC;
pub const SLANG_DXBC_ASM: CompileTarget = CompileTarget::DXBC_ASM;
pub const SLANG_DXIL: CompileTarget = CompileTarget::DXIL;
pub const SLANG_DXIL_ASM: CompileTarget = CompileTarget::DXIL_ASM;
pub const SLANG_C_SOURCE: CompileTarget = CompileTarget::C_SOURCE;
pub const SLANG_CPP_SOURCE: CompileTarget = CompileTarget::CPP_SOURCE;
pub const SLANG_HOST_EXECUTABLE: CompileTarget = CompileTarget::HOST_EXECUTABLE;
pub const SLANG_SHADER_SHARED_LIBRARY: CompileTarget = CompileTarget::SHADER_SHARED_LIBRARY;
pub const SLANG_SHADER_HOST_CALLABLE: CompileTarget = CompileTarget::SHADER_HOST_CALLABLE;
pub const SLANG_CUDA_SOURCE: CompileTarget = CompileTarget::CUDA_SOURCE;
pub const SLANG_PTX: CompileTarget = CompileTarget::PTX;
pub const SLANG_CUDA_OBJECT_CODE: CompileTarget = CompileTarget::CUDA_OBJECT_CODE;
pub const SLANG_OBJECT_CODE: CompileTarget = CompileTarget::OBJECT_CODE;
pub const SLANG_HOST_CPP_SOURCE: CompileTarget = CompileTarget::HOST_CPP_SOURCE;
pub const SLANG_HOST_HOST_CALLABLE: CompileTarget = CompileTarget::HOST_HOST_CALLABLE;
pub const SLANG_CPP_PYTORCH_BINDING: CompileTarget = CompileTarget::CPP_PYTORCH_BINDING;
pub const SLANG_METAL: CompileTarget = CompileTarget::METAL;
pub const SLANG_METAL_LIB: CompileTarget = CompileTarget::METAL_LIB;
pub const SLANG_METAL_LIB_ASM: CompileTarget = CompileTarget::METAL_LIB_ASM;
pub const SLANG_HOST_SHARED_LIBRARY: CompileTarget = CompileTarget::HOST_SHARED_LIBRARY;
pub const SLANG_WGSL: CompileTarget = CompileTarget::WGSL;
pub const SLANG_WGSL_SPIRV_ASM: CompileTarget = CompileTarget::WGSL_SPIRV_ASM;
pub const SLANG_WGSL_SPIRV: CompileTarget = CompileTarget::WGSL_SPIRV;
pub const SLANG_HOST_VM: CompileTarget = CompileTarget::HOST_VM;
pub const SLANG_CPP_HEADER: CompileTarget = CompileTarget::CPP_HEADER;
pub const SLANG_CUDA_HEADER: CompileTarget = CompileTarget::CUDA_HEADER;
pub const SLANG_HOST_OBJECT_CODE: CompileTarget = CompileTarget::HOST_OBJECT_CODE;
pub const SLANG_HOST_LLVM_IR: CompileTarget = CompileTarget::HOST_LLVM_IR;
pub const SLANG_SHADER_LLVM_IR: CompileTarget = CompileTarget::SHADER_LLVM_IR;

pub const SLANG_TARGET_FLAG_PARAMETER_BLOCKS_USE_REGISTER_SPACES: TargetFlags =
    TargetFlags::PARAMETER_BLOCKS_USE_REGISTER_SPACES;
pub const SLANG_TARGET_FLAG_GENERATE_WHOLE_PROGRAM: TargetFlags =
    TargetFlags::GENERATE_WHOLE_PROGRAM;
pub const SLANG_TARGET_FLAG_DUMP_IR: TargetFlags = TargetFlags::DUMP_IR;
pub const SLANG_TARGET_FLAG_GENERATE_SPIRV_DIRECTLY: TargetFlags =
    TargetFlags::GENERATE_SPIRV_DIRECTLY;
pub const K_DEFAULT_TARGET_FLAGS: TargetFlags = TargetFlags::DEFAULT;

pub const SLANG_FLOATING_POINT_MODE_DEFAULT: FloatingPointMode = FloatingPointMode::DEFAULT;
pub const SLANG_FLOATING_POINT_MODE_FAST: FloatingPointMode = FloatingPointMode::FAST;
pub const SLANG_FLOATING_POINT_MODE_PRECISE: FloatingPointMode = FloatingPointMode::PRECISE;

pub const SLANG_FP_DENORM_MODE_ANY: FpDenormalMode = FpDenormalMode::ANY;
pub const SLANG_FP_DENORM_MODE_PRESERVE: FpDenormalMode = FpDenormalMode::PRESERVE;
pub const SLANG_FP_DENORM_MODE_FTZ: FpDenormalMode = FpDenormalMode::FTZ;

pub const SLANG_LINE_DIRECTIVE_MODE_DEFAULT: LineDirectiveMode = LineDirectiveMode::DEFAULT;
pub const SLANG_LINE_DIRECTIVE_MODE_NONE: LineDirectiveMode = LineDirectiveMode::NONE;
pub const SLANG_LINE_DIRECTIVE_MODE_STANDARD: LineDirectiveMode = LineDirectiveMode::STANDARD;
pub const SLANG_LINE_DIRECTIVE_MODE_GLSL: LineDirectiveMode = LineDirectiveMode::GLSL;
pub const SLANG_LINE_DIRECTIVE_MODE_SOURCE_MAP: LineDirectiveMode = LineDirectiveMode::SOURCE_MAP;

pub const SLANG_MATRIX_LAYOUT_MODE_UNKNOWN: MatrixLayoutMode = MatrixLayoutMode::UNKNOWN;
pub const SLANG_MATRIX_LAYOUT_ROW_MAJOR: MatrixLayoutMode = MatrixLayoutMode::ROW_MAJOR;
pub const SLANG_MATRIX_LAYOUT_COLUMN_MAJOR: MatrixLayoutMode = MatrixLayoutMode::COLUMN_MAJOR;

pub const SLANG_DEBUG_INFO_LEVEL_NONE: DebugInfoLevel = DebugInfoLevel::NONE;
pub const SLANG_DEBUG_INFO_LEVEL_MINIMAL: DebugInfoLevel = DebugInfoLevel::MINIMAL;
pub const SLANG_DEBUG_INFO_LEVEL_STANDARD: DebugInfoLevel = DebugInfoLevel::STANDARD;
pub const SLANG_DEBUG_INFO_LEVEL_MAXIMAL: DebugInfoLevel = DebugInfoLevel::MAXIMAL;

pub const SLANG_DEBUG_INFO_FORMAT_DEFAULT: DebugInfoFormat = DebugInfoFormat::DEFAULT;
pub const SLANG_DEBUG_INFO_FORMAT_C7: DebugInfoFormat = DebugInfoFormat::C7;
pub const SLANG_DEBUG_INFO_FORMAT_PDB: DebugInfoFormat = DebugInfoFormat::PDB;
pub const SLANG_DEBUG_INFO_FORMAT_STABS: DebugInfoFormat = DebugInfoFormat::STABS;
pub const SLANG_DEBUG_INFO_FORMAT_COFF: DebugInfoFormat = DebugInfoFormat::COFF;
pub const SLANG_DEBUG_INFO_FORMAT_DWARF: DebugInfoFormat = DebugInfoFormat::DWARF;

pub const SLANG_OPTIMIZATION_LEVEL_NONE: OptimizationLevel = OptimizationLevel::NONE;
pub const SLANG_OPTIMIZATION_LEVEL_DEFAULT: OptimizationLevel = OptimizationLevel::DEFAULT;
pub const SLANG_OPTIMIZATION_LEVEL_HIGH: OptimizationLevel = OptimizationLevel::HIGH;
pub const SLANG_OPTIMIZATION_LEVEL_MAXIMAL: OptimizationLevel = OptimizationLevel::MAXIMAL;

pub const SLANG_WARNING_LEVEL_DEFAULT: WarningLevel = WarningLevel::DEFAULT;
pub const SLANG_WARNING_LEVEL_ALL: WarningLevel = WarningLevel::ALL;
pub const SLANG_WARNING_LEVEL_EXTRA: WarningLevel = WarningLevel::EXTRA;
pub const SLANG_WARNING_LEVEL_PEDANTIC: WarningLevel = WarningLevel::PEDANTIC;

pub const K_SESSION_FLAGS_NONE: SessionFlags = SessionFlags::NONE;

pub const SLANG_STAGE_NONE: Stage = Stage::NONE;
pub const SLANG_STAGE_VERTEX: Stage = Stage::VERTEX;
pub const SLANG_STAGE_HULL: Stage = Stage::HULL;
pub const SLANG_STAGE_DOMAIN: Stage = Stage::DOMAIN;
pub const SLANG_STAGE_GEOMETRY: Stage = Stage::GEOMETRY;
pub const SLANG_STAGE_FRAGMENT: Stage = Stage::FRAGMENT;
pub const SLANG_STAGE_PIXEL: Stage = Stage::PIXEL;
pub const SLANG_STAGE_COMPUTE: Stage = Stage::COMPUTE;
pub const SLANG_STAGE_RAY_GENERATION: Stage = Stage::RAY_GENERATION;
pub const SLANG_STAGE_INTERSECTION: Stage = Stage::INTERSECTION;
pub const SLANG_STAGE_ANY_HIT: Stage = Stage::ANY_HIT;
pub const SLANG_STAGE_CLOSEST_HIT: Stage = Stage::CLOSEST_HIT;
pub const SLANG_STAGE_MISS: Stage = Stage::MISS;
pub const SLANG_STAGE_CALLABLE: Stage = Stage::CALLABLE;
pub const SLANG_STAGE_MESH: Stage = Stage::MESH;
pub const SLANG_STAGE_AMPLIFICATION: Stage = Stage::AMPLIFICATION;
pub const SLANG_STAGE_DISPATCH: Stage = Stage::DISPATCH;
pub const SLANG_STAGE_NODE: Stage = Stage::NODE;

pub const SLANG_SOURCE_LANGUAGE_UNKNOWN: SourceLanguage = SourceLanguage::UNKNOWN;
pub const SLANG_SOURCE_LANGUAGE_SLANG: SourceLanguage = SourceLanguage::SLANG;
pub const SLANG_SOURCE_LANGUAGE_HLSL: SourceLanguage = SourceLanguage::HLSL;
pub const SLANG_SOURCE_LANGUAGE_GLSL: SourceLanguage = SourceLanguage::GLSL;
pub const SLANG_SOURCE_LANGUAGE_C: SourceLanguage = SourceLanguage::C;
pub const SLANG_SOURCE_LANGUAGE_CPP: SourceLanguage = SourceLanguage::CPP;
pub const SLANG_SOURCE_LANGUAGE_CUDA: SourceLanguage = SourceLanguage::CUDA;
pub const SLANG_SOURCE_LANGUAGE_SPIRV: SourceLanguage = SourceLanguage::SPIRV;
pub const SLANG_SOURCE_LANGUAGE_METAL: SourceLanguage = SourceLanguage::METAL;
pub const SLANG_SOURCE_LANGUAGE_WGSL: SourceLanguage = SourceLanguage::WGSL;
pub const SLANG_SOURCE_LANGUAGE_LLVM: SourceLanguage = SourceLanguage::LLVM;

pub const COMPILER_OPTION_LANGUAGE: CompilerOptionName = CompilerOptionName::LANGUAGE;
pub const COMPILER_OPTION_MATRIX_LAYOUT_COLUMN: CompilerOptionName =
    CompilerOptionName::MATRIX_LAYOUT_COLUMN;
pub const COMPILER_OPTION_MATRIX_LAYOUT_ROW: CompilerOptionName =
    CompilerOptionName::MATRIX_LAYOUT_ROW;
pub const COMPILER_OPTION_ZERO_INITIALIZE: CompilerOptionName = CompilerOptionName::ZERO_INITIALIZE;
pub const COMPILER_OPTION_WARNINGS_AS_ERRORS: CompilerOptionName =
    CompilerOptionName::WARNINGS_AS_ERRORS;
pub const COMPILER_OPTION_DISABLE_WARNINGS: CompilerOptionName =
    CompilerOptionName::DISABLE_WARNINGS;
pub const COMPILER_OPTION_ENABLE_WARNING: CompilerOptionName = CompilerOptionName::ENABLE_WARNING;
pub const COMPILER_OPTION_DISABLE_WARNING: CompilerOptionName = CompilerOptionName::DISABLE_WARNING;
pub const COMPILER_OPTION_SKIP_SPIRV_VALIDATION: CompilerOptionName =
    CompilerOptionName::SKIP_SPIRV_VALIDATION;
pub const COMPILER_OPTION_MINIMUM_SLANG_OPTIMIZATION: CompilerOptionName =
    CompilerOptionName::MINIMUM_SLANG_OPTIMIZATION;
pub const COMPILER_OPTION_PRESERVE_PARAMETERS: CompilerOptionName =
    CompilerOptionName::PRESERVE_PARAMETERS;
pub const COMPILER_OPTION_CAPABILITY: CompilerOptionName = CompilerOptionName::CAPABILITY;
pub const COMPILER_OPTION_DEFAULT_IMAGE_FORMAT_UNKNOWN: CompilerOptionName =
    CompilerOptionName::DEFAULT_IMAGE_FORMAT_UNKNOWN;
pub const COMPILER_OPTION_FLOATING_POINT_MODE: CompilerOptionName =
    CompilerOptionName::FLOATING_POINT_MODE;
pub const COMPILER_OPTION_DEBUG_INFORMATION: CompilerOptionName =
    CompilerOptionName::DEBUG_INFORMATION;
pub const COMPILER_OPTION_LINE_DIRECTIVE_MODE: CompilerOptionName =
    CompilerOptionName::LINE_DIRECTIVE_MODE;
pub const COMPILER_OPTION_OPTIMIZATION: CompilerOptionName = CompilerOptionName::OPTIMIZATION;
pub const COMPILER_OPTION_OBFUSCATE: CompilerOptionName = CompilerOptionName::OBFUSCATE;
pub const COMPILER_OPTION_VULKAN_BIND_SHIFT: CompilerOptionName =
    CompilerOptionName::VULKAN_BIND_SHIFT;
pub const COMPILER_OPTION_VULKAN_BIND_GLOBALS: CompilerOptionName =
    CompilerOptionName::VULKAN_BIND_GLOBALS;
pub const COMPILER_OPTION_VULKAN_INVERT_Y: CompilerOptionName = CompilerOptionName::VULKAN_INVERT_Y;
pub const COMPILER_OPTION_VULKAN_USE_DX_POSITION_W: CompilerOptionName =
    CompilerOptionName::VULKAN_USE_DX_POSITION_W;
pub const COMPILER_OPTION_VULKAN_USE_ENTRY_POINT_NAME: CompilerOptionName =
    CompilerOptionName::VULKAN_USE_ENTRY_POINT_NAME;
pub const COMPILER_OPTION_VULKAN_USE_GL_LAYOUT: CompilerOptionName =
    CompilerOptionName::VULKAN_USE_GL_LAYOUT;
pub const COMPILER_OPTION_VULKAN_EMIT_REFLECTION: CompilerOptionName =
    CompilerOptionName::VULKAN_EMIT_REFLECTION;
pub const COMPILER_OPTION_GLSL_FORCE_SCALAR_LAYOUT: CompilerOptionName =
    CompilerOptionName::GLSL_FORCE_SCALAR_LAYOUT;
pub const COMPILER_OPTION_ENABLE_EFFECT_ANNOTATIONS: CompilerOptionName =
    CompilerOptionName::ENABLE_EFFECT_ANNOTATIONS;
pub const COMPILER_OPTION_EMIT_SPIRV_DIRECTLY: CompilerOptionName =
    CompilerOptionName::EMIT_SPIRV_DIRECTLY;
pub const COMPILER_OPTION_NO_MANGLE: CompilerOptionName = CompilerOptionName::NO_MANGLE;
pub const COMPILER_OPTION_ALLOW_GLSL: CompilerOptionName = CompilerOptionName::ALLOW_GLSL;
pub const COMPILER_OPTION_BINDLESS_SPACE_INDEX: CompilerOptionName =
    CompilerOptionName::BINDLESS_SPACE_INDEX;
pub const COMPILER_OPTION_LANGUAGE_VERSION: CompilerOptionName =
    CompilerOptionName::LANGUAGE_VERSION;
pub const COMPILER_OPTION_EMIT_REFLECTION_JSON: CompilerOptionName =
    CompilerOptionName::EMIT_REFLECTION_JSON;
pub const COMPILER_OPTION_DEBUG_INFORMATION_FORMAT: CompilerOptionName =
    CompilerOptionName::DEBUG_INFORMATION_FORMAT;
pub const COMPILER_OPTION_VULKAN_BIND_SHIFT_ALL: CompilerOptionName =
    CompilerOptionName::VULKAN_BIND_SHIFT_ALL;
pub const COMPILER_OPTION_GENERATE_WHOLE_PROGRAM: CompilerOptionName =
    CompilerOptionName::GENERATE_WHOLE_PROGRAM;
pub const COMPILER_OPTION_FORCE_DX_LAYOUT: CompilerOptionName = CompilerOptionName::FORCE_DX_LAYOUT;
pub const COMPILER_OPTION_DENORMAL_MODE_FP16: CompilerOptionName =
    CompilerOptionName::DENORMAL_MODE_FP16;
pub const COMPILER_OPTION_DENORMAL_MODE_FP32: CompilerOptionName =
    CompilerOptionName::DENORMAL_MODE_FP32;
pub const COMPILER_OPTION_DENORMAL_MODE_FP64: CompilerOptionName =
    CompilerOptionName::DENORMAL_MODE_FP64;
pub const COMPILER_OPTION_FORCE_C_LAYOUT: CompilerOptionName = CompilerOptionName::FORCE_C_LAYOUT;
pub const COMPILER_OPTION_WARNING_LEVEL: CompilerOptionName = CompilerOptionName::WARNING_LEVEL;
pub const COMPILER_OPTION_DEBUG_INFO_INCLUDE_SOURCE: CompilerOptionName =
    CompilerOptionName::DEBUG_INFO_INCLUDE_SOURCE;
pub const COMPILER_OPTION_ENABLE_EXTENDED_HLSL_BACKWARDS_COMPATIBILITY: CompilerOptionName =
    CompilerOptionName::ENABLE_EXTENDED_HLSL_BACKWARDS_COMPATIBILITY;
pub const COMPILER_OPTION_HLSL_METHODS_MUTATING_BY_DEFAULT: CompilerOptionName =
    CompilerOptionName::HLSL_METHODS_MUTATING_BY_DEFAULT;

pub const SLANG_TYPE_KIND_NONE: TypeKind = TypeKind::NONE;
pub const SLANG_TYPE_KIND_STRUCT: TypeKind = TypeKind::STRUCT;
pub const SLANG_TYPE_KIND_ARRAY: TypeKind = TypeKind::ARRAY;
pub const SLANG_TYPE_KIND_MATRIX: TypeKind = TypeKind::MATRIX;
pub const SLANG_TYPE_KIND_VECTOR: TypeKind = TypeKind::VECTOR;
pub const SLANG_TYPE_KIND_SCALAR: TypeKind = TypeKind::SCALAR;
pub const SLANG_TYPE_KIND_CONSTANT_BUFFER: TypeKind = TypeKind::CONSTANT_BUFFER;
pub const SLANG_TYPE_KIND_RESOURCE: TypeKind = TypeKind::RESOURCE;
pub const SLANG_TYPE_KIND_SAMPLER_STATE: TypeKind = TypeKind::SAMPLER_STATE;
pub const SLANG_TYPE_KIND_TEXTURE_BUFFER: TypeKind = TypeKind::TEXTURE_BUFFER;
pub const SLANG_TYPE_KIND_SHADER_STORAGE_BUFFER: TypeKind = TypeKind::SHADER_STORAGE_BUFFER;
pub const SLANG_TYPE_KIND_PARAMETER_BLOCK: TypeKind = TypeKind::PARAMETER_BLOCK;
pub const SLANG_TYPE_KIND_GENERIC_TYPE_PARAMETER: TypeKind = TypeKind::GENERIC_TYPE_PARAMETER;
pub const SLANG_TYPE_KIND_INTERFACE: TypeKind = TypeKind::INTERFACE;
pub const SLANG_TYPE_KIND_OUTPUT_STREAM: TypeKind = TypeKind::OUTPUT_STREAM;
pub const SLANG_TYPE_KIND_MESH_OUTPUT: TypeKind = TypeKind::MESH_OUTPUT;
pub const SLANG_TYPE_KIND_SPECIALIZED: TypeKind = TypeKind::SPECIALIZED;
pub const SLANG_TYPE_KIND_FEEDBACK: TypeKind = TypeKind::FEEDBACK;
pub const SLANG_TYPE_KIND_POINTER: TypeKind = TypeKind::POINTER;
pub const SLANG_TYPE_KIND_DYNAMIC_RESOURCE: TypeKind = TypeKind::DYNAMIC_RESOURCE;
pub const SLANG_TYPE_KIND_ENUM: TypeKind = TypeKind::ENUM;

pub const SLANG_SCALAR_TYPE_NONE: ScalarType = ScalarType::NONE;
pub const SLANG_SCALAR_TYPE_VOID: ScalarType = ScalarType::VOID;
pub const SLANG_SCALAR_TYPE_BOOL: ScalarType = ScalarType::BOOL;
pub const SLANG_SCALAR_TYPE_INT32: ScalarType = ScalarType::INT32;
pub const SLANG_SCALAR_TYPE_UINT32: ScalarType = ScalarType::UINT32;
pub const SLANG_SCALAR_TYPE_INT64: ScalarType = ScalarType::INT64;
pub const SLANG_SCALAR_TYPE_UINT64: ScalarType = ScalarType::UINT64;
pub const SLANG_SCALAR_TYPE_FLOAT16: ScalarType = ScalarType::FLOAT16;
pub const SLANG_SCALAR_TYPE_FLOAT32: ScalarType = ScalarType::FLOAT32;
pub const SLANG_SCALAR_TYPE_FLOAT64: ScalarType = ScalarType::FLOAT64;
pub const SLANG_SCALAR_TYPE_INT8: ScalarType = ScalarType::INT8;
pub const SLANG_SCALAR_TYPE_UINT8: ScalarType = ScalarType::UINT8;
pub const SLANG_SCALAR_TYPE_INT16: ScalarType = ScalarType::INT16;
pub const SLANG_SCALAR_TYPE_UINT16: ScalarType = ScalarType::UINT16;
pub const SLANG_SCALAR_TYPE_INTPTR: ScalarType = ScalarType::INTPTR;
pub const SLANG_SCALAR_TYPE_UINTPTR: ScalarType = ScalarType::UINTPTR;
pub const SLANG_SCALAR_TYPE_BFLOAT16: ScalarType = ScalarType::BFLOAT16;
pub const SLANG_SCALAR_TYPE_FLOAT_E4M3: ScalarType = ScalarType::FLOAT_E4M3;
pub const SLANG_SCALAR_TYPE_FLOAT_E5M2: ScalarType = ScalarType::FLOAT_E5M2;

pub const SLANG_RESOURCE_BASE_SHAPE_MASK: ResourceShape = ResourceShape::BASE_SHAPE_MASK;
pub const SLANG_RESOURCE_NONE: ResourceShape = ResourceShape::NONE;
pub const SLANG_TEXTURE_1D: ResourceShape = ResourceShape::TEXTURE_1D;
pub const SLANG_TEXTURE_2D: ResourceShape = ResourceShape::TEXTURE_2D;
pub const SLANG_TEXTURE_3D: ResourceShape = ResourceShape::TEXTURE_3D;
pub const SLANG_TEXTURE_CUBE: ResourceShape = ResourceShape::TEXTURE_CUBE;
pub const SLANG_TEXTURE_BUFFER: ResourceShape = ResourceShape::TEXTURE_BUFFER;
pub const SLANG_STRUCTURED_BUFFER: ResourceShape = ResourceShape::STRUCTURED_BUFFER;
pub const SLANG_BYTE_ADDRESS_BUFFER: ResourceShape = ResourceShape::BYTE_ADDRESS_BUFFER;
pub const SLANG_RESOURCE_UNKNOWN: ResourceShape = ResourceShape::UNKNOWN;
pub const SLANG_ACCELERATION_STRUCTURE: ResourceShape = ResourceShape::ACCELERATION_STRUCTURE;
pub const SLANG_TEXTURE_SUBPASS: ResourceShape = ResourceShape::TEXTURE_SUBPASS;
pub const SLANG_RESOURCE_EXT_SHAPE_MASK: ResourceShape = ResourceShape::EXT_SHAPE_MASK;
pub const SLANG_TEXTURE_FEEDBACK_FLAG: ResourceShape = ResourceShape::TEXTURE_FEEDBACK_FLAG;
pub const SLANG_TEXTURE_SHADOW_FLAG: ResourceShape = ResourceShape::TEXTURE_SHADOW_FLAG;
pub const SLANG_TEXTURE_ARRAY_FLAG: ResourceShape = ResourceShape::TEXTURE_ARRAY_FLAG;
pub const SLANG_TEXTURE_MULTISAMPLE_FLAG: ResourceShape = ResourceShape::TEXTURE_MULTISAMPLE_FLAG;
pub const SLANG_TEXTURE_COMBINED_FLAG: ResourceShape = ResourceShape::TEXTURE_COMBINED_FLAG;
pub const SLANG_TEXTURE_1D_ARRAY: ResourceShape = ResourceShape::TEXTURE_1D_ARRAY;
pub const SLANG_TEXTURE_2D_ARRAY: ResourceShape = ResourceShape::TEXTURE_2D_ARRAY;
pub const SLANG_TEXTURE_CUBE_ARRAY: ResourceShape = ResourceShape::TEXTURE_CUBE_ARRAY;
pub const SLANG_TEXTURE_2D_MULTISAMPLE: ResourceShape = ResourceShape::TEXTURE_2D_MULTISAMPLE;
pub const SLANG_TEXTURE_2D_MULTISAMPLE_ARRAY: ResourceShape =
    ResourceShape::TEXTURE_2D_MULTISAMPLE_ARRAY;
pub const SLANG_TEXTURE_SUBPASS_MULTISAMPLE: ResourceShape =
    ResourceShape::TEXTURE_SUBPASS_MULTISAMPLE;

pub const SLANG_RESOURCE_ACCESS_NONE: ResourceAccess = ResourceAccess::NONE;
pub const SLANG_RESOURCE_ACCESS_READ: ResourceAccess = ResourceAccess::READ;
pub const SLANG_RESOURCE_ACCESS_READ_WRITE: ResourceAccess = ResourceAccess::READ_WRITE;
pub const SLANG_RESOURCE_ACCESS_RASTER_ORDERED: ResourceAccess = ResourceAccess::RASTER_ORDERED;
pub const SLANG_RESOURCE_ACCESS_APPEND: ResourceAccess = ResourceAccess::APPEND;
pub const SLANG_RESOURCE_ACCESS_CONSUME: ResourceAccess = ResourceAccess::CONSUME;
pub const SLANG_RESOURCE_ACCESS_WRITE: ResourceAccess = ResourceAccess::WRITE;
pub const SLANG_RESOURCE_ACCESS_FEEDBACK: ResourceAccess = ResourceAccess::FEEDBACK;
pub const SLANG_RESOURCE_ACCESS_UNKNOWN: ResourceAccess = ResourceAccess::UNKNOWN;

pub const SLANG_PARAMETER_CATEGORY_NONE: ParameterCategory = ParameterCategory::NONE;
pub const SLANG_PARAMETER_CATEGORY_MIXED: ParameterCategory = ParameterCategory::MIXED;
pub const SLANG_PARAMETER_CATEGORY_CONSTANT_BUFFER: ParameterCategory =
    ParameterCategory::CONSTANT_BUFFER;
pub const SLANG_PARAMETER_CATEGORY_SHADER_RESOURCE: ParameterCategory =
    ParameterCategory::SHADER_RESOURCE;
pub const SLANG_PARAMETER_CATEGORY_UNORDERED_ACCESS: ParameterCategory =
    ParameterCategory::UNORDERED_ACCESS;
pub const SLANG_PARAMETER_CATEGORY_VARYING_INPUT: ParameterCategory =
    ParameterCategory::VARYING_INPUT;
pub const SLANG_PARAMETER_CATEGORY_VARYING_OUTPUT: ParameterCategory =
    ParameterCategory::VARYING_OUTPUT;
pub const SLANG_PARAMETER_CATEGORY_SAMPLER_STATE: ParameterCategory =
    ParameterCategory::SAMPLER_STATE;
pub const SLANG_PARAMETER_CATEGORY_UNIFORM: ParameterCategory = ParameterCategory::UNIFORM;
pub const SLANG_PARAMETER_CATEGORY_DESCRIPTOR_TABLE_SLOT: ParameterCategory =
    ParameterCategory::DESCRIPTOR_TABLE_SLOT;
pub const SLANG_PARAMETER_CATEGORY_SPECIALIZATION_CONSTANT: ParameterCategory =
    ParameterCategory::SPECIALIZATION_CONSTANT;
pub const SLANG_PARAMETER_CATEGORY_PUSH_CONSTANT_BUFFER: ParameterCategory =
    ParameterCategory::PUSH_CONSTANT_BUFFER;
pub const SLANG_PARAMETER_CATEGORY_REGISTER_SPACE: ParameterCategory =
    ParameterCategory::REGISTER_SPACE;
pub const SLANG_PARAMETER_CATEGORY_GENERIC: ParameterCategory = ParameterCategory::GENERIC;
pub const SLANG_PARAMETER_CATEGORY_RAY_PAYLOAD: ParameterCategory = ParameterCategory::RAY_PAYLOAD;
pub const SLANG_PARAMETER_CATEGORY_HIT_ATTRIBUTES: ParameterCategory =
    ParameterCategory::HIT_ATTRIBUTES;
pub const SLANG_PARAMETER_CATEGORY_CALLABLE_PAYLOAD: ParameterCategory =
    ParameterCategory::CALLABLE_PAYLOAD;
pub const SLANG_PARAMETER_CATEGORY_SHADER_RECORD: ParameterCategory =
    ParameterCategory::SHADER_RECORD;
pub const SLANG_PARAMETER_CATEGORY_EXISTENTIAL_TYPE_PARAM: ParameterCategory =
    ParameterCategory::EXISTENTIAL_TYPE_PARAM;
pub const SLANG_PARAMETER_CATEGORY_EXISTENTIAL_OBJECT_PARAM: ParameterCategory =
    ParameterCategory::EXISTENTIAL_OBJECT_PARAM;
pub const SLANG_PARAMETER_CATEGORY_SUB_ELEMENT_REGISTER_SPACE: ParameterCategory =
    ParameterCategory::SUB_ELEMENT_REGISTER_SPACE;
pub const SLANG_PARAMETER_CATEGORY_SUBPASS: ParameterCategory = ParameterCategory::SUBPASS;
pub const SLANG_PARAMETER_CATEGORY_METAL_ARGUMENT_BUFFER_ELEMENT: ParameterCategory =
    ParameterCategory::METAL_ARGUMENT_BUFFER_ELEMENT;
pub const SLANG_PARAMETER_CATEGORY_METAL_ATTRIBUTE: ParameterCategory =
    ParameterCategory::METAL_ATTRIBUTE;
pub const SLANG_PARAMETER_CATEGORY_METAL_PAYLOAD: ParameterCategory =
    ParameterCategory::METAL_PAYLOAD;
pub const SLANG_PARAMETER_CATEGORY_METAL_BUFFER: ParameterCategory =
    ParameterCategory::METAL_BUFFER;
pub const SLANG_PARAMETER_CATEGORY_METAL_TEXTURE: ParameterCategory =
    ParameterCategory::METAL_TEXTURE;
pub const SLANG_PARAMETER_CATEGORY_METAL_SAMPLER: ParameterCategory =
    ParameterCategory::METAL_SAMPLER;
pub const SLANG_PARAMETER_CATEGORY_VERTEX_INPUT: ParameterCategory =
    ParameterCategory::VERTEX_INPUT;
pub const SLANG_PARAMETER_CATEGORY_FRAGMENT_OUTPUT: ParameterCategory =
    ParameterCategory::FRAGMENT_OUTPUT;

pub const SLANG_LAYOUT_RULES_DEFAULT: LayoutRules = LayoutRules::DEFAULT;
pub const SLANG_LAYOUT_RULES_METAL_ARGUMENT_BUFFER_TIER_2: LayoutRules =
    LayoutRules::METAL_ARGUMENT_BUFFER_TIER_2;
pub const SLANG_LAYOUT_RULES_DEFAULT_STRUCTURED_BUFFER: LayoutRules =
    LayoutRules::DEFAULT_STRUCTURED_BUFFER;
pub const SLANG_LAYOUT_RULES_DEFAULT_CONSTANT_BUFFER: LayoutRules =
    LayoutRules::DEFAULT_CONSTANT_BUFFER;

pub type SlangCompileTarget = CompileTarget;
pub type SlangProfileID = ProfileId;
pub type SlangTargetFlags = TargetFlags;
pub type SlangFloatingPointMode = FloatingPointMode;
pub type SlangFpDenormalMode = FpDenormalMode;
pub type SlangLineDirectiveMode = LineDirectiveMode;
pub type SlangMatrixLayoutMode = MatrixLayoutMode;
pub type SlangDebugInfoLevel = DebugInfoLevel;
pub type SlangDebugInfoFormat = DebugInfoFormat;
pub type SlangOptimizationLevel = OptimizationLevel;
pub type SlangWarningLevel = WarningLevel;
pub type SlangStage = Stage;
pub type SlangSourceLanguage = SourceLanguage;
pub type SlangTypeKind = TypeKind;
pub type SlangScalarType = ScalarType;
pub type SlangResourceShape = ResourceShape;
pub type SlangResourceAccess = ResourceAccess;
pub type SlangParameterCategory = ParameterCategory;
pub type SlangLayoutRules = LayoutRules;
