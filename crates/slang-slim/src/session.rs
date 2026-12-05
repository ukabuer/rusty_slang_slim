use std::{
    ffi::{CStr, CString},
    fmt, ptr,
    rc::Rc,
};

use slang_slim_sys as sys;

use crate::{
    Blob, Error, Output, Result,
    component::{ComponentType, CompositeComponentType, Module},
    error::{finish_handle, is_success},
    types::{
        CompileTarget, CompilerOptionName, DebugInfoFormat, DebugInfoLevel, FloatingPointMode,
        FpDenormalMode, LanguageVersion, LineDirectiveMode, MatrixLayoutMode, OptimizationLevel,
        ProfileId, SessionFlags, SourceLanguage, TargetFlags, VulkanRegisterClass, WarningLevel,
    },
    vfs::FileSystem,
};

/// Options passed when creating a Slang global session.
#[derive(Clone, Copy, Debug)]
pub struct GlobalSessionDesc {
    /// Slang API version requested by the caller.
    pub api_version: u32,
    /// Minimum Slang language version accepted by the session.
    pub min_language_version: LanguageVersion,
    /// Whether GLSL support should be enabled in the global session.
    pub enable_glsl: bool,
}

impl Default for GlobalSessionDesc {
    fn default() -> Self {
        Self {
            api_version: sys::SLANG_API_VERSION,
            min_language_version: LanguageVersion::V2025,
            enable_glsl: false,
        }
    }
}

impl GlobalSessionDesc {
    fn to_raw(self) -> sys::SlangGlobalSessionDesc {
        sys::SlangGlobalSessionDesc {
            structure_size: std::mem::size_of::<sys::SlangGlobalSessionDesc>() as u32,
            api_version: self.api_version,
            min_language_version: self.min_language_version.as_raw(),
            enable_glsl: self.enable_glsl as u8,
            _enable_glsl_padding: [0; 3],
            reserved: [0; 16],
        }
    }
}

/// A compiler option value used by a target or session descriptor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompilerOption {
    /// An integer option. `value1` is available for options that use two
    /// integer fields.
    Int {
        name: CompilerOptionName,
        value0: i32,
        value1: i32,
    },
    /// A string option with an optional second string field.
    String {
        name: CompilerOptionName,
        value0: String,
        value1: Option<String>,
    },
}

impl CompilerOption {
    /// Creates a single-value integer compiler option.
    pub fn int(name: CompilerOptionName, value: i32) -> Self {
        Self::Int {
            name,
            value0: value,
            value1: 0,
        }
    }

    /// Creates an integer compiler option with two values.
    pub fn int_pair(name: CompilerOptionName, value0: i32, value1: i32) -> Self {
        Self::Int {
            name,
            value0,
            value1,
        }
    }

    /// Explicitly selects the input source language dialect.
    pub fn language(language: SourceLanguage) -> Self {
        Self::int(CompilerOptionName::LANGUAGE, language.as_raw())
    }

    /// Selects the Slang language version.
    pub fn language_version(version: LanguageVersion) -> Self {
        Self::int(
            CompilerOptionName::LANGUAGE_VERSION,
            version.as_raw() as i32,
        )
    }

    /// Sets the compiler optimization level.
    pub fn optimization(level: OptimizationLevel) -> Self {
        Self::int(CompilerOptionName::OPTIMIZATION, level.as_raw() as i32)
    }

    /// Sets the emitted debug information level.
    pub fn debug_information(level: DebugInfoLevel) -> Self {
        Self::int(CompilerOptionName::DEBUG_INFORMATION, level.as_raw() as i32)
    }

    /// Sets the emitted debug information format.
    ///
    /// Mirrors upstream `CompilerOptionName::DebugInformationFormat`; in this
    /// slim session/component API it may have no effect because direct SPIR-V
    /// and source targets do not switch separate debug container formats here.
    pub fn debug_information_format(format: DebugInfoFormat) -> Self {
        Self::int(
            CompilerOptionName::DEBUG_INFORMATION_FORMAT,
            format.as_raw() as i32,
        )
    }

    /// Sets the floating-point code-generation mode.
    pub fn floating_point_mode(mode: FloatingPointMode) -> Self {
        Self::int(
            CompilerOptionName::FLOATING_POINT_MODE,
            mode.as_raw() as i32,
        )
    }

