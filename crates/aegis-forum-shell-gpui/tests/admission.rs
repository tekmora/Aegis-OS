// SPDX-FileCopyrightText: 2026 Lusoris <lusoris@proton.me>
// SPDX-License-Identifier: EUPL-1.2

//! E28-1: gpui's admission (D102). The pin is one rev of zed-industries/zed,
//! declared once in `[workspace.dependencies]` and locked at that rev; a
//! branch or a tag in its place fails. Every package in this member's closure
//! (D78, all platforms, all dependency kinds) carries a licence expression
//! recorded below, and one that is not recorded fails; MPL-2.0 is recorded for
//! option-ext 0.2.0 and dwrote 0.11.5 alone, each locked unmodified from
//! crates.io (D113). The member is written out, uses the workspace lints and
//! holds no `unsafe` token. `cargo tree --locked` shows gpui's git source at
//! the rev, and the `accesskit_unix` the rev resolves is recorded beside the
//! newest release as D69 drift.

#[path = "../../dependency_closure.rs"]
mod dependency_closure;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use dependency_closure::{Invocation, closure, metadata, plant, set, synthetic};

/// This member's package name.
const PACKAGE: &str = "aegis-forum-shell-gpui";

/// The zed-industries/zed commit gpui is pinned to (D102), read on 2026-10-18.
const ZED_REV: &str = "56934ec0560bce8929025497411de7f5322fb6ca";

/// The zed crates admitted from that commit.
const ZED_CRATES: [&str; 2] = ["gpui", "gpui_linux"];

/// The `accesskit_unix` version the zed rev resolves.
const ACCESSKIT_UNIX_LOCKED: &str = "0.22.1";

/// The newest `accesskit_unix` release, read from the crates.io API on
/// 2026-10-18 (0.24.0, published 2026-09-25).
const ACCESSKIT_UNIX_NEWEST: &str = "0.24.0";

/// Where the D69 drift is recorded.
const ADMISSION_DOC: &str = "docs/roadmap/toolchain-admission.md";

/// The licence expressions recorded for the closure, exactly as each crate's
/// manifest spells them. A new expression is a maintainer decision first
/// (M28 exit criterion 1); a non-permissive one is named in
/// `docs/roadmap/toolchain-admission.md`.
const RECORDED_LICENCES: &[&str] = &[
    "(MIT OR Apache-2.0) AND NCSA",
    "(MIT OR Apache-2.0) AND Unicode-3.0",
    "0BSD OR MIT OR Apache-2.0",
    "Apache-2.0",
    "Apache-2.0 OR BSL-1.0",
    "Apache-2.0 OR GPL-2.0-only",
    "Apache-2.0 OR MIT",
    "Apache-2.0 OR MIT OR Zlib",
    "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
    "Apache-2.0/MIT",
    "BSD-2-Clause",
    "BSD-2-Clause OR Apache-2.0 OR MIT",
    "BSD-3-Clause",
    "BSD-3-Clause OR Apache-2.0",
    "CC0-1.0 OR Apache-2.0",
    "EUPL-1.2",
    "ISC",
    "MIT",
    "MIT / Apache-2.0",
    "MIT OR Apache-2.0",
    "MIT OR Apache-2.0 OR LGPL-2.1-or-later",
    "MIT OR Apache-2.0 OR Zlib",
    "MIT OR Zlib OR Apache-2.0",
    "MIT/Apache-2.0",
    "Unicode-3.0",
    "Unlicense OR MIT",
    "Unlicense/MIT",
    "Zlib",
    "Zlib OR Apache-2.0 OR MIT",
];

/// Expressions recorded for one package each, as (expression, package) (D113):
/// option-ext 0.2.0 and dwrote 0.11.5 are taken under MPL-2.0 unmodified. A
/// third MPL-2.0 package, or a patched one of these, is a new decision first,
/// because MPL-2.0 is file-level copyleft.
const PACKAGE_LICENCES: &[(&str, &str)] = &[("MPL-2.0", "option-ext"), ("MPL-2.0", "dwrote")];

/// The one `Cargo.lock` entry D113 admits option-ext as: the crates.io release
/// with the checksum the crates.io index records for 0.2.0 (read 2026-10-17).
const OPTION_EXT_ENTRY: &str = "name = \"option-ext\"
version = \"0.2.0\"
source = \"registry+https://github.com/rust-lang/crates.io-index\"
checksum = \"04744f49eae99ab78e0d5c0b603ab218f515ea8cfe5a456d7629ad883a3b6e7d\"
";

