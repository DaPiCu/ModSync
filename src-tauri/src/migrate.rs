//! „Weitere Dateien übernehmen“: Configs, Einstellungen (options.txt), Server-Liste, Screenshots,
//! Welten, Ressourcen-/Shaderpakete usw. von der alten in die neue Instanz kopieren.

use crate::models::Progress;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct Known {
    id: &'static str,
    label: &'static str,
    description: &'static str,
    paths: &'static [&'static str],
    default: bool,
    warning: Option<&'static str>,
}

const KNOWN: &[Known] = &[
    Known {
        id: "options",
        label: "Minecraft-Einstellungen & Tastenbelegung",
        description: "options.txt – Grafik, Sound, Steuerung, Hotkeys, Sprache (inkl. OptiFine-/Shader-Optionen)",
        paths: &["options.txt", "optionsof.txt", "optionsshaders.txt"],
        default: true,
        warning: None,
    },
    Known {
        id: "config",
        label: "Mod-Einstellungen (Configs)",
        description: "Ordner config/ – Einstellungen aller Mods (auch StandardSettings, Mod Menu usw.)",
        paths: &["config", "defaultconfigs"],
        default: true,
        warning: Some("Configs von Mods, die sich stark verändert haben, können veraltet sein – die Mods setzen dann meist selbst Standardwerte."),
    },
    Known {
        id: "servers",
        label: "Server-Liste",
        description: "servers.dat – deine gespeicherten Multiplayer-Server",
        paths: &["servers.dat", "servers.dat_old"],
        default: true,
        warning: None,
    },
    Known {
        id: "resourcepacks",
        label: "Ressourcenpakete",
        description: "Ordner resourcepacks/",
        paths: &["resourcepacks"],
        default: true,
        warning: None,
    },
    Known {
        id: "shaderpacks",
        label: "Shaderpakete",
        description: "Ordner shaderpacks/ (Iris/OptiFine)",
        paths: &["shaderpacks"],
        default: true,
        warning: None,
    },
    Known {
        id: "screenshots",
        label: "Screenshots",
        description: "Ordner screenshots/",
        paths: &["screenshots"],
        default: false,
        warning: None,
    },
    Known {
        id: "saves",
        label: "Einzelspieler-Welten",
        description: "Ordner saves/ – die Originale bleiben in der alten Instanz erhalten",
        paths: &["saves"],
        default: false,
        warning: Some("Eine Welt, die einmal in einer neueren Version geöffnet wurde, lässt sich nicht mehr in der alten öffnen. Die Kopie ist davon betroffen, das Original nicht."),
    },
    Known {
        id: "schematics",
        label: "Schematics",
        description: "Ordner schematics/ (Litematica) und syncmatics/",
        paths: &["schematics", "syncmatics"],
        default: true,
        warning: None,
    },
    Known {
        id: "maps",
        label: "Karten-Daten",
        description: "Xaero's Minimap/Weltkarte, JourneyMap, VoxelMap",
        paths: &["xaero", "XaeroWaypoints", "XaeroWorldMap", "journeymap", "voxelmap"],
        default: true,
        warning: None,
    },
];

