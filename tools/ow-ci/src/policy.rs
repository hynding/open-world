//! The dependency policy and the layering rule.

use crate::manifest::{Manifest, Section, parse_manifest, parse_workspace_dependencies};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Where a crate sits in the architecture, outermost last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    /// `crates/core`: the simulation itself.
    Core,
    /// `crates/ports`: the interfaces adapters implement.
    Ports,
    /// `crates/adapter-kit`: null adapters and the conformance suite.
    AdapterKit,
    /// `crates/runtime`: wiring.
    Runtime,
    /// `tools`: developer tools, which depend on nothing in the workspace.
    Tools,
}

/// One crate and where it sits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateInfo {
    /// The layer, from the folder the crate is in.
    pub layer: Layer,
    /// The manifest's readable parts.
    pub manifest: Manifest,
}

/// The outcome of checking a workspace.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Summary {
    /// The number of crates read.
    pub crates_checked: usize,
    /// Every rule that was broken, as a sentence.
    pub violations: Vec<String>,
}

/// True when a crate in `from` may depend on a crate in `to` in shipped code.
fn layer_allows(from: Layer, to: Layer) -> bool {
    match from {
        Layer::Core => to == Layer::Core,
        Layer::Ports => matches!(to, Layer::Core | Layer::Ports),
        Layer::AdapterKit => matches!(to, Layer::Core | Layer::Ports | Layer::AdapterKit),
        Layer::Runtime => to != Layer::Tools,
        Layer::Tools => false,
    }
}

/// Checks a set of crates against the policy. `core_order` is the fixed order
/// of the core crates, innermost first.
pub fn check_crates(
    crates: &[CrateInfo],
    core_order: &[String],
    workspace_dependencies: &[(String, bool)],
) -> Vec<String> {
    let mut violations = Vec::new();
    let layers: BTreeMap<&str, Layer> = crates
        .iter()
        .map(|c| (c.manifest.name.as_str(), c.layer))
        .collect();
    let position = |name: &str| core_order.iter().position(|entry| entry == name);

    for (name, local) in workspace_dependencies {
        if !local {
            violations.push(format!(
                "workspace dependency `{name}` is not a path inside this repository"
            ));
        }
    }

    for info in crates {
        let name = info.manifest.name.as_str();
        for section in &info.manifest.unreadable_sections {
            violations.push(format!(
                "`{name}` uses the table `[{section}]`; list dependencies under a plain section"
            ));
        }
        if info.layer == Layer::Core && position(name).is_none() {
            violations.push(format!("core crate `{name}` is missing from ci/layers.txt"));
        }
        for dependency in &info.manifest.dependencies {
            let target = dependency.name.as_str();
            let Some(target_layer) = layers.get(target).copied() else {
                if dependency.section == Section::Shipped {
                    violations.push(format!(
                        "`{name}` depends on `{target}`, which is not a crate of this workspace"
                    ));
                }
                continue;
            };
            if !dependency.from_workspace {
                violations.push(format!(
                    "`{name}` names `{target}` directly; use `{target}.workspace = true`"
                ));
            }
            if dependency.section == Section::Dev {
                continue;
            }
            if !layer_allows(info.layer, target_layer) {
                violations.push(format!(
                    "`{name}` ({:?}) may not depend on `{target}` ({target_layer:?})",
                    info.layer
                ));
            }
            if info.layer == Layer::Core
                && target_layer == Layer::Core
                && let (Some(own), Some(other)) = (position(name), position(target))
                && other >= own
            {
                violations.push(format!("core crate `{name}` depends on `{target}`, which is not above it in ci/layers.txt"));
            }
        }
    }
    violations
}

