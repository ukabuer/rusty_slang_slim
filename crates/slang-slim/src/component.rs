use std::{
    ffi::{CStr, CString},
    fmt,
    ops::Deref,
    ptr,
    rc::Rc,
};

use slang_slim_sys as sys;

use crate::{
    Blob, Error, Output, Result,
    error::{finish_handle, finish_native_blob},
    session::SessionInner,
    types::{
        LayoutRules, MatrixLayoutMode, ParameterCategory, ResourceAccess, ResourceShape,
        ScalarType, Stage, TypeKind,
    },
};

pub(crate) struct ComponentInner {
    pub(crate) raw: ptr::NonNull<sys::IComponentType>,
    pub(crate) session: Rc<SessionInner>,
}

/// The common safe view of Slang's `IComponentType` interface.
///
/// Slang's module, entry-point, composite, and linked objects all implement
/// `IComponentType`. The safe wrapper keeps the common operations on this type
/// and exposes the more specific object names as distinct wrappers below.
#[derive(Clone)]
pub struct ComponentType {
    pub(crate) inner: Rc<ComponentInner>,
}

/// A module loaded into a [`crate::Session`].
#[derive(Clone)]
pub struct Module {
    pub(crate) component: ComponentType,
}

/// An entry point discovered from a [`Module`].
#[derive(Clone)]
pub struct EntryPoint {
    pub(crate) component: ComponentType,
}

/// A component graph returned by [`crate::Session::create_composite_component_type`].
#[derive(Clone)]
pub struct CompositeComponentType {
    pub(crate) component: ComponentType,
}

/// A fully linked component graph.
#[derive(Clone)]
pub struct LinkedComponentType {
    pub(crate) component: ComponentType,
}

/// A component that can participate in Slang composition.
///
/// The trait is intentionally limited to the common `IComponentType` view
/// needed by `Session::create_composite_component_type`. Concrete wrappers
/// retain their distinct methods and ownership.
pub trait Component {
    fn as_component_type(&self) -> &ComponentType;
}

impl Component for ComponentType {
    fn as_component_type(&self) -> &ComponentType {
        self
    }
}

impl Component for Module {
    fn as_component_type(&self) -> &ComponentType {
        &self.component
    }
}

impl Component for EntryPoint {
    fn as_component_type(&self) -> &ComponentType {
        &self.component
    }
}

impl Component for CompositeComponentType {
    fn as_component_type(&self) -> &ComponentType {
        &self.component
    }
}

impl Component for LinkedComponentType {
    fn as_component_type(&self) -> &ComponentType {
        &self.component
    }
}

impl AsRef<ComponentType> for ComponentType {
    fn as_ref(&self) -> &ComponentType {
        self
    }
}

impl AsRef<ComponentType> for dyn Component + '_ {
    fn as_ref(&self) -> &ComponentType {
        self.as_component_type()
    }
}

impl fmt::Debug for ComponentType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ComponentType")
            .field("raw", &self.inner.raw)
            .finish()
    }
}

macro_rules! impl_component_wrapper {
    ($type:ty, $name:literal) => {
        impl Deref for $type {
            type Target = ComponentType;

            fn deref(&self) -> &Self::Target {
                &self.component
            }
        }

        impl AsRef<ComponentType> for $type {
            fn as_ref(&self) -> &ComponentType {
                &self.component
            }
        }

        impl fmt::Debug for $type {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter
                    .debug_struct($name)
                    .field("raw", &self.component.inner.raw)
                    .finish()
            }
        }
    };
}

impl_component_wrapper!(Module, "Module");
impl_component_wrapper!(EntryPoint, "EntryPoint");
impl_component_wrapper!(CompositeComponentType, "CompositeComponentType");
impl_component_wrapper!(LinkedComponentType, "LinkedComponentType");

