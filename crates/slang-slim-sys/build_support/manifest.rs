use super::json::{self, Value};

#[derive(Debug)]
pub struct NativeManifest {
    pub schema_version: u32,
    pub package: String,
    pub version: String,
    pub abi_version: u32,
    pub target: String,
    pub android_ndk_version: Option<String>,
    pub link: LinkManifest,
    pub files: Vec<FileManifest>,
}

#[derive(Debug)]
pub struct LinkManifest {
    pub kind: String,
    pub search_path: String,
    pub libraries: Vec<LibraryManifest>,
    pub runtime_libraries: Vec<String>,
    pub system_libraries: Vec<String>,
    pub arguments: Vec<String>,
}

#[derive(Debug)]
pub struct LibraryManifest {
    pub name: String,
    pub path: String,
}

#[derive(Debug)]
pub struct FileManifest {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

impl NativeManifest {
    pub fn parse(input: &str) -> json::Result<Self> {
        let mut fields = json::parse(input)?.object()?;
        Ok(Self {
            schema_version: fields.required("schema_version", Value::integer)?,
            package: fields.required("package", Value::string)?,
            version: fields.required("version", Value::string)?,
            abi_version: fields.required("abi_version", Value::integer)?,
            target: fields.required("target", Value::string)?,
            android_ndk_version: fields.optional_string("android_ndk_version")?,
            link: fields.required("link", LinkManifest::parse)?,
            files: fields.required("files", |value| value.array(FileManifest::parse))?,
        })
    }
}

impl LinkManifest {
    fn parse(value: Value<'_>) -> json::Result<Self> {
        let mut fields = value.object()?;
        let string_array = |value: Value<'_>| value.array(Value::string);
        Ok(Self {
            kind: fields.required("kind", Value::string)?,
            search_path: fields.required("search_path", Value::string)?,
            libraries: fields.required("libraries", |value| value.array(LibraryManifest::parse))?,
            runtime_libraries: fields.required("runtime_libraries", string_array)?,
            system_libraries: fields.required("system_libraries", string_array)?,
            arguments: fields.required("arguments", string_array)?,
        })
    }
}

impl LibraryManifest {
    fn parse(value: Value<'_>) -> json::Result<Self> {
        let mut fields = value.object()?;
        Ok(Self {
            name: fields.required("name", Value::string)?,
            path: fields.required("path", Value::string)?,
        })
    }
}

impl FileManifest {
    fn parse(value: Value<'_>) -> json::Result<Self> {
        let mut fields = value.object()?;
        Ok(Self {
            path: fields.required("path", Value::string)?,
            size: fields.required("size", Value::integer)?,
            sha256: fields.required("sha256", Value::string)?,
        })
    }
}

#[derive(Debug)]
pub struct GitHubRelease {
    pub assets: Vec<GitHubReleaseAsset>,
}

#[derive(Debug)]
pub struct GitHubReleaseAsset {
    pub name: String,
    pub digest: Option<String>,
}

impl GitHubRelease {
    pub fn parse(input: &str) -> json::Result<Self> {
        let mut fields = json::parse(input)?.object()?;
        Ok(Self {
            assets: fields.required("assets", |value| value.array(GitHubReleaseAsset::parse))?,
        })
    }
}

impl GitHubReleaseAsset {
    fn parse(value: Value<'_>) -> json::Result<Self> {
        let mut fields = value.object()?;
        Ok(Self {
            name: fields.required("name", Value::string)?,
            digest: fields.optional_string("digest")?,
        })
    }
}
