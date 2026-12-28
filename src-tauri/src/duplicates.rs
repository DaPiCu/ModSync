//! Doppelte Mods im mods-Ordner finden (gleiche Mod-ID, mehrere Dateien) und die älteren
//! in eine Sicherung verschieben – nie endgültig löschen.

use crate::scan;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DupFile {
    pub file_name: String,
    pub version: Option<String>,
    pub size: u64,
    pub modified: u64,
    pub disabled: bool,
    /// Vorschlag: diese Datei behalten
    pub keep: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DupGroup {
    pub mod_id: String,
    pub name: String,
    pub files: Vec<DupFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupResult {
    pub moved: Vec<String>,
    pub failed: Vec<String>,
    pub backup_dir: String,
}

/// Vergleicht Versionen „natürlich“: Zahlenblöcke numerisch, Vorabversionen (beta, alpha, rc …) niedriger.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn parts(v: &str) -> Vec<String> {
        // Minecraft-Anhang (+mc26.3, +26.3) ignorieren, er ist bei Duplikaten meist gleich
        let core = v.split('+').next().unwrap_or(v);
        let mut out = Vec::new();
        let mut cur = String::new();
        let mut digit = None;
        for c in core.chars() {
            if !c.is_ascii_alphanumeric() {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                digit = None;
                continue;
            }
            let d = c.is_ascii_digit();
            if digit.is_some_and(|x| x != d) && !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            digit = Some(d);
            cur.push(c.to_ascii_lowercase());
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    }
    let pre = |s: &str| matches!(s, "alpha" | "a" | "beta" | "b" | "pre" | "rc" | "snapshot" | "dev");
    let (pa, pb) = (parts(a), parts(b));
    for i in 0..pa.len().max(pb.len()) {
        match (pa.get(i), pb.get(i)) {
            (Some(x), Some(y)) => {
                let o = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(n), Ok(m)) => n.cmp(&m),
                    (Ok(_), Err(_)) => Ordering::Greater,
                    (Err(_), Ok(_)) => Ordering::Less,
                    _ => {
                        let rank = |s: &str| match s {
                            "alpha" | "a" => 0,
                            "beta" | "b" => 1,
                            "pre" | "rc" => 2,
                            _ => 3,
                        };
                        rank(x).cmp(&rank(y)).then_with(|| x.cmp(y))
                    }
                };
                if o != Ordering::Equal {
                    return o;
                }
            }
            // 1.2 > 1.2-beta, aber 1.2.1 > 1.2
            (Some(x), None) => return if pre(x) { Ordering::Less } else { Ordering::Greater },
            (None, Some(y)) => return if pre(y) { Ordering::Greater } else { Ordering::Less },
            (None, None) => break,
        }
    }
    Ordering::Equal
}

fn is_mod_file(name: &str) -> bool {
    let l = name.to_lowercase();
    l.ends_with(".jar") || l.ends_with(".jar.disabled")
}

/// Findet Gruppen mit gleicher Mod-ID. `prefer` = gerade installierte Dateien (werden behalten).
pub fn find(dir: &Path, prefer: &[String]) -> Result<Vec<DupGroup>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("Ordner kann nicht gelesen werden: {e}"))?;
    let mut all: Vec<(String, String, DupFile)> = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Ok(ft) = e.file_type() else { continue };
        if !ft.is_file() || !is_mod_file(&name) {
            continue;
        }
        let Ok(data) = std::fs::read(e.path()) else { continue };
        let Some(meta) = scan::read_meta(&data) else { continue };
        let modified = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        all.push((
            meta.mod_id.clone(),
            meta.name.clone().unwrap_or_else(|| meta.mod_id.clone()),
            DupFile {
                disabled: name.to_lowercase().ends_with(".disabled"),
                file_name: name,
                version: meta.version.clone(),
                size: data.len() as u64,
                modified,
                keep: false,
            },
        ));
    }
    let mut groups: Vec<DupGroup> = Vec::new();
    for (id, name, f) in all {
        match groups.iter_mut().find(|g| g.mod_id == id) {
            Some(g) => g.files.push(f),
            None => groups.push(DupGroup { mod_id: id, name, files: vec![f] }),
        }
    }
    groups.retain(|g| g.files.len() > 1);
    for g in &mut groups {
        // Reihenfolge: gerade installiert > aktiv > höhere Version > neuer
        g.files.sort_by(|a, b| {
            let pa = prefer.contains(&a.file_name);
            let pb = prefer.contains(&b.file_name);
            pb.cmp(&pa)
                .then_with(|| a.disabled.cmp(&b.disabled))
                .then_with(|| {
                    compare_versions(b.version.as_deref().unwrap_or(""), a.version.as_deref().unwrap_or(""))
                })
                .then_with(|| b.modified.cmp(&a.modified))
        });
        g.files[0].keep = true;
    }
    groups.sort_by_key(|g| g.name.to_lowercase());
    Ok(groups)
}

