// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! debclean-compatible Debian build-artifact cleaner.
//!
//! devscripts' `debclean` removes files a package build generates that are
//! not part of the upstream source: debhelper stamps/logs/substvars, the
//! `debian/files` packaging manifest, `.deb`/`.buildinfo`/`.changes`/`.dsc`
//! outputs, and the `debian/tmp`/`debian/.debhelper` scratch dirs.
//! This module scans a source tree, classifies artifacts, and produces a
//! removal plan (dry-run by default; apply removes only inside the root).

use std::fs;
use std::path::{Path, PathBuf};

/// What kind of build artifact a path is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArtifactKind {
    /// `debian/.debhelper/` stamp directory.
    DebhelperDir,
    /// `debian/debhelper-build-stamp`.
    DebhelperStamp,
    /// `debian/files` packaging manifest.
    DebhelperFiles,
    /// `debian/*.debhelper.log`, `debian/*.substvars`, `debian/*.debhelper`.
    DebhelperLog,
    /// `debian/tmp/` scratch dir.
    DebhelperTmp,
    /// `*.deb` binary package.
    Deb,
    /// `*.buildinfo` build information.
    Buildinfo,
    /// `*.changes` upload manifest.
    Changes,
    /// `*.dsc` source descriptor.
    Dsc,
    /// `*.diff.gz` quilt/debian diff.
    DiffGz,
    /// `debian/patches/.pc/` applied-patch state (xclean territory but
    /// commonly cleaned).
    PcDir,
    /// `debian/.pc/` applied-patch state.
    DotPcDir,
}

impl ArtifactKind {
    /// Human-readable label.
    pub fn label(self) -> &'static str {
        match self {
            Self::DebhelperDir => "debhelper stamp dir",
            Self::DebhelperStamp => "debhelper build stamp",
            Self::DebhelperFiles => "debhelper files manifest",
            Self::DebhelperLog => "debhelper log/substvars",
            Self::DebhelperTmp => "debian/tmp scratch",
            Self::Deb => "binary package",
            Self::Buildinfo => "buildinfo",
            Self::Changes => "changes file",
            Self::Dsc => "source descriptor",
            Self::DiffGz => "debian diff",
            Self::PcDir | Self::DotPcDir => "applied-patch state",
        }
    }
}

/// One artifact found during a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    /// Path relative to the scanned root.
    pub rel_path: PathBuf,
    /// Absolute path.
    pub abs_path: PathBuf,
    /// Classification.
    pub kind: ArtifactKind,
    /// Whether it's a directory (removed recursively).
    pub is_dir: bool,
}

/// Classify a path relative to the source root. `rel` uses `/` separators.
pub fn classify(rel: &Path) -> Option<ArtifactKind> {
    let s = rel.to_string_lossy().replace('\\', "/");
    let name = rel.file_name()?.to_string_lossy();
    if s == "debian/.debhelper" {
        return Some(ArtifactKind::DebhelperDir);
    }
    if s == "debian/tmp" {
        return Some(ArtifactKind::DebhelperTmp);
    }
    if s == "debian/patches/.pc" || s == "debian/.pc" {
        return Some(if s == "debian/.pc" {
            ArtifactKind::DotPcDir
        } else {
            ArtifactKind::PcDir
        });
    }
    if s == "debian/debhelper-build-stamp" {
        return Some(ArtifactKind::DebhelperStamp);
    }
    if s == "debian/files" {
        return Some(ArtifactKind::DebhelperFiles);
    }
    if s.starts_with("debian/")
        && (name.ends_with(".debhelper.log")
            || name.ends_with(".substvars")
            || name.ends_with(".debhelper")
            || name == "debhelper.log")
    {
        return Some(ArtifactKind::DebhelperLog);
    }
    // Top-level outputs (any depth under root except inside .git).
    if s.starts_with(".git/") {
        return None;
    }
    if name.ends_with(".deb") {
        return Some(ArtifactKind::Deb);
    }
    if name.ends_with(".buildinfo") {
        return Some(ArtifactKind::Buildinfo);
    }
    if name.ends_with(".changes") {
        return Some(ArtifactKind::Changes);
    }
    if name.ends_with(".dsc") {
        return Some(ArtifactKind::Dsc);
    }
    if name.ends_with(".diff.gz") {
        return Some(ArtifactKind::DiffGz);
    }
    None
}

/// Recursively scan `root` for build artifacts.
pub fn scan(root: &Path) -> std::io::Result<Vec<Artifact>> {
    let mut out = Vec::new();
    scan_into(root, root, &mut out)?;
    out.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    Ok(out)
}

