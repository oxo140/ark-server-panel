//! Ten logical guided-setting restore points, without credentials or server identity.
use crate::{
    config,
    model::{self, Profile},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub at: u64,
    pub count: usize,
    pub before: Value,
    pub after: Value,
    #[serde(default)]
    pub uncertain: bool,
}
#[derive(Default, Serialize, Deserialize)]
struct History {
    entries: Vec<Entry>,
}
fn file(data: &Path, p: &Profile) -> PathBuf {
    data.join(format!("tuning-history-{}.json", p.id))
}
fn intent(data: &Path, p: &Profile) -> PathBuf {
    data.join(format!("tuning-history-intent-{}.json", p.id))
}
pub fn values(current: &Value) -> Result<Value, String> {
    let mut values = serde_json::Map::new();
    for f in current["fields"]
        .as_array()
        .ok_or("Réglages indisponibles.")?
    {
        let value = if f["value"].is_number() {
            json!(f["value"].as_f64())
        } else {
            f["value"].clone()
        };
        values.insert(f["key"].as_str().ok_or("Clé invalide.")?.into(), value);
    }
    let values = json!(values);
    validate(&values)?;
    Ok(values)
}
pub fn validate(values: &Value) -> Result<(), String> {
    config::validate_changes(values)?;
    let allowed: Vec<_> = config::schema()
        .iter()
        .map(|f| f.key)
        .filter(|k| {
            ![
                "DifficultyOffset",
                "OverrideOfficialDifficulty",
                "MaxDifficulty",
            ]
            .contains(k)
        })
        .chain(std::iter::once("MaxWildDinoLevel"))
        .collect();
    if values
        .as_object()
        .unwrap()
        .keys()
        .any(|k| !allowed.contains(&k.as_str()))
    {
        return Err("Ce profil contient des réglages non transférables.".into());
    }
    Ok(())
}
fn append(data: &Path, p: &Profile, entry: Entry) -> Result<(), String> {
    let mut h: History = model::load(&file(data, p))?;
    if !h.entries.iter().any(|e| e.id == entry.id) {
        h.entries.push(entry);
    }
    let len = h.entries.len();
    if len > 10 {
        h.entries.drain(..len - 10);
    }
    model::save(&file(data, p), &h)?;
    remove(&intent(data, p))
}
fn remove(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
pub fn recover(data: &Path, p: &Profile, current: &Value) -> Result<(), String> {
    let waiting: Option<Entry> = model::load(&intent(data, p))?;
    if let Some(mut entry) = waiting {
        let now = values(current)?;
        if now == entry.before {
            return remove(&intent(data, p));
        }
        entry.uncertain = now != entry.after;
        append(data, p, entry)?;
    }
    Ok(())
}
pub fn begin(
    data: &Path,
    p: &Profile,
    current: &Value,
    changes: &Value,
) -> Result<Option<Entry>, String> {
    recover(data, p, current)?;
    let before = values(current)?;
    let mut after = before.clone();
    for (key, value) in changes.as_object().ok_or("Modifications invalides.")? {
        after[key] = if value.is_number() {
            json!(value.as_f64())
        } else {
            value.clone()
        };
    }
    validate(&after)?;
    let count = before
        .as_object()
        .unwrap()
        .iter()
        .filter(|(k, v)| after.get(*k) != Some(*v))
        .count();
    if count == 0 {
        return Ok(None);
    }
    let entry = Entry {
        id: uuid::Uuid::new_v4().to_string(),
        at: crate::now(),
        count,
        before,
        after,
        uncertain: false,
    };
    model::save(&intent(data, p), &Some(&entry))?;
    Ok(Some(entry))
}
pub fn complete(data: &Path, p: &Profile, entry: Option<Entry>) -> Result<(), String> {
    if let Some(entry) = entry {
        append(data, p, entry)?;
    }
    Ok(())
}
pub fn begin_raw(data: &Path, p: &Profile, current: &Value) -> Result<Entry, String> {
    recover(data, p, current)?;
    let before = values(current)?;
    let entry = Entry {
        id: uuid::Uuid::new_v4().to_string(),
        at: crate::now(),
        count: 0,
        before: before.clone(),
        after: before,
        uncertain: true,
    };
    model::save(&intent(data, p), &Some(&entry))?;
    Ok(entry)
}
pub fn complete_raw(
    data: &Path,
    p: &Profile,
    mut entry: Entry,
    current: &Value,
) -> Result<(), String> {
    entry.after = values(current)?;
    entry.count = entry
        .before
        .as_object()
        .unwrap()
        .iter()
        .filter(|(k, v)| entry.after.get(*k) != Some(*v))
        .count();
    if entry.count == 0 {
        return remove(&intent(data, p));
    }
    entry.uncertain = false;
    append(data, p, entry)
}
pub fn list(data: &Path, p: &Profile, current: &Value) -> Result<Value, String> {
    recover(data, p, current)?;
    let h: History = model::load(&file(data, p))?;
    Ok(json!(h.entries.into_iter().rev().collect::<Vec<_>>()))
}
pub fn review(current: &Value, expected: &str, changes: &Value) -> Result<Value, String> {
    if current["revision"].as_str() != Some(expected) {
        return Err("Les réglages ont changé ailleurs. Rechargez avant de confirmer.".into());
    }
    if let Some(error) = current["pendingError"].as_str() {
        return Err(error.into());
    }
    validate(changes)?;
    let before = values(current)?;
    let mut differences = vec![];
    for (key, value) in changes.as_object().unwrap() {
        let field = current["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["key"] == *key)
            .ok_or("Réglage inconnu.")?;
        let equal = if value.is_number() {
            value.as_f64() == field["value"].as_f64()
        } else {
            *value == field["value"]
        };
        if !equal {
            differences
                .push(json!({"key":key,"label":field["label"],"before":before[key],"after":value}));
        }
    }
    let token = config::hash(
        json!({"revision":current["revision"],"hashes":current["hashes"],"changes":changes})
            .to_string()
            .as_bytes(),
    );
    Ok(json!({"token":token,"differences":differences,"count":differences.len()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last_ten_validations_restore_effective_values_without_secrets() {
        let root = std::env::temp_dir().join(format!("ark-history-{}", uuid::Uuid::new_v4()));
        let data = root.join("panel");
        std::fs::create_dir_all(&data).unwrap();
        let p = Profile {
            id: uuid::Uuid::new_v4().to_string(),
            name: "History".into(),
            directory: root.join("game").to_string_lossy().into(),
            map: "TheIsland_WP".into(),
            game_port: 17777,
            rcon_port: 27777,
            mods: String::new(),
        };
        let ini = model::ini_path(&p, "GameUserSettings.ini").unwrap();
        model::save_bytes(&ini,b"[ServerSettings]\nServerAdminPassword=private-history-secret\nUnknown=keep\nXPMultiplier=1\n").unwrap();
        for value in 2..=13 {
            let current = crate::tuning_save::read(&data, &p).unwrap();
            crate::tuning_save::save(
                &data,
                &p,
                current["revision"].as_str().unwrap(),
                &json!({"XPMultiplier":value}),
                false,
            )
            .unwrap();
        }
        let current = crate::tuning_save::read(&data, &p).unwrap();
        let entries = list(&data, &p, &current).unwrap();
        assert_eq!(entries.as_array().unwrap().len(), 10);
        assert_eq!(entries[0]["before"]["XPMultiplier"], 12.);
        assert_eq!(entries[9]["before"]["XPMultiplier"], 3.);
        assert!(!entries.to_string().contains("private-history-secret"));
        crate::tuning_save::save(
            &data,
            &p,
            current["revision"].as_str().unwrap(),
            &entries[9]["before"],
            false,
        )
        .unwrap();
        let text = std::fs::read_to_string(&ini).unwrap();
        assert!(
            text.contains("XPMultiplier=3")
                && text.contains("ServerAdminPassword=private-history-secret")
                && text.contains("Unknown=keep")
        );
        assert_eq!(
            list(&data, &p, &crate::tuning_save::read(&data, &p).unwrap())
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            10
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn interrupted_commit_is_recovered_once_and_unapplied_intent_is_not_a_change() {
        let root =
            std::env::temp_dir().join(format!("ark-history-recovery-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let p = Profile {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Recovery".into(),
            directory: root.join("game").to_string_lossy().into(),
            map: "TheIsland_WP".into(),
            game_port: 17777,
            rcon_port: 27777,
            mods: String::new(),
        };
        let current = crate::tuning_save::read(&root, &p).unwrap();
        begin(&root, &p, &current, &json!({"XPMultiplier":3})).unwrap();
        assert_eq!(list(&root, &p, &current).unwrap(), json!([]));
        begin(&root, &p, &current, &json!({"XPMultiplier":3})).unwrap();
        config::save(&p, &current["hashes"], &json!({"XPMultiplier":3})).unwrap();
        let changed = crate::tuning_save::read(&root, &p).unwrap();
        assert_eq!(
            list(&root, &p, &changed).unwrap().as_array().unwrap().len(),
            1
        );
        assert_eq!(
            list(&root, &p, &changed).unwrap().as_array().unwrap().len(),
            1
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
