//! The rule that the framework knows no place on the real Earth.

use std::fs;
use std::path::{Path, PathBuf};

/// The code of a source file that ships: without comments that fill a line, and without the
/// module of tests at its end. Each line comes with its number, from 1.
fn shipped_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let lines: Vec<&str> = text.lines().collect();
    let ends = lines
        .windows(2)
        .position(|pair| pair[0].trim() == "#[cfg(test)]" && pair[1].ends_with("mod tests {"))
        .unwrap_or(lines.len());
    (1..)
        .zip(lines)
        .take(ends)
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
}

/// The lines of a file that hold one of `names`, each as a sentence.
fn named_in(file: &str, text: &str, names: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    for (number, line) in shipped_lines(text) {
        if let Some(name) = names.iter().find(|name| line.contains(name.as_str())) {
            found.push(format!(
                "{file}:{number} names `{name}`; what a world is like is given by whoever makes it"
            ));
        }
    }
    found
}

/// Every source file and every book of phrases below a folder that ships with it.
fn files_below(folder: &Path, found: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    for path in entries.filter_map(|entry| entry.ok().map(|entry| entry.path())) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if name != "tests" {
                files_below(&path, found)?;
            }
        } else if name != "tests.rs" && (name.ends_with(".rs") || name.ends_with(".phrases")) {
            found.push(path);
        }
    }
    Ok(())
}

/// Looks through `crates` of the workspace at `root` for the names in `ci/places.txt`.
pub fn check_places(root: &Path) -> Result<Vec<String>, String> {
    let list = root.join("ci/places.txt");
    let list = fs::read_to_string(&list).map_err(|error| format!("{}: {error}", list.display()))?;
    let names: Vec<String> = list
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    let mut files = Vec::new();
    files_below(&root.join("crates"), &mut files)?;
    files.sort();
    let mut found = Vec::new();
    for file in files {
        let text =
            fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        let file = file.strip_prefix(root).unwrap_or(&file).to_string_lossy();
        found.extend(named_in(&file, &text, &names));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_found_in_code_and_not_in_comments_or_tests() {
        let text = "/// As in Atlantis.\nlet name = \"Atlantis\";\n\
                    #[cfg(test)]\nmod tests {\n    let name = \"Atlantis\";\n}\n";
        let found = named_in("a.rs", text, &["Atlantis".to_owned()]);
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("a.rs:2 names `Atlantis`"));
        assert!(named_in("a.rs", text, &["Lemuria".to_owned()]).is_empty());
    }
}