impl ComponentType {
    pub(crate) fn from_raw(
        raw: ptr::NonNull<sys::IComponentType>,
        session: Rc<SessionInner>,
    ) -> Self {
        Self {
            inner: Rc::new(ComponentInner { raw, session }),
        }
    }

    /// Links this component graph and returns the linked component.
    pub fn link(&self) -> Result<Output<LinkedComponentType>> {
        let mut raw_linked = ptr::null_mut();
        let mut diagnostics = ptr::null_mut();
        let status = unsafe {
            sys::slang_component_type_link(
                self.inner.raw.as_ptr(),
                &mut raw_linked,
                &mut diagnostics,
            )
        };
        unsafe {
            finish_handle(
                status,
                raw_linked,
                diagnostics,
                sys::slang_component_type_destroy,
                |raw_linked| LinkedComponentType {
                    component: ComponentType::from_raw(raw_linked, self.inner.session.clone()),
                },
            )
        }
    }

    /// Returns complete target code for this component graph as a zero-copy
    /// native [`Blob`].
    pub fn get_target_code_blob(&self, target_index: sys::SlangInt) -> Result<Output<Blob>> {
        let mut raw_code = ptr::null_mut();
        let mut diagnostics = ptr::null_mut();
        let status = unsafe {
            sys::slang_component_type_get_target_code(
                self.inner.raw.as_ptr(),
                target_index,
                &mut raw_code,
                &mut diagnostics,
            )
        };
        unsafe { finish_native_blob(status, raw_code, diagnostics) }
    }

    /// Returns complete target code for this component graph copied into a
    /// `Vec<u8>`.
    pub fn get_target_code(&self, target_index: sys::SlangInt) -> Result<Output<Vec<u8>>> {
        Ok(self
            .get_target_code_blob(target_index)?
            .map(|blob| blob.to_vec()))
    }

    /// Returns code for one entry point and one target as a zero-copy native
    /// [`Blob`].
    pub fn get_entry_point_code_blob(
        &self,
        entry_point_index: sys::SlangInt,
        target_index: sys::SlangInt,
    ) -> Result<Output<Blob>> {
        let mut raw_code = ptr::null_mut();
        let mut diagnostics = ptr::null_mut();
        let status = unsafe {
            sys::slang_component_type_get_entry_point_code(
                self.inner.raw.as_ptr(),
                entry_point_index,
                target_index,
                &mut raw_code,
                &mut diagnostics,
            )
        };
        unsafe { finish_native_blob(status, raw_code, diagnostics) }
    }

    /// Returns code for one entry point and one target copied into a `Vec<u8>`.
    pub fn get_entry_point_code(
        &self,
        entry_point_index: sys::SlangInt,
        target_index: sys::SlangInt,
    ) -> Result<Output<Vec<u8>>> {
        Ok(self
            .get_entry_point_code_blob(entry_point_index, target_index)?
            .map(|blob| blob.to_vec()))
    }

    /// Returns the reflection layout for one target.
    pub fn get_layout(&self, target_index: sys::SlangInt) -> Result<Output<ProgramLayout>> {
        let mut raw_layout = ptr::null_mut();
        let mut diagnostics = ptr::null_mut();
        let status = unsafe {
            sys::slang_component_type_get_layout(
                self.inner.raw.as_ptr(),
                target_index,
                &mut raw_layout,
                &mut diagnostics,
            )
        };
        unsafe {
            finish_handle(
                status,
                raw_layout,
                diagnostics,
                sys::slang_program_layout_destroy,
                |raw_layout| ProgramLayout {
                    inner: Rc::new(ProgramLayoutInner {
                        raw: raw_layout,
                        _owner: self.inner.clone(),
                    }),
                },
            )
        }
    }
}

