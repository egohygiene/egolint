//! Bounded Cargo source selection without metadata, builds, registries or consumer commands.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::capabilities::{CapabilityConfig, CapabilityContext, glob_matches};
use crate::error::{EgolintError, Result};

const MAX_FILE: u64 = 4 * 1024 * 1024;
const MAX_TOTAL: usize = 64 * 1024 * 1024;
const MAX_FILES: usize = 10_000;
const MAX_PACKAGES: usize = 128;

/// One selected package, including its original declarative metadata.
#[derive(Debug, Clone)]
pub struct CargoPackage {
    pub manifest: PathBuf,
    pub name: String,
    pub version: Option<String>,
    pub publish: Option<toml::Value>,
    pub document: toml::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(entries: &[(&str, &str)]) -> BTreeMap<PathBuf, Vec<u8>> {
        entries
            .iter()
            .map(|(p, bytes)| (PathBuf::from(p), bytes.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn virtual_workspace_inheritance_and_excluded_unrelated_manifests_are_deterministic() {
        let snapshot = CargoSnapshot::from_inputs(files(&[
            ("Cargo.toml", "[workspace]\nmembers=['crates/*']\nexclude=['crates/excluded']\n[workspace.package]\nversion='1.2.3'\npublish=false\n"),
            ("crates/member/Cargo.toml", "[package]\nname='member'\nversion.workspace=true\npublish.workspace=true\n"),
            ("crates/member/src/lib.rs", "pub fn example() {}\n"),
            ("crates/excluded/Cargo.toml", "not valid TOML!"),
            ("crates/excluded/src/lib.rs", "ignored source"),
            (".cargo/config.toml", "[alias]\ncheck='!touch must-not-execute'\n"),
        ])).unwrap().unwrap();
        assert_eq!(snapshot.packages.len(), 1);
        assert_eq!(snapshot.packages[0].version.as_deref(), Some("1.2.3"));
        assert_eq!(
            snapshot.packages[0].publish,
            Some(toml::Value::Boolean(false))
        );
        assert!(
            !snapshot
                .inputs
                .contains_key(Path::new(".cargo/config.toml"))
        );
        assert!(
            !snapshot
                .inputs
                .contains_key(Path::new("crates/excluded/src/lib.rs"))
        );
    }

    #[test]
    fn local_dependencies_and_explicit_workspace_paths_are_bounded() {
        let snapshot = CargoSnapshot::from_inputs(files(&[
            (
                "Cargo.toml",
                "[package]\nname='root'\nversion='0.1.0'\n[dependencies]\nhelper={path='helper'}\n",
            ),
            (
                "helper/Cargo.toml",
                "[package]\nname='helper'\nversion='0.1.0'\n",
            ),
        ]))
        .unwrap()
        .unwrap();
        assert_eq!(snapshot.packages.len(), 2);
        for unsafe_path in ["../outside", "/etc/passwd", "a/../../outside"] {
            assert!(relative_path(Path::new(""), unsafe_path).is_err());
        }
        assert!(
            CargoSnapshot::from_inputs(files(&[(
                "Cargo.toml",
                "[workspace]\nmembers=['missing']\n"
            )]))
            .is_err()
        );
    }

    #[test]
    fn newly_added_source_and_ignored_lock_changes_invalidate_the_observation() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("src")).unwrap();
        std::fs::write(
            root.path().join("Cargo.toml"),
            "[package]\nname='example'\nversion='0.1.0'\n",
        )
        .unwrap();
        std::fs::write(root.path().join("src/lib.rs"), "pub fn example() {}\n").unwrap();
        std::fs::write(root.path().join("Cargo.lock"), "version = 4\n").unwrap();
        let snapshot = CargoSnapshot::discover(root.path()).unwrap().unwrap();
        snapshot.verify(root.path()).unwrap();
        std::fs::write(root.path().join("src/new.rs"), "pub fn additional() {}\n").unwrap();
        assert!(snapshot.verify(root.path()).is_err());
        std::fs::remove_file(root.path().join("src/new.rs")).unwrap();
        std::fs::write(root.path().join("Cargo.lock"), "changed\n").unwrap();
        assert!(snapshot.verify(root.path()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn selected_member_symlinks_cannot_import_external_source() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("Cargo.toml"),
            "[workspace]\nmembers=['member']\n",
        )
        .unwrap();
        std::fs::write(
            outside.path().join("Cargo.toml"),
            "[package]\nname='outside'\nversion='0.1.0'\n",
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("member")).unwrap();
        assert!(CargoSnapshot::discover(root.path()).is_err());
    }
}

/// A deterministic, source-bound read set suitable for disposable host checks.
#[derive(Debug, Clone)]
pub struct CargoSnapshot {
    pub packages: Vec<CargoPackage>,
    pub inputs: BTreeMap<PathBuf, Vec<u8>>,
    pub absent_inputs: BTreeSet<PathBuf>,
}

fn invalid(message: &str) -> EgolintError {
    EgolintError::Configuration(message.to_owned())
}

fn project_manifest(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == "Cargo.toml")
        && !path.components().any(|part| {
            ["vendor", "generated", "fixtures"]
                .iter()
                .any(|name| part.as_os_str() == *name)
        })
}

/// Inspect only candidate project metadata, without provider/Cargo execution.
/// # Errors
/// Reports malformed selected manifests; fixture-only Cargo trees are not projects.
pub fn applicable(workspace: &Path, context: &CapabilityContext) -> Result<bool> {
    let candidates: Vec<_> = if context.paths.contains("Cargo.toml") {
        vec!["Cargo.toml"]
    } else {
        context
            .paths
            .iter()
            .filter(|name| project_manifest(Path::new(name)))
            .map(String::as_str)
            .collect()
    };
    for candidate in candidates {
        let document = parse_manifest(&read_regular(workspace, Path::new(candidate))?)?;
        if document.get("package").is_some_and(toml::Value::is_table)
            || document.get("workspace").is_some_and(toml::Value::is_table)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Resolve a declared path lexically inside the represented repository.
/// # Errors
/// Rejects absolute paths, control characters and repository escapes.
pub fn relative_path(base: &Path, requested: &str) -> Result<PathBuf> {
    if requested.is_empty()
        || requested.contains('\\')
        || requested.chars().any(char::is_control)
        || Path::new(requested).is_absolute()
    {
        return Err(invalid("Cargo paths must remain inside the repository"));
    }
    let mut path = base.to_path_buf();
    for component in Path::new(requested).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(value) if value != ".git" => path.push(value),
            Component::ParentDir if path.pop() => {}
            _ => return Err(invalid("Cargo path escapes the represented repository")),
        }
    }
    Ok(path)
}

fn read_regular(root: &Path, relative: &Path) -> Result<Vec<u8>> {
    let mut path = root.to_path_buf();
    for component in relative.components() {
        if !matches!(component, Component::Normal(_)) {
            return Err(invalid("Cargo input paths must be normalized"));
        }
        path.push(component);
        if std::fs::symlink_metadata(&path)
            .map_err(|error| EgolintError::requested_input(relative, error))?
            .file_type()
            .is_symlink()
        {
            return Err(invalid("Cargo inputs may not contain symlinks"));
        }
    }
    let metadata =
        std::fs::metadata(&path).map_err(|error| EgolintError::requested_input(relative, error))?;
    if !metadata.is_file() || metadata.len() > MAX_FILE {
        return Err(invalid("Cargo input exceeds the regular-file budget"));
    }
    let bytes =
        std::fs::read(path).map_err(|error| EgolintError::requested_input(relative, error))?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(invalid("Cargo input changed beyond its byte budget"));
    }
    Ok(bytes)
}