fn scan_into(root: &Path, dir: &Path, out: &mut Vec<Artifact>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" {
            continue;
        }
        let is_dir = entry.file_type()?.is_dir();
        if let Some(kind) = classify(&rel) {
            out.push(Artifact {
                rel_path: rel,
                abs_path: path.clone(),
                kind,
                is_dir,
            });
            // Don't descend into classified dirs (they're removed whole).
            if is_dir {
                continue;
            }
        }
        if is_dir {
            scan_into(root, &path, out)?;
        }
    }
    Ok(())
}

/// Options controlling what gets cleaned.
#[derive(Debug, Clone, Default)]
pub struct CleanOpts {
    /// Remove `debian/patches/.pc` / `debian/.pc` state (xclean behavior).
    pub include_pc: bool,
    /// Remove `*.diff.gz` files.
    pub include_diff_gz: bool,
    /// Remove `.dsc`/`.changes`/`.buildinfo` outputs.
    pub include_uploads: bool,
}

impl CleanOpts {
    /// debclean defaults: no .pc state, no diff.gz, yes uploads? — debclean
    /// removes .deb/.changes/.buildinfo/.dsc outputs but keeps source diffs.
    pub fn debclean() -> Self {
        Self {
            include_pc: false,
            include_diff_gz: false,
            include_uploads: true,
        }
    }
    /// xclean-style: everything including .pc and diff.gz.
    pub fn xclean() -> Self {
        Self {
            include_pc: true,
            include_diff_gz: true,
            include_uploads: true,
        }
    }
}

/// Filter artifacts by options.
pub fn plan<'a>(artifacts: &'a [Artifact], opts: &CleanOpts) -> Vec<&'a Artifact> {
    artifacts
        .iter()
        .filter(|a| match a.kind {
            ArtifactKind::PcDir | ArtifactKind::DotPcDir => opts.include_pc,
            ArtifactKind::DiffGz => opts.include_diff_gz,
            ArtifactKind::Dsc | ArtifactKind::Changes | ArtifactKind::Buildinfo => {
                opts.include_uploads
            }
            _ => true,
        })
        .collect()
}

/// Remove planned artifacts. Every path is re-verified to live under
/// `root` before deletion (defense against symlinked parents is best
/// effort — callers should run on trusted trees).
pub fn apply(root: &Path, artifacts: &[&Artifact]) -> std::io::Result<Vec<PathBuf>> {
    let mut removed = Vec::new();
    for a in artifacts {
        // Canonicalize root once per call is fine; verify prefix on the
        // lexical path (artifacts came from scan() so they're already
        // root-relative, but re-check anyway).
        let canon_root = fs::canonicalize(root)?;
        let canon_path = fs::canonicalize(&a.abs_path).unwrap_or_else(|_| a.abs_path.clone());
        if !canon_path.starts_with(&canon_root) {
            continue; // refuse anything escaping root
        }
        if a.is_dir {
            fs::remove_dir_all(&a.abs_path)?;
        } else {
            fs::remove_file(&a.abs_path)?;
        }
        removed.push(a.rel_path.clone());
    }
    Ok(removed)
}

