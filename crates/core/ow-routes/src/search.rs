//! Finding places by name.

/// How well a name matches what was typed: lower is better.
fn rank(name: &str, query: &str) -> Option<u8> {
    let name = name.to_lowercase();
    if name == query {
        Some(0)
    } else if name.starts_with(query) {
        Some(1)
    } else if name
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.starts_with(query))
    {
        Some(2)
    } else if name.contains(query) {
        Some(3)
    } else {
        None
    }
}

/// The positions in `names` of those that match `query`, best first: the
/// whole name, then names that start with it, then names with a word that
/// starts with it, then names that hold it anywhere. Letter case is
/// ignored. Equal matches keep the order they were given in, so a caller
/// that lists the most important places first gets them first. At most
/// `limit` are returned, and nothing matches an empty query.
pub fn search<'a>(
    names: impl IntoIterator<Item = &'a str>,
    query: &str,
    limit: usize,
) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(u8, usize)> = names
        .into_iter()
        .enumerate()
        .filter_map(|(index, name)| rank(name, &query).map(|rank| (rank, index)))
        .collect();
    found.sort();
    found.truncate(limit);
    found.into_iter().map(|(_, index)| index).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn better_matches_come_first_and_ties_keep_their_order() {
        let names = [
            "Santa Monica Pier",
            "Pier Avenue",
            "Ocean Park",
            "Pacific Palisades",
            "Santa Monica",
            "Spier Court",
        ];
        assert_eq!(search(names, "pier", 10), vec![1, 0, 5]);
        assert_eq!(search(names, "santa monica", 10), vec![4, 0]);
        assert_eq!(search(names, "  PAC ", 10), vec![3]);
        assert_eq!(search(names, "p", 2), vec![1, 3]);
        assert!(search(names, "", 10).is_empty());
        assert!(search(names, "venice", 10).is_empty());
    }
}