/// Ordner/Dateien, die nie als „sonstige“ angeboten werden (Laufzeitdaten, Logs, Launcher-Dateien).
const IGNORED: &[&str] = &[
    "mods", "logs", "crash-reports", "debug", "libraries", "versions", "assets", "natives", "bin",
    ".fabric", ".quilt", ".cache", ".mixin.out", "downloads", "usercache.json", "usernamecache.json",
    "launcher_profiles.json", "launcher_accounts.json", "launcher_log.txt", "command_history.txt",
    ".modsync-backup", "realms_persistence.json", "patchouli_data.json", "hs_err_pid", "icon.png",
    "instance.cfg", "mmc-pack.json", ".DS_Store", "Thumbs.db", "desktop.ini",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraItem {
    pub id: String,
    pub label: String,
    pub description: String,
    pub paths: Vec<String>,
    pub files: u64,
    pub bytes: u64,
    /// Dateien, die es im Ziel schon gibt
    pub conflicts: u64,
    pub default_selected: bool,
    pub warning: Option<String>,
    pub other: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtrasScan {
    pub source_root: String,
    pub target_root: String,
    pub items: Vec<ExtraItem>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ConflictMode {
    /// Vorhandene Dateien im Ziel behalten
    Skip,
    /// Vorhandene Dateien ersetzen (vorher Sicherung)
    Overwrite,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyResult {
    pub copied: u64,
    pub overwritten: u64,
    pub skipped: u64,
    pub failed: Vec<String>,
    pub bytes: u64,
    pub backup_dir: Option<String>,
    pub cancelled: bool,
}

/// Instanzordner = Ordner, in dem der mods-Ordner liegt.
pub fn instance_root(mods_dir: &Path) -> Result<PathBuf, String> {
    let name = mods_dir
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if name != "mods" {
        return Err(format!(
            "„{}“ ist kein mods-Ordner. Weitere Dateien lassen sich nur übernehmen, wenn Quelle und Ziel jeweils der mods-Ordner einer Instanz sind.",
            mods_dir.display()
        ));
    }
    mods_dir
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "Instanzordner nicht gefunden.".to_string())
}

fn safe_top_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(|c| (c as u32) < 0x20)
}

/// Zählt Dateien und Bytes; ermittelt Konflikte im Ziel. Folgt keinen Symlinks.
fn measure(src: &Path, dst: &Path, files: &mut u64, bytes: &mut u64, conflicts: &mut u64) {
    let Ok(meta) = std::fs::symlink_metadata(src) else { return };
    if meta.file_type().is_symlink() {
        return;
    }
    if meta.is_file() {
        *files += 1;
        *bytes += meta.len();
        if dst.is_file() {
            *conflicts += 1;
        }
    } else if meta.is_dir() {
        let Ok(entries) = std::fs::read_dir(src) else { return };
        for e in entries.flatten() {
            measure(&e.path(), &dst.join(e.file_name()), files, bytes, conflicts);
        }
    }
}

pub fn scan(source_mods: &Path, target_mods: &Path) -> Result<ExtrasScan, String> {
    let src = instance_root(source_mods)?;
    let dst = instance_root(target_mods)?;
    let same = match (src.canonicalize(), dst.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => src == dst,
    };
    if same {
        return Err("Quell- und Ziel-Instanz sind derselbe Ordner – es gibt nichts zu übernehmen.".into());
    }
    let mut notes = Vec::new();
    let looks_like_instance = ["options.txt", "config", "saves", "logs"]
        .iter()
        .any(|p| src.join(p).exists());
    if !looks_like_instance {
        notes.push(format!(
            "In {} wurden keine typischen Minecraft-Dateien gefunden – ist das die richtige Instanz?",
            src.display()
        ));
    }

    let mut items = Vec::new();
    let mut known_names: Vec<String> = Vec::new();
    for k in KNOWN {
        let (mut files, mut bytes, mut conflicts) = (0, 0, 0);
        let mut present = Vec::new();
        for p in k.paths {
            known_names.push(p.to_lowercase());
            if src.join(p).exists() {
                present.push(p.to_string());
                measure(&src.join(p), &dst.join(p), &mut files, &mut bytes, &mut conflicts);
            }
        }
        if present.is_empty() || files == 0 {
            continue;
        }
        items.push(ExtraItem {
            id: k.id.into(),
            label: k.label.into(),
            description: k.description.into(),
            paths: present,
            files,
            bytes,
            conflicts,
            default_selected: k.default,
            warning: k.warning.map(String::from),
            other: false,
        });
    }

    // Sonstige Einträge im Instanzordner (z. B. Daten einzelner Mods)
    if let Ok(entries) = std::fs::read_dir(&src) {
        let mut others: Vec<_> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                let lower = name.to_lowercase();
                if !safe_top_name(&name)
                    || known_names.contains(&lower)
                    || IGNORED.iter().any(|i| lower == i.to_lowercase() || lower.starts_with("hs_err_pid"))
                    || lower.ends_with(".log")
                    || lower.ends_with(".tmp")
                {
                    return None;
                }
                let ft = e.file_type().ok()?;
                if ft.is_symlink() {
                    return None;
                }
                Some(name)
            })
            .collect();
        others.sort_by_key(|n| n.to_lowercase());
        for name in others {
            let (mut files, mut bytes, mut conflicts) = (0, 0, 0);
            measure(&src.join(&name), &dst.join(&name), &mut files, &mut bytes, &mut conflicts);
            if files == 0 {
                continue;
            }
            let is_dir = src.join(&name).is_dir();
            items.push(ExtraItem {
                id: format!("other:{name}"),
                label: name.clone(),
                description: if is_dir { "Weiterer Ordner (meist Daten einer Mod)".into() } else { "Weitere Datei".into() },
                paths: vec![name],
                files,
                bytes,
                conflicts,
                default_selected: false,
                warning: None,
                other: true,
            });
        }
    }

    Ok(ExtrasScan {
        source_root: src.to_string_lossy().to_string(),
        target_root: dst.to_string_lossy().to_string(),
        items,
        notes,
    })
}

