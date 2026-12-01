//! Reviewed copy of guided settings; identity and secrets never enter the payload.
use crate::{config, model::Profile, tuning_save};
use serde_json::{Value, json};
use std::path::Path;
pub struct Copy {
    pub changes: Value,
    pub token: String,
    pub revision: String,
    pub preview: Value,
}
pub fn prepare(data: &Path, source: &Profile, target: &Profile) -> Result<Copy, String> {
    if source.id == target.id {
        return Err("Choisissez un autre serveur destinataire.".into());
    }
    let from = tuning_save::read(data, source)?;
    let to = tuning_save::read(data, target)?;
    for current in [&from, &to] {
        if let Some(error) = current["pendingError"].as_str() {
            return Err(error.into());
        }
    }
    let mut changes = serde_json::Map::new();
    let mut differences = Vec::new();
    for field in from["fields"]
        .as_array()
        .ok_or("Réglages source indisponibles.")?
    {
        if field["warning"].is_string() {
            return Err(format!(
                "Corrigez le réglage source avant de copier : {}",
                field["key"].as_str().unwrap_or("?")
            ));
        }
        let key = field["key"].as_str().ok_or("Clé source invalide.")?;
        let before = to["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["key"] == key)
            .ok_or("Réglage cible incompatible.")?;
        let equal = if field["value"].is_number() {
            field["value"].as_f64() == before["value"].as_f64()
        } else {
            field["value"] == before["value"]
        };
        if !equal || before["warning"].is_string() {
            changes.insert(key.into(), field["value"].clone());
            differences.push(json!({"key":key,"label":field["label"],"before":before["value"],"after":field["value"]}));
        }
    }
    let changes = json!(changes);
    if !differences.is_empty() {
        config::validate_changes(&changes)?;
    }
    let token=config::hash(json!({"source":from["revision"],"sourceHashes":from["hashes"],"target":to["revision"],"targetHashes":to["hashes"],"changes":changes}).to_string().as_bytes());
    Ok(Copy {
        revision: to["revision"].as_str().unwrap().into(),
        token: token.clone(),
        changes,
        preview: json!({"token":token,"sourceName":source.name,"targetName":target.name,"count":differences.len(),"differences":differences,"sourcePending":from["pending"],"targetPending":to["pending"]}),
    })
}
