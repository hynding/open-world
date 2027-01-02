//! Reading the few parts of a Cargo manifest the checks need.
//!
//! This is not a TOML parser. It understands the shapes this workspace uses
//! and reports anything else as a violation, which keeps manifests uniform.

/// The kind of a dependency section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// `[dependencies]` or `[build-dependencies]`: shipped code.
    Shipped,
    /// `[dev-dependencies]`: tests only.
    Dev,
}

/// One dependency line of a manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// The crate named.
    pub name: String,
    /// The section it was found in.
    pub section: Section,
    /// True when the line defers to the workspace table.
    pub from_workspace: bool,
}

/// The parts of a crate manifest the checks read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Manifest {
    /// The package name.
    pub name: String,
    /// Every dependency line.
    pub dependencies: Vec<Dependency>,
    /// Sections the reader does not understand, such as `[dependencies.foo]`
    /// or target-specific dependency tables.
    pub unreadable_sections: Vec<String>,
}

fn strip_comment(line: &str) -> &str {
    line.split('#').next().unwrap_or("").trim()
}

/// Reads a crate manifest.
pub fn parse_manifest(text: &str) -> Manifest {
    let mut manifest = Manifest::default();
    let mut section = String::new();
    for raw in text.lines() {
        let line = strip_comment(raw);
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            section = line.trim_matches(['[', ']']).trim().to_owned();
            let is_plain = matches!(
                section.as_str(),
                "dependencies" | "dev-dependencies" | "build-dependencies"
            );
            if section.contains("dependencies") && !is_plain {
                manifest.unreadable_sections.push(section.clone());
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        if section == "package" && key == "name" {
            manifest.name = value.trim_matches('"').to_owned();
        }
        let kind = match section.as_str() {
            "dependencies" | "build-dependencies" => Section::Shipped,
            "dev-dependencies" => Section::Dev,
            _ => continue,
        };
        let (name, dotted_workspace) = match key.strip_suffix(".workspace") {
            Some(name) => (name, value == "true"),
            None => (key, false),
        };
        let inline_workspace = value.replace(' ', "").contains("workspace=true");
        manifest.dependencies.push(Dependency {
            name: name.trim_matches('"').to_owned(),
            section: kind,
            from_workspace: dotted_workspace || inline_workspace,
        });
    }
    manifest
}

/// Reads `[workspace.dependencies]` from the root manifest: each name and
/// whether it is a path dependency with no outside source.
pub fn parse_workspace_dependencies(text: &str) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    let mut inside = false;
    for raw in text.lines() {
        let line = strip_comment(raw);
        if line.starts_with('[') {
            inside = line == "[workspace.dependencies]";
            continue;
        }
        if !inside {
            continue;
        }
        if let Some((name, value)) = line.split_once('=') {
            let compact = value.replace(' ', "");
            let local = compact.contains("path=\"")
                && !compact.contains("git=")
                && !compact.contains("registry")
                && !compact.contains("path=\"..")
                && !compact.contains("path=\"/");
            found.push((name.trim().to_owned(), local));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependency_lines_are_read_in_every_form_this_workspace_uses() {
        let manifest = parse_manifest(
            "[package]\nname = \"ow-demo\" # the name\n\n[dependencies]\now-math.workspace = true\n\
             ow-wire = { workspace = true }\nserde = \"1\"\n\n[dev-dependencies]\nproptest = \"1\"\n",
        );
        assert_eq!(manifest.name, "ow-demo");
        let summary: Vec<_> = manifest
            .dependencies
            .iter()
            .map(|d| (d.name.as_str(), d.section, d.from_workspace))
            .collect();
        assert_eq!(
            summary,
            vec![
                ("ow-math", Section::Shipped, true),
                ("ow-wire", Section::Shipped, true),
                ("serde", Section::Shipped, false),
                ("proptest", Section::Dev, false),
            ]
        );
    }

    #[test]
    fn unusual_dependency_tables_are_flagged() {
        let manifest = parse_manifest(
            "[dependencies.serde]\nversion = \"1\"\n[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n",
        );
        assert_eq!(manifest.unreadable_sections.len(), 2);
    }

    #[test]
    fn workspace_dependencies_must_be_local_paths() {
        let found = parse_workspace_dependencies(
            "[workspace.dependencies]\na = { path = \"crates/a\", version = \"0.1\" }\nb = \"1.0\"\n\
             c = { git = \"https://example.com/c\" }\nd = { path = \"../elsewhere\" }\n[workspace.lints]\ne = \"x\"\n",
        );
        assert_eq!(
            found,
            vec![
                ("a".to_owned(), true),
                ("b".to_owned(), false),
                ("c".to_owned(), false),
                ("d".to_owned(), false)
            ]
        );
    }
}