impl Module {
    /// Finds and validates an entry point in this module.
    pub fn find_and_check_entry_point(
        &self,
        name: &str,
        stage: Stage,
    ) -> Result<Output<EntryPoint>> {
        let name = CString::new(name).map_err(|_| Error::invalid_argument())?;
        let mut raw_entry_point = ptr::null_mut();
        let mut diagnostics = ptr::null_mut();
        let status = unsafe {
            sys::slang_module_find_and_check_entry_point(
                self.component.inner.raw.as_ptr().cast::<sys::IModule>(),
                name.as_ptr(),
                stage.as_raw(),
                &mut raw_entry_point,
                &mut diagnostics,
            )
        };
        unsafe {
            finish_handle(
                status,
                raw_entry_point.cast::<sys::IComponentType>(),
                diagnostics,
                sys::slang_component_type_destroy,
                |raw_entry_point| EntryPoint {
                    component: ComponentType::from_raw(
                        raw_entry_point,
                        self.component.inner.session.clone(),
                    ),
                },
            )
        }
    }

    /// Returns the module name copied into an owned Rust string.
    pub fn name(&self) -> Option<String> {
        let name = unsafe {
            sys::slang_module_get_name(self.component.inner.raw.as_ptr().cast::<sys::IModule>())
        };
        c_string(name)
    }

    /// Returns the source file path copied into an owned Rust string.
    pub fn file_path(&self) -> Option<String> {
        let path = unsafe {
            sys::slang_module_get_file_path(
                self.component.inner.raw.as_ptr().cast::<sys::IModule>(),
            )
        };
        c_string(path)
    }
}

struct ProgramLayoutInner {
    raw: ptr::NonNull<sys::ProgramLayout>,
    // Slang documents layouts as belonging to their component type. Keeping
    // the owner alive prevents the native layout from outliving its graph.
    _owner: Rc<ComponentInner>,
}

/// Reflection layout for a component graph.
#[derive(Clone)]
pub struct ProgramLayout {
    inner: Rc<ProgramLayoutInner>,
}

impl fmt::Debug for ProgramLayout {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ProgramLayout")
            .field("raw", &self.inner.raw)
            .finish()
    }
}

impl ProgramLayout {
    fn raw_reflection(&self) -> Option<ptr::NonNull<sys::SlangReflection>> {
        ptr::NonNull::new(unsafe {
            sys::slang_program_layout_get_reflection(self.inner.raw.as_ptr())
        })
    }

    /// Returns the number of global shader parameters in this layout.
    pub fn get_parameter_count(&self) -> u32 {
        let Some(reflection) = self.raw_reflection() else {
            return 0;
        };
        unsafe { sys::slang_reflection_get_parameter_count(reflection.as_ptr()) }
    }