    /// Sets the FP16 denormal handling mode.
    pub fn denormal_mode_fp16(mode: FpDenormalMode) -> Self {
        Self::int(CompilerOptionName::DENORMAL_MODE_FP16, mode.as_raw() as i32)
    }

    /// Sets the FP32 denormal handling mode.
    pub fn denormal_mode_fp32(mode: FpDenormalMode) -> Self {
        Self::int(CompilerOptionName::DENORMAL_MODE_FP32, mode.as_raw() as i32)
    }

    /// Sets the FP64 denormal handling mode.
    pub fn denormal_mode_fp64(mode: FpDenormalMode) -> Self {
        Self::int(CompilerOptionName::DENORMAL_MODE_FP64, mode.as_raw() as i32)
    }

    /// Sets the line-directive mode for emitted source targets.
    pub fn line_directive_mode(mode: LineDirectiveMode) -> Self {
        Self::int(
            CompilerOptionName::LINE_DIRECTIVE_MODE,
            mode.as_raw() as i32,
        )
    }

    /// Enables a compiler warning group (may be passed multiple times).
    pub fn warning_level(level: WarningLevel) -> Self {
        Self::int(CompilerOptionName::WARNING_LEVEL, level.as_raw())
    }

    /// Treats the given comma-separated diagnostic names/IDs (or `"all"`) as errors.
    pub fn warnings_as_errors(warnings: impl Into<String>) -> Self {
        Self::string(CompilerOptionName::WARNINGS_AS_ERRORS, warnings)
    }

    /// Disables the given comma-separated diagnostic names or numeric ID strings.
    pub fn disable_warnings(warnings: impl Into<String>) -> Self {
        Self::string(CompilerOptionName::DISABLE_WARNINGS, warnings)
    }

    /// Enables a single diagnostic warning by name or numeric ID string.
    pub fn enable_warning(warning: impl Into<String>) -> Self {
        Self::string(CompilerOptionName::ENABLE_WARNING, warning)
    }

    /// Disables a single diagnostic warning by name or numeric ID string.
    pub fn disable_warning(warning: impl Into<String>) -> Self {
        Self::string(CompilerOptionName::DISABLE_WARNING, warning)
    }

    /// Requests a target capability by name (for example `"spirv_1_5"`).
    ///
    /// Pass one option entry per capability rather than `+`-joined CLI syntax.
    pub fn capability(name: impl Into<String>) -> Self {
        Self::string(CompilerOptionName::CAPABILITY, name)
    }

    /// Shifts Vulkan bindings for one HLSL register class in a specific descriptor set
    /// (`-fvk-{u|s|t|b}-shift <shift> <set>`).
    ///
    /// Returns [`Error::status`] == `SLANG_E_INVALID_ARG` if `set` exceeds 24 bits
    /// (`0x00FF_FFFF`) or `shift == i32::MIN` (reserved by Slang's layout options).
    pub fn vulkan_bind_shift(
        register_class: VulkanRegisterClass,
        set: u32,
        shift: i32,
    ) -> Result<Self> {
        if set > 0x00FF_FFFF || shift == i32::MIN {
            return Err(Error::invalid_argument());
        }
        let packed = ((u32::from(register_class.as_raw())) << 24) | set;
        Ok(Self::int_pair(
            CompilerOptionName::VULKAN_BIND_SHIFT,
            packed as i32,
            shift,
        ))
    }

    /// Shifts Vulkan bindings for one HLSL register class across all descriptor sets
    /// (`-fvk-{u|s|t|b}-shift <shift> all`).
    ///
    /// Per-set [`Self::vulkan_bind_shift`] entries take precedence over this option.
    /// Returns [`Error::status`] == `SLANG_E_INVALID_ARG` if `shift == i32::MIN`.
    pub fn vulkan_bind_shift_all(register_class: VulkanRegisterClass, shift: i32) -> Result<Self> {
        if shift == i32::MIN {
            return Err(Error::invalid_argument());
        }
        Ok(Self::int_pair(
            CompilerOptionName::VULKAN_BIND_SHIFT_ALL,
            i32::from(register_class.as_raw()),
            shift,
        ))
    }

