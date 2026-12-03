//! Reversible profile deletion; disk files are removed only by explicit emptying.
#[cfg(test)]
include!("trash_tests.inc.rs");
use crate::model::{self, Profile};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Store {
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub active_sizes: HashMap<String, Size>,
    #[serde(default)]
    pub receipts: Vec<Value>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub profile: Profile,
    pub deleted_at: u64,
    pub root_id: Option<String>,
    pub size: Option<Size>,
    pub phase: String,
    pub error: Option<String>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Size {
    pub directory: String,
    pub bytes: u64,
    pub files: u64,
    pub measured_at: u64,
    pub error: Option<String>,
}
fn store_path(data: &Path) -> PathBuf {
    data.join("server-trash.json")
}
impl Store {
    pub fn load(data: &Path) -> Result<Self, String> {
        let mut s: Self = model::load(&store_path(data))?;
        for e in &mut s.entries {
            if e.phase == "deleting" {
                e.phase = "failed".into();
                e.error = Some(
                    "Suppression interrompue. Vérifiez le dossier puis relancez le vidage.".into(),
                );
            }
        }
        Ok(s)
    }
    pub fn persist(&self, data: &Path) -> Result<(), String> {
        model::save(&store_path(data), self)
    }
    pub fn add(&mut self, p: &Profile) -> Result<(), String> {
        if self
            .entries
            .iter()
            .any(|e| overlap(&e.profile.directory, &p.directory))
        {
            return Err("Ce dossier est déjà dans la corbeille.".into());
        }
        let root_id = root_id(Path::new(&p.directory))?;
        let size = self
            .active_sizes
            .remove(&p.id)
            .filter(|s| s.directory == p.directory);
        self.entries.push(Entry {
            id: uuid::Uuid::new_v4().to_string(),
            profile: p.clone(),
            deleted_at: crate::now(),
            root_id,
            size,
            phase: "ready".into(),
            error: None,
        });
        Ok(())
    }
    pub fn reserved(&self, p: &Profile) -> Result<(), String> {
        if self
            .entries
            .iter()
            .any(|e| overlap(&e.profile.directory, &p.directory))
        {
            return Err("Ce dossier appartient à un serveur dans la corbeille. Restaurez-le ou videz la corbeille avant de le réutiliser.".into());
        }
        Ok(())
    }
}
fn normalized(s: &str) -> String {
    Path::new(s)
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(s))
        .to_string_lossy()
        .replace('/', "\\")
        .trim_start_matches("\\\\?\\")
        .trim_end_matches('\\')
        .to_lowercase()
}
pub fn overlap(a: &str, b: &str) -> bool {
    let a = normalized(a);
    let b = normalized(b);
    a == b || a.starts_with(&(b.clone() + "\\")) || b.starts_with(&(a + "\\"))
}
fn link(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    false
}
pub fn root_id(path: &Path) -> Result<Option<String>, String> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    if link(&meta) || !meta.is_dir() {
        return Err("Dossier de serveur invalide : lien, jonction ou fichier refusé.".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
        use windows_sys::Win32::Storage::FileSystem::{
            BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
        };
        let file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(0x02000000)
            .open(path)
            .map_err(|e| e.to_string())?;
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(Some(format!(
            "{}:{}:{}",
            info.dwVolumeSerialNumber, info.nFileIndexHigh, info.nFileIndexLow
        )))
    }
    #[cfg(not(windows))]
    {
        Ok(Some(format!("{:?}", meta.created().ok())))
    }
}
pub fn validate(entry: &Entry, data: &Path, active: &[Profile]) -> Result<(), String> {
    model::validate_profile(&entry.profile, &[], data)?;
    if active.iter().any(|p| p.id == entry.profile.id) {
        return Err("Ce profil est déjà actif dans le panneau. Suppression refusée.".into());
    }
    if Path::new(&entry.profile.directory)
        .ancestors()
        .last()
        .is_none_or(|root| !root.exists())
    {
        return Err(
            "Le disque du serveur est indisponible. Reconnectez-le avant de vider la corbeille."
                .into(),
        );
    }
    if active
        .iter()
        .any(|p| overlap(&p.directory, &entry.profile.directory))
    {
        return Err(
            "Le dossier recouvre un serveur actif dans le panneau. Suppression refusée.".into(),
        );
    }
    let dir = normalized(&entry.profile.directory);
    for protected in [std::env::current_exe().ok(), std::env::current_dir().ok()]
        .into_iter()
        .flatten()
    {
        let protected = normalized(&protected.to_string_lossy());
        if protected == dir || protected.starts_with(&(dir.clone() + "\\")) {
            return Err(
                "Le dossier contient le panneau ou son espace de travail. Suppression refusée."
                    .into(),
            );
        }
    }
    let actual = root_id(Path::new(&entry.profile.directory))?;
    if actual.is_some() && actual != entry.root_id {
        return Err("L’identité du dossier a changé depuis sa mise à la corbeille. Aucune suppression effectuée.".into());
    }
    Ok(())
}
pub fn scan(directory: &str) -> Result<Size, String> {
    fn walk(path: &Path, size: &mut Size) -> Result<(), String> {
        let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
        if link(&meta) {
            return Err("Lien ou jonction détecté : calcul et suppression refusés pour préserver les dossiers externes.".into());
        }
        if meta.is_dir() {
            for item in fs::read_dir(path).map_err(|e| e.to_string())? {
                let item = item.map_err(|e| e.to_string())?;
                match walk(&item.path(), size) {
                    Ok(()) => {}
                    Err(e) => return Err(e),
                }
            }
        } else {
            size.bytes = size.bytes.saturating_add(meta.len());
            size.files = size.files.saturating_add(1);
        }
        Ok(())
    }
    let mut size = Size {
        directory: directory.into(),
        measured_at: crate::now(),
        ..Default::default()
    };
    if Path::new(directory).exists() {
        walk(Path::new(directory), &mut size)?;
    }
    Ok(size)
}
fn owned_paths(data: &Path, p: &Profile) -> Result<Vec<PathBuf>, String> {
    if p.id.is_empty()
        || p.id.len() > 100
        || !p
            .id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
    {
        return Err("Identifiant du serveur invalide.".into());
    }
    let mut paths = vec![
        data.join("backups").join(&p.id),
        data.join("steamcmd-workers").join(&p.id),
        data.join("logs").join(format!("{}.log", p.id)),
        data.join("logs").join(format!("{}-steamcmd.log", p.id)),
    ];
    for prefix in [
        "job-",
        "job-spec-",
        "server-version-",
        "schedule-",
        "tuning-pending-",
        "tuning-history-",
        "tuning-history-intent-",
        "tuning-daily-",
    ] {
        paths.push(data.join(format!("{prefix}{}.json", p.id)));
    }
    Ok(paths)
}
pub fn scan_profile(data: &Path, p: &Profile) -> Result<Size, String> {
    let mut size = scan(&p.directory)?;
    for path in owned_paths(data, p)? {
        let extra = scan(&path.to_string_lossy())?;
        size.bytes = size.bytes.saturating_add(extra.bytes);
        size.files = size.files.saturating_add(extra.files);
    }
    Ok(size)
}
pub fn erase(entry: &Entry, data: &Path, active: &[Profile]) -> Result<u64, String> {
    validate(entry, data, active)?;
    let size = scan_profile(data, &entry.profile)?;
    validate(entry, data, active)?;
    let paths = std::iter::once(PathBuf::from(&entry.profile.directory))
        .chain(owned_paths(data, &entry.profile)?);
    for path in paths {
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.to_string()),
        };
        if link(&meta) {
            return Err("Lien ou jonction refusé pendant le vidage.".into());
        }
        let result = if meta.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        result.map_err(|e|format!("Suppression incomplète : {e}. Des fichiers sont peut-être utilisés. Relancez le vidage après vérification."))?;
    }
    Ok(size.bytes)
}
pub fn volumes() -> Vec<Value> {
    sysinfo::Disks::new_with_refreshed_list().iter().map(|d|json!({"mount":d.mount_point().to_string_lossy(),"totalBytes":d.total_space(),"availableBytes":d.available_space()})).collect()
}
pub fn receipt(
    before: &[Value],
    after: &[Value],
    bytes: u64,
    count: u64,
    errors: Vec<String>,
) -> Value {
    let volumes:Vec<_>=after.iter().filter_map(|a|{let b=before.iter().find(|b|b["mount"]==a["mount"])?;let delta=a["availableBytes"].as_u64()? as i128-b["availableBytes"].as_u64()? as i128;Some(json!({"mount":a["mount"],"before":b["availableBytes"],"after":a["availableBytes"],"delta":delta}))}).collect();
    json!({"at":crate::now(),"bytesDeleted":bytes,"serversDeleted":count,"volumes":volumes,"errors":errors})
}
