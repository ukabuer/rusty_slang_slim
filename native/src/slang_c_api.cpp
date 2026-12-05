#include <slang-com-ptr.h>
#include <slang.h>
#include <core/slang-blob.h>

#include "slang_c_api.h"

#include <atomic>
#include <cstring>
#include <limits>
#include <memory>
#include <new>
#include <vector>

namespace
{
/* Keep the C projection mechanically honest as Slang evolves. The fields
 * below are the ABI-visible subset of the corresponding C++ records; all
 * translation into the namespaced Slang records happens in one place. */
static_assert(sizeof(SlangTargetDesc) == sizeof(slang::TargetDesc));
static_assert(offsetof(SlangTargetDesc, structureSize) == offsetof(slang::TargetDesc, structureSize));
static_assert(offsetof(SlangTargetDesc, format) == offsetof(slang::TargetDesc, format));
static_assert(offsetof(SlangTargetDesc, profile) == offsetof(slang::TargetDesc, profile));
static_assert(offsetof(SlangTargetDesc, flags) == offsetof(slang::TargetDesc, flags));
static_assert(offsetof(SlangTargetDesc, floatingPointMode) ==
              offsetof(slang::TargetDesc, floatingPointMode));
static_assert(offsetof(SlangTargetDesc, lineDirectiveMode) ==
              offsetof(slang::TargetDesc, lineDirectiveMode));
static_assert(offsetof(SlangTargetDesc, forceGLSLScalarBufferLayout) ==
              offsetof(slang::TargetDesc, forceGLSLScalarBufferLayout));
static_assert(offsetof(SlangTargetDesc, compilerOptionEntries) ==
              offsetof(slang::TargetDesc, compilerOptionEntries));
static_assert(offsetof(SlangTargetDesc, compilerOptionEntryCount) ==
              offsetof(slang::TargetDesc, compilerOptionEntryCount));
static_assert(sizeof(CompilerOptionValue) == sizeof(slang::CompilerOptionValue));
static_assert(offsetof(CompilerOptionValue, kind) == offsetof(slang::CompilerOptionValue, kind));
static_assert(offsetof(CompilerOptionValue, intValue0) ==
              offsetof(slang::CompilerOptionValue, intValue0));
static_assert(offsetof(CompilerOptionValue, intValue1) ==
              offsetof(slang::CompilerOptionValue, intValue1));
static_assert(offsetof(CompilerOptionValue, stringValue0) ==
              offsetof(slang::CompilerOptionValue, stringValue0));
static_assert(offsetof(CompilerOptionValue, stringValue1) ==
              offsetof(slang::CompilerOptionValue, stringValue1));
static_assert(sizeof(CompilerOptionEntry) == sizeof(slang::CompilerOptionEntry));
static_assert(offsetof(CompilerOptionEntry, name) == offsetof(slang::CompilerOptionEntry, name));
static_assert(offsetof(CompilerOptionEntry, value) == offsetof(slang::CompilerOptionEntry, value));
static_assert(sizeof(SlangSessionDesc) == sizeof(slang::SessionDesc));
static_assert(offsetof(SlangSessionDesc, structureSize) == offsetof(slang::SessionDesc, structureSize));
static_assert(offsetof(SlangSessionDesc, targets) == offsetof(slang::SessionDesc, targets));
static_assert(offsetof(SlangSessionDesc, targetCount) == offsetof(slang::SessionDesc, targetCount));
static_assert(offsetof(SlangSessionDesc, flags) == offsetof(slang::SessionDesc, flags));
static_assert(offsetof(SlangSessionDesc, defaultMatrixLayoutMode) ==
              offsetof(slang::SessionDesc, defaultMatrixLayoutMode));
static_assert(offsetof(SlangSessionDesc, searchPaths) == offsetof(slang::SessionDesc, searchPaths));
static_assert(offsetof(SlangSessionDesc, searchPathCount) ==
              offsetof(slang::SessionDesc, searchPathCount));
static_assert(offsetof(SlangSessionDesc, preprocessorMacros) ==
              offsetof(slang::SessionDesc, preprocessorMacros));
static_assert(offsetof(SlangSessionDesc, preprocessorMacroCount) ==
              offsetof(slang::SessionDesc, preprocessorMacroCount));
static_assert(offsetof(SlangSessionDesc, fileSystem) == offsetof(slang::SessionDesc, fileSystem));
static_assert(offsetof(SlangSessionDesc, enableEffectAnnotations) ==
              offsetof(slang::SessionDesc, enableEffectAnnotations));
static_assert(offsetof(SlangSessionDesc, allowGLSLSyntax) ==
              offsetof(slang::SessionDesc, allowGLSLSyntax));
static_assert(offsetof(SlangSessionDesc, compilerOptionEntries) ==
              offsetof(slang::SessionDesc, compilerOptionEntries));
static_assert(offsetof(SlangSessionDesc, compilerOptionEntryCount) ==
              offsetof(slang::SessionDesc, compilerOptionEntryCount));
static_assert(offsetof(SlangSessionDesc, skipSPIRVValidation) ==
              offsetof(slang::SessionDesc, skipSPIRVValidation));

/* Verify projected upstream scalar/enum values so Slang upgrades cannot
 * silently shift constants mirrored by slang_c_api.h and slang-slim-sys. */
static_assert(static_cast<int32_t>(slang::CompilerOptionValueKind::Int) == COMPILER_OPTION_VALUE_INT);
static_assert(static_cast<int32_t>(slang::CompilerOptionValueKind::String) == COMPILER_OPTION_VALUE_STRING);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::Language) == COMPILER_OPTION_LANGUAGE);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::MatrixLayoutColumn) ==
              COMPILER_OPTION_MATRIX_LAYOUT_COLUMN);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::MatrixLayoutRow) ==
              COMPILER_OPTION_MATRIX_LAYOUT_ROW);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::ZeroInitialize) ==
              COMPILER_OPTION_ZERO_INITIALIZE);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::WarningsAsErrors) ==
              COMPILER_OPTION_WARNINGS_AS_ERRORS);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DisableWarnings) ==
              COMPILER_OPTION_DISABLE_WARNINGS);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::EnableWarning) ==
              COMPILER_OPTION_ENABLE_WARNING);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DisableWarning) ==
              COMPILER_OPTION_DISABLE_WARNING);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::SkipSPIRVValidation) ==
              COMPILER_OPTION_SKIP_SPIRV_VALIDATION);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::MinimumSlangOptimization) ==
              COMPILER_OPTION_MINIMUM_SLANG_OPTIMIZATION);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::PreserveParameters) ==
              COMPILER_OPTION_PRESERVE_PARAMETERS);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::Capability) ==
              COMPILER_OPTION_CAPABILITY);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DefaultImageFormatUnknown) ==
              COMPILER_OPTION_DEFAULT_IMAGE_FORMAT_UNKNOWN);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::FloatingPointMode) ==
              COMPILER_OPTION_FLOATING_POINT_MODE);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DebugInformation) ==
              COMPILER_OPTION_DEBUG_INFORMATION);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::LineDirectiveMode) ==
              COMPILER_OPTION_LINE_DIRECTIVE_MODE);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::Optimization) ==
              COMPILER_OPTION_OPTIMIZATION);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::Obfuscate) ==
              COMPILER_OPTION_OBFUSCATE);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::VulkanBindShift) ==
              COMPILER_OPTION_VULKAN_BIND_SHIFT);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::VulkanBindGlobals) ==
              COMPILER_OPTION_VULKAN_BIND_GLOBALS);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::VulkanInvertY) ==
              COMPILER_OPTION_VULKAN_INVERT_Y);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::VulkanUseDxPositionW) ==
              COMPILER_OPTION_VULKAN_USE_DX_POSITION_W);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::VulkanUseEntryPointName) ==
              COMPILER_OPTION_VULKAN_USE_ENTRY_POINT_NAME);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::VulkanUseGLLayout) ==
              COMPILER_OPTION_VULKAN_USE_GL_LAYOUT);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::VulkanEmitReflection) ==
              COMPILER_OPTION_VULKAN_EMIT_REFLECTION);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::GLSLForceScalarLayout) ==
              COMPILER_OPTION_GLSL_FORCE_SCALAR_LAYOUT);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::EnableEffectAnnotations) ==
              COMPILER_OPTION_ENABLE_EFFECT_ANNOTATIONS);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::EmitSpirvDirectly) ==
              COMPILER_OPTION_EMIT_SPIRV_DIRECTLY);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::NoMangle) ==
              COMPILER_OPTION_NO_MANGLE);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::AllowGLSL) ==
              COMPILER_OPTION_ALLOW_GLSL);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::BindlessSpaceIndex) ==
              COMPILER_OPTION_BINDLESS_SPACE_INDEX);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::LanguageVersion) ==
              COMPILER_OPTION_LANGUAGE_VERSION);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::EmitReflectionJSON) ==
              COMPILER_OPTION_EMIT_REFLECTION_JSON);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DebugInformationFormat) ==
              COMPILER_OPTION_DEBUG_INFORMATION_FORMAT);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::VulkanBindShiftAll) ==
              COMPILER_OPTION_VULKAN_BIND_SHIFT_ALL);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::GenerateWholeProgram) ==
              COMPILER_OPTION_GENERATE_WHOLE_PROGRAM);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::ForceDXLayout) ==
              COMPILER_OPTION_FORCE_DX_LAYOUT);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DenormalModeFp16) ==
              COMPILER_OPTION_DENORMAL_MODE_FP16);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DenormalModeFp32) ==
              COMPILER_OPTION_DENORMAL_MODE_FP32);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DenormalModeFp64) ==
              COMPILER_OPTION_DENORMAL_MODE_FP64);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::ForceCLayout) ==
              COMPILER_OPTION_FORCE_C_LAYOUT);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::WarningLevel) ==
              COMPILER_OPTION_WARNING_LEVEL);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::DebugInfoIncludeSource) ==
              COMPILER_OPTION_DEBUG_INFO_INCLUDE_SOURCE);