    /// Returns one global shader parameter layout by index.
    pub fn get_parameter_by_index(&self, index: u32) -> Option<VariableLayoutReflection> {
        let reflection = self.raw_reflection()?;
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_get_parameter_by_index(reflection.as_ptr(), index)
        })?;
        Some(VariableLayoutReflection {
            raw,
            owner: self.inner.clone(),
        })
    }

    /// Iterates over all global shader parameters in this layout.
    pub fn parameters(&self) -> impl Iterator<Item = VariableLayoutReflection> + '_ {
        (0..self.get_parameter_count()).filter_map(|index| self.get_parameter_by_index(index))
    }

    /// Returns the number of entry points in this layout.
    pub fn get_entry_point_count(&self) -> sys::SlangUInt {
        let Some(reflection) = self.raw_reflection() else {
            return 0;
        };
        unsafe { sys::slang_reflection_get_entry_point_count(reflection.as_ptr()) }
    }

    /// Returns one entry-point reflection object by index.
    pub fn get_entry_point_by_index(&self, index: sys::SlangUInt) -> Option<EntryPointReflection> {
        let reflection = self.raw_reflection()?;
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_get_entry_point_by_index(reflection.as_ptr(), index)
        })?;
        Some(EntryPointReflection {
            raw,
            owner: self.inner.clone(),
        })
    }

    /// Iterates over all reflected entry points in this layout.
    pub fn entry_points(&self) -> impl Iterator<Item = EntryPointReflection> + '_ {
        (0..self.get_entry_point_count()).filter_map(|index| self.get_entry_point_by_index(index))
    }

    /// Finds an entry point by its reflected name.
    pub fn find_entry_point_by_name(&self, name: &str) -> Result<Option<EntryPointReflection>> {
        let name = CString::new(name).map_err(|_| Error::invalid_argument())?;
        let Some(reflection) = self.raw_reflection() else {
            return Ok(None);
        };
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_find_entry_point_by_name(reflection.as_ptr(), name.as_ptr())
        });
        Ok(raw.map(|raw| EntryPointReflection {
            raw,
            owner: self.inner.clone(),
        }))
    }

    /// Finds a reflected shader type by its fully qualified name.
    pub fn find_type_by_name(&self, name: &str) -> Result<Option<TypeReflection>> {
        let name = CString::new(name).map_err(|_| Error::invalid_argument())?;
        let Some(reflection) = self.raw_reflection() else {
            return Ok(None);
        };
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_find_type_by_name(reflection.as_ptr(), name.as_ptr())
        });
        Ok(raw.map(|raw| TypeReflection {
            raw,
            owner: self.inner.clone(),
        }))
    }

    /// Returns layout information for a reflected type under the requested
    /// Slang layout rules.
    pub fn get_type_layout(
        &self,
        reflection_type: &TypeReflection,
        rules: LayoutRules,
    ) -> Result<Option<TypeLayoutReflection>> {
        if !Rc::ptr_eq(&self.inner, &reflection_type.owner) {
            return Err(Error::invalid_argument());
        }
        let Some(reflection) = self.raw_reflection() else {
            return Ok(None);
        };
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_get_type_layout(
                reflection.as_ptr(),
                reflection_type.raw.as_ptr(),
                rules.as_raw(),
            )
        });
        Ok(raw.map(|raw| TypeLayoutReflection {
            raw,
            owner: self.inner.clone(),
        }))
    }

    /// Returns the layout for global-scope parameters.
    pub fn get_global_params_type_layout(&self) -> Option<TypeLayoutReflection> {
        let reflection = self.raw_reflection()?;
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_get_global_params_type_layout(reflection.as_ptr())
        })?;
        Some(TypeLayoutReflection {
            raw,
            owner: self.inner.clone(),
        })
    }

    /// Returns the variable layout for global-scope parameters.
    pub fn get_global_params_var_layout(&self) -> Option<VariableLayoutReflection> {
        let reflection = self.raw_reflection()?;
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_get_global_params_var_layout(reflection.as_ptr())
        })?;
        Some(VariableLayoutReflection {
            raw,
            owner: self.inner.clone(),
        })
    }

    /// Serializes this layout using Slang's JSON reflection format as a
    /// zero-copy native [`Blob`].
    pub fn to_json_blob(&self) -> Result<Output<Blob>> {
        let Some(reflection) = self.raw_reflection() else {
            return Err(Error::from_status(sys::SLANG_E_INVALID_HANDLE));
        };
        let mut raw_json = ptr::null_mut();
        let status = unsafe { sys::slang_reflection_to_json(reflection.as_ptr(), &mut raw_json) };
        unsafe { finish_native_blob(status, raw_json, ptr::null_mut()) }
    }

    /// Serializes this layout using Slang's JSON reflection format copied into
    /// a `Vec<u8>`.
    pub fn to_json(&self) -> Result<Output<Vec<u8>>> {
        Ok(self.to_json_blob()?.map(|blob| blob.to_vec()))
    }

    /// Serializes this layout and decodes it as UTF-8 with replacement for
    /// malformed bytes.
    pub fn to_json_string(&self) -> Result<Output<String>> {
        Ok(self
            .to_json_blob()?
            .map(|blob| blob.to_string_lossy().into_owned()))
    }
}

/// Reflection for one entry point in a [`ProgramLayout`].
#[derive(Clone)]
pub struct EntryPointReflection {
    raw: ptr::NonNull<sys::SlangReflectionEntryPoint>,
    owner: Rc<ProgramLayoutInner>,
}