/// The one `Cargo.lock` entry D113 admits dwrote as, read the same way for
/// 0.11.5. dwrote is reached only on Windows, through zed-font-kit.
const DWROTE_ENTRY: &str = "name = \"dwrote\"
version = \"0.11.5\"
source = \"registry+https://github.com/rust-lang/crates.io-index\"
checksum = \"9e1b35532432acc8b19ceed096e35dfa088d3ea037fe4f3c085f1f97f33b4d02\"
";

/// Each MPL-2.0 package D113 admits, with the lock entry it is held to.
const MPL_ENTRIES: [(&str, &str); 2] = [("option-ext", OPTION_EXT_ENTRY), ("dwrote", DWROTE_ENTRY)];

/// The crates.io releases admitted for the protocol XML, including index checksums.
const PLASMA_ENTRY: &str = "name = \"wayland-protocols-plasma\"
version = \"0.3.12\"
source = \"registry+https://github.com/rust-lang/crates.io-index\"
checksum = \"2b6d8cf1eb2c1c31ed1f5643c88a6e53538129d4af80030c8cabd1f9fa884d91\"
";
const MISC_ENTRY: &str = "name = \"wayland-protocols-misc\"
version = \"0.3.12\"
source = \"registry+https://github.com/rust-lang/crates.io-index\"
checksum = \"6e9567599ef23e09b8dad6e429e5738d4509dfc46b3b21f32841a304d16b29c8\"
";

/// D113 admits these LGPL-2.1-or-later XML files unmodified.
const PLASMA_LGPL_XML: &[&str] = &[
    "plasma-wayland-protocols/src/protocols/appmenu.xml",
    "plasma-wayland-protocols/src/protocols/blur.xml",
    "plasma-wayland-protocols/src/protocols/contrast.xml",
    "plasma-wayland-protocols/src/protocols/dpms.xml",
    "plasma-wayland-protocols/src/protocols/fake-input.xml",
    "plasma-wayland-protocols/src/protocols/idle.xml",
    "plasma-wayland-protocols/src/protocols/kde-lockscreen-overlay-v1.xml",
    "plasma-wayland-protocols/src/protocols/keystate.xml",
    "plasma-wayland-protocols/src/protocols/org-kde-plasma-virtual-desktop.xml",
    "plasma-wayland-protocols/src/protocols/plasma-shell.xml",
    "plasma-wayland-protocols/src/protocols/plasma-window-management.xml",
    "plasma-wayland-protocols/src/protocols/remote-access.xml",
    "plasma-wayland-protocols/src/protocols/server-decoration-palette.xml",
    "plasma-wayland-protocols/src/protocols/server-decoration.xml",
    "plasma-wayland-protocols/src/protocols/shadow.xml",
    "plasma-wayland-protocols/src/protocols/slide.xml",
    "plasma-wayland-protocols/src/protocols/zkde-screencast-unstable-v1.xml",
];
const MISC_LGPL_XML: &[&str] = &["protocols/server-decoration.xml"];
const LGPL_XML: [(&str, &[&str], &str); 2] = [
    ("wayland-protocols-plasma", PLASMA_LGPL_XML, PLASMA_ENTRY),
    ("wayland-protocols-misc", MISC_LGPL_XML, MISC_ENTRY),
];
const MAX_XML_ENTRIES: usize = 512;
const MAX_XML_DEPTH: usize = 8;
const MAX_XML_FILES: usize = 128;

type Fallible = Result<(), Box<dyn std::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_default()
}

/// Why `line`, a `[workspace.dependencies]` declaration of `name`, is not an
/// admitted pin: it must name the zed repository and `rev = ZED_REV`, and
/// neither a branch nor a tag.
fn pin_fault(line: &str, name: &str) -> Option<&'static str> {
    if !line.starts_with(&format!(
        "{name} = {{ git = \"https://github.com/zed-industries/zed\""
    )) {
        return Some("not the zed git source");
    }
    if line.contains("branch =") || line.contains("tag =") {
        return Some("a branch or a tag in place of a rev");
    }
    if !line.contains(&format!("rev = \"{ZED_REV}\"")) {
        return Some("not the admitted rev");
    }
    None
}