fn parse_manifest(bytes: &[u8]) -> Result<toml::Value> {
    let text = std::str::from_utf8(bytes).map_err(|_| invalid("Cargo manifest must be UTF-8"))?;
    toml::from_str(text).map_err(|_| invalid("invalid selected Cargo manifest"))
}

fn strings(value: Option<&toml::Value>) -> Result<Vec<String>> {
    value.map_or_else(
        || Ok(Vec::new()),
        |value| {
            value
                .as_array()
                .ok_or_else(|| invalid("Cargo path selection must be an array"))?
                .iter()
                .map(|item| {
                    item.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| invalid("Cargo path selection must contain strings"))
                })
                .collect()
        },
    )
}

fn dependency_paths(value: &toml::Value, base: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    if let Some(table) = value.as_table() {
        for (key, value) in table {
            if key == "metadata" {
                continue;
            }
            if key == "dependencies" || key.ends_with("-dependencies") {
                for dependency in value
                    .as_table()
                    .ok_or_else(|| invalid("invalid Cargo dependencies"))?
                    .values()
                {
                    if let Some(path) = dependency.get("path") {
                        paths.push(
                            relative_path(
                                base,
                                path.as_str()
                                    .ok_or_else(|| invalid("invalid Cargo dependency path"))?,
                            )?
                            .join("Cargo.toml"),
                        );
                    }
                }
            } else {
                dependency_paths(value, base, paths)?;
            }
        }
    }
    Ok(())
}

