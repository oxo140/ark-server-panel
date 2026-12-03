use crate::{model, tuning_history};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;
#[derive(Serialize, Deserialize)]
struct Preset {
    id: String,
    name: String,
    at: u64,
    values: Value,
}
#[derive(Default, Serialize, Deserialize)]
struct Library {
    profiles: Vec<Preset>,
}
pub fn list(data: &Path) -> Result<Value, String> {
    let l: Library = model::load(&data.join("tuning-profiles.json"))?;
    Ok(json!(l.profiles))
}
pub fn save(data: &Path, id: Option<&str>, name: &str, values: &Value) -> Result<Value, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 || name.chars().any(char::is_control) {
        return Err("Nom du profil : 1 à 80 caractères.".into());
    }
    tuning_history::validate(values)?;
    let mut l: Library = model::load(&data.join("tuning-profiles.json"))?;
    if l.profiles
        .iter()
        .any(|p| Some(p.id.as_str()) != id && p.name.to_lowercase() == name.to_lowercase())
    {
        return Err("Un profil porte déjà ce nom. Choisissez un autre nom ou mettez à jour le profil existant.".into());
    }
    let id = if let Some(id) = id {
        if !l.profiles.iter().any(|p| p.id == id) {
            return Err("Profil de réglages introuvable.".into());
        }
        id.to_string()
    } else {
        if l.profiles.len() >= 100 {
            return Err("Maximum de 100 profils enregistrés.".into());
        }
        uuid::Uuid::new_v4().to_string()
    };
    l.profiles.retain(|p| p.id != id);
    l.profiles.push(Preset {
        id: id.clone(),
        name: name.into(),
        at: crate::now(),
        values: values.clone(),
    });
    model::save(&data.join("tuning-profiles.json"), &l)?;
    Ok(json!({"id":id,"message":"Profil de réglages enregistré. Le serveur n’a pas été modifié."}))
}
pub fn delete(data: &Path, id: &str) -> Result<Value, String> {
    let mut l: Library = model::load(&data.join("tuning-profiles.json"))?;
    if !l.profiles.iter().any(|p| p.id == id) {
        return Err("Profil de réglages introuvable.".into());
    }
    l.profiles.retain(|p| p.id != id);
    model::save(&data.join("tuning-profiles.json"), &l)?;
    Ok(json!({"message":"Profil de réglages supprimé."}))
}