/// The lock-file source line every zed crate carries.
fn pinned_source() -> String {
    format!("source = \"git+https://github.com/zed-industries/zed?rev={ZED_REV}#{ZED_REV}\"")
}

/// The line at `offset` after the header of each `Cargo.lock` entry named `name`.
fn locked_entry_lines<'l>(lock: &'l str, name: &str, offset: usize) -> Vec<&'l str> {
    let header = format!("name = \"{name}\"");
    let lines: Vec<&str> = lock.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| **line == header)
        .filter_map(|(at, _)| lines.get(at.saturating_add(offset)).copied())
        .collect()
}

/// The source line of each `Cargo.lock` entry named `name` (the line after
/// its version line), in lock order.
fn locked_sources<'l>(lock: &'l str, name: &str) -> Vec<&'l str> {
    locked_entry_lines(lock, name, 2)
}

/// Every declaration of `name` in `manifest`, at the start of a line.
fn declarations<'m>(manifest: &'m str, name: &str) -> Vec<&'m str> {
    let prefix = format!("{name} = ");
    manifest
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .collect()
}

/// Every licence expression a package named in `names` carries, by name; a
/// package with no `license` field maps to the empty string.
fn licences(metadata: &Value, names: &BTreeSet<String>) -> BTreeMap<String, BTreeSet<String>> {
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    for package in packages {
        let Some(name) = package.get("name").and_then(Value::as_str) else {
            continue;
        };
        if names.contains(name) {
            let licence = package.get("license").and_then(Value::as_str).unwrap_or("");
            found
                .entry(licence.to_owned())
                .or_default()
                .insert(name.to_owned());
        }
    }
    found
}

/// The expressions in `found` that are not recorded, with who carries them; a
/// package recorded for its expression in `PACKAGE_LICENCES` is left out.
fn unrecorded(found: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    found
        .iter()
        .filter(|(licence, _)| !RECORDED_LICENCES.contains(&licence.as_str()))
        .filter_map(|(licence, names)| {
            let rest: BTreeSet<&String> = names
                .iter()
                .filter(|name| !PACKAGE_LICENCES.contains(&(licence.as_str(), name.as_str())))
                .collect();
            (!rest.is_empty()).then(|| format!("{licence:?}: {rest:?}"))
        })
        .collect()
}

/// The version line of each `Cargo.lock` entry named `name`, in lock order.
fn locked_versions<'l>(lock: &'l str, name: &str) -> Vec<&'l str> {
    locked_entry_lines(lock, name, 1)
}

/// Why `lock` and `doc` do not hold the D69 record: one `accesskit_unix` entry
/// at `locked`, and the admission naming it beside `newest` as D69 drift.
fn drift_fault(lock: &str, doc: &str, locked: &str, newest: &str) -> Option<&'static str> {
    if locked_versions(lock, "accesskit_unix") != [format!("version = \"{locked}\"")] {
        return Some("not the one accesskit_unix the pin resolves");
    }
    let prose = doc.split_whitespace().collect::<Vec<_>>().join(" ");
    let record = format!("accesskit_unix {locked}, ");
    let newest = format!("the newest release, {newest} ");
    let named = prose
        .split(record.as_str())
        .nth(1)
        .and_then(|rest| rest.split_once("D69 drift"))
        .is_some_and(|(before, _)| before.contains(newest.as_str()));
    (!named).then_some("the drift is not recorded beside the newest release")
}

/// Why `line`, the first line `cargo tree -i gpui` prints, is not gpui at the
/// admitted rev of the zed git source.
fn tree_fault(line: &str) -> Option<&'static str> {
    let source = format!(
        " (https://github.com/zed-industries/zed?rev={ZED_REV}#{})",
        ZED_REV.get(..8).unwrap_or_default()
    );
    if !line.starts_with("gpui v") {
        return Some("not the gpui package");
    }
    (!line.ends_with(&source)).then_some("not the zed git source at the admitted rev")
}

/// The first line `cargo tree --locked --offline` prints for `name`, inverted
/// from this member at depth 0, under the D78 deadline.
fn tree_head(name: &str) -> Result<String, String> {
    let mut invocation = Invocation::recorded()?;
    invocation.args = ["tree", "--locked", "--offline", "-p", PACKAGE, "-i", name]
        .into_iter()
        .chain(["--depth", "0"])
        .map(str::to_owned)
        .collect();
    let text = invocation.run_text()?;
    Ok(text.lines().next().unwrap_or_default().to_owned())
}