    /// Binds global uniform parameters to a specific Vulkan `(binding, set)`
    /// (`-fvk-bind-globals <binding> <set>`).
    ///
    /// Returns [`Error::status`] == `SLANG_E_INVALID_ARG` if either index exceeds `i32::MAX`.
    pub fn vulkan_bind_globals(binding: u32, set: u32) -> Result<Self> {
        let binding = i32::try_from(binding).map_err(|_| Error::invalid_argument())?;
        let set = i32::try_from(set).map_err(|_| Error::invalid_argument())?;
        Ok(Self::int_pair(
            CompilerOptionName::VULKAN_BIND_GLOBALS,
            binding,
            set,
        ))
    }

    /// Creates a string compiler option.
    pub fn string(name: CompilerOptionName, value: impl Into<String>) -> Self {
        Self::String {
            name,
            value0: value.into(),
            value1: None,
        }
    }

    /// Creates a string compiler option with two string values.
    pub fn string_pair(
        name: CompilerOptionName,
        value0: impl Into<String>,
        value1: impl Into<String>,
    ) -> Self {
        Self::String {
            name,
            value0: value0.into(),
            value1: Some(value1.into()),
        }
    }
}

struct RawCompilerOptions {
    entries: Vec<sys::CompilerOptionEntry>,
    len: u32,
    // CString owns the allocations referenced by entries. Moving a CString
    // does not move its NUL-terminated allocation, so the pointers remain
    // valid while this storage is alive.
    strings: Vec<CString>,
}

impl RawCompilerOptions {
    fn new(options: &[CompilerOption]) -> Result<Self> {
        let len = u32::try_from(options.len()).map_err(|_| Error::invalid_argument())?;
        let mut entries = Vec::with_capacity(options.len());
        let mut strings = Vec::new();

        for option in options {
            let entry = match option {
                CompilerOption::Int {
                    name,
                    value0,
                    value1,
                } => sys::CompilerOptionEntry {
                    name: name.as_raw(),
                    value: sys::CompilerOptionValue {
                        kind: sys::COMPILER_OPTION_VALUE_INT,
                        int_value0: *value0,
                        int_value1: *value1,
                        string_value0: ptr::null(),
                        string_value1: ptr::null(),
                    },
                },
                CompilerOption::String {
                    name,
                    value0,
                    value1,
                } => {
                    let value0 = make_cstring(value0)?;
                    let value0_ptr = value0.as_ptr();
                    strings.push(value0);

                    let value1_ptr = if let Some(value1) = value1 {
                        let value1 = make_cstring(value1)?;
                        let value1_ptr = value1.as_ptr();
                        strings.push(value1);
                        value1_ptr
                    } else {
                        ptr::null()
                    };

                    sys::CompilerOptionEntry {
                        name: name.as_raw(),
                        value: sys::CompilerOptionValue {
                            kind: sys::COMPILER_OPTION_VALUE_STRING,
                            int_value0: 0,
                            int_value1: 0,
                            string_value0: value0_ptr,
                            string_value1: value1_ptr,
                        },
                    }
                }
            };
            entries.push(entry);
        }

        Ok(Self {
            entries,
            len,
            strings,
        })
    }

    fn as_ptr(&self) -> *const sys::CompilerOptionEntry {
        if self.entries.is_empty() {
            ptr::null()
        } else {
            self.entries.as_ptr()
        }
    }

    fn len(&self) -> u32 {
        self.len
    }

    fn keep_strings_alive(&self) {
        // This method makes the ownership relationship explicit at call
        // sites. The vector is otherwise intentionally only read by Slang.
        let _ = self.strings.len();
    }
}

/// A code-generation target in a [`SessionDesc`].
#[derive(Clone, Debug)]
pub struct TargetDesc {
    pub format: CompileTarget,
    pub profile: ProfileId,
    pub flags: TargetFlags,
    pub floating_point_mode: FloatingPointMode,
    pub line_directive_mode: LineDirectiveMode,
    pub force_glsl_scalar_buffer_layout: bool,
    pub compiler_options: Vec<CompilerOption>,
}

impl TargetDesc {
    /// Creates a target with Slang's default target flags and modes.
    pub fn new(format: CompileTarget, profile: ProfileId) -> Self {
        Self {
            format,
            profile,
            flags: TargetFlags::DEFAULT,
            floating_point_mode: FloatingPointMode::DEFAULT,
            line_directive_mode: LineDirectiveMode::DEFAULT,
            force_glsl_scalar_buffer_layout: false,
            compiler_options: Vec::new(),
        }
    }

