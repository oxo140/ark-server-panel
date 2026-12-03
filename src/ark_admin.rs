//! RCON credentials stay outside guided settings, exports and the Junie context.
#[cfg(test)]
include!("ark_admin_tests.inc.rs");
use crate::{
    config,
    model::{self, Profile},
};
use serde_json::{Value, json};
const SECTION: &str = "ServerSettings";
fn values(p: &Profile) -> Result<(String, bool, String), String> {
    let (_, text) = config::read_file(p, "GameUserSettings.ini")?;
    let enabled = config::read_value(&text, SECTION, "RCONEnabled")
        .is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1");
    let password = config::read_value(&text, SECTION, "ServerAdminPassword").unwrap_or_default();
    Ok((text, enabled, password))
}
fn revision(p: &Profile, text: &str, enabled: bool, password: &str) -> String {
    config::hash(
        format!(
            "{}:{enabled}:{password}:{}",
            p.rcon_port,
            config::read_value(text, SECTION, "RCONPort").unwrap_or_default()
        )
        .as_bytes(),
    )
}
pub fn read(p: &Profile) -> Result<Value, String> {
    let (text, enabled, password) = values(p)?;
    Ok(
        json!({"enabled":enabled,"passwordSet":!password.is_empty(),"port":p.rcon_port,"revision":revision(p,&text,enabled,&password)}),
    )
}
pub fn save(p: &Profile, expected: &str, enabled: bool, password: &str) -> Result<Value, String> {
    let (text, old_enabled, old_password) = values(p)?;
    if revision(p, &text, old_enabled, &old_password) != expected {
        return Err("Les paramètres RCON ont changé. Rechargez cet onglet.".into());
    }
    if !password.is_empty()
        && (!(8..=128).contains(&password.len())
            || !password
                .bytes()
                .all(|b| b.is_ascii_graphic() && !b";#\"\\".contains(&b)))
    {
        return Err("Mot de passe ARK : 8 à 128 caractères ASCII, sans espace, guillemet, point-virgule, # ou antislash.".into());
    }
    if enabled && password.is_empty() && old_password.is_empty() {
        return Err("Renseignez un mot de passe administrateur pour activer RCON.".into());
    }
    let mut out = config::patch(
        &text,
        SECTION,
        "RCONEnabled",
        if enabled { "True" } else { "False" },
    );
    out = config::patch(&out, SECTION, "RCONPort", &p.rcon_port.to_string());
    if !password.is_empty() {
        out = config::patch(&out, SECTION, "ServerAdminPassword", password);
    }
    if out != text {
        let path = model::ini_path(p, "GameUserSettings.ini")?;
        std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        if path.exists() {
            std::fs::copy(
                &path,
                path.with_extension(format!("ini.admin-{}.bak", uuid::Uuid::new_v4())),
            )
            .map_err(|e| e.to_string())?;
        }
        model::save_bytes(&path, out.as_bytes())?;
    }
    Ok(
        json!({"admin":read(p)?,"message":"Administration ARK enregistrée. RCON sera appliqué au prochain lancement du serveur."}),
    )
}
/// Prepare the administration channel before launching ARK, never a live server.
pub fn ensure(p: &Profile) -> Result<(), String> {
    let (text, enabled, password) = values(p)?;
    if enabled
        && !password.is_empty()
        && config::read_value(&text, SECTION, "RCONPort") == Some(p.rcon_port.to_string())
    {
        return Ok(());
    }
    let generated = if password.is_empty() {
        format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        )
    } else {
        String::new()
    };
    save(p, &revision(p, &text, enabled, &password), true, &generated)?;
    Ok(())
}