/// Löst eine Auswahl-ID wieder in relative Pfade auf (nie Pfade vom Frontend übernehmen).
fn resolve_id(src: &Path, id: &str) -> Result<Vec<String>, String> {
    if let Some(name) = id.strip_prefix("other:") {
        if !safe_top_name(name) || !src.join(name).exists() {
            return Err(format!("Ungültige Auswahl: {id}"));
        }
        return Ok(vec![name.to_string()]);
    }
    let k = KNOWN
        .iter()
        .find(|k| k.id == id)
        .ok_or_else(|| format!("Unbekannte Auswahl: {id}"))?;
    Ok(k.paths
        .iter()
        .filter(|p| src.join(p).exists())
        .map(|p| p.to_string())
        .collect())
}

struct Copier<'a, P: Fn(Progress)> {
    src_root: PathBuf,
    dst_root: PathBuf,
    backup_root: PathBuf,
    mode: ConflictMode,
    result: CopyResult,
    done: u64,
    total: u64,
    progress: &'a P,
    cancel: &'a AtomicBool,
}

impl<P: Fn(Progress)> Copier<'_, P> {
    fn rel(&self, p: &Path) -> String {
        p.strip_prefix(&self.src_root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    }

    fn copy_path(&mut self, src: &Path, dst: &Path) {
        if self.cancel.load(Ordering::SeqCst) {
            self.result.cancelled = true;
            return;
        }
        let Ok(meta) = std::fs::symlink_metadata(src) else { return };
        if meta.file_type().is_symlink() {
            return;
        }
        if meta.is_dir() {
            if dst.is_file() {
                self.result.failed.push(format!("{}: Im Ziel ist hier eine Datei statt eines Ordners.", self.rel(src)));
                return;
            }
            if let Err(e) = std::fs::create_dir_all(dst) {
                self.result.failed.push(format!("{}: {e}", self.rel(src)));
                return;
            }
            let Ok(entries) = std::fs::read_dir(src) else { return };
            let mut entries: Vec<_> = entries.flatten().collect();
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                self.copy_path(&e.path(), &dst.join(e.file_name()));
                if self.result.cancelled {
                    return;
                }
            }
            return;
        }
        if !meta.is_file() {
            return;
        }
        self.done += 1;
        if self.done % 25 == 1 || self.done == self.total {
            (self.progress)(Progress {
                phase: "migrate".into(),
                done: self.done as usize,
                total: self.total as usize,
                label: self.rel(src),
            });
        }
        let exists = dst.exists();
        if exists {
            if dst.is_dir() {
                self.result.failed.push(format!("{}: Im Ziel ist hier ein Ordner statt einer Datei.", self.rel(src)));
                return;
            }
            if self.mode == ConflictMode::Skip {
                self.result.skipped += 1;
                return;
            }
            // Gleicher Inhalt → nichts zu tun
            if std::fs::metadata(dst).map(|m| m.len()).ok() == Some(meta.len())
                && std::fs::read(dst).ok() == std::fs::read(src).ok()
            {
                self.result.skipped += 1;
                return;
            }
            let rel = dst.strip_prefix(&self.dst_root).unwrap_or(dst).to_path_buf();
            let bak = self.backup_root.join(rel);
            if let Some(parent) = bak.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Err(e) = std::fs::copy(dst, &bak) {
                self.result.failed.push(format!("{}: Sicherung fehlgeschlagen ({e}) – nicht überschrieben.", self.rel(src)));
                return;
            }
            self.result.backup_dir = Some(self.backup_root.to_string_lossy().to_string());
        }
        if let Some(parent) = dst.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                self.result.failed.push(format!("{}: {e}", self.rel(src)));
                return;
            }
        }
        match std::fs::copy(src, dst) {
            Ok(n) => {
                self.result.bytes += n;
                if exists {
                    self.result.overwritten += 1;
                } else {
                    self.result.copied += 1;
                }
            }
            Err(e) => self.result.failed.push(format!("{}: {e}", self.rel(src))),
        }
    }
}

