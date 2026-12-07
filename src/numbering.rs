//! Stable numbers for `--rename-to-numbers`.
//!
//! Each output album keeps a small mapping file (`.sgg-numbers`) that assigns
//! every source file name a number. Numbers are never changed or reused:
//! existing photos keep their number across runs, newly added photos get the
//! next free number, and removed photos keep their number reserved (so they get
//! it back if they reappear). This keeps output file names — and therefore deep
//! links like `#7` — stable no matter how the input folder changes.
//!
//! File format: one `number<TAB>source file name` entry per line.

use std::{collections::HashMap, fs, path::{Path, PathBuf}};

pub const NUMBERS_FILE: &str = ".sgg-numbers";

pub struct Numbering {
    path: PathBuf,
    numbers: HashMap<String, usize>,
    /// Numbers loaded from disk. Only their output files are known to match
    /// the source photo and may be reused without reprocessing.
    persisted: HashMap<String, usize>,
    next: usize,
}

impl Numbering {
    /// Load the mapping for an output album directory (empty if none exists yet).
    pub fn load(output_dir: &Path) -> Numbering {
        let path = output_dir.join(NUMBERS_FILE);
        let mut numbers = HashMap::new();
        if let Ok(content) = fs::read_to_string(&path) {
            for line in content.lines() {
                if let Some((n, name)) = line.split_once('\t') {
                    if let Ok(n) = n.trim().parse::<usize>() {
                        if n > 0 && !name.is_empty() {
                            numbers.insert(name.to_string(), n);
                        }
                    }
                }
            }
        }
        let next = numbers.values().max().map_or(1, |m| m + 1);
        Numbering { path, persisted: numbers.clone(), numbers, next }
    }

    /// Number for a source file name, assigning the next free one if it is new.
    pub fn number_for(&mut self, file_name: &str) -> usize {
        if let Some(&n) = self.numbers.get(file_name) {
            return n;
        }
        let n = self.next;
        self.next += 1;
        self.numbers.insert(file_name.to_string(), n);
        n
    }

    /// Whether the number of this file came from a previous run, i.e. existing
    /// output files with that number belong to this photo.
    pub fn is_persisted(&self, file_name: &str) -> bool {
        self.persisted.contains_key(file_name)
    }

    /// Write the mapping back to disk, sorted by number.
    pub fn save(&self) {
        if self.numbers == self.persisted && self.path.exists() {
            return;
        }
        let mut entries: Vec<_> = self.numbers.iter().collect();
        entries.sort_by_key(|(_, &n)| n);
        let content: String = entries.iter().map(|(name, n)| format!("{n}\t{name}\n")).collect();
        if let Err(e) = fs::write(&self.path, content) {
            eprintln!("error writing {}: {}", self.path.display(), e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_stable_across_runs() {
        let dir = tempfile::tempdir().unwrap();

        let mut first = Numbering::load(dir.path());
        assert_eq!(first.number_for("b.jpg"), 1);
        assert_eq!(first.number_for("d.jpg"), 2);
        assert_eq!(first.number_for("b.jpg"), 1);
        assert!(!first.is_persisted("b.jpg"));
        first.save();

        // "a.jpg" and "c.jpg" are added (sorting before/between existing ones),
        // "d.jpg" is removed: existing numbers must not move.
        let mut second = Numbering::load(dir.path());
        assert_eq!(second.number_for("a.jpg"), 3);
        assert_eq!(second.number_for("b.jpg"), 1);
        assert_eq!(second.number_for("c.jpg"), 4);
        assert!(second.is_persisted("b.jpg"));
        assert!(!second.is_persisted("a.jpg"));
        second.save();

        // The removed file keeps its number reserved and gets it back.
        let mut third = Numbering::load(dir.path());
        assert_eq!(third.number_for("e.jpg"), 5);
        assert_eq!(third.number_for("d.jpg"), 2);
    }

    #[test]
    fn handles_odd_file_names_and_garbage_lines() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(NUMBERS_FILE), "7\tmy photo #1.jpg\nnonsense\n0\tzero.jpg\n").unwrap();
        let mut n = Numbering::load(dir.path());
        assert_eq!(n.number_for("my photo #1.jpg"), 7);
        assert_eq!(n.number_for("zero.jpg"), 8);
    }
}