fn validate_file_paths(document: &toml::Value, base: &Path) -> Result<()> {
    if let Some(package) = document.get("package") {
        for key in ["build", "readme", "license-file", "workspace"] {
            if let Some(path) = package.get(key).and_then(toml::Value::as_str) {
                relative_path(base, path)?;
            }
        }
    }
    for key in ["lib", "bin", "test", "bench", "example"] {
        if let Some(value) = document.get(key) {
            let targets = value
                .as_array()
                .map_or_else(|| vec![value], |items| items.iter().collect());
            for target in targets {
                if let Some(path) = target.get("path") {
                    relative_path(
                        base,
                        path.as_str()
                            .ok_or_else(|| invalid("invalid Cargo target path"))?,
                    )?;
                }
            }
        }
    }
    Ok(())
}

impl CargoSnapshot {
    /// Select only repository-visible source; never invoke Cargo or consumer code.
    /// # Errors
    /// Rejects unsafe metadata, missing members and bounded-input violations.
    pub fn discover(workspace: &Path) -> Result<Option<Self>> {
        let context = CapabilityContext::discover(workspace, &CapabilityConfig::default())?;
        if !applicable(workspace, &context)? {
            return Ok(None);
        }
        if context.paths.len() > MAX_FILES {
            return Err(invalid("Cargo snapshot exceeds 10000 source files"));
        }
        let mut inputs = BTreeMap::new();
        let mut total = 0;
        for name in context.paths {
            let path = PathBuf::from(name);
            // The native consumers inspect Cargo metadata and Rust source, not
            // unrelated image/video/archive payloads in a polyglot repository.
            if path.extension().is_none_or(|extension| extension != "rs")
                && !path
                    .file_name()
                    .is_some_and(|name| name == "Cargo.toml" || name == "Cargo.lock")
            {
                continue;
            }
            // Cargo configuration can execute credential providers, aliases or wrappers.
            // These checks deliberately do not consume it in a staged source tree.
            if path.components().any(|part| part.as_os_str() == ".cargo") {
                continue;
            }
            let bytes = read_regular(workspace, &path)?;
            total += bytes.len();
            if total > MAX_TOTAL {
                return Err(invalid("Cargo snapshot exceeds 64 MiB"));
            }
            inputs.insert(path, bytes);
        }
        let Some(mut snapshot) = Self::from_inputs(inputs)? else {
            return Ok(None);
        };
        for lock in snapshot.absent_inputs.clone() {
            snapshot.include_optional(workspace, &lock)?;
        }
        Ok(Some(snapshot))
    }