static_assert(
    static_cast<int32_t>(slang::CompilerOptionName::EnableExtendedHLSLBackwardsCompatibility) ==
    COMPILER_OPTION_ENABLE_EXTENDED_HLSL_BACKWARDS_COMPATIBILITY);
static_assert(static_cast<int32_t>(slang::CompilerOptionName::HLSLMethodsMutatingByDefault) ==
              COMPILER_OPTION_HLSL_METHODS_MUTATING_BY_DEFAULT);

static_assert(SLANG_API_VERSION == 0);
static_assert(SLANG_LANGUAGE_VERSION_UNKNOWN == 0);
static_assert(SLANG_LANGUAGE_VERSION_LEGACY == 2018);
static_assert(SLANG_LANGUAGE_VERSION_2025 == 2025);
static_assert(SLANG_LANGUAGE_VERSION_2026 == 2026);
static_assert(SLANG_LANGUAGE_VERSION_202C == 2027);
static_assert(SLANG_LANGUAGE_VERSION_DEFAULT == SLANG_LANGUAGE_VERSION_LEGACY);
static_assert(SLANG_LANGUAGE_VERSION_LATEST == SLANG_LANGUAGE_VERSION_2026);
static_assert(SLANG_LANGUAGE_VERSION_NEXT == SLANG_LANGUAGE_VERSION_202C);

static_assert(SLANG_TARGET_UNKNOWN == 0);
static_assert(SLANG_GLSL == 2);
static_assert(SLANG_HLSL == 5);
static_assert(SLANG_SPIRV == 6);
static_assert(SLANG_SPIRV_ASM == 7);
static_assert(SLANG_DXBC == 8);
static_assert(SLANG_DXIL == 10);
static_assert(SLANG_METAL == 24);
static_assert(SLANG_WGSL == 28);
static_assert(SLANG_SHADER_LLVM_IR == 36);
static_assert(SLANG_TARGET_COUNT_OF == 37);

static_assert(SLANG_TARGET_FLAG_PARAMETER_BLOCKS_USE_REGISTER_SPACES == (1u << 4));
static_assert(SLANG_TARGET_FLAG_GENERATE_WHOLE_PROGRAM == (1u << 8));
static_assert(SLANG_TARGET_FLAG_DUMP_IR == (1u << 9));
static_assert(SLANG_TARGET_FLAG_GENERATE_SPIRV_DIRECTLY == (1u << 10));

static_assert(SLANG_FLOATING_POINT_MODE_DEFAULT == 0);
static_assert(SLANG_FLOATING_POINT_MODE_FAST == 1);
static_assert(SLANG_FLOATING_POINT_MODE_PRECISE == 2);

static_assert(SLANG_FP_DENORM_MODE_ANY == 0);
static_assert(SLANG_FP_DENORM_MODE_PRESERVE == 1);
static_assert(SLANG_FP_DENORM_MODE_FTZ == 2);

static_assert(SLANG_LINE_DIRECTIVE_MODE_DEFAULT == 0);
static_assert(SLANG_LINE_DIRECTIVE_MODE_NONE == 1);
static_assert(SLANG_LINE_DIRECTIVE_MODE_STANDARD == 2);
static_assert(SLANG_LINE_DIRECTIVE_MODE_GLSL == 3);
static_assert(SLANG_LINE_DIRECTIVE_MODE_SOURCE_MAP == 4);

static_assert(SLANG_MATRIX_LAYOUT_MODE_UNKNOWN == 0);
static_assert(SLANG_MATRIX_LAYOUT_ROW_MAJOR == 1);
static_assert(SLANG_MATRIX_LAYOUT_COLUMN_MAJOR == 2);

static_assert(SLANG_DEBUG_INFO_LEVEL_NONE == 0);
static_assert(SLANG_DEBUG_INFO_LEVEL_MINIMAL == 1);
static_assert(SLANG_DEBUG_INFO_LEVEL_STANDARD == 2);
static_assert(SLANG_DEBUG_INFO_LEVEL_MAXIMAL == 3);