pub fn copy<P: Fn(Progress)>(
    source_mods: &Path,
    target_mods: &Path,
    ids: &[String],
    mode: ConflictMode,
    progress: P,
    cancel: &AtomicBool,
) -> Result<CopyResult, String> {
    let scan = scan(source_mods, target_mods)?;
    let src = PathBuf::from(&scan.source_root);
    let dst = PathBuf::from(&scan.target_root);
    let mut rels = Vec::new();
    for id in ids {
        for p in resolve_id(&src, id)? {
            if !rels.contains(&p) {
                rels.push(p);
            }
        }
    }
    if rels.is_empty() {
        return Err("Nichts ausgewählt.".into());
    }
    let mut total = 0;
    let (mut b, mut c) = (0, 0);
    for r in &rels {
        measure(&src.join(r), &dst.join(r), &mut total, &mut b, &mut c);
    }
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let mut copier = Copier {
        src_root: src.clone(),
        dst_root: dst.clone(),
        backup_root: dst.join(".modsync-backup").join(ts.to_string()),
        mode,
        result: CopyResult::default(),
        done: 0,
        total,
        progress: &progress,
        cancel,
    };
    std::fs::create_dir_all(&dst).map_err(|e| format!("Zielordner: {e}"))?;
    for r in &rels {
        copier.copy_path(&src.join(r), &dst.join(r));
        if copier.result.cancelled {
            break;
        }
    }
    Ok(copier.result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(p: &Path, c: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, c).unwrap();
    }

    fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let old = d.path().join("old/minecraft");
        let new = d.path().join("new/minecraft");
        write(&old.join("mods/a.jar"), "jar");
        write(&old.join("options.txt"), "version:3955\nkey_key.jump:key.keyboard.space\n");
        write(&old.join("config/sodium-options.json"), "{\"old\":true}");
        write(&old.join("config/sub/deep.toml"), "x=1");
        write(&old.join("servers.dat"), "srv");
        write(&old.join("screenshots/2026-01-01.png"), "png");
        write(&old.join("saves/Welt/level.dat"), "lvl");
        write(&old.join("logs/latest.log"), "log");
        write(&old.join("xaero/minimap.txt"), "map");
        write(&old.join("wynntils/data.json"), "{}");
        write(&old.join("crash.log"), "x");
        write(&new.join("mods/b.jar"), "jar");
        write(&new.join("config/sodium-options.json"), "{\"new\":true}");
        (d, old.join("mods"), new.join("mods"))
    }

    #[test]
    fn scans_categories() {
        let (_d, old, new) = setup();
        let s = scan(&old, &new).unwrap();
        let ids: Vec<&str> = s.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, ["options", "config", "servers", "screenshots", "saves", "maps", "other:wynntils"]);
        let cfg = s.items.iter().find(|i| i.id == "config").unwrap();
        assert_eq!(cfg.files, 2);
        assert_eq!(cfg.conflicts, 1);
        assert!(cfg.default_selected);
        assert!(!s.items.iter().find(|i| i.id == "saves").unwrap().default_selected);
        assert!(s.items.iter().all(|i| i.id != "other:logs" && i.id != "other:crash.log"));
    }

    #[test]
    fn copies_with_skip_and_overwrite_backup() {
        let (_d, old, new) = setup();
        let root_new = new.parent().unwrap().to_path_buf();
        let cancel = AtomicBool::new(false);
        let ids: Vec<String> = ["options", "config", "other:wynntils"].iter().map(|s| s.to_string()).collect();

        let r = copy(&old, &new, &ids, ConflictMode::Skip, |_| {}, &cancel).unwrap();
        assert_eq!(r.copied, 3);
        assert_eq!(r.skipped, 1);
        assert!(r.backup_dir.is_none());
        assert_eq!(std::fs::read_to_string(root_new.join("config/sodium-options.json")).unwrap(), "{\"new\":true}");
        assert!(root_new.join("options.txt").exists());
        assert!(root_new.join("config/sub/deep.toml").exists());
        assert!(root_new.join("wynntils/data.json").exists());
        assert!(!root_new.join("screenshots").exists());

        let r = copy(&old, &new, &ids, ConflictMode::Overwrite, |_| {}, &cancel).unwrap();
        assert_eq!(r.overwritten, 1);
        assert_eq!(r.skipped, 3, "identische Dateien werden übersprungen");
        assert_eq!(std::fs::read_to_string(root_new.join("config/sodium-options.json")).unwrap(), "{\"old\":true}");
        let bak = PathBuf::from(r.backup_dir.unwrap());
        assert_eq!(std::fs::read_to_string(bak.join("config/sodium-options.json")).unwrap(), "{\"new\":true}");
        // Sicherungsordner wird beim nächsten Scan nicht angeboten
        assert!(scan(&old, &new).unwrap().items.iter().all(|i| !i.label.contains("modsync")));
    }

    #[test]
    fn rejects_bad_input() {
        let (d, old, new) = setup();
        let cancel = AtomicBool::new(false);
        assert!(copy(&old, &new, &["other:../x".into()], ConflictMode::Skip, |_| {}, &cancel).is_err());
        assert!(copy(&old, &new, &["nope".into()], ConflictMode::Skip, |_| {}, &cancel).is_err());
        assert!(scan(&old, &old).is_err());
        assert!(scan(&d.path().join("old/minecraft"), &new).is_err(), "kein mods-Ordner");
    }

    #[test]
    fn cancel_stops() {
        let (_d, old, new) = setup();
        let cancel = AtomicBool::new(true);
        let r = copy(&old, &new, &["config".into()], ConflictMode::Skip, |_| {}, &cancel).unwrap();
        assert!(r.cancelled);
        assert_eq!(r.copied, 0);
    }
}