/// Why `lock` and `manifest` do not hold `name` as D113 admits it: one lock
/// entry, equal to `entry` (the crates.io release with its index checksum),
/// and no override of it in the workspace manifest.
fn entry_fault(lock: &str, manifest: &str, name: &str, entry: &str) -> Option<&'static str> {
    if lock.matches(&format!("name = \"{name}\"\n")).count() != 1 {
        return Some("not exactly one lock entry");
    }
    if !lock.contains(entry) {
        return Some("not the crates.io release D113 admits");
    }
    if manifest.contains(name) {
        return Some("the workspace manifest overrides it");
    }
    None
}

/// The source directory selected by cargo metadata for one locked package.
fn protocol_source(metadata: &Value, name: &str) -> Result<PathBuf, String> {
    let packages = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata has no packages")?;
    let package = packages
        .iter()
        .find(|package| package["name"] == name)
        .ok_or_else(|| format!("{name}: absent from cargo metadata"))?;
    if package["version"] != "0.3.12"
        || package["source"] != "registry+https://github.com/rust-lang/crates.io-index"
    {
        return Err(format!(
            "{name}: metadata is not the admitted crates.io release"
        ));
    }
    let manifest = package["manifest_path"]
        .as_str()
        .ok_or_else(|| format!("{name}: no manifest path"))?;
    let source = Path::new(manifest)
        .parent()
        .ok_or_else(|| format!("{name}: manifest has no source directory"))?;
    if !source.is_dir() {
        return Err(format!(
            "{name}: source directory missing: {}",
            source.display()
        ));
    }
    Ok(source.to_path_buf())
}