static_assert(SLANG_DEBUG_INFO_FORMAT_DEFAULT == 0);
static_assert(SLANG_DEBUG_INFO_FORMAT_C7 == 1);
static_assert(SLANG_DEBUG_INFO_FORMAT_PDB == 2);
static_assert(SLANG_DEBUG_INFO_FORMAT_STABS == 3);
static_assert(SLANG_DEBUG_INFO_FORMAT_COFF == 4);
static_assert(SLANG_DEBUG_INFO_FORMAT_DWARF == 5);

static_assert(SLANG_OPTIMIZATION_LEVEL_NONE == 0);
static_assert(SLANG_OPTIMIZATION_LEVEL_DEFAULT == 1);
static_assert(SLANG_OPTIMIZATION_LEVEL_HIGH == 2);
static_assert(SLANG_OPTIMIZATION_LEVEL_MAXIMAL == 3);

static_assert(SLANG_WARNING_LEVEL_DEFAULT == 0);
static_assert(SLANG_WARNING_LEVEL_ALL == 1);
static_assert(SLANG_WARNING_LEVEL_EXTRA == 2);
static_assert(SLANG_WARNING_LEVEL_PEDANTIC == 3);

static_assert(SLANG_STAGE_NONE == 0);
static_assert(SLANG_STAGE_VERTEX == 1);
static_assert(SLANG_STAGE_HULL == 2);
static_assert(SLANG_STAGE_DOMAIN == 3);
static_assert(SLANG_STAGE_GEOMETRY == 4);
static_assert(SLANG_STAGE_FRAGMENT == 5);
static_assert(SLANG_STAGE_PIXEL == SLANG_STAGE_FRAGMENT);
static_assert(SLANG_STAGE_COMPUTE == 6);
static_assert(SLANG_STAGE_RAY_GENERATION == 7);
static_assert(SLANG_STAGE_MESH == 13);
static_assert(SLANG_STAGE_AMPLIFICATION == 14);
static_assert(SLANG_STAGE_DISPATCH == 15);
static_assert(SLANG_STAGE_NODE == 16);
static_assert(SLANG_STAGE_COUNT == 17);

static_assert(SLANG_SOURCE_LANGUAGE_UNKNOWN == 0);
static_assert(SLANG_SOURCE_LANGUAGE_SLANG == 1);
static_assert(SLANG_SOURCE_LANGUAGE_HLSL == 2);
static_assert(SLANG_SOURCE_LANGUAGE_GLSL == 3);
static_assert(SLANG_SOURCE_LANGUAGE_COUNT_OF == 11);

static_assert(SLANG_TYPE_KIND_NONE == 0);
static_assert(SLANG_TYPE_KIND_STRUCT == 1);
static_assert(SLANG_TYPE_KIND_CONSTANT_BUFFER == 6);
static_assert(SLANG_TYPE_KIND_RESOURCE == 7);
static_assert(SLANG_TYPE_KIND_PARAMETER_BLOCK == 11);
static_assert(SLANG_TYPE_KIND_POINTER == 18);
static_assert(SLANG_TYPE_KIND_DYNAMIC_RESOURCE == 19);
static_assert(SLANG_TYPE_KIND_ENUM == 20);
static_assert(SLANG_TYPE_KIND_COUNT == 21);

static_assert(SLANG_SCALAR_TYPE_NONE == 0);
static_assert(SLANG_SCALAR_TYPE_VOID == 1);
static_assert(SLANG_SCALAR_TYPE_BOOL == 2);
static_assert(SLANG_SCALAR_TYPE_INT32 == 3);
static_assert(SLANG_SCALAR_TYPE_UINT32 == 4);
static_assert(SLANG_SCALAR_TYPE_FLOAT32 == 8);
static_assert(SLANG_SCALAR_TYPE_BFLOAT16 == 16);
static_assert(SLANG_SCALAR_TYPE_FLOAT_E4M3 == 17);
static_assert(SLANG_SCALAR_TYPE_FLOAT_E5M2 == 18);

static_assert(SLANG_RESOURCE_BASE_SHAPE_MASK == 0x0F);
static_assert(SLANG_TEXTURE_2D == 0x02);
static_assert(SLANG_STRUCTURED_BUFFER == 0x06);
static_assert(SLANG_ACCELERATION_STRUCTURE == 0x09);
static_assert(SLANG_RESOURCE_EXT_SHAPE_MASK == 0x1F0);
static_assert(SLANG_RESOURCE_ACCESS_READ == 1);
static_assert(SLANG_RESOURCE_ACCESS_READ_WRITE == 2);
static_assert(SLANG_RESOURCE_ACCESS_UNKNOWN == 0x7FFFFFFF);

static_assert(SLANG_PARAMETER_CATEGORY_NONE == 0);
static_assert(SLANG_PARAMETER_CATEGORY_CONSTANT_BUFFER == 2);
static_assert(SLANG_PARAMETER_CATEGORY_SHADER_RESOURCE == 3);
static_assert(SLANG_PARAMETER_CATEGORY_UNORDERED_ACCESS == 4);
static_assert(SLANG_PARAMETER_CATEGORY_VARYING_INPUT == 5);
static_assert(SLANG_PARAMETER_CATEGORY_VARYING_OUTPUT == 6);
static_assert(SLANG_PARAMETER_CATEGORY_SAMPLER_STATE == 7);
static_assert(SLANG_PARAMETER_CATEGORY_UNIFORM == 8);
static_assert(SLANG_PARAMETER_CATEGORY_DESCRIPTOR_TABLE_SLOT == 9);
static_assert(SLANG_PARAMETER_CATEGORY_PUSH_CONSTANT_BUFFER == 11);
static_assert(SLANG_PARAMETER_CATEGORY_REGISTER_SPACE == 12);
static_assert(SLANG_PARAMETER_CATEGORY_SUBPASS == 21);
static_assert(SLANG_PARAMETER_CATEGORY_METAL_PAYLOAD == 24);
static_assert(SLANG_PARAMETER_CATEGORY_COUNT == 25);

static_assert(SLANG_LAYOUT_RULES_DEFAULT == 0);
static_assert(SLANG_LAYOUT_RULES_METAL_ARGUMENT_BUFFER_TIER_2 == 1);
static_assert(SLANG_LAYOUT_RULES_DEFAULT_STRUCTURED_BUFFER == 2);
static_assert(SLANG_LAYOUT_RULES_DEFAULT_CONSTANT_BUFFER == 3);

bool sameGuid(const SlangUUID& left, const SlangUUID& right) noexcept
{
    return std::memcmp(&left, &right, sizeof(SlangUUID)) == 0;
}

class RawFileSystem final : public ISlangFileSystem
{
public:
    RawFileSystem(
        SlangLoadFileFunc callback,
        void* callbackUserData,
        SlangDestroyUserDataFunc destroyUserData)
        : m_callback(callback)
        , m_callbackUserData(callbackUserData)
        , m_destroyUserData(destroyUserData)
    {}

    ~RawFileSystem()
    {
        if (!m_destroyUserData)
            return;
        try
        {
            m_destroyUserData(m_callbackUserData);
        }
        catch (...)
        {
            // Destructors across the C ABI must never throw.
        }
    }