/// Verschiebt die angegebenen Dateien nach `<Instanz>/.modsync-backup/<Zeit>/mods/`.
pub fn move_away(dir: &Path, files: &[String]) -> Result<CleanupResult, String> {
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let base = dir.parent().unwrap_or(dir).join(".modsync-backup").join(ts.to_string()).join("mods");
    let mut result = CleanupResult { moved: vec![], failed: vec![], backup_dir: base.to_string_lossy().to_string() };
    for f in files {
        let bad = f.is_empty() || f.contains(['/', '\\', ':']) || f.starts_with('.') || !is_mod_file(f);
        let src: PathBuf = dir.join(f);
        if bad || !src.is_file() {
            result.failed.push(format!("{f}: nicht gefunden oder ungültig"));
            continue;
        }
        if let Err(e) = std::fs::create_dir_all(&base) {
            result.failed.push(format!("{f}: Sicherungsordner ({e})"));
            continue;
        }
        let dst = base.join(f);
        let moved = std::fs::rename(&src, &dst).or_else(|_| {
            // anderes Laufwerk: kopieren und dann entfernen
            std::fs::copy(&src, &dst).and_then(|_| std::fs::remove_file(&src))
        });
        match moved {
            Ok(()) => result.moved.push(f.clone()),
            Err(e) => result.failed.push(format!("{f}: {e}")),
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn jar(dir: &Path, file: &str, id: &str, version: &str) {
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            z.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
            write!(z, r#"{{"schemaVersion":1,"id":"{id}","name":"{id}","version":"{version}"}}"#).unwrap();
            z.finish().unwrap();
        }
        std::fs::write(dir.join(file), buf.into_inner()).unwrap();
    }

    #[test]
    fn version_order() {
        use Ordering::*;
        assert_eq!(compare_versions("0.9.4-beta.2+mc26.3", "0.9.3-beta.4+mc26.3"), Greater);
        assert_eq!(compare_versions("4.06", "4.05"), Greater);
        assert_eq!(compare_versions("2.0.10", "2.0.9"), Greater);
        assert_eq!(compare_versions("26.3-v2.21.3", "26.3-v2.21.0"), Greater);
        assert_eq!(compare_versions("1.2.0", "1.2.0-beta.1"), Greater);
        assert_eq!(compare_versions("1.2.0-rc.1", "1.2.0-beta.3"), Greater);
        assert_eq!(compare_versions("1.2.1", "1.2"), Greater);
        assert_eq!(compare_versions("1.0", "1.0"), Equal);
    }

    #[test]
    fn finds_and_moves_duplicates() {
        let d = tempfile::tempdir().unwrap();
        let mods = d.path().join("minecraft/mods");
        std::fs::create_dir_all(&mods).unwrap();
        jar(&mods, "sodium-old.jar", "sodium", "0.9.3-beta.4+mc26.3");
        jar(&mods, "sodium-new.jar", "sodium", "0.9.4-beta.2+mc26.3");
        jar(&mods, "ncr-old.jar.disabled", "nochatreports", "26.3-v2.21.0");
        jar(&mods, "ncr-new.jar", "nochatreports", "26.3-v2.21.3");
        jar(&mods, "lithium.jar", "lithium", "0.26.4");
        std::fs::write(mods.join("notes.txt"), "x").unwrap();

        let g = find(&mods, &[]).unwrap();
        assert_eq!(g.len(), 2);
        let s = g.iter().find(|x| x.mod_id == "sodium").unwrap();
        assert_eq!(s.files[0].file_name, "sodium-new.jar");
        assert!(s.files[0].keep && !s.files[1].keep);

        // Gerade installierte Datei wird bevorzugt, auch wenn die Versionsnummer kleiner ist
        let g = find(&mods, &["sodium-old.jar".into()]).unwrap();
        assert_eq!(g.iter().find(|x| x.mod_id == "sodium").unwrap().files[0].file_name, "sodium-old.jar");

        let r = move_away(&mods, &["sodium-old.jar".into(), "ncr-old.jar.disabled".into(), "../x.jar".into()]).unwrap();
        assert_eq!(r.moved.len(), 2);
        assert_eq!(r.failed.len(), 1);
        assert!(!mods.join("sodium-old.jar").exists());
        assert!(PathBuf::from(&r.backup_dir).join("sodium-old.jar").exists());
        assert!(r.backup_dir.contains(".modsync-backup"));
        assert!(find(&mods, &[]).unwrap().is_empty());
    }
}
