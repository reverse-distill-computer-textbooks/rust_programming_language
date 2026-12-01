//! Repository-wide invariants: every study topic has source, rich exam study notes,
//! a non-empty runnable demo, unit tests, and valid cross-links.
use std::collections::HashSet;
use std::path::Path;
use trpl_notes::{registry, CATEGORIES};

#[test]
fn every_entry_is_complete() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut ids = HashSet::new();
    let valid_editions = ["2018", "2021", "2024"];
    for e in registry::ENTRIES {
        assert!(ids.insert(e.id), "duplicate id {}", e.id);
        assert!(
            CATEGORIES.iter().any(|c| c.0 == e.category),
            "{}: unknown category {}",
            e.id,
            e.category
        );
        assert!(
            !e.editions.is_empty() && e.editions.iter().all(|x| valid_editions.contains(x)),
            "{}: invalid editions {:?}",
            e.id,
            e.editions
        );
        assert!(root.join(e.source).is_file(), "{}: missing source {}", e.id, e.source);
        let doc = fs_read(&root.join(e.doc), e.id);
        assert!(doc.starts_with("# "), "{}: doc must start with # Heading", e.id);
        assert!(doc.len() > 1500, "{}: study note too short ({} chars) for exam self-study", e.id, doc.len());
        assert!(doc.contains("## "), "{}: doc missing structured sections", e.id);
        let out = (e.demo)();
        assert!(!out.trim().is_empty(), "{}: empty demo output", e.id);
    }
}

fn fs_read(path: &Path, id: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|_| panic!("{id}: missing doc {}", path.display()))
}

#[test]
fn no_orphan_docs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let docs = root.join("docs");
    if !docs.exists() {
        return;
    }
    for cat in std::fs::read_dir(docs).unwrap().flatten() {
        if !cat.path().is_dir() {
            continue;
        }
        for f in std::fs::read_dir(cat.path()).unwrap().flatten() {
            let p = f.path();
            if p.extension().is_some_and(|x| x == "md") {
                let id = p.file_stem().unwrap().to_string_lossy().to_string();
                assert!(
                    registry::ENTRIES.iter().any(|e| e.id == id),
                    "orphan doc {}",
                    p.display()
                );
            }
        }
    }
}

#[test]
fn doc_cross_links_resolve() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ids: HashSet<&str> = registry::ENTRIES.iter().map(|e| e.id).collect();
    let mut broken = vec![];
    for e in registry::ENTRIES {
        let doc = std::fs::read_to_string(root.join(e.doc)).unwrap();
        let mut rest = doc.as_str();
        while let Some(p) = rest.find("(#/") {
            let tail = &rest[p + 3..];
            let end = tail.find(')').unwrap_or(0);
            let target = &tail[..end];
            let id_only = target.split(['?', '#']).next().unwrap_or("");
            if !ids.contains(id_only) {
                broken.push(format!("{} -> {}", e.id, target));
            }
            rest = &tail[end..];
        }
    }
    assert!(broken.is_empty(), "broken doc links: {broken:?}");
}

#[test]
fn every_source_has_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for e in registry::ENTRIES {
        let src = std::fs::read_to_string(root.join(e.source)).unwrap();
        assert!(
            src.contains("#[cfg(test)]") && src.contains("#[test]"),
            "{}: source must contain unit tests",
            e.id
        );
    }
}