    SLANG_NO_THROW SlangResult SLANG_MCALL queryInterface(
        SlangUUID const& uuid,
        void** outObject) override
    {
        if (!outObject)
            return SLANG_E_INVALID_ARG;
        *outObject = nullptr;
        if (sameGuid(uuid, ISlangFileSystem::getTypeGuid()))
            *outObject = static_cast<ISlangFileSystem*>(this);
        else if (sameGuid(uuid, ISlangCastable::getTypeGuid()))
            *outObject = static_cast<ISlangCastable*>(this);
        else if (sameGuid(uuid, ISlangUnknown::getTypeGuid()))
            *outObject = static_cast<ISlangUnknown*>(this);
        else
            return SLANG_E_NO_INTERFACE;
        addRef();
        return SLANG_OK;
    }

    SLANG_NO_THROW uint32_t SLANG_MCALL addRef() override
    {
        return m_refCount.fetch_add(1, std::memory_order_relaxed) + 1;
    }

    SLANG_NO_THROW uint32_t SLANG_MCALL release() override
    {
        const uint32_t remaining = m_refCount.fetch_sub(1, std::memory_order_acq_rel) - 1;
        if (remaining == 0)
            delete this;
        return remaining;
    }

    SLANG_NO_THROW void* SLANG_MCALL castAs(const SlangUUID& uuid) override
    {
        if (sameGuid(uuid, ISlangFileSystem::getTypeGuid()))
            return static_cast<ISlangFileSystem*>(this);
        if (sameGuid(uuid, ISlangCastable::getTypeGuid()))
            return static_cast<ISlangCastable*>(this);
        if (sameGuid(uuid, ISlangUnknown::getTypeGuid()))
            return static_cast<ISlangUnknown*>(this);
        return nullptr;
    }

    SLANG_NO_THROW SlangResult SLANG_MCALL loadFile(
        const char* path,
        ISlangBlob** outBlob) override
    {
        if (!path || !outBlob)
            return SLANG_E_INVALID_ARG;
        *outBlob = nullptr;
        if (!m_callback)
            return SLANG_E_NOT_FOUND;
        return m_callback(m_callbackUserData, path, outBlob);
    }

private:
    std::atomic<uint32_t> m_refCount = 1;
    SlangLoadFileFunc m_callback = nullptr;
    void* m_callbackUserData = nullptr;
    SlangDestroyUserDataFunc m_destroyUserData = nullptr;
};

} // namespace

/*
 * Opaque owners for the Slang-shaped raw ABI. The native interface deliberately
 * keeps the upstream COM objects behind these handles: callers see the same
 * ownership boundaries as Slang, while no C++ vtable crosses the FFI boundary.
 */
struct GlobalSession
{
    Slang::ComPtr<slang::IGlobalSession> native;
};

struct Session
{
    Slang::ComPtr<slang::IGlobalSession> global;
    Slang::ComPtr<slang::ISession> native;
};

struct ComponentType
{
    Slang::ComPtr<slang::IComponentType> native;
    Slang::ComPtr<slang::ISession> session;
    slang::IModule* module = nullptr;
};

struct ProgramLayout
{
    Slang::ComPtr<slang::IComponentType> owner;
    slang::ProgramLayout* native = nullptr;
};

namespace
{
/* Keep signed count/index values representable before converting them to a
 * size_t for the temporary pointer array. This is an ABI-safety guard, not a
 * Slang target or feature policy. */
template<typename T>
bool fitsRawSlangInt(T value) noexcept
{
    return value >= 0 && static_cast<uint64_t>(value) <=
        static_cast<uint64_t>(std::numeric_limits<SlangInt>::max());
}

/*
 * The public C header projects Slang's namespaced SessionDesc into a C
 * record. Keep this conversion deliberately shallow: Slang owns/copies the
 * pointed-to descriptors during createSession, just as it does for a native
 * C++ caller. The only work here is copying the versioned prefix into a
 * correctly typed C++ object, which avoids crossing the FFI boundary with a
 * C++ reference or vtable.
 */
slang::SessionDesc makeNativeSessionDesc(const SlangSessionDesc* source) noexcept
{
    slang::SessionDesc destination = {};
    if (!source)
        return destination;

    const std::size_t sourceSize = source->structureSize;
    const std::size_t copySize = sourceSize < sizeof(destination) ? sourceSize : sizeof(destination);
    std::memcpy(&destination, source, copySize);
    return destination;
}

SlangResult exportRawBlob(
    const Slang::ComPtr<slang::IBlob>& source,
    ISlangBlob** outBlob)
{
    if (!outBlob)
        return SLANG_OK;
    *outBlob = nullptr;
    if (!source)
        return SLANG_OK;
    *outBlob = source.get();
    (*outBlob)->addRef();
    return SLANG_OK;
}

std::unique_ptr<ComponentType> makeRawComponent(
    const Slang::ComPtr<slang::IComponentType>& native,
    slang::ISession* session,
    slang::IModule* module = nullptr)
{
    auto handle = std::make_unique<ComponentType>();
    handle->native = native;
    handle->session = session;
    handle->module = module;
    return handle;
}

template<typename Handle, typename Reset>
void destroyRawHandle(Handle* handle, Reset&& reset) noexcept
{
    if (!handle)
        return;
    try
    {
        reset(handle);
        delete handle;
    }
    catch (...)
    {
        // C++ exceptions must not cross the stable C ABI. The opaque handle is
        // intentionally leaked if an unexpected destructor throws.
    }
}
} // namespace