impl fmt::Debug for EntryPointReflection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EntryPointReflection")
            .field("name", &self.get_name())
            .field("stage", &self.get_stage())
            .finish()
    }
}

impl EntryPointReflection {
    /// Returns the reflected entry-point name.
    pub fn get_name(&self) -> Option<String> {
        let name = unsafe { sys::slang_reflection_entry_point_get_name(self.raw.as_ptr()) };
        c_string(name)
    }

    /// Returns the Slang stage associated with this entry point.
    pub fn get_stage(&self) -> Stage {
        Stage::from_raw(unsafe { sys::slang_reflection_entry_point_get_stage(self.raw.as_ptr()) })
    }

    /// Returns the number of reflected entry-point parameters.
    pub fn get_parameter_count(&self) -> u32 {
        unsafe { sys::slang_reflection_entry_point_get_parameter_count(self.raw.as_ptr()) }
    }

    /// Returns one reflected entry-point parameter by index.
    pub fn get_parameter_by_index(&self, index: u32) -> Option<VariableLayoutReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_entry_point_get_parameter_by_index(self.raw.as_ptr(), index)
        })?;
        Some(VariableLayoutReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Iterates over all reflected parameters of this entry point.
    pub fn parameters(&self) -> impl Iterator<Item = VariableLayoutReflection> + '_ {
        (0..self.get_parameter_count()).filter_map(|index| self.get_parameter_by_index(index))
    }

    /// Returns the reflected layout of the entry-point parameter block.
    pub fn get_var_layout(&self) -> Option<VariableLayoutReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_entry_point_get_var_layout(self.raw.as_ptr())
        })?;
        Some(VariableLayoutReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the reflected layout of the entry-point result variable.
    pub fn get_result_var_layout(&self) -> Option<VariableLayoutReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_entry_point_get_result_var_layout(self.raw.as_ptr())
        })?;
        Some(VariableLayoutReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the compute thread-group dimensions for the requested number
    /// of axes.
    pub fn get_compute_thread_group_size(&self, axis_count: usize) -> Result<Vec<sys::SlangUInt>> {
        let axis_count_u64 =
            sys::SlangUInt::try_from(axis_count).map_err(|_| Error::invalid_argument())?;
        let mut sizes = vec![0; axis_count];
        unsafe {
            sys::slang_reflection_entry_point_get_compute_thread_group_size(
                self.raw.as_ptr(),
                axis_count_u64,
                sizes.as_mut_ptr(),
            );
        }
        Ok(sizes)
    }
}

/// Reflection for a Slang type declaration.
#[derive(Clone)]
pub struct TypeReflection {
    raw: ptr::NonNull<sys::SlangReflectionType>,
    owner: Rc<ProgramLayoutInner>,
}

impl fmt::Debug for TypeReflection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TypeReflection")
            .field("name", &self.get_name())
            .field("kind", &self.get_kind())
            .finish()
    }
}

impl TypeReflection {
    /// Returns the Slang type kind.
    pub fn get_kind(&self) -> TypeKind {
        TypeKind::from_raw(unsafe { sys::slang_reflection_type_get_kind(self.raw.as_ptr()) })
    }

    /// Returns the reflected type name.
    pub fn get_name(&self) -> Option<String> {
        let name = unsafe { sys::slang_reflection_type_get_name(self.raw.as_ptr()) };
        c_string(name)
    }

    /// Returns the number of fields for a struct type.
    pub fn get_field_count(&self) -> u32 {
        unsafe { sys::slang_reflection_type_get_field_count(self.raw.as_ptr()) }
    }