/// Render a removal plan, one `kind\tpath` per line.
pub fn render_plan(artifacts: &[&Artifact]) -> String {
    let mut s = String::new();
    for a in artifacts {
        s.push_str(&format!("{}\t{}\n", a.kind.label(), a.rel_path.display()));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        fs::create_dir_all(root.join("debian/.debhelper")).unwrap();
        fs::create_dir_all(root.join("debian/tmp")).unwrap();
        fs::create_dir_all(root.join("debian/patches/.pc")).unwrap();
        fs::write(root.join("debian/.debhelper/build-stamp"), b"x").unwrap();
        fs::write(root.join("debian/debhelper-build-stamp"), b"x").unwrap();
        fs::write(root.join("debian/files"), b"x").unwrap();
        fs::write(root.join("debian/foo.debhelper.log"), b"x").unwrap();
        fs::write(root.join("debian/foo.substvars"), b"x").unwrap();
        fs::write(root.join("foo_1.0-1_amd64.deb"), b"x").unwrap();
        fs::write(root.join("foo_1.0-1_amd64.buildinfo"), b"x").unwrap();
        fs::write(root.join("foo_1.0-1_amd64.changes"), b"x").unwrap();
        fs::write(root.join("foo_1.0-1.dsc"), b"x").unwrap();
        fs::write(root.join("debian/patches/0001-x.diff.gz"), b"x").unwrap();
        fs::write(root.join("debian/changelog"), b"keep me\n").unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/main.c"), b"int main(){}\n").unwrap();
        d
    }

    #[test]
    fn classify_kinds() {
        assert_eq!(
            classify(Path::new("debian/.debhelper")),
            Some(ArtifactKind::DebhelperDir)
        );
        assert_eq!(
            classify(Path::new("debian/files")),
            Some(ArtifactKind::DebhelperFiles)
        );
        assert_eq!(
            classify(Path::new("debian/x.substvars")),
            Some(ArtifactKind::DebhelperLog)
        );
        assert_eq!(
            classify(Path::new("a_1.0_amd64.deb")),
            Some(ArtifactKind::Deb)
        );
        assert_eq!(
            classify(Path::new("debian/patches/.pc")),
            Some(ArtifactKind::PcDir)
        );
        assert_eq!(classify(Path::new("debian/changelog")), None);
        assert_eq!(classify(Path::new("src/main.c")), None);
    }

    #[test]
    fn scan_finds_all_artifacts() {
        let d = fixture();
        let arts = scan(d.path()).unwrap();
        let kinds: Vec<_> = arts.iter().map(|a| a.kind).collect();
        assert!(kinds.contains(&ArtifactKind::DebhelperDir));
        assert!(kinds.contains(&ArtifactKind::DebhelperStamp));
        assert!(kinds.contains(&ArtifactKind::DebhelperFiles));
        assert!(kinds.contains(&ArtifactKind::DebhelperLog)); // log + substvars = 2 entries
        assert!(kinds.contains(&ArtifactKind::Deb));
        assert!(kinds.contains(&ArtifactKind::Buildinfo));
        assert!(kinds.contains(&ArtifactKind::Changes));
        assert!(kinds.contains(&ArtifactKind::Dsc));
        assert!(kinds.contains(&ArtifactKind::PcDir));
        assert!(kinds.contains(&ArtifactKind::DiffGz));
        // changelog/src untouched
        assert!(!arts
            .iter()
            .any(|a| a.rel_path == Path::new("debian/changelog")));
    }

    #[test]
    fn plan_filters_by_opts() {
        let d = fixture();
        let arts = scan(d.path()).unwrap();
        let deb = plan(&arts, &CleanOpts::debclean());
        assert!(!deb.iter().any(|a| a.kind == ArtifactKind::PcDir));
        assert!(!deb.iter().any(|a| a.kind == ArtifactKind::DiffGz));
        assert!(deb.iter().any(|a| a.kind == ArtifactKind::Dsc));
        let xc = plan(&arts, &CleanOpts::xclean());
        assert!(xc.iter().any(|a| a.kind == ArtifactKind::PcDir));
        assert!(xc.iter().any(|a| a.kind == ArtifactKind::DiffGz));
    }

    #[test]
    fn apply_removes_and_preserves() {
        let d = fixture();
        let arts = scan(d.path()).unwrap();
        let plan = plan(&arts, &CleanOpts::debclean());
        let removed = apply(d.path(), &plan).unwrap();
        assert!(!removed.is_empty());
        assert!(!d.path().join("foo_1.0-1_amd64.deb").exists());
        assert!(!d.path().join("debian/.debhelper").exists());
        assert!(!d.path().join("debian/files").exists());
        // preserved
        assert!(d.path().join("debian/changelog").exists());
        assert!(d.path().join("src/main.c").exists());
        // .pc kept under debclean opts
        assert!(d.path().join("debian/patches/.pc").exists());
    }

    #[test]
    fn render_plan_format() {
        let d = fixture();
        let arts = scan(d.path()).unwrap();
        let p = plan(&arts, &CleanOpts::xclean());
        let out = render_plan(&p);
        assert!(out.contains("binary package\tfoo_1.0-1_amd64.deb"));
        assert!(out.contains("debhelper files manifest\tdebian/files"));
    }

    #[test]
    fn empty_tree_no_artifacts() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("src")).unwrap();
        fs::write(d.path().join("src/x.c"), b"x").unwrap();
        assert!(scan(d.path()).unwrap().is_empty());
    }

    #[test]
    fn apply_refuses_escape() {
        // Artifact whose abs_path is outside root is skipped, not removed.
        let d = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("evil.deb"), b"x").unwrap();
        let a = Artifact {
            rel_path: PathBuf::from("../evil.deb"),
            abs_path: outside.path().join("evil.deb"),
            kind: ArtifactKind::Deb,
            is_dir: false,
        };
        let removed = apply(d.path(), &[&a]).unwrap();
        assert!(removed.is_empty());
        assert!(outside.path().join("evil.deb").exists());
    }
}
