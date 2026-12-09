use crate::starter::my_sketches_dir;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeRowKind {
    Section { index: usize, expanded: bool, count: usize },
    File(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRow {
    pub label: String,
    pub kind: TreeRowKind,
}

#[derive(Debug, Clone)]
pub struct ExplorerSection {
    pub title: String,
    pub root: PathBuf,
    pub expanded: bool,
    pub files: Vec<PathBuf>,
}

/// Minimal text-tree file explorer listing `examples/` and `my sketches/`.
#[derive(Debug, Clone)]
pub struct FileExplorer {
    sections: Vec<ExplorerSection>,
    selected: usize,
    scroll: usize,
}

impl FileExplorer {
    pub fn discover() -> Self {
        let mut sections = Vec::new();

        let my_dir = my_sketches_dir();
        sections.push(ExplorerSection {
            title: "my sketches/".to_string(),
            root: my_dir,
            expanded: true,
            files: Vec::new(),
        });

        if let Some(examples_dir) = discover_examples_dir() {
            sections.push(ExplorerSection {
                title: "examples/".to_string(),
                root: examples_dir,
                expanded: true,
                files: Vec::new(),
            });
        }

        let mut explorer = Self {
            sections,
            selected: 0,
            scroll: 0,
        };
        explorer.refresh();
        explorer
    }

    pub fn from_roots(my_sketches: PathBuf, examples: Option<PathBuf>) -> Self {
        let mut sections = vec![ExplorerSection {
            title: "my sketches/".to_string(),
            root: my_sketches,
            expanded: true,
            files: Vec::new(),
        }];
        if let Some(ex) = examples {
            sections.push(ExplorerSection {
                title: "examples/".to_string(),
                root: ex,
                expanded: true,
                files: Vec::new(),
            });
        }
        let mut explorer = Self {
            sections,
            selected: 0,
            scroll: 0,
        };
        explorer.refresh();
        explorer
    }

    pub fn refresh(&mut self) {
        for section in &mut self.sections {
            section.files = list_rs_files(&section.root);
        }
        let row_count = self.rows().len();
        if row_count == 0 {
            self.selected = 0;
        } else if self.selected >= row_count {
            self.selected = row_count - 1;
        }
    }

    pub fn rows(&self) -> Vec<TreeRow> {
        let mut out = Vec::new();
        for (idx, section) in self.sections.iter().enumerate() {
            out.push(TreeRow {
                label: section.title.clone(),
                kind: TreeRowKind::Section {
                    index: idx,
                    expanded: section.expanded,
                    count: section.files.len(),
                },
            });
            if section.expanded {
                for path in &section.files {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string());
                    out.push(TreeRow {
                        label: name,
                        kind: TreeRowKind::File(path.clone()),
                    });
                }
            }
        }
        out
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn scroll_offset(&self) -> usize {
        self.scroll
    }

    pub fn move_up(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn move_down(&mut self) {
        let count = self.rows().len();
        if count > 0 && self.selected + 1 < count {
            self.selected += 1;
        }
    }

    pub fn select_index(&mut self, idx: usize) {
        let count = self.rows().len();
        if count > 0 {
            self.selected = idx.min(count - 1);
        }
    }

    pub fn select_path(&mut self, path: &Path) {
        let target = canonical_or_owned(path);
        for (idx, row) in self.rows().iter().enumerate() {
            if let TreeRowKind::File(p) = &row.kind {
                if canonical_or_owned(p) == target {
                    self.selected = idx;
                    return;
                }
            }
        }
    }

    /// Activates the currently selected row: toggles a section or returns the chosen file path.
    pub fn activate_selected(&mut self) -> Option<PathBuf> {
        let rows = self.rows();
        let row = rows.get(self.selected)?;
        match &row.kind {
            TreeRowKind::Section { index, .. } => {
                if let Some(sec) = self.sections.get_mut(*index) {
                    sec.expanded = !sec.expanded;
                }
                let new_len = self.rows().len();
                if self.selected >= new_len {
                    self.selected = new_len.saturating_sub(1);
                }
                None
            }
            TreeRowKind::File(path) => Some(path.clone()),
        }
    }

    pub fn ensure_visible(&mut self, viewport_rows: usize) {
        let rows = viewport_rows.max(1);
        if self.selected < self.scroll {
            self.scroll = self.selected;
        } else if self.selected >= self.scroll + rows {
            self.scroll = self.selected + 1 - rows;
        }
    }

    pub fn my_sketches_root(&self) -> PathBuf {
        self.sections
            .first()
            .map(|s| s.root.clone())
            .unwrap_or_else(my_sketches_dir)
    }
}

fn list_rs_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut normal = Vec::new();
    let mut refs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let is_ref = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("ref_"));
            if is_ref {
                refs.push(path);
            } else {
                normal.push(path);
            }
        }
    }
    normal.sort();
    refs.sort();
    normal.extend(refs);
    normal
}

fn discover_examples_dir() -> Option<PathBuf> {
    let candidates = [
        std::env::current_dir().ok(),
        std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from),
        std::env::current_exe().ok(),
    ];
    for start in candidates.into_iter().flatten() {
        for ancestor in start.ancestors() {
            let ex = ancestor.join("examples");
            let sketch_crate = ancestor.join("crates").join("hipparchia-sketch");
            if ex.is_dir() && sketch_crate.is_dir() {
                return Some(ex);
            }
        }
    }
    None
}

fn canonical_or_owned(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_and_toggles_sections() {
        let temp = tempfile::tempdir().expect("tempdir");
        let my_dir = temp.path().join("my");
        let ex_dir = temp.path().join("examples");
        fs::create_dir_all(&my_dir).unwrap();
        fs::create_dir_all(&ex_dir).unwrap();
        fs::write(my_dir.join("a.rs"), "").unwrap();
        fs::write(ex_dir.join("dither.rs"), "").unwrap();
        fs::write(ex_dir.join("ref_circle.rs"), "").unwrap();

        let mut exp = FileExplorer::from_roots(my_dir.clone(), Some(ex_dir.clone()));
        let rows = exp.rows();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].label, "my sketches/");
        assert_eq!(rows[1].label, "a.rs");
        assert_eq!(rows[2].label, "examples/");
        assert_eq!(rows[3].label, "dither.rs");
        assert_eq!(rows[4].label, "ref_circle.rs");

        // Collapse my sketches
        assert_eq!(exp.activate_selected(), None);
        assert_eq!(exp.rows().len(), 4);

        // Expand and open a.rs
        assert_eq!(exp.activate_selected(), None);
        exp.move_down();
        assert_eq!(exp.activate_selected(), Some(my_dir.join("a.rs")));
    }
}