    /// Appends a target-specific compiler option.
    pub fn add_compiler_option(&mut self, option: CompilerOption) -> &mut Self {
        self.compiler_options.push(option);
        self
    }

    fn to_raw(&self, options: &RawCompilerOptions) -> sys::SlangTargetDesc {
        options.keep_strings_alive();
        sys::SlangTargetDesc {
            structure_size: std::mem::size_of::<sys::SlangTargetDesc>(),
            format: self.format.as_raw(),
            profile: self.profile.as_raw(),
            flags: self.flags.as_raw(),
            floating_point_mode: self.floating_point_mode.as_raw(),
            line_directive_mode: self.line_directive_mode.as_raw(),
            force_glsl_scalar_buffer_layout: self.force_glsl_scalar_buffer_layout as u8,
            _force_glsl_scalar_buffer_layout_padding: [0; 3],
            compiler_option_entries: options.as_ptr(),
            compiler_option_entry_count: options.len(),
        }
    }
}

/// Options passed when creating a Slang session.
#[derive(Clone, Debug)]
pub struct SessionDesc<'a> {
    pub targets: Vec<TargetDesc>,
    pub flags: SessionFlags,
    pub default_matrix_layout_mode: MatrixLayoutMode,
    pub search_paths: Vec<String>,
    pub preprocessor_macros: Vec<(String, String)>,
    pub file_system: Option<&'a FileSystem>,
    pub enable_effect_annotations: bool,
    pub allow_glsl_syntax: bool,
    pub compiler_options: Vec<CompilerOption>,
    pub skip_spirv_validation: bool,
}

impl<'a> Default for SessionDesc<'a> {
    fn default() -> Self {
        Self {
            targets: Vec::new(),
            flags: SessionFlags::NONE,
            default_matrix_layout_mode: MatrixLayoutMode::ROW_MAJOR,
            search_paths: Vec::new(),
            preprocessor_macros: Vec::new(),
            file_system: None,
            enable_effect_annotations: false,
            allow_glsl_syntax: false,
            compiler_options: Vec::new(),
            skip_spirv_validation: false,
        }
    }
}

impl<'a> SessionDesc<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_target(&mut self, target: TargetDesc) -> &mut Self {
        self.targets.push(target);
        self
    }

    pub fn add_search_path(&mut self, path: impl Into<String>) -> &mut Self {
        self.search_paths.push(path.into());
        self
    }

    pub fn add_preprocessor_macro(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.preprocessor_macros.push((name.into(), value.into()));
        self
    }

    /// Appends a session-wide compiler option.
    pub fn add_compiler_option(&mut self, option: CompilerOption) -> &mut Self {
        self.compiler_options.push(option);
        self
    }

    pub fn set_file_system(&mut self, file_system: &'a FileSystem) -> &mut Self {
        self.file_system = Some(file_system);
        self
    }
}

pub(crate) struct GlobalSessionInner {
    pub(crate) raw: ptr::NonNull<sys::IGlobalSession>,
}

/// A Slang global session.
#[derive(Clone)]
pub struct GlobalSession {
    pub(crate) inner: Rc<GlobalSessionInner>,
}

impl fmt::Debug for GlobalSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GlobalSession")
            .field("raw", &self.inner.raw)
            .finish()
    }
}

impl GlobalSession {
    /// Creates a global session with [`GlobalSessionDesc::default`].
    pub fn new() -> Result<Self> {
        Self::with_desc(GlobalSessionDesc::default())
    }

    /// Creates a global session with explicit Slang global options.
    pub fn with_desc(desc: GlobalSessionDesc) -> Result<Self> {
        let raw_desc = desc.to_raw();
        let mut raw = ptr::null_mut();
        let status = unsafe { sys::slang_create_global_session(&raw_desc, &mut raw) };
        if !is_success(status) {
            if !raw.is_null() {
                unsafe { sys::slang_global_session_destroy(raw) };
            }
            return Err(Error::from_status(status));
        }
        let Some(raw) = ptr::NonNull::new(raw) else {
            return Err(Error::from_status(sys::SLANG_FAIL));
        };
        Ok(Self {
            inner: Rc::new(GlobalSessionInner { raw }),
        })
    }