    /// Returns one struct field by index.
    pub fn get_field_by_index(&self, index: u32) -> Option<VariableReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_type_get_field_by_index(self.raw.as_ptr(), index)
        })?;
        Some(VariableReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Iterates over all struct fields of this type.
    pub fn fields(&self) -> impl Iterator<Item = VariableReflection> + '_ {
        (0..self.get_field_count()).filter_map(|index| self.get_field_by_index(index))
    }

    /// Returns the number of elements in an array or vector type.
    ///
    /// Unbounded arrays return [`crate::SLANG_UNBOUNDED_SIZE`]; unknown counts
    /// return [`crate::SLANG_UNKNOWN_SIZE`].
    pub fn get_element_count(&self) -> usize {
        unsafe { sys::slang_reflection_type_get_element_count(self.raw.as_ptr()) }
    }

    /// Returns the element type for an array or vector type.
    pub fn get_element_type(&self) -> Option<TypeReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_type_get_element_type(self.raw.as_ptr())
        })?;
        Some(TypeReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the row count for a matrix type.
    pub fn get_row_count(&self) -> u32 {
        unsafe { sys::slang_reflection_type_get_row_count(self.raw.as_ptr()) }
    }

    /// Returns the column count for a matrix or vector type.
    pub fn get_column_count(&self) -> u32 {
        unsafe { sys::slang_reflection_type_get_column_count(self.raw.as_ptr()) }
    }

    /// Returns the scalar type for a scalar, vector, or matrix type.
    pub fn get_scalar_type(&self) -> ScalarType {
        ScalarType::from_raw(unsafe {
            sys::slang_reflection_type_get_scalar_type(self.raw.as_ptr())
        })
    }

    /// Returns the resource shape for a resource type.
    pub fn get_resource_shape(&self) -> ResourceShape {
        ResourceShape::from_raw(unsafe {
            sys::slang_reflection_type_get_resource_shape(self.raw.as_ptr())
        })
    }

    /// Returns the resource access mode for a resource type.
    pub fn get_resource_access(&self) -> ResourceAccess {
        ResourceAccess::from_raw(unsafe {
            sys::slang_reflection_type_get_resource_access(self.raw.as_ptr())
        })
    }

    /// Returns the result type for a resource type.
    pub fn get_resource_result_type(&self) -> Option<TypeReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_type_get_resource_result_type(self.raw.as_ptr())
        })?;
        Some(TypeReflection {
            raw,
            owner: self.owner.clone(),
        })
    }
}

/// Target-specific layout information for a reflected type.
#[derive(Clone)]
pub struct TypeLayoutReflection {
    raw: ptr::NonNull<sys::SlangReflectionTypeLayout>,
    owner: Rc<ProgramLayoutInner>,
}

impl fmt::Debug for TypeLayoutReflection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TypeLayoutReflection")
            .field("kind", &self.get_kind())
            .field("category", &self.get_parameter_category())
            .finish()
    }
}