    /// Select projects from already represented immutable file bytes.
    /// # Errors
    /// Applies the same manifest selection and containment as live discovery.
    #[allow(clippy::too_many_lines)]
    pub fn from_inputs(mut inputs: BTreeMap<PathBuf, Vec<u8>>) -> Result<Option<Self>> {
        inputs.retain(|path, _| !path.components().any(|part| part.as_os_str() == ".cargo"));
        let manifests: BTreeSet<_> = inputs
            .keys()
            .filter(|p| p.file_name().is_some_and(|n| n == "Cargo.toml"))
            .cloned()
            .collect();
        if manifests.is_empty() {
            return Ok(None);
        }
        if inputs.len() > MAX_FILES
            || inputs.values().map(Vec::len).sum::<usize>() > MAX_TOTAL
            || inputs.values().any(|bytes| bytes.len() as u64 > MAX_FILE)
        {
            return Err(invalid("Cargo snapshot exceeds its input budget"));
        }
        for path in inputs.keys() {
            if path
                .components()
                .any(|part| !matches!(part, Component::Normal(_)) || part.as_os_str() == ".git")
            {
                return Err(invalid("Cargo snapshot contains an unnormalized input"));
            }
        }
        let mut pending = if manifests.contains(Path::new("Cargo.toml")) {
            vec![PathBuf::from("Cargo.toml")]
        } else {
            manifests
                .iter()
                .filter(|path| project_manifest(path))
                .cloned()
                .collect()
        };
        let mut documents = BTreeMap::new();
        while let Some(path) = pending.pop() {
            if documents.contains_key(&path) {
                continue;
            }
            if documents.len() >= MAX_PACKAGES {
                return Err(invalid("Cargo snapshot exceeds 128 selected manifests"));
            }
            let bytes = inputs.get(&path).ok_or_else(|| {
                invalid("selected Cargo member or path dependency is unavailable")
            })?;
            let document = parse_manifest(bytes)?;
            let base = path.parent().unwrap_or_else(|| Path::new(""));
            validate_file_paths(&document, base)?;
            if let Some(workspace) = document.get("workspace") {
                if !workspace.is_table() {
                    return Err(invalid("Cargo workspace must be a table"));
                }
                let excludes = strings(workspace.get("exclude"))?;
                for member in strings(workspace.get("members"))? {
                    let pattern = relative_path(base, &member)?
                        .to_string_lossy()
                        .replace('\\', "/");
                    let mut matched = false;
                    for candidate in &manifests {
                        let directory = candidate.parent().unwrap_or_else(|| Path::new(""));
                        let name = directory.to_string_lossy();
                        if glob_matches(&pattern, &name) {
                            matched = true;
                            if !excludes.iter().any(|exclude| {
                                relative_path(base, exclude)
                                    .is_ok_and(|p| glob_matches(&p.to_string_lossy(), &name))
                            }) {
                                pending.push(candidate.clone());
                            }
                        }
                    }
                    if !matched {
                        return Err(invalid("declared Cargo workspace member is unavailable"));
                    }
                }
                for exclude in excludes {
                    relative_path(base, &exclude)?;
                }
            }
            if let Some(workspace) = document.get("package").and_then(|p| p.get("workspace")) {
                pending.push(
                    relative_path(
                        base,
                        workspace
                            .as_str()
                            .ok_or_else(|| invalid("invalid package.workspace path"))?,
                    )?
                    .join("Cargo.toml"),
                );
            }
            dependency_paths(&document, base, &mut pending)?;
            documents.insert(path, document);
        }
        let mut packages = Vec::new();
        for (manifest, document) in &documents {
            let Some(package) = document.get("package") else {
                continue;
            };
            let name = package
                .get("name")
                .and_then(toml::Value::as_str)
                .filter(|name| {
                    !name.is_empty()
                        && name.len() <= 128
                        && name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                })
                .ok_or_else(|| invalid("selected Cargo package requires a portable name"))?;
            let explicit = package
                .get("workspace")
                .and_then(toml::Value::as_str)
                .map(|path| {
                    relative_path(manifest.parent().unwrap_or_else(|| Path::new("")), path)
                        .map(|p| p.join("Cargo.toml"))
                })
                .transpose()?;
            let inherited = documents
                .iter()
                .filter(|(parent, doc)| {
                    explicit.as_ref().map_or_else(
                        || manifest.starts_with(parent.parent().unwrap_or_else(|| Path::new(""))),
                        |path| path == *parent,
                    ) && doc.get("workspace").is_some()
                })
                .max_by_key(|(parent, _)| parent.components().count())
                .and_then(|(_, doc)| doc.get("workspace")?.get("package"));
            let version = match package.get("version") {
                Some(toml::Value::String(version)) => Some(version.clone()),
                Some(value)
                    if value.get("workspace").and_then(toml::Value::as_bool) == Some(true) =>
                {
                    Some(
                        inherited
                            .and_then(|p| p.get("version")?.as_str())
                            .ok_or_else(|| invalid("inherited Cargo version is unavailable"))?
                            .to_owned(),
                    )
                }
                None => None,
                _ => return Err(invalid("invalid Cargo package version")),
            };
            let publish = match package.get("publish") {
                Some(value)
                    if value.get("workspace").and_then(toml::Value::as_bool) == Some(true) =>
                {
                    Some(
                        inherited
                            .and_then(|p| p.get("publish"))
                            .ok_or_else(|| {
                                invalid("inherited Cargo publication policy is unavailable")
                            })?
                            .clone(),
                    )
                }
                value => value.cloned(),
            };
            if publish.as_ref().is_some_and(|v| {
                !v.is_bool()
                    && !v
                        .as_array()
                        .is_some_and(|a| a.iter().all(toml::Value::is_str))
            }) {
                return Err(invalid("invalid Cargo publication policy"));
            }
            packages.push(CargoPackage {
                manifest: manifest.clone(),
                name: name.to_owned(),
                version,
                publish,
                document: document.clone(),
            });
        }
        if packages.is_empty() {
            return Ok(None);
        }
        let unselected: Vec<_> = manifests
            .difference(&documents.keys().cloned().collect())
            .map(|p| p.parent().unwrap_or_else(|| Path::new("")).to_path_buf())
            .collect();
        inputs.retain(|path, _| {
            !unselected
                .iter()
                .any(|directory| path.starts_with(directory))
        });
        let mut absent_inputs = BTreeSet::new();
        for manifest in documents.keys() {
            let lock = manifest
                .parent()
                .unwrap_or_else(|| Path::new(""))
                .join("Cargo.lock");
            if !inputs.contains_key(&lock) {
                absent_inputs.insert(lock);
            }
        }
        Ok(Some(Self {
            packages,
            inputs,
            absent_inputs,
        }))
    }