    /// Returns Slang's build tag, if the native library provides one.
    pub fn build_tag(&self) -> Option<String> {
        let raw = unsafe { sys::slang_global_session_get_build_tag(self.inner.raw.as_ptr()) };
        if raw.is_null() {
            None
        } else {
            Some(
                unsafe { CStr::from_ptr(raw) }
                    .to_string_lossy()
                    .into_owned(),
            )
        }
    }

    /// Finds a profile by its Slang name, returning `None` for an unknown
    /// profile or an input containing an interior NUL byte.
    pub fn find_profile(&self, name: &str) -> Option<ProfileId> {
        let name = CString::new(name).ok()?;
        let profile = unsafe {
            sys::slang_global_session_find_profile(self.inner.raw.as_ptr(), name.as_ptr())
        };
        (profile != sys::SLANG_PROFILE_UNKNOWN).then_some(ProfileId::from_raw(profile))
    }

    /// Checks whether a target is supported by this Slang build.
    pub fn check_compile_target_support(&self, target: CompileTarget) -> Result<()> {
        let status = unsafe {
            sys::slang_global_session_check_compile_target_support(
                self.inner.raw.as_ptr(),
                target.as_raw(),
            )
        };
        if is_success(status) {
            Ok(())
        } else {
            Err(Error::from_status(status))
        }
    }

    /// Creates a session. Descriptor-owned strings and arrays are kept alive
    /// for the complete native call, while Slang retains only its own
    /// references after returning.
    pub fn create_session(&self, desc: &SessionDesc<'_>) -> Result<Session> {
        let mut raw_target_options = Vec::with_capacity(desc.targets.len());
        for target in &desc.targets {
            raw_target_options.push(RawCompilerOptions::new(&target.compiler_options)?);
        }
        let raw_targets: Vec<_> = desc
            .targets
            .iter()
            .zip(&raw_target_options)
            .map(|(target, options)| target.to_raw(options))
            .collect();

        let mut search_paths = Vec::with_capacity(desc.search_paths.len());
        for path in &desc.search_paths {
            search_paths.push(make_cstring(path)?);
        }
        let search_path_ptrs: Vec<_> = search_paths.iter().map(|path| path.as_ptr()).collect();

        let mut macro_names = Vec::with_capacity(desc.preprocessor_macros.len());
        let mut macro_values = Vec::with_capacity(desc.preprocessor_macros.len());
        for (name, value) in &desc.preprocessor_macros {
            macro_names.push(make_cstring(name)?);
            macro_values.push(make_cstring(value)?);
        }
        let raw_macros: Vec<_> = macro_names
            .iter()
            .zip(&macro_values)
            .map(|(name, value)| sys::SlangPreprocessorMacroDesc {
                name: name.as_ptr(),
                value: value.as_ptr(),
            })
            .collect();
        let raw_session_options = RawCompilerOptions::new(&desc.compiler_options)?;

        let file_system = desc.file_system.map(|file_system| file_system.raw());
        let raw_desc = sys::SlangSessionDesc {
            structure_size: std::mem::size_of::<sys::SlangSessionDesc>(),
            targets: non_empty_ptr(raw_targets.as_ptr(), raw_targets.len()),
            target_count: count_as_int(raw_targets.len())?,
            flags: desc.flags.as_raw(),
            default_matrix_layout_mode: desc.default_matrix_layout_mode.as_raw(),
            search_paths: non_empty_ptr(search_path_ptrs.as_ptr(), search_path_ptrs.len()),
            search_path_count: count_as_int(search_path_ptrs.len())?,
            preprocessor_macros: non_empty_ptr(raw_macros.as_ptr(), raw_macros.len()),
            preprocessor_macro_count: count_as_int(raw_macros.len())?,
            file_system: file_system.unwrap_or(ptr::null_mut()),
            enable_effect_annotations: desc.enable_effect_annotations as u8,
            allow_glsl_syntax: desc.allow_glsl_syntax as u8,
            _session_bool_padding: [0; 6],
            compiler_option_entries: raw_session_options.as_ptr(),
            compiler_option_entry_count: raw_session_options.len(),
            skip_spirv_validation: desc.skip_spirv_validation as u8,
            _skip_spirv_validation_padding: [0; 3],
        };

        let mut raw = ptr::null_mut();
        let status = unsafe {
            sys::slang_global_session_create_session(self.inner.raw.as_ptr(), &raw_desc, &mut raw)
        };
        if !is_success(status) {
            if !raw.is_null() {
                unsafe { sys::slang_session_destroy(raw) };
            }
            return Err(Error::from_status(status));
        }
        let Some(raw) = ptr::NonNull::new(raw) else {
            return Err(Error::from_status(sys::SLANG_FAIL));
        };
        Ok(Session {
            inner: Rc::new(SessionInner {
                raw,
                _global: self.inner.clone(),
            }),
        })
    }
}