impl TypeLayoutReflection {
    /// Returns the reflected type represented by this layout.
    pub fn get_type(&self) -> Option<TypeReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_type_layout_get_type(self.raw.as_ptr())
        })?;
        Some(TypeReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the Slang type kind.
    pub fn get_kind(&self) -> TypeKind {
        TypeKind::from_raw(unsafe { sys::slang_reflection_type_layout_get_kind(self.raw.as_ptr()) })
    }

    /// Returns the size in the requested parameter category.
    ///
    /// Unbounded sizes return [`crate::SLANG_UNBOUNDED_SIZE`]; unknown sizes
    /// return [`crate::SLANG_UNKNOWN_SIZE`].
    pub fn get_size(&self, category: ParameterCategory) -> usize {
        unsafe { sys::slang_reflection_type_layout_get_size(self.raw.as_ptr(), category.as_raw()) }
    }

    /// Returns the stride in the requested parameter category.
    ///
    /// May return [`crate::SLANG_UNBOUNDED_SIZE`] or [`crate::SLANG_UNKNOWN_SIZE`].
    pub fn get_stride(&self, category: ParameterCategory) -> usize {
        unsafe {
            sys::slang_reflection_type_layout_get_stride(self.raw.as_ptr(), category.as_raw())
        }
    }

    /// Returns the alignment in the requested parameter category.
    pub fn get_alignment(&self, category: ParameterCategory) -> i32 {
        unsafe {
            sys::slang_reflection_type_layout_get_alignment(self.raw.as_ptr(), category.as_raw())
        }
    }

    /// Returns the number of fields in a struct layout.
    pub fn get_field_count(&self) -> u32 {
        unsafe { sys::slang_reflection_type_layout_get_field_count(self.raw.as_ptr()) }
    }

    /// Returns one field layout by index.
    pub fn get_field_by_index(&self, index: u32) -> Option<VariableLayoutReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_type_layout_get_field_by_index(self.raw.as_ptr(), index)
        })?;
        Some(VariableLayoutReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Iterates over all struct field layouts of this type layout.
    pub fn fields(&self) -> impl Iterator<Item = VariableLayoutReflection> + '_ {
        (0..self.get_field_count()).filter_map(|index| self.get_field_by_index(index))
    }

    /// Returns the element stride in the requested parameter category.
    pub fn get_element_stride(&self, category: ParameterCategory) -> usize {
        unsafe {
            sys::slang_reflection_type_layout_get_element_stride(
                self.raw.as_ptr(),
                category.as_raw(),
            )
        }
    }

    /// Returns the element type layout for an array or vector layout.
    pub fn get_element_type_layout(&self) -> Option<TypeLayoutReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_type_layout_get_element_type_layout(self.raw.as_ptr())
        })?;
        Some(TypeLayoutReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the element variable layout for an array or vector layout.
    pub fn get_element_var_layout(&self) -> Option<VariableLayoutReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_type_layout_get_element_var_layout(self.raw.as_ptr())
        })?;
        Some(VariableLayoutReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the variable layout that contains this type layout.
    pub fn get_container_var_layout(&self) -> Option<VariableLayoutReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_type_layout_get_container_var_layout(self.raw.as_ptr())
        })?;
        Some(VariableLayoutReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the primary parameter category for this layout.
    pub fn get_parameter_category(&self) -> ParameterCategory {
        ParameterCategory::from_raw(unsafe {
            sys::slang_reflection_type_layout_get_parameter_category(self.raw.as_ptr())
        })
    }

    /// Returns the matrix layout mode used by this type layout.
    pub fn get_matrix_layout_mode(&self) -> MatrixLayoutMode {
        MatrixLayoutMode::from_raw(unsafe {
            sys::slang_reflection_type_layout_get_matrix_layout_mode(self.raw.as_ptr())
        })
    }
}

/// Reflection for a variable declaration.
#[derive(Clone)]
pub struct VariableReflection {
    raw: ptr::NonNull<sys::SlangReflectionVariable>,
    owner: Rc<ProgramLayoutInner>,
}

impl fmt::Debug for VariableReflection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VariableReflection")
            .field("name", &self.get_name())
            .finish()
    }
}

impl VariableReflection {
    /// Returns the reflected variable name.
    pub fn get_name(&self) -> Option<String> {
        let name = unsafe { sys::slang_reflection_variable_get_name(self.raw.as_ptr()) };
        c_string(name)
    }

    /// Returns the reflected variable type.
    pub fn get_type(&self) -> Option<TypeReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_variable_get_type(self.raw.as_ptr())
        })?;
        Some(TypeReflection {
            raw,
            owner: self.owner.clone(),
        })
    }
}

/// Target-specific layout information for a reflected variable.
#[derive(Clone)]
pub struct VariableLayoutReflection {
    raw: ptr::NonNull<sys::SlangReflectionVariableLayout>,
    owner: Rc<ProgramLayoutInner>,
}

