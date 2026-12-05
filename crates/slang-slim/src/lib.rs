//! Safe Rust bindings for the focused Slang C ABI.
//!
//! The wrapper follows Slang's object flow: create a global session, create a
//! session, load a module, find entry points, compose/link components, and
//! request target code or reflection. Native handles remain private and are
//! released when the corresponding Rust value is dropped.
//!
//! Strongly-typed scalar wrappers (such as [`CompileTarget`], [`Stage`],
//! [`SourceLanguage`], [`CompilerOptionName`], [`TypeKind`], and
//! [`ParameterCategory`]) prevent mixing unrelated Slang enum/flag values while
//! retaining `from_raw` / `as_raw` escape hatches and typed `SLANG_*` constant
//! aliases. The [`sys`] module also exposes the raw FFI declarations.
//!
//! The `native` feature is enabled by default and selects the matching
//! prebuilt native asset. Use `--no-default-features` for source-only checks or
//! documentation builds.
//!
//! Slang calls are synchronous. The wrapper does not create worker threads or
//! add synchronization around the native library; callers must follow Slang's
//! synchronization requirements when sharing objects between threads. Native
//! handle wrappers are deliberately not `Send`/`Sync`; the VFS callback state
//! is kept separately and must implement `Send + Sync` because Slang may call
//! it from its own execution context.

mod component;
mod error;
mod session;
mod types;
mod vfs;

pub use component::{
    Component, ComponentType, CompositeComponentType, EntryPoint, EntryPointReflection,
    LinkedComponentType, Module, ProgramLayout, TypeLayoutReflection, TypeReflection,
    VariableLayoutReflection, VariableReflection,
};
pub use error::{Blob, Diagnostics, Error, Output, Result};
pub use session::{
    CompilerOption, GlobalSession, GlobalSessionDesc, Session, SessionDesc, TargetDesc,
};
pub use types::*;
pub use vfs::{FileSystem, VirtualFileSystem};

/// Raw FFI declarations, native descriptor layouts, and ABI metadata.
pub use slang_slim_sys as sys;

// Primitive scalar aliases and untyped count/sentinel/result constants.
pub use sys::{
    COMPILER_OPTION_VALUE_INT, COMPILER_OPTION_VALUE_STRING, CompilerOptionValueKind,
    SLANG_API_VERSION, SLANG_E_CANNOT_OPEN, SLANG_E_INVALID_ARG, SLANG_E_INVALID_HANDLE,
    SLANG_E_NO_INTERFACE, SLANG_E_NOT_AVAILABLE, SLANG_E_NOT_FOUND, SLANG_E_NOT_IMPLEMENTED,
    SLANG_E_OUT_OF_MEMORY, SLANG_FAIL, SLANG_OK, SLANG_PARAMETER_CATEGORY_COUNT,
    SLANG_PARAMETER_CATEGORY_COUNT_V1, SLANG_SOURCE_LANGUAGE_COUNT_OF, SLANG_STAGE_COUNT,
    SLANG_TARGET_COUNT_OF, SLANG_TYPE_KIND_COUNT, SLANG_UNBOUNDED_SIZE, SLANG_UNKNOWN_SIZE,
    SlangCompileTargetIntegral, SlangDebugInfoFormatIntegral, SlangDebugInfoLevelIntegral,
    SlangFloatingPointModeIntegral, SlangFpDenormalModeIntegral, SlangInt, SlangInt32,
    SlangLineDirectiveModeIntegral, SlangMatrixLayoutModeIntegral, SlangOptimizationLevelIntegral,
    SlangProfileIDIntegral, SlangResult, SlangSourceLanguageIntegral, SlangStageIntegral,
    SlangUInt, SlangUInt32, SlangWarningLevelIntegral,
};