    /// Materialize declared source into a new disposable tree, without Cargo config.
    /// # Errors
    /// Returns a filesystem error for failed creation or writing.
    pub fn materialize(&self, target: &Path) -> Result<()> {
        for (name, bytes) in &self.inputs {
            let path = target.join(name);
            std::fs::create_dir_all(path.parent().unwrap_or(target)).map_err(|source| {
                EgolintError::Filesystem {
                    path: name.clone(),
                    source,
                }
            })?;
            std::fs::write(&path, bytes).map_err(|source| EgolintError::Filesystem {
                path: name.clone(),
                source,
            })?;
        }
        Ok(())
    }

    /// Bind an explicitly consumed optional input, including ignored lockfiles.
    /// # Errors
    /// Rejects symlinks, inaccessible bytes and an enlarged snapshot budget.
    pub fn include_optional(&mut self, workspace: &Path, name: &Path) -> Result<()> {
        match workspace.join(name).symlink_metadata() {
            Ok(_) => {
                self.inputs
                    .insert(name.to_path_buf(), read_regular(workspace, name)?);
                self.absent_inputs.remove(name);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.absent_inputs.insert(name.to_path_buf());
            }
            Err(error) => return Err(EgolintError::requested_input(name, error)),
        }
        if self.inputs.values().map(Vec::len).sum::<usize>() > MAX_TOTAL {
            return Err(invalid("Cargo snapshot exceeds 64 MiB"));
        }
        Ok(())
    }

    /// Verify the represented source and absent lockfiles after an observation.
    /// # Errors
    /// Rejects drift rather than attaching a pass to different source.
    pub fn verify(&self, workspace: &Path) -> Result<()> {
        for (name, bytes) in &self.inputs {
            if read_regular(workspace, name)? != *bytes {
                return Err(invalid("Cargo source changed during the observation"));
            }
        }
        for name in &self.absent_inputs {
            if workspace.join(name).symlink_metadata().is_ok() {
                return Err(invalid(
                    "Cargo observation created or changed an absent lockfile",
                ));
            }
        }
        let current = Self::discover(workspace)?
            .ok_or_else(|| invalid("Cargo selection disappeared during the observation"))?;
        if current
            .inputs
            .iter()
            .any(|(name, bytes)| self.inputs.get(name) != Some(bytes))
        {
            return Err(invalid(
                "Cargo source inventory changed during the observation",
            ));
        }
        Ok(())
    }

    /// Content identity includes exact paths and bytes, independent of checkout name.
    #[must_use]
    pub fn source_sha256(&self) -> String {
        let mut hash = Sha256::new();
        for (name, bytes) in &self.inputs {
            hash.update(name.to_string_lossy().as_bytes());
            hash.update([0]);
            hash.update(bytes);
            hash.update([0]);
        }
        for name in &self.absent_inputs {
            hash.update(name.to_string_lossy().as_bytes());
            hash.update(b"\0absent\0");
        }
        format!("{:x}", hash.finalize())
    }
}