fn crate_directories(root: &Path) -> Result<Vec<(Layer, PathBuf)>, String> {
    let groups = [
        (Layer::Core, "crates/core"),
        (Layer::Ports, "crates/ports"),
        (Layer::AdapterKit, "crates/adapter-kit"),
        (Layer::Runtime, "crates/runtime"),
        (Layer::Tools, "tools"),
    ];
    let mut found = Vec::new();
    for (layer, folder) in groups {
        let directory = root.join(folder);
        let entries = fs::read_dir(&directory)
            .map_err(|error| format!("{}: {error}", directory.display()))?;
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .collect();
        paths.sort();
        found.extend(
            paths
                .into_iter()
                .filter(|path| path.join("Cargo.toml").is_file())
                .map(|path| (layer, path)),
        );
    }
    Ok(found)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Checks the workspace rooted at `root`.
pub fn check_workspace(root: &Path) -> Result<Summary, String> {
    let core_order: Vec<String> = read(&root.join("ci/layers.txt"))?
        .lines()
        .map(|line| line.split('#').next().unwrap_or("").trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect();
    let workspace_dependencies = parse_workspace_dependencies(&read(&root.join("Cargo.toml"))?);
    let mut crates = Vec::new();
    for (layer, directory) in crate_directories(root)? {
        crates.push(CrateInfo {
            layer,
            manifest: parse_manifest(&read(&directory.join("Cargo.toml"))?),
        });
    }
    let mut violations = check_crates(&crates, &core_order, &workspace_dependencies);
    // The lock file is the last word: nothing in it may come from a registry
    // or a git repository.
    if let Ok(lock) = read(&root.join("Cargo.lock")) {
        let outside = lock
            .lines()
            .filter(|line| line.trim_start().starts_with("source ="))
            .count();
        if outside > 0 {
            violations.push(format!(
                "Cargo.lock lists {outside} package(s) from outside this repository"
            ));
        }
    }
    Ok(Summary {
        crates_checked: crates.len(),
        violations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Dependency;

    fn krate(layer: Layer, name: &str, dependencies: &[(&str, Section, bool)]) -> CrateInfo {
        CrateInfo {
            layer,
            manifest: Manifest {
                name: name.to_owned(),
                dependencies: dependencies
                    .iter()
                    .map(|(name, section, from_workspace)| Dependency {
                        name: (*name).to_owned(),
                        section: *section,
                        from_workspace: *from_workspace,
                    })
                    .collect(),
                unreadable_sections: Vec::new(),
            },
        }
    }

    fn order() -> Vec<String> {
        vec!["ow-math".to_owned(), "ow-entity".to_owned()]
    }

    #[test]
    fn a_well_layered_workspace_passes() {
        let crates = [
            krate(Layer::Core, "ow-math", &[]),
            krate(
                Layer::Core,
                "ow-entity",
                &[("ow-math", Section::Shipped, true)],
            ),
            krate(
                Layer::Ports,
                "ow-port-render",
                &[("ow-math", Section::Shipped, true)],
            ),
            krate(
                Layer::AdapterKit,
                "ow-null",
                &[("ow-port-render", Section::Shipped, true)],
            ),
            krate(
                Layer::AdapterKit,
                "ow-conformance",
                &[("ow-null", Section::Dev, true)],
            ),
            krate(
                Layer::Runtime,
                "ow-runtime",
                &[("ow-null", Section::Shipped, true)],
            ),
            krate(Layer::Tools, "ow-ci", &[]),
        ];
        assert_eq!(
            check_crates(&crates, &order(), &[("ow-math".to_owned(), true)]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_third_party_crate_in_shipped_code_is_a_violation() {
        let crates = [krate(
            Layer::Core,
            "ow-math",
            &[("glam", Section::Shipped, false)],
        )];
        let violations = check_crates(&crates, &order(), &[]);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].contains("glam"));
    }

    #[test]
    fn a_third_party_crate_used_only_by_tests_is_allowed() {
        let crates = [krate(
            Layer::Core,
            "ow-math",
            &[("proptest", Section::Dev, false)],
        )];
        assert!(check_crates(&crates, &order(), &[]).is_empty());
    }

    #[test]
    fn dependencies_must_point_inward() {
        let crates = [
            krate(
                Layer::Core,
                "ow-math",
                &[("ow-port-render", Section::Shipped, true)],
            ),
            krate(
                Layer::Ports,
                "ow-port-render",
                &[("ow-null", Section::Shipped, true)],
            ),
            krate(
                Layer::AdapterKit,
                "ow-null",
                &[("ow-runtime", Section::Shipped, true)],
            ),
            krate(Layer::Runtime, "ow-runtime", &[]),
            krate(
                Layer::Tools,
                "ow-ci",
                &[("ow-math", Section::Shipped, true)],
            ),
        ];
        assert_eq!(check_crates(&crates, &order(), &[]).len(), 4);
    }

    #[test]
    fn core_crates_must_follow_the_fixed_order() {
        let crates = [
            krate(
                Layer::Core,
                "ow-math",
                &[("ow-entity", Section::Shipped, true)],
            ),
            krate(Layer::Core, "ow-entity", &[]),
            krate(Layer::Core, "ow-unlisted", &[]),
        ];
        let violations = check_crates(&crates, &order(), &[]);
        assert!(violations.iter().any(|v| v.contains("not above it")));
        assert!(
            violations
                .iter()
                .any(|v| v.contains("missing from ci/layers.txt"))
        );
    }

    #[test]
    fn workspace_dependencies_from_outside_are_violations() {
        let violations = check_crates(&[], &order(), &[("serde".to_owned(), false)]);
        assert_eq!(violations.len(), 1);
    }
}
