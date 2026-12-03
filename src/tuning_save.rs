//! Durable guided autosaves; running servers keep their INI files untouched.
#[cfg(test)]
include!("tuning_save_tests.inc.rs");
use crate::{
    config,
    model::{self, Profile},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
#[derive(Default, Serialize, Deserialize)]
struct Pending {
    profile: String,
    hashes: Value,
    changes: serde_json::Map<String, Value>,
    #[serde(default)]
    error: Option<String>,
}
fn path(data: &Path, p: &Profile) -> PathBuf {
    data.join(format!("tuning-pending-{}.json", p.id))
}
fn fingerprint(p: &Profile) -> String {
    config::hash(&serde_json::to_vec(p).unwrap())
}
pub fn exists(data: &Path, p: &Profile) -> bool {
    path(data, p).is_file()
}
fn pending(data: &Path, p: &Profile) -> Result<Option<Pending>, String> {
    model::load(&path(data, p))
}
fn conflict(p: &Profile, current: &Value, pending: &Pending) -> Option<String> {
    if pending.profile != fingerprint(p) {
        Some("Le profil a changé depuis la mise en attente. Annulez les réglages en attente puis rechargez.".into())
    } else if current["hashes"] != pending.hashes {
        Some("Les fichiers INI ont changé depuis la mise en attente. Aucun fichier écrasé : annulez les réglages en attente puis rechargez.".into())
    } else {
        None
    }
}
fn validate(current: &Value, changes: &Value) -> Result<(), String> {
    config::validate_changes(changes)?;
    for key in changes.as_object().unwrap().keys() {
        if !current["fields"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["key"] == *key)
        {
            return Err("Réglage non autorisé pour l’enregistrement automatique.".into());
        }
    }
    Ok(())
}
fn revision(p: &Profile, current: &Value) -> String {
    let values: serde_json::Map<String, Value> = current["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let v = &f["value"];
            (
                f["key"].as_str().unwrap().into(),
                if v.is_number() {
                    json!(v.as_f64())
                } else {
                    v.clone()
                },
            )
        })
        .collect();
    config::hash(format!("{}:{}", fingerprint(p), json!(values)).as_bytes())
}
pub fn read(data: &Path, p: &Profile) -> Result<Value, String> {
    let mut current = config::read(p)?;
    let mut error = None;
    let mut count = 0;
    if let Some(waiting) = pending(data, p)? {
        count = waiting.changes.len();
        let changed = conflict(p, &current, &waiting);
        error = changed.clone().or(waiting.error.clone());
        if changed.is_none() {
            let changes = json!(waiting.changes);
            validate(&current, &changes)?;
            for f in current["fields"].as_array_mut().unwrap() {
                if let Some(value) = changes.get(f["key"].as_str().unwrap()) {
                    f["value"] = value.clone();
                    f["configured"] = json!(true);
                    f["warning"] = Value::Null;
                }
            }
        }
    }
    current["revision"] = json!(revision(p, &current));
    current["pending"] = json!(count > 0);
    current["pendingCount"] = json!(count);
    current["pendingError"] = json!(error);
    Ok(current)
}
pub fn save(
    data: &Path,
    p: &Profile,
    expected: &str,
    changes: &Value,
    defer: bool,
) -> Result<Value, String> {
    let current = read(data, p)?;
    crate::tuning_backups::capture(data, p, &current)?;
    crate::tuning_history::recover(data, p, &current)?;
    if let Some(e) = current["pendingError"].as_str() {
        return Err(e.into());
    }
    validate(&current, changes)?;
    if current["revision"] != expected {
        let matches = changes.as_object().unwrap().iter().all(|(key, value)| {
            current["fields"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["key"] == *key)
                .is_some_and(|f| {
                    if value.is_number() {
                        f["value"].as_f64() == value.as_f64()
                    } else {
                        f["value"] == *value
                    }
                })
        });
        if matches {
            return Ok(json!({"tuning":current,"message":"Réglages déjà enregistrés."}));
        }
        return Err("Les réglages ont changé ailleurs. Rechargez avant de continuer.".into());
    }
    let history = crate::tuning_history::begin(data, p, &current, changes)?;
    if history.is_none()
        && changes.as_object().unwrap().keys().all(|key| {
            current["fields"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["key"] == *key)
                .is_some_and(|f| f["warning"].is_null())
        })
    {
        return Ok(json!({"tuning":current,"message":"Réglages déjà enregistrés."}));
    }
    let mut waiting = pending(data, p)?.unwrap_or(Pending {
        profile: fingerprint(p),
        hashes: current["hashes"].clone(),
        changes: Default::default(),
        error: None,
    });
    waiting.changes.extend(changes.as_object().unwrap().clone());
    let saved = (|| {
        if defer {
            model::save(&path(data, p), &Some(waiting))?;
        } else {
            config::save(p, &current["hashes"], &json!(waiting.changes))?;
            discard(data, p)?;
        }
        Ok::<(), String>(())
    })();
    if let Err(error) = saved {
        if let Ok(now) = read(data, p) {
            let _ = crate::tuning_history::recover(data, p, &now);
        }
        return Err(error);
    }
    crate::tuning_history::complete(data, p, history)?;
    Ok(
        json!({"tuning":read(data,p)?,"message":if defer{"Réglages enregistrés. Application après l’arrêt du serveur."}else{"Réglages enregistrés automatiquement."}}),
    )
}
pub fn apply(data: &Path, p: &Profile) -> Result<(), String> {
    if let Some(mut waiting) = pending(data, p)? {
        let result = (|| {
            let current = config::read(p)?;
            if let Some(e) = conflict(p, &current, &waiting) {
                return Err(e);
            }
            let changes = json!(&waiting.changes);
            validate(&current, &changes)?;
            config::save(p, &current["hashes"], &changes)?;
            Ok::<(), String>(())
        })();
        if let Err(e) = result {
            if waiting.error.as_ref() != Some(&e) {
                waiting.error = Some(e.clone());
                let _ = model::save(&path(data, p), &Some(waiting));
            }
            return Err(e);
        }
        discard(data, p)?;
    }
    Ok(())
}
pub fn discard(data: &Path, p: &Profile) -> Result<(), String> {
    match std::fs::remove_file(path(data, p)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
