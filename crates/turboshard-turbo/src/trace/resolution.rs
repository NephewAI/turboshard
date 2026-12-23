//! The package versions that reads inside `node_modules` collapse to.

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use super::lock_key::LockKey;

/// The directory that holds an installed package's files.
pub(super) const MODULES_DIRECTORY: &str = "node_modules";
/// The directory of pnpm's virtual store, inside `node_modules`.
pub(super) const PNPM_STORE: &str = ".pnpm";
/// What pnpm writes before the hash of the patch a package has applied.
const PATCH_MARKER: &str = "patch_hash=";
/// How many characters of a patch hash a version keeps, as pnpm cuts long
/// store names short.
const PATCH_LENGTH: usize = 16;

/// # Package Version
///
/// The installed version of a package and the start of the hash of the patch
/// applied to it, without the suffix that lists the peers it was installed
/// with.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct PackageVersion(pub String);

impl PackageVersion {
    /// # Add Patch Hash
    ///
    /// Builds the version from the bare `version` and the `suffix` that
    /// follows it in a lockfile key or a store directory, keeping the patch
    /// hash that opens the suffix.
    pub(super) fn with_patch(version: &str, suffix: &str) -> Self {
        let patch = suffix.strip_prefix(PATCH_MARKER).map(|hash| {
            hash.chars()
                .take_while(char::is_ascii_hexdigit)
                .take(PATCH_LENGTH)
                .collect::<String>()
        });
        Self(match patch {
            Some(patch) => format!("{version}_{PATCH_MARKER}{patch}"),
            None => version.to_owned(),
        })
    }
}

/// # Package Resolution
///
/// One installed package version that a task's reads resolved to, found from
/// a path of the form
/// `node_modules/.pnpm/<name>@<version>.../node_modules/<name>/`. It stands
/// for every file, probe and listing below that directory.
///
/// # Examples
///
/// ```
/// use turboshard_turbo::PackageResolution;
///
/// let json = r#"{"name":"@types/node","version":"20.1.0"}"#;
/// let resolution: PackageResolution = serde_json::from_str(json).unwrap();
/// assert_eq!(resolution.name, "@types/node");
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TypeGenerator,
)]
pub struct PackageResolution {
    /// The package name, with its scope when it has one.
    pub name: String,
    /// The installed version, with its patch and without its peers.
    pub version: PackageVersion,
}

impl PackageResolution {
    /// Reads the package from its key in a lockfile, such as
    /// `react-dom@18.2.0(react@18.2.0)`.
    pub(super) fn from_lock_key(key: &str) -> Option<Self> {
        let bare = LockKey::strip_peers(key);
        let (name, version) = bare
            .split_older_form()
            .or_else(|| bare.split_current_form())
            .filter(|(name, version)| {
                !name.is_empty() && !version.is_empty()
            })?;
        let suffix = key.split_once('(').map_or("", |(_, suffix)| suffix);
        Some(Self {
            name: name.to_owned(),
            version: PackageVersion::with_patch(version, suffix),
        })
    }

    /// Reads the package from the components below a `node_modules`
    /// directory, when they run through pnpm's store.
    pub(super) fn read_below_modules(below: &[&str]) -> Option<Self> {
        let (store, rest) = below.split_first()?;
        let (id, rest) = rest.split_first()?;
        let (modules, package) = rest.split_first()?;
        (*store == PNPM_STORE && *modules == MODULES_DIRECTORY).then_some(())?;
        let name = Self::read_package_name(package)?;
        (Self::read_store_name(id)? == name).then_some(())?;
        Some(Self {
            name,
            version: Self::read_store_version(id)?,
        })
    }

    /// Reads the package name from a store directory, where a scope's `/` is
    /// written `+`. A package inside another's store directory links to a
    /// dependency, which has another name.
    fn read_store_name(id: &str) -> Option<String> {
        let scoped = id.starts_with('@');
        let (name, _) = id.strip_prefix('@').unwrap_or(id).split_once('@')?;
        Some(if scoped {
            format!("@{}", name.replacen('+', "/", 1))
        } else {
            name.to_owned()
        })
    }

    /// Reads the package name from the components under the store's inner
    /// `node_modules`, which take two for a scoped package.
    fn read_package_name(package: &[&str]) -> Option<String> {
        let (first, rest) = package.split_first()?;
        if first.starts_with('@') {
            rest.first().map(|second| format!("{first}/{second}"))
        } else {
            Some((*first).to_owned())
        }
    }

    /// Reads the version from a store directory such as `@types+node@20.1.0`
    /// or `react-dom@18.2.0_react@18.2.0`.
    fn read_store_version(id: &str) -> Option<PackageVersion> {
        let (_, version) =
            id.strip_prefix('@').unwrap_or(id).split_once('@')?;
        let (version, suffix) =
            version.split_once(['_', '(']).unwrap_or((version, ""));
        (!version.is_empty())
            .then(|| PackageVersion::with_patch(version, suffix))
    }
}