impl Drop for GlobalSessionInner {
    fn drop(&mut self) {
        unsafe { sys::slang_global_session_destroy(self.raw.as_ptr()) };
    }
}

pub(crate) struct SessionInner {
    pub(crate) raw: ptr::NonNull<sys::ISession>,
    pub(crate) _global: Rc<GlobalSessionInner>,
}

/// A Slang compilation session.
#[derive(Clone)]
pub struct Session {
    pub(crate) inner: Rc<SessionInner>,
}

impl fmt::Debug for Session {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Session")
            .field("raw", &self.inner.raw)
            .finish()
    }
}

impl Session {
    /// Loads and compiles a module from source bytes.
    pub fn load_module_from_source(
        &self,
        module_name: &str,
        path: &str,
        source: &[u8],
    ) -> Result<Output<Module>> {
        let module_name = make_cstring(module_name)?;
        let path = make_cstring(path)?;
        let source = Blob::from_bytes(source)?;
        let mut diagnostics = ptr::null_mut();
        let mut raw_module = ptr::null_mut();
        let status = unsafe {
            sys::slang_session_load_module_from_source(
                self.inner.raw.as_ptr(),
                module_name.as_ptr(),
                path.as_ptr(),
                source.as_ptr(),
                &mut diagnostics,
                &mut raw_module,
            )
        };

        unsafe {
            finish_handle(
                status,
                raw_module.cast::<sys::IComponentType>(),
                diagnostics,
                sys::slang_component_type_destroy,
                |raw_module| Module {
                    component: ComponentType::from_raw(raw_module, self.inner.clone()),
                },
            )
        }
    }

    /// Creates a composite component from modules, entry points, or already
    /// composed components.
    ///
    /// Accepts any iterator of borrowed component references (such as `[&vertex,
    /// &fragment]`, `&[&vertex, &fragment]`, or heterogeneous `&[&dyn
    /// Component]` slices).
    pub fn create_composite_component_type<'a, I, C>(
        &self,
        components: I,
    ) -> Result<Output<CompositeComponentType>>
    where
        I: IntoIterator<Item = &'a C>,
        C: AsRef<ComponentType> + ?Sized + 'a,
    {
        let mut raw_components = Vec::new();
        for component in components {
            let component = component.as_ref();
            if !Rc::ptr_eq(&component.inner.session, &self.inner) {
                return Err(Error::invalid_argument());
            }
            raw_components.push(component.inner.raw.as_ptr());
        }
        let mut raw_component = ptr::null_mut();
        let mut diagnostics = ptr::null_mut();
        let status = unsafe {
            sys::slang_session_create_composite_component_type(
                self.inner.raw.as_ptr(),
                non_empty_ptr(raw_components.as_ptr(), raw_components.len()),
                count_as_int(raw_components.len())?,
                &mut raw_component,
                &mut diagnostics,
            )
        };
        unsafe {
            finish_handle(
                status,
                raw_component,
                diagnostics,
                sys::slang_component_type_destroy,
                |raw_component| CompositeComponentType {
                    component: ComponentType::from_raw(raw_component, self.inner.clone()),
                },
            )
        }
    }
}

impl Drop for SessionInner {
    fn drop(&mut self) {
        unsafe { sys::slang_session_destroy(self.raw.as_ptr()) };
    }
}

fn make_cstring(value: &str) -> Result<CString> {
    CString::new(value).map_err(|_| Error::invalid_argument())
}

fn count_as_int(value: usize) -> Result<sys::SlangInt> {
    sys::SlangInt::try_from(value).map_err(|_| Error::invalid_argument())
}

fn non_empty_ptr<T>(pointer: *const T, len: usize) -> *const T {
    if len == 0 { ptr::null() } else { pointer }
}