extern "C"
{
SLANG_C_API SlangResult slang_create_global_session(
    const SlangGlobalSessionDesc* desc,
    IGlobalSession** outGlobalSession)
{
    if (!desc || !outGlobalSession)
        return SLANG_E_INVALID_ARG;
    *outGlobalSession = nullptr;
    try
    {
        auto handle = std::make_unique<GlobalSession>();
        const SlangResult status =
            slang_createGlobalSession2(desc, handle->native.writeRef());
        if (SLANG_FAILED(status))
            return status;
        *outGlobalSession = handle.release();
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API void slang_global_session_destroy(IGlobalSession* globalSession)
{
    destroyRawHandle(globalSession, [](GlobalSession* value) {
        value->native.setNull();
    });
}

SLANG_C_API const char* slang_global_session_get_build_tag(
    const IGlobalSession* globalSession)
{
    if (!globalSession || !globalSession->native)
        return nullptr;
    try
    {
        const char* result = nullptr;
        result = globalSession->native->getBuildTagString();
        return result;
    }
    catch (...)
    {
        return nullptr;
    }
}

SLANG_C_API SlangProfileID slang_global_session_find_profile(
    const IGlobalSession* globalSession,
    const char* name)
{
    if (!globalSession || !globalSession->native || !name)
        return SLANG_PROFILE_UNKNOWN;
    try
    {
        SlangProfileID result = SLANG_PROFILE_UNKNOWN;
        result = globalSession->native->findProfile(name);
        return result;
    }
    catch (...)
    {
        return SLANG_PROFILE_UNKNOWN;
    }
}

SLANG_C_API SlangResult slang_global_session_check_compile_target_support(
    const IGlobalSession* globalSession,
    SlangCompileTarget target)
{
    if (!globalSession || !globalSession->native)
        return SLANG_E_INVALID_ARG;
    try
    {
        const SlangResult status = globalSession->native->checkCompileTargetSupport(
            static_cast<SlangCompileTarget>(target));
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API SlangResult slang_global_session_create_session(
    const IGlobalSession* globalSession,
    const SlangSessionDesc* desc,
    ISession** outSession)
{
    if (!globalSession || !globalSession->native || !desc || !outSession)
        return SLANG_E_INVALID_ARG;
    *outSession = nullptr;
    try
    {
        auto handle = std::make_unique<Session>();
        const auto nativeDesc = makeNativeSessionDesc(desc);
        const SlangResult status = globalSession->native->createSession(
            nativeDesc,
            handle->native.writeRef());
        if (SLANG_FAILED(status))
            return status;
        handle->global = globalSession->native;
        *outSession = handle.release();
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API SlangResult slang_file_system_create(
    const SlangFileSystemDesc* desc,
    ISlangFileSystem** outFileSystem)
{
    if (!outFileSystem)
        return SLANG_E_INVALID_ARG;
    *outFileSystem = nullptr;
    try
    {
        SlangLoadFileFunc callback = nullptr;
        void* callbackUserData = nullptr;
        SlangDestroyUserDataFunc destroyUserData = nullptr;
        if (desc)
        {
            const std::size_t descSize = desc->structureSize;
            if (descSize == 0 ||
                descSize >= offsetof(SlangFileSystemDesc, loadFile) + sizeof(desc->loadFile))
                callback = desc->loadFile;
            if (descSize == 0 ||
                descSize >= offsetof(SlangFileSystemDesc, loadFileUserData) +
                                sizeof(desc->loadFileUserData))
                callbackUserData = desc->loadFileUserData;
            if (descSize >= offsetof(SlangFileSystemDesc, destroyUserData) +
                                sizeof(desc->destroyUserData))
                destroyUserData = desc->destroyUserData;
        }
        auto native = std::make_unique<RawFileSystem>(
            callback,
            callbackUserData,
            destroyUserData);
        *outFileSystem = static_cast<ISlangFileSystem*>(native.release());
        return SLANG_OK;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API void slang_file_system_destroy(ISlangFileSystem* fileSystem)
{
    if (!fileSystem)
        return;
    try
    {
        fileSystem->release();
    }
    catch (...)
    {
        // C++ exceptions must not cross the stable C ABI.
    }
}

SLANG_C_API SlangResult slang_create_blob(
    const void* data,
    size_t size,
    ISlangBlob** outBlob)
{
    if (!outBlob || (!data && size != 0))
        return SLANG_E_INVALID_ARG;
    *outBlob = nullptr;
    Slang::ComPtr<ISlangBlob> blob;
    const SlangResult status = Slang::RawBlob::tryCreate(data, size, blob);
    if (SLANG_FAILED(status))
        return status;
    *outBlob = blob.detach();
    return SLANG_OK;
}

SLANG_C_API void slang_session_destroy(ISession* session)
{
    destroyRawHandle(session, [](Session* value) {
        value->native.setNull();
        value->global.setNull();
    });
}

SLANG_C_API SlangResult slang_session_load_module_from_source(
    ISession* session,
    const char* moduleName,
    const char* path,
    ISlangBlob* source,
    ISlangBlob** outDiagnostics,
    IModule** outModule)
{
    if (!session || !session->native || !moduleName || !path || !source || !outModule)
        return SLANG_E_INVALID_ARG;
    *outModule = nullptr;
    if (outDiagnostics)
        *outDiagnostics = nullptr;
    try
    {
        SlangResult status = SLANG_FAIL;
        Slang::ComPtr<slang::IBlob> diagnostics;
        slang::IModule* rawModule = session->native->loadModuleFromSource(
            moduleName,
            path,
            source,
            diagnostics.writeRef());
        exportRawBlob(diagnostics, outDiagnostics);
        if (!rawModule)
            return SLANG_FAIL;
        // `ISession::loadModuleFromSource` returns a borrowed module pointer:
        // the session's loaded-module table owns the reference. Take our own
        // reference before storing it in the opaque handle.
        Slang::ComPtr<slang::IModule> module(rawModule);
        Slang::ComPtr<slang::IComponentType> component(
            static_cast<slang::IComponentType*>(module.get()));
        auto handle = makeRawComponent(component, session->native.get(), module.get());
        *outModule = handle.release();
        status = SLANG_OK;
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API SlangResult slang_session_create_composite_component_type(
    ISession* session,
    IComponentType* const* componentTypes,
    SlangInt componentTypeCount,
    IComponentType** outComponentType,
    ISlangBlob** outDiagnostics)
{
    if (!session || !session->native || !outComponentType || componentTypeCount < 0 ||
        !fitsRawSlangInt(componentTypeCount) ||
        (componentTypeCount != 0 && !componentTypes))
        return SLANG_E_INVALID_ARG;
    *outComponentType = nullptr;
    if (outDiagnostics)
        *outDiagnostics = nullptr;
    try
    {
        SlangResult status = SLANG_FAIL;
        std::vector<slang::IComponentType*> nativeComponents;
        nativeComponents.reserve(static_cast<std::size_t>(componentTypeCount));
        for (SlangInt index = 0; index < componentTypeCount; ++index)
        {
            if (!componentTypes[index] || !componentTypes[index]->native)
            {
                status = SLANG_E_INVALID_ARG;
                return status;
            }
            nativeComponents.push_back(componentTypes[index]->native.get());
        }
        Slang::ComPtr<slang::IBlob> diagnostics;
        slang::IComponentType* rawComponent = nullptr;
        status = session->native->createCompositeComponentType(
            nativeComponents.data(),
            static_cast<SlangInt>(nativeComponents.size()),
            &rawComponent,
            diagnostics.writeRef());
        exportRawBlob(diagnostics, outDiagnostics);
        if (SLANG_FAILED(status) || !rawComponent)
            return status;
        Slang::ComPtr<slang::IComponentType> component(Slang::INIT_ATTACH, rawComponent);
        auto handle = makeRawComponent(component, session->native.get());
        *outComponentType = handle.release();
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API SlangResult slang_module_find_and_check_entry_point(
    IModule* module,
    const char* name,
    SlangStage stage,
    IEntryPoint** outEntryPoint,
    ISlangBlob** outDiagnostics)
{
    if (!module || !module->native || !module->module || !name || !outEntryPoint)
        return SLANG_E_INVALID_ARG;
    *outEntryPoint = nullptr;
    if (outDiagnostics)
        *outDiagnostics = nullptr;
    try
    {
        SlangResult status = SLANG_FAIL;
        Slang::ComPtr<slang::IBlob> diagnostics;
        slang::IEntryPoint* rawEntryPoint = nullptr;
        status = module->module->findAndCheckEntryPoint(
            name,
            static_cast<SlangStage>(stage),
            &rawEntryPoint,
            diagnostics.writeRef());
        exportRawBlob(diagnostics, outDiagnostics);
        if (SLANG_FAILED(status) || !rawEntryPoint)
            return status;
        Slang::ComPtr<slang::IEntryPoint> entryPoint(Slang::INIT_ATTACH, rawEntryPoint);
        Slang::ComPtr<slang::IComponentType> component(
            static_cast<slang::IComponentType*>(entryPoint.get()));
        auto handle = makeRawComponent(component, module->session.get());
        *outEntryPoint = handle.release();
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API const char* slang_module_get_name(const IModule* module)
{
    if (!module || !module->module)
        return nullptr;
    try
    {
        const char* result = nullptr;
        result = module->module->getName();
        return result;
    }
    catch (...)
    {
        return nullptr;
    }
}

SLANG_C_API const char* slang_module_get_file_path(const IModule* module)
{
    if (!module || !module->module)
        return nullptr;
    try
    {
        const char* result = nullptr;
        result = module->module->getFilePath();
        return result;
    }
    catch (...)
    {
        return nullptr;
    }
}

SLANG_C_API void slang_component_type_destroy(IComponentType* componentType)
{
    destroyRawHandle(componentType, [](ComponentType* value) {
        value->native.setNull();
        value->session.setNull();
        value->module = nullptr;
    });
}

SLANG_C_API SlangResult slang_component_type_link(
    IComponentType* componentType,
    IComponentType** outLinkedComponentType,
    ISlangBlob** outDiagnostics)
{
    if (!componentType || !componentType->native || !outLinkedComponentType)
        return SLANG_E_INVALID_ARG;
    *outLinkedComponentType = nullptr;
    if (outDiagnostics)
        *outDiagnostics = nullptr;
    try
    {
        SlangResult status = SLANG_FAIL;
        Slang::ComPtr<slang::IBlob> diagnostics;
        Slang::ComPtr<slang::IComponentType> linked;
        status = componentType->native->link(linked.writeRef(), diagnostics.writeRef());
        exportRawBlob(diagnostics, outDiagnostics);
        if (SLANG_FAILED(status) || !linked)
            return status;
        auto handle = makeRawComponent(linked, componentType->session.get());
        *outLinkedComponentType = handle.release();
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API SlangResult slang_component_type_get_target_code(
    IComponentType* componentType,
    SlangInt targetIndex,
    ISlangBlob** outCode,
    ISlangBlob** outDiagnostics)
{
    if (!componentType || !componentType->native || targetIndex < 0 ||
        !fitsRawSlangInt(targetIndex) || !outCode)
        return SLANG_E_INVALID_ARG;
    *outCode = nullptr;
    if (outDiagnostics)
        *outDiagnostics = nullptr;
    try
    {
        SlangResult status = SLANG_FAIL;
        Slang::ComPtr<slang::IBlob> code;
        Slang::ComPtr<slang::IBlob> diagnostics;
        status = componentType->native->getTargetCode(
            static_cast<SlangInt>(targetIndex),
            code.writeRef(),
            diagnostics.writeRef());
        exportRawBlob(code, outCode);
        exportRawBlob(diagnostics, outDiagnostics);
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API SlangResult slang_component_type_get_entry_point_code(
    IComponentType* componentType,
    SlangInt entryPointIndex,
    SlangInt targetIndex,
    ISlangBlob** outCode,
    ISlangBlob** outDiagnostics)
{
    if (!componentType || !componentType->native || entryPointIndex < 0 || targetIndex < 0 ||
        !fitsRawSlangInt(entryPointIndex) || !fitsRawSlangInt(targetIndex) || !outCode)
        return SLANG_E_INVALID_ARG;
    *outCode = nullptr;
    if (outDiagnostics)
        *outDiagnostics = nullptr;
    try
    {
        SlangResult status = SLANG_FAIL;
        Slang::ComPtr<slang::IBlob> code;
        Slang::ComPtr<slang::IBlob> diagnostics;
        status = componentType->native->getEntryPointCode(
            static_cast<SlangInt>(entryPointIndex),
            static_cast<SlangInt>(targetIndex),
            code.writeRef(),
            diagnostics.writeRef());
        exportRawBlob(code, outCode);
        exportRawBlob(diagnostics, outDiagnostics);
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API SlangResult slang_component_type_get_layout(
    IComponentType* componentType,
    SlangInt targetIndex,
    ProgramLayout** outLayout,
    ISlangBlob** outDiagnostics)
{
    if (!componentType || !componentType->native || targetIndex < 0 ||
        !fitsRawSlangInt(targetIndex) || !outLayout)
        return SLANG_E_INVALID_ARG;
    *outLayout = nullptr;
    if (outDiagnostics)
        *outDiagnostics = nullptr;
    try
    {
        SlangResult status = SLANG_FAIL;
        Slang::ComPtr<slang::IBlob> diagnostics;
        slang::ProgramLayout* nativeLayout = componentType->native->getLayout(
            static_cast<SlangInt>(targetIndex),
            diagnostics.writeRef());
        exportRawBlob(diagnostics, outDiagnostics);
        if (!nativeLayout)
            return SLANG_FAIL;
        auto handle = std::make_unique<ProgramLayout>();
        handle->owner = componentType->native;
        handle->native = nativeLayout;
        *outLayout = handle.release();
        status = SLANG_OK;
        return status;
    }
    catch (const std::bad_alloc&)
    {
        return SLANG_E_OUT_OF_MEMORY;
    }
    catch (...)
    {
        return SLANG_FAIL;
    }
}

SLANG_C_API void slang_program_layout_destroy(ProgramLayout* layout)
{
    destroyRawHandle(layout, [](ProgramLayout* value) {
        value->native = nullptr;
        value->owner.setNull();
    });
}

SLANG_C_API SlangReflection* slang_program_layout_get_reflection(ProgramLayout* layout)
{
    if (!layout || !layout->native)
        return nullptr;
    return reinterpret_cast<SlangReflection*>(layout->native);
}

/*
 * Reflection bridge
 * -----------------
 *
 * The public C++ reflection records are intentionally layout-compatible with
 * Slang's opaque C names.  Keep the casts in this translation unit so the
 * packaged header never exposes a C++ vtable.  These wrappers call the C++
 * methods rather than the deprecated spReflection_* entry points; the latter
 * are implementation details of the currently pinned Slang release and may
 * disappear from a future slang-deprecated.h.
 */

SLANG_C_API SlangResult slang_reflection_to_json(
    SlangReflection* reflection,
    ISlangBlob** outBlob)
{
    return reinterpret_cast<slang::ShaderReflection*>(reflection)->toJson(outBlob);
}

SLANG_C_API unsigned slang_reflection_get_parameter_count(SlangReflection* reflection)
{
    return reinterpret_cast<slang::ShaderReflection*>(reflection)->getParameterCount();
}

SLANG_C_API SlangReflectionParameter* slang_reflection_get_parameter_by_index(
    SlangReflection* reflection,
    unsigned index)
{
    return reinterpret_cast<SlangReflectionParameter*>(
        reinterpret_cast<slang::ShaderReflection*>(reflection)->getParameterByIndex(index));
}

SLANG_C_API SlangUInt slang_reflection_get_entry_point_count(SlangReflection* reflection)
{
    return reinterpret_cast<slang::ShaderReflection*>(reflection)->getEntryPointCount();
}

SLANG_C_API SlangReflectionEntryPoint* slang_reflection_get_entry_point_by_index(
    SlangReflection* reflection,
    SlangUInt index)
{
    return reinterpret_cast<SlangReflectionEntryPoint*>(
        reinterpret_cast<slang::ShaderReflection*>(reflection)->getEntryPointByIndex(index));
}

SLANG_C_API SlangReflectionEntryPoint* slang_reflection_find_entry_point_by_name(
    SlangReflection* reflection,
    const char* name)
{
    return reinterpret_cast<SlangReflectionEntryPoint*>(
        reinterpret_cast<slang::ShaderReflection*>(reflection)->findEntryPointByName(name));
}

SLANG_C_API SlangReflectionType* slang_reflection_find_type_by_name(
    SlangReflection* reflection,
    const char* name)
{
    return reinterpret_cast<SlangReflectionType*>(
        reinterpret_cast<slang::ShaderReflection*>(reflection)->findTypeByName(name));
}

SLANG_C_API SlangReflectionTypeLayout* slang_reflection_get_type_layout(
    SlangReflection* reflection,
    SlangReflectionType* reflectionType,
    SlangLayoutRules rules)
{
    return reinterpret_cast<SlangReflectionTypeLayout*>(
        reinterpret_cast<slang::ShaderReflection*>(reflection)->getTypeLayout(
            reinterpret_cast<slang::TypeReflection*>(reflectionType),
            static_cast<slang::LayoutRules>(rules)));
}

SLANG_C_API SlangReflectionTypeLayout* slang_reflection_get_global_params_type_layout(
    SlangReflection* reflection)
{
    return reinterpret_cast<SlangReflectionTypeLayout*>(
        reinterpret_cast<slang::ShaderReflection*>(reflection)->getGlobalParamsTypeLayout());
}

SLANG_C_API SlangReflectionVariableLayout* slang_reflection_get_global_params_var_layout(
    SlangReflection* reflection)
{
    return reinterpret_cast<SlangReflectionVariableLayout*>(
        reinterpret_cast<slang::ShaderReflection*>(reflection)->getGlobalParamsVarLayout());
}

SLANG_C_API const char* slang_reflection_entry_point_get_name(
    SlangReflectionEntryPoint* entryPoint)
{
    return reinterpret_cast<slang::EntryPointReflection*>(entryPoint)->getName();
}

SLANG_C_API unsigned slang_reflection_entry_point_get_parameter_count(
    SlangReflectionEntryPoint* entryPoint)
{
    return reinterpret_cast<slang::EntryPointReflection*>(entryPoint)->getParameterCount();
}

SLANG_C_API SlangReflectionVariableLayout*
slang_reflection_entry_point_get_parameter_by_index(
    SlangReflectionEntryPoint* entryPoint,
    unsigned index)
{
    return reinterpret_cast<SlangReflectionVariableLayout*>(
        reinterpret_cast<slang::EntryPointReflection*>(entryPoint)->getParameterByIndex(index));
}

SLANG_C_API SlangStage slang_reflection_entry_point_get_stage(
    SlangReflectionEntryPoint* entryPoint)
{
    return reinterpret_cast<slang::EntryPointReflection*>(entryPoint)->getStage();
}

SLANG_C_API void slang_reflection_entry_point_get_compute_thread_group_size(
    SlangReflectionEntryPoint* entryPoint,
    SlangUInt axisCount,
    SlangUInt* outSizeAlongAxis)
{
    reinterpret_cast<slang::EntryPointReflection*>(entryPoint)->getComputeThreadGroupSize(
        axisCount,
        outSizeAlongAxis);
}

SLANG_C_API SlangReflectionVariableLayout* slang_reflection_entry_point_get_var_layout(
    SlangReflectionEntryPoint* entryPoint)
{
    return reinterpret_cast<SlangReflectionVariableLayout*>(
        reinterpret_cast<slang::EntryPointReflection*>(entryPoint)->getVarLayout());
}

SLANG_C_API SlangReflectionVariableLayout* slang_reflection_entry_point_get_result_var_layout(
    SlangReflectionEntryPoint* entryPoint)
{
    return reinterpret_cast<SlangReflectionVariableLayout*>(
        reinterpret_cast<slang::EntryPointReflection*>(entryPoint)->getResultVarLayout());
}

SLANG_C_API SlangTypeKind slang_reflection_type_get_kind(SlangReflectionType* type)
{
    return static_cast<SlangTypeKind>(
        reinterpret_cast<slang::TypeReflection*>(type)->getKind());
}

SLANG_C_API unsigned slang_reflection_type_get_field_count(SlangReflectionType* type)
{
    return reinterpret_cast<slang::TypeReflection*>(type)->getFieldCount();
}

SLANG_C_API SlangReflectionVariable* slang_reflection_type_get_field_by_index(
    SlangReflectionType* type,
    unsigned index)
{
    return reinterpret_cast<SlangReflectionVariable*>(
        reinterpret_cast<slang::TypeReflection*>(type)->getFieldByIndex(index));
}

SLANG_C_API size_t slang_reflection_type_get_element_count(SlangReflectionType* type)
{
    return reinterpret_cast<slang::TypeReflection*>(type)->getElementCount();
}

SLANG_C_API SlangReflectionType* slang_reflection_type_get_element_type(
    SlangReflectionType* type)
{
    return reinterpret_cast<SlangReflectionType*>(
        reinterpret_cast<slang::TypeReflection*>(type)->getElementType());
}

SLANG_C_API unsigned slang_reflection_type_get_row_count(SlangReflectionType* type)
{
    return reinterpret_cast<slang::TypeReflection*>(type)->getRowCount();
}

SLANG_C_API unsigned slang_reflection_type_get_column_count(SlangReflectionType* type)
{
    return reinterpret_cast<slang::TypeReflection*>(type)->getColumnCount();
}

SLANG_C_API SlangScalarType slang_reflection_type_get_scalar_type(SlangReflectionType* type)
{
    return static_cast<SlangScalarType>(
        reinterpret_cast<slang::TypeReflection*>(type)->getScalarType());
}

SLANG_C_API SlangResourceShape slang_reflection_type_get_resource_shape(
    SlangReflectionType* type)
{
    return reinterpret_cast<slang::TypeReflection*>(type)->getResourceShape();
}

SLANG_C_API SlangResourceAccess slang_reflection_type_get_resource_access(
    SlangReflectionType* type)
{
    return reinterpret_cast<slang::TypeReflection*>(type)->getResourceAccess();
}

SLANG_C_API SlangReflectionType* slang_reflection_type_get_resource_result_type(
    SlangReflectionType* type)
{
    return reinterpret_cast<SlangReflectionType*>(
        reinterpret_cast<slang::TypeReflection*>(type)->getResourceResultType());
}

SLANG_C_API const char* slang_reflection_type_get_name(SlangReflectionType* type)
{
    return reinterpret_cast<slang::TypeReflection*>(type)->getName();
}

SLANG_C_API SlangReflectionType* slang_reflection_type_layout_get_type(
    SlangReflectionTypeLayout* type)
{
    return reinterpret_cast<SlangReflectionType*>(
        reinterpret_cast<slang::TypeLayoutReflection*>(type)->getType());
}

SLANG_C_API SlangTypeKind slang_reflection_type_layout_get_kind(
    SlangReflectionTypeLayout* type)
{
    return static_cast<SlangTypeKind>(
        reinterpret_cast<slang::TypeLayoutReflection*>(type)->getKind());
}

SLANG_C_API size_t slang_reflection_type_layout_get_size(
    SlangReflectionTypeLayout* type,
    SlangParameterCategory category)
{
    return reinterpret_cast<slang::TypeLayoutReflection*>(type)->getSize(category);
}

SLANG_C_API size_t slang_reflection_type_layout_get_stride(
    SlangReflectionTypeLayout* type,
    SlangParameterCategory category)
{
    return reinterpret_cast<slang::TypeLayoutReflection*>(type)->getStride(category);
}

SLANG_C_API int32_t slang_reflection_type_layout_get_alignment(
    SlangReflectionTypeLayout* type,
    SlangParameterCategory category)
{
    return reinterpret_cast<slang::TypeLayoutReflection*>(type)->getAlignment(category);
}

SLANG_C_API uint32_t slang_reflection_type_layout_get_field_count(
    SlangReflectionTypeLayout* type)
{
    return reinterpret_cast<slang::TypeLayoutReflection*>(type)->getFieldCount();
}

SLANG_C_API SlangReflectionVariableLayout* slang_reflection_type_layout_get_field_by_index(
    SlangReflectionTypeLayout* type,
    unsigned index)
{
    return reinterpret_cast<SlangReflectionVariableLayout*>(
        reinterpret_cast<slang::TypeLayoutReflection*>(type)->getFieldByIndex(index));
}

SLANG_C_API size_t slang_reflection_type_layout_get_element_stride(
    SlangReflectionTypeLayout* type,
    SlangParameterCategory category)
{
    return reinterpret_cast<slang::TypeLayoutReflection*>(type)->getElementStride(category);
}

SLANG_C_API SlangReflectionTypeLayout* slang_reflection_type_layout_get_element_type_layout(
    SlangReflectionTypeLayout* type)
{
    return reinterpret_cast<SlangReflectionTypeLayout*>(
        reinterpret_cast<slang::TypeLayoutReflection*>(type)->getElementTypeLayout());
}

SLANG_C_API SlangReflectionVariableLayout* slang_reflection_type_layout_get_element_var_layout(
    SlangReflectionTypeLayout* type)
{
    return reinterpret_cast<SlangReflectionVariableLayout*>(
        reinterpret_cast<slang::TypeLayoutReflection*>(type)->getElementVarLayout());
}

SLANG_C_API SlangReflectionVariableLayout* slang_reflection_type_layout_get_container_var_layout(
    SlangReflectionTypeLayout* type)
{
    return reinterpret_cast<SlangReflectionVariableLayout*>(
        reinterpret_cast<slang::TypeLayoutReflection*>(type)->getContainerVarLayout());
}

SLANG_C_API SlangParameterCategory slang_reflection_type_layout_get_parameter_category(
    SlangReflectionTypeLayout* type)
{
    return static_cast<SlangParameterCategory>(
        reinterpret_cast<slang::TypeLayoutReflection*>(type)->getParameterCategory());
}

SLANG_C_API SlangMatrixLayoutMode slang_reflection_type_layout_get_matrix_layout_mode(
    SlangReflectionTypeLayout* type)
{
    return reinterpret_cast<slang::TypeLayoutReflection*>(type)->getMatrixLayoutMode();
}

SLANG_C_API const char* slang_reflection_variable_get_name(SlangReflectionVariable* variable)
{
    return reinterpret_cast<slang::VariableReflection*>(variable)->getName();
}

SLANG_C_API SlangReflectionType* slang_reflection_variable_get_type(
    SlangReflectionVariable* variable)
{
    return reinterpret_cast<SlangReflectionType*>(
        reinterpret_cast<slang::VariableReflection*>(variable)->getType());
}

SLANG_C_API SlangReflectionVariable* slang_reflection_variable_layout_get_variable(
    SlangReflectionVariableLayout* variable)
{
    return reinterpret_cast<SlangReflectionVariable*>(
        reinterpret_cast<slang::VariableLayoutReflection*>(variable)->getVariable());
}

SLANG_C_API SlangReflectionTypeLayout* slang_reflection_variable_layout_get_type_layout(
    SlangReflectionVariableLayout* variable)
{
    return reinterpret_cast<SlangReflectionTypeLayout*>(
        reinterpret_cast<slang::VariableLayoutReflection*>(variable)->getTypeLayout());
}

SLANG_C_API size_t slang_reflection_variable_layout_get_offset(
    SlangReflectionVariableLayout* variable,
    SlangParameterCategory category)
{
    return reinterpret_cast<slang::VariableLayoutReflection*>(variable)->getOffset(category);
}

SLANG_C_API size_t slang_reflection_variable_layout_get_space(
    SlangReflectionVariableLayout* variable,
    SlangParameterCategory category)
{
    return reinterpret_cast<slang::VariableLayoutReflection*>(variable)->getBindingSpace(category);
}

SLANG_C_API const char* slang_reflection_variable_layout_get_semantic_name(
    SlangReflectionVariableLayout* variable)
{
    return reinterpret_cast<slang::VariableLayoutReflection*>(variable)->getSemanticName();
}

SLANG_C_API size_t slang_reflection_variable_layout_get_semantic_index(
    SlangReflectionVariableLayout* variable)
{
    return reinterpret_cast<slang::VariableLayoutReflection*>(variable)->getSemanticIndex();
}

SLANG_C_API SlangStage slang_reflection_variable_layout_get_stage(
    SlangReflectionVariableLayout* variable)
{
    return reinterpret_cast<slang::VariableLayoutReflection*>(variable)->getStage();
}

SLANG_C_API unsigned slang_reflection_parameter_get_binding_index(
    SlangReflectionParameter* parameter)
{
    return reinterpret_cast<slang::VariableLayoutReflection*>(parameter)->getBindingIndex();
}

SLANG_C_API unsigned slang_reflection_parameter_get_binding_space(
    SlangReflectionParameter* parameter)
{
    return reinterpret_cast<slang::VariableLayoutReflection*>(parameter)->getBindingSpace();
}

SLANG_C_API void slang_blob_destroy(ISlangBlob* blob)
{
    if (!blob)
        return;
    try
    {
        blob->release();
    }
    catch (...)
    {
        // C++ exceptions must not cross the stable C ABI.
    }
}

SLANG_C_API const void* slang_blob_get_buffer_pointer(
    ISlangBlob* blob)
{
    return blob ? blob->getBufferPointer() : nullptr;
}

SLANG_C_API size_t slang_blob_get_buffer_size(ISlangBlob* blob)
{
    return blob ? blob->getBufferSize() : 0;
}

SLANG_C_API uint32_t slang_abi_version(void)
{
    return SLANG_C_API_ABI_VERSION;
}

}