/// Read every XML file under a package source with depth, entry and file caps.
fn protocol_xml(source: &Path) -> Result<Vec<(String, String)>, String> {
    let mut pending = vec![(source.to_path_buf(), 0_usize)];
    let mut files = Vec::new();
    let mut entries = 0_usize;
    while let Some((dir, depth)) = pending.pop() {
        let children =
            std::fs::read_dir(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
        for child in children {
            if entries >= MAX_XML_ENTRIES {
                return Err(format!(
                    "{}: XML walk entry limit reached",
                    source.display()
                ));
            }
            entries = entries.saturating_add(1);
            let child = child.map_err(|error| format!("{}: {error}", dir.display()))?;
            let kind = child
                .file_type()
                .map_err(|error| format!("{}: {error}", child.path().display()))?;
            let path = child.path();
            if kind.is_symlink() {
                return Err(format!("{}: symlink in XML source", path.display()));
            }
            if kind.is_dir() && depth >= MAX_XML_DEPTH {
                return Err(format!("{}: XML walk depth limit reached", path.display()));
            }
            if kind.is_dir() {
                pending.push((path, depth.saturating_add(1)));
                continue;
            }
            if !kind.is_file() || path.extension().is_none_or(|ext| ext != "xml") {
                continue;
            }
            record_xml(source, &path, &mut files)?;
        }
    }
    Ok(files)
}

/// Add one XML file, refusing to read beyond the explicit file cap.
fn record_xml(source: &Path, path: &Path, files: &mut Vec<(String, String)>) -> Result<(), String> {
    if files.len() >= MAX_XML_FILES {
        return Err(format!("{}: XML file limit reached", path.display()));
    }
    let relative = path
        .strip_prefix(source)
        .map_err(|error| error.to_string())?;
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let path = relative
        .to_str()
        .ok_or_else(|| format!("{}: non-UTF-8 XML path", relative.display()))?;
    files.push((path.replace('\\', "/"), text));
    Ok(())
}

/// Pure comparison of the recorded XML paths and the LGPL-marked source files.
fn xml_faults(recorded: &[&str], files: &[(String, String)]) -> Vec<String> {
    if files.is_empty() || files.len() > MAX_XML_FILES || recorded.len() > MAX_XML_FILES {
        return vec!["XML file count is zero or exceeds the limit".to_owned()];
    }
    let listed: BTreeSet<&str> = recorded.iter().copied().collect();
    let marked: BTreeSet<&str> = files
        .iter()
        .filter(|(_, text)| {
            let lower = text.to_ascii_lowercase();
            lower.contains("lgpl") || lower.contains("lesser general")
        })
        .map(|(path, _)| path.as_str())
        .collect();
    let mut faults: Vec<String> = marked
        .difference(&listed)
        .map(|path| format!("unrecorded LGPL XML: {path}"))
        .collect();
    faults.extend(
        listed
            .difference(&marked)
            .map(|path| format!("recorded LGPL XML missing: {path}")),
    );
    if listed.len() != recorded.len() {
        faults.push("duplicate recorded LGPL XML path".to_owned());
    }
    faults
}

/// Every package must have one table row naming each admitted XML path.
fn xml_doc_faults(doc: &str, name: &str, recorded: &[&str]) -> Vec<String> {
    let prefix = format!("| {name} |");
    let rows: Vec<&str> = doc
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .collect();
    let row = match rows.as_slice() {
        [row] => *row,
        _ => {
            return vec![format!(
                "{name}: expected one admission row, found {}",
                rows.len()
            )];
        }
    };
    recorded
        .iter()
        .filter(|path| !row.contains(&format!("`{path}`")))
        .map(|path| format!("{name}: admission row omits {path}"))
        .collect()
}

// --- Positive -------------------------------------------------------------

/// Positive: a written-out member with the workspace lints, unpublished.
#[test]
fn the_member_is_written_out_with_workspace_lints() {
    assert!(read("Cargo.toml").contains("    \"crates/aegis-forum-shell-gpui\",\n"));
    assert!(read("Cargo.lock").contains("name = \"aegis-forum-shell-gpui\""));
    let manifest = read("crates/aegis-forum-shell-gpui/Cargo.toml");
    assert!(manifest.contains("[lints]\nworkspace = true"));
    assert!(manifest.contains("publish = false"));
    assert!(manifest.contains("aegis-forum-shell = { path = \"../aegis-forum-shell\" }"));
}

/// Positive: each zed crate is declared once, at the admitted rev, used by
/// reference, and locked from that rev.
#[test]
fn the_zed_crates_are_pinned_to_one_rev_and_locked() {
    let manifest = read("Cargo.toml");
    let member = read("crates/aegis-forum-shell-gpui/Cargo.toml");
    let lock = read("Cargo.lock");
    for name in ZED_CRATES {
        let lines = declarations(&manifest, name);
        assert_eq!(lines.len(), 1, "{name}: {lines:?}");
        assert_eq!(lines.first().and_then(|line| pin_fault(line, name)), None);
        assert!(
            member.contains(&format!("{name}.workspace = true")),
            "{name}"
        );
        assert_eq!(locked_sources(&lock, name), vec![pinned_source()], "{name}");
    }
}

/// Positive: `cargo tree --locked` shows gpui's git source at the admitted
/// rev, and `accesskit_unix` at the version the rev resolves.
#[test]
fn cargo_tree_shows_the_pinned_rev() -> Fallible {
    let gpui = tree_head("gpui")?;
    assert_eq!(tree_fault(&gpui), None, "{gpui}");
    let accesskit_unix = tree_head("accesskit_unix")?;
    assert_eq!(
        accesskit_unix,
        format!("accesskit_unix v{ACCESSKIT_UNIX_LOCKED}")
    );
    Ok(())
}

/// Positive (D69): the `accesskit_unix` the rev resolves is recorded beside the
/// newest release.
#[test]
fn the_accesskit_unix_drift_is_recorded() {
    let (lock, doc) = (read("Cargo.lock"), read(ADMISSION_DOC));
    assert_eq!(
        drift_fault(&lock, &doc, ACCESSKIT_UNIX_LOCKED, ACCESSKIT_UNIX_NEWEST),
        None
    );
}

/// Positive: every licence in this member's closure is recorded.
#[test]
fn every_licence_in_the_closure_is_recorded() -> Fallible {
    let metadata = metadata()?;
    let names = closure(&metadata, PACKAGE)?;
    assert!(names.contains("gpui") && names.contains("accesskit_unix"));
    let missing = unrecorded(&licences(&metadata, &names));
    assert!(missing.is_empty(), "{missing:#?}");
    Ok(())
}

/// Positive (D113): each admitted MPL-2.0 package is locked unmodified from
/// crates.io at its recorded release.
#[test]
fn the_mpl_packages_are_locked_unmodified_from_crates_io() {
    let (lock, manifest) = (read("Cargo.lock"), read("Cargo.toml"));
    for (name, entry) in MPL_ENTRIES {
        assert_eq!(entry_fault(&lock, &manifest, name, entry), None, "{name}");
    }
}

/// Positive (D113): all LGPL-marked protocol XML is recorded under its package.
#[test]
fn every_lgpl_protocol_xml_is_admitted() -> Fallible {
    let metadata = metadata()?;
    let closure = closure(&metadata, PACKAGE)?;
    let (lock, manifest, doc) = (read("Cargo.lock"), read("Cargo.toml"), read(ADMISSION_DOC));
    for (name, recorded, entry) in LGPL_XML {
        assert!(
            closure.contains(name),
            "{name}: not in this member's closure"
        );
        assert_eq!(entry_fault(&lock, &manifest, name, entry), None, "{name}");
        let source = protocol_source(&metadata, name)?;
        let files = protocol_xml(&source)?;
        assert!(
            !files.is_empty(),
            "{name}: source directory contains zero XML files"
        );
        let faults = xml_faults(recorded, &files);
        assert!(faults.is_empty(), "{name}: {}", faults.join("; "));
        let doc_faults = xml_doc_faults(&doc, name, recorded);
        assert!(doc_faults.is_empty(), "{}", doc_faults.join("; "));
    }
    Ok(())
}

/// Positive: the member's sources hold no `unsafe` token.
#[test]
fn the_sources_hold_no_unsafe_token() -> Fallible {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut read = 0_usize;
    for dir in [src.clone(), src.join("bin")] {
        for entry in std::fs::read_dir(dir)?.take(64) {
            let path = entry?.path();
            if path.is_dir() {
                continue;
            }
            let text = std::fs::read_to_string(&path)?;
            assert!(!text.contains("unsafe"), "{}", path.display());
            read += 1;
        }
    }
    assert!(read >= 4, "the sweep read {read} source files");
    Ok(())
}

// --- Negative -------------------------------------------------------------

/// Negative: a branch, a tag, another rev or another source is refused.
#[test]
fn a_branch_a_tag_or_another_rev_is_refused() {
    let base = "gpui = { git = \"https://github.com/zed-industries/zed\"";
    assert_eq!(
        pin_fault(&format!("{base}, branch = \"main\" }}"), "gpui"),
        Some("a branch or a tag in place of a rev")
    );
    assert_eq!(
        pin_fault(&format!("{base}, tag = \"v0.200.0\" }}"), "gpui"),
        Some("a branch or a tag in place of a rev")
    );
    assert_eq!(
        pin_fault(&format!("{base}, rev = \"{}\" }}", "0".repeat(40)), "gpui"),
        Some("not the admitted rev")
    );
    assert_eq!(
        pin_fault(&format!("{base} }}"), "gpui"),
        Some("not the admitted rev")
    );
    assert_eq!(
        pin_fault("gpui = { version = \"0.2.2\" }", "gpui"),
        Some("not the zed git source")
    );
}

/// Negative: a gpui `cargo tree` reports from a branch, another source or
/// under another name is refused.
#[test]
fn a_tree_line_off_the_pin_is_refused() {
    let short = ZED_REV.get(..8).unwrap_or_default();
    let base = "gpui v0.2.2 (https://github.com/zed-industries/zed";
    assert_eq!(
        tree_fault(&format!("{base}?branch=main#{short})")),
        Some("not the zed git source at the admitted rev")
    );
    assert_eq!(
        tree_fault("gpui v0.2.2"),
        Some("not the zed git source at the admitted rev")
    );
    assert_eq!(
        tree_fault(&format!("gpui_linux v0.1.0 {base}?rev={ZED_REV}#{short})")),
        Some("not the gpui package")
    );
}

/// Negative (D69): a lock moved to another `accesskit_unix`, a second entry, or
/// an admission that drops the newest release or the drift is refused.
#[test]
fn an_unrecorded_drift_is_refused() {
    let (lock, doc) = (read("Cargo.lock"), read(ADMISSION_DOC));
    let (locked, newest) = (ACCESSKIT_UNIX_LOCKED, ACCESSKIT_UNIX_NEWEST);
    let entry = format!("name = \"accesskit_unix\"\nversion = \"{locked}\"\n");
    let moved = format!("name = \"accesskit_unix\"\nversion = \"{newest}\"\n");
    for planted in [moved.clone(), format!("{entry}{moved}"), String::new()] {
        assert_eq!(
            drift_fault(&planted, &doc, locked, newest),
            Some("not the one accesskit_unix the pin resolves")
        );
    }
    let unnamed = doc.replace(&format!("release, {newest}"), "release");
    let undeclared = doc.replace("D69 drift", "drift");
    for planted in [unnamed, undeclared] {
        assert_eq!(
            drift_fault(&lock, &planted, locked, newest),
            Some("the drift is not recorded beside the newest release")
        );
    }
}

/// Negative: a package whose licence is not recorded, or that has none, is
/// named.
#[test]
fn an_unrecorded_licence_is_named() -> Fallible {
    let mut doc = synthetic(PACKAGE, &["permissive"]);
    plant(&mut doc, PACKAGE, "copyleft", None)?;
    plant(&mut doc, PACKAGE, "silent", None)?;
    if let Some(packages) = doc.get_mut("packages").and_then(Value::as_array_mut) {
        for package in packages.iter_mut() {
            let licence = match package.get("name").and_then(Value::as_str) {
                Some("permissive") => "MIT",
                Some("copyleft") => "GPL-3.0-only",
                _ => continue,
            };
            set(package, "license", Value::from(licence));
        }
    }
    let names = closure(&doc, PACKAGE)?;
    let missing = unrecorded(&licences(&doc, &names));
    assert_eq!(
        missing,
        vec![
            "\"\": {\"aegis-forum-shell-gpui\", \"silent\"}".to_owned(),
            "\"GPL-3.0-only\": {\"copyleft\"}".to_owned(),
        ]
    );
    Ok(())
}

/// Negative (D113): MPL-2.0 on a third package is named, and a git-sourced,
/// doubled or overridden admitted package is refused.
#[test]
fn a_third_mpl_package_or_a_changed_entry_is_refused() -> Fallible {
    let mut doc = synthetic(PACKAGE, &["option-ext", "dwrote", "other-mpl"]);
    if let Some(packages) = doc.get_mut("packages").and_then(Value::as_array_mut) {
        for package in packages.iter_mut() {
            set(package, "license", Value::from("MPL-2.0"));
        }
    }
    let names = closure(&doc, PACKAGE)?;
    assert_eq!(
        unrecorded(&licences(&doc, &names)),
        vec!["\"MPL-2.0\": {\"aegis-forum-shell-gpui\", \"other-mpl\"}".to_owned()]
    );
    for (name, entry) in MPL_ENTRIES {
        let git = entry.replace(
            "registry+https://github.com/rust-lang/crates.io-index",
            "git+https://github.com/example/fork#0",
        );
        assert_eq!(
            entry_fault(&git, "", name, entry),
            Some("not the crates.io release D113 admits"),
            "{name}"
        );
        assert_eq!(
            entry_fault(&format!("{entry}\n{entry}"), "", name, entry),
            Some("not exactly one lock entry"),
            "{name}"
        );
        let patch = format!("[patch.crates-io]\n{name} = {{ path = \"x\" }}\n");
        assert_eq!(
            entry_fault(entry, &patch, name, entry),
            Some("the workspace manifest overrides it"),
            "{name}"
        );
    }
    Ok(())
}

/// Negative: an unrecorded marked file and a recorded missing file are named.
#[test]
fn planted_lgpl_protocol_drift_is_named() {
    let files = vec![
        (
            "one.xml".to_owned(),
            "SPDX-License-Identifier: LGPL-2.1-or-later".to_owned(),
        ),
        (
            "extra.xml".to_owned(),
            "GNU Lesser General Public License".to_owned(),
        ),
    ];
    assert_eq!(
        xml_faults(&["one.xml", "missing.xml"], &files),
        [
            "unrecorded LGPL XML: extra.xml",
            "recorded LGPL XML missing: missing.xml",
        ]
    );
}

/// Boundary: case-folded markers count; unmarked XML does not; zero XML fails.
#[test]
fn unmarked_and_empty_protocol_sources_are_told_apart() {
    let files = vec![
        ("marked.xml".to_owned(), "SpDx: lGpL-2.1".to_owned()),
        ("plain.xml".to_owned(), "MIT".to_owned()),
    ];
    assert_eq!(xml_faults(&["marked.xml"], &files), [] as [String; 0]);
    assert_eq!(
        xml_faults(&["marked.xml"], &[]),
        ["XML file count is zero or exceeds the limit"]
    );
}

/// Negative: a changed lock checksum and a missing table path are refused.
#[test]
fn changed_protocol_release_or_unlisted_xml_is_refused() {
    for (name, paths, entry) in LGPL_XML {
        let changed = entry.replace("checksum = ", "checksum = \"wrong\" # ");
        assert_eq!(
            entry_fault(&changed, "", name, entry),
            Some("not the crates.io release D113 admits"),
            "{name}"
        );
        assert_eq!(
            xml_doc_faults(&format!("| {name} | other |\n"), name, paths).len(),
            paths.len(),
            "{name}"
        );
    }
}

// --- Boundary -------------------------------------------------------------

/// Boundary (D113): the next patch release, or the admitted release with the
/// checksum's last character changed, is not the admitted entry; no entry at
/// all is refused.
#[test]
fn a_near_entry_is_told_apart() {
    let cases = [
        (
            "option-ext",
            OPTION_EXT_ENTRY,
            "0.2.0",
            "0.2.1",
            "6e7d\"",
            "6e7e\"",
        ),
        (
            "dwrote",
            DWROTE_ENTRY,
            "0.11.5",
            "0.11.6",
            "4d02\"",
            "4d03\"",
        ),
    ];
    for (name, entry, version, next, tail, near_tail) in cases {
        let next = entry.replace(version, next);
        let near = entry.replace(tail, near_tail);
        assert_ne!(near, entry, "{name}");
        for planted in [next.as_str(), near.as_str()] {
            assert_eq!(
                entry_fault(planted, "", name, entry),
                Some("not the crates.io release D113 admits"),
                "{name}"
            );
        }
        assert_eq!(
            entry_fault("", "", name, entry),
            Some("not exactly one lock entry"),
            "{name}"
        );
    }
}

/// Boundary (D69): the record wrapped across lines still counts; a lock one
/// patch release off, or a newest release one patch on, is refused; a tree
/// line one character short of the rev is refused.
#[test]
fn a_near_drift_record_is_told_apart() {
    let (lock, doc) = (read("Cargo.lock"), read(ADMISSION_DOC));
    let (locked, newest) = (ACCESSKIT_UNIX_LOCKED, ACCESSKIT_UNIX_NEWEST);
    let rewrapped = doc.replace(
        &format!("release, {newest}"),
        &format!("release,\n{newest}"),
    );
    assert_eq!(drift_fault(&lock, &rewrapped, locked, newest), None);
    let near_lock = lock.replace(
        &format!("name = \"accesskit_unix\"\nversion = \"{locked}\""),
        "name = \"accesskit_unix\"\nversion = \"0.22.2\"",
    );
    assert_ne!(near_lock, lock);
    assert_eq!(
        drift_fault(&near_lock, &doc, locked, newest),
        Some("not the one accesskit_unix the pin resolves")
    );
    assert_eq!(
        drift_fault(&lock, &doc, locked, "0.24.1"),
        Some("the drift is not recorded beside the newest release")
    );
    let short = ZED_REV.get(..7).unwrap_or_default();
    let line = format!("gpui v0.2.2 (https://github.com/zed-industries/zed?rev={ZED_REV}#{short})");
    assert_eq!(
        tree_fault(&line),
        Some("not the zed git source at the admitted rev")
    );
}

/// Boundary: a second declaration of a zed crate is caught, a rev that
/// differs from the admitted one in its last character is refused, and a lock
/// entry at that near rev is told apart from the pinned one.
#[test]
fn a_second_declaration_and_a_near_rev_are_caught() {
    let entry = format!(
        "name = \"gpui\"\nversion = \"0.2.2\"\n{}\n",
        pinned_source()
    );
    assert_eq!(locked_sources(&entry, "gpui"), vec![pinned_source()]);
    let near_entry = entry.replacen(&format!("#{ZED_REV}"), "#0", 1);
    assert_ne!(locked_sources(&near_entry, "gpui"), vec![pinned_source()]);
    assert_eq!(locked_sources(&entry, "gpu"), [] as [&str; 0]);
    let line = format!(
        "gpui = {{ git = \"https://github.com/zed-industries/zed\", rev = \"{ZED_REV}\" }}"
    );
    assert_eq!(declarations(&format!("{line}\n{line}\n"), "gpui").len(), 2);
    let near = format!("{}0", &ZED_REV[..39]);
    assert_ne!(near, ZED_REV);
    assert_eq!(
        pin_fault(&line.replace(ZED_REV, &near), "gpui"),
        Some("not the admitted rev")
    );
}