impl fmt::Debug for VariableLayoutReflection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VariableLayoutReflection")
            .field(
                "name",
                &self.get_variable().and_then(|variable| variable.get_name()),
            )
            .field("semantic_name", &self.get_semantic_name())
            .field("stage", &self.get_stage())
            .finish()
    }
}

impl VariableLayoutReflection {
    /// Returns the reflected variable declaration.
    pub fn get_variable(&self) -> Option<VariableReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_variable_layout_get_variable(self.raw.as_ptr())
        })?;
        Some(VariableReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the target-specific type layout.
    pub fn get_type_layout(&self) -> Option<TypeLayoutReflection> {
        let raw = ptr::NonNull::new(unsafe {
            sys::slang_reflection_variable_layout_get_type_layout(self.raw.as_ptr())
        })?;
        Some(TypeLayoutReflection {
            raw,
            owner: self.owner.clone(),
        })
    }

    /// Returns the offset in the requested parameter category.
    ///
    /// May return [`crate::SLANG_UNKNOWN_SIZE`] when the offset is not known.
    pub fn get_offset(&self, category: ParameterCategory) -> usize {
        unsafe {
            sys::slang_reflection_variable_layout_get_offset(self.raw.as_ptr(), category.as_raw())
        }
    }

    /// Returns the register space/set in the requested parameter category.
    ///
    /// May return [`crate::SLANG_UNKNOWN_SIZE`] when the space is not known.
    pub fn get_space(&self, category: ParameterCategory) -> usize {
        unsafe {
            sys::slang_reflection_variable_layout_get_space(self.raw.as_ptr(), category.as_raw())
        }
    }

    /// Returns the semantic name, if one is present.
    pub fn get_semantic_name(&self) -> Option<String> {
        let name =
            unsafe { sys::slang_reflection_variable_layout_get_semantic_name(self.raw.as_ptr()) };
        c_string(name)
    }

    /// Returns the semantic index.
    pub fn get_semantic_index(&self) -> usize {
        unsafe { sys::slang_reflection_variable_layout_get_semantic_index(self.raw.as_ptr()) }
    }

    /// Returns the stage associated with this variable, if any.
    pub fn get_stage(&self) -> Stage {
        Stage::from_raw(unsafe {
            sys::slang_reflection_variable_layout_get_stage(self.raw.as_ptr())
        })
    }

    /// Returns the register/binding index for a shader parameter.
    ///
    /// Mirrors upstream `spReflectionParameter_GetBindingIndex`, which narrows
    /// `size_t` to `u32` (so an unknown index is `u32::MAX - 1`). Use
    /// [`Self::get_offset`] to preserve full `usize` sentinel width.
    pub fn get_binding_index(&self) -> u32 {
        unsafe {
            sys::slang_reflection_parameter_get_binding_index(
                self.raw.as_ptr().cast::<sys::SlangReflectionParameter>(),
            )
        }
    }

    /// Returns the register space/set for a shader parameter.
    ///
    /// Mirrors upstream `spReflectionParameter_GetBindingSpace`, which narrows
    /// `size_t` to `u32` (so an unknown space is `u32::MAX - 1`). Use
    /// [`Self::get_space`] to preserve full `usize` sentinel width.
    pub fn get_binding_space(&self) -> u32 {
        unsafe {
            sys::slang_reflection_parameter_get_binding_space(
                self.raw.as_ptr().cast::<sys::SlangReflectionParameter>(),
            )
        }
    }
}

impl Drop for ComponentInner {
    fn drop(&mut self) {
        unsafe { sys::slang_component_type_destroy(self.raw.as_ptr()) };
    }
}

impl Drop for ProgramLayoutInner {
    fn drop(&mut self) {
        unsafe { sys::slang_program_layout_destroy(self.raw.as_ptr()) };
    }
}

fn c_string(value: *const std::ffi::c_char) -> Option<String> {
    if value.is_null() {
        None
    } else {
        Some(
            unsafe { CStr::from_ptr(value) }
                .to_string_lossy()
                .into_owned(),
        )
    }
}
