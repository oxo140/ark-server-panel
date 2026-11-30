//! Same-host clusters. The panel owns the shared directory and transfer policy.
use crate::{
    config,
    model::{self, Profile},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cluster {
    pub id: String,
    pub name: String,
    pub members: Vec<String>,
    pub allow_items: bool,
    pub allow_dinos: bool,
    pub allow_survivors: bool,
}
pub fn load(data: &Path) -> Result<Vec<Cluster>, String> {
    model::load(&data.join("clusters.json"))
}
pub fn revision(groups: &[Cluster]) -> String {
    config::hash(&serde_json::to_vec(groups).unwrap())
}
pub fn affected(old: &[Cluster], next: &[Cluster]) -> HashSet<String> {
    old.iter()
        .filter(|g| !next.contains(g))
        .chain(next.iter().filter(|g| !old.contains(g)))
        .flat_map(|g| g.members.iter().cloned())
        .collect()
}
pub fn directory(data: &Path, id: &str) -> PathBuf {
    data.join("cluster-data").join(id)
}
pub fn view(data: &Path) -> Result<Value, String> {
    let groups = load(data)?;
    Ok(
        json!({"revision":revision(&groups),"clusters":groups,"baseDirectory":data.join("cluster-data")}),
    )
}
pub fn validate(groups: &[Cluster], profiles: &[Profile]) -> Result<(), String> {
    if groups.len() > 100 {
        return Err("Trop de clusters.".into());
    }
    let mut ids = HashSet::new();
    let mut members = HashSet::new();
    for g in groups {
        if uuid::Uuid::parse_str(&g.id).is_err()
            || !ids.insert(&g.id)
            || g.name.trim().is_empty()
            || g.name.len() > 100
            || g.name.chars().any(char::is_control)
            || g.members.is_empty()
        {
            return Err(
                "Cluster invalide : identifiant unique, nom et au moins un serveur requis.".into(),
            );
        }
        for id in &g.members {
            if !profiles.iter().any(|p| &p.id == id) || !members.insert(id) {
                return Err("Chaque serveur doit exister et appartenir à un seul cluster.".into());
            }
        }
    }
    Ok(())
}
fn patched(text: &str, group: Option<&Cluster>) -> String {
    let (items, dinos, survivors) = group
        .map(|g| (g.allow_items, g.allow_dinos, g.allow_survivors))
        .unwrap_or((false, false, false));
    let mut out = text.to_owned();
    for (key, prevent) in [
        ("noTributeDownloads", !items && !dinos && !survivors),
        ("PreventDownloadItems", !items),
        ("PreventUploadItems", !items),
        ("PreventDownloadDinos", !dinos),
        ("PreventUploadDinos", !dinos),
        ("PreventDownloadSurvivors", !survivors),
        ("PreventUploadSurvivors", !survivors),
    ] {
        out = config::patch(
            &out,
            "ServerSettings",
            key,
            if prevent { "True" } else { "False" },
        );
    }
    out
}
pub fn launch_args(data: &Path, p: &Profile) -> Result<Vec<String>, String> {
    let groups = load(data)?;
    // Full membership is validated on save. Never trust a persisted ID as a path.
    if groups.iter().any(|g| uuid::Uuid::parse_str(&g.id).is_err()) {
        return Err("Identifiant de cluster invalide.".into());
    }
    let matches: Vec<_> = groups
        .iter()
        .filter(|g| g.members.contains(&p.id))
        .collect();
    if matches.len() > 1 {
        return Err("Serveur présent dans plusieurs clusters.".into());
    }
    if let Some(g) = matches.first() {
        let dir = directory(data, &g.id);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let (exists, text) = config::read_file(p, "GameUserSettings.ini")?;
        let out = patched(&text, Some(g));
        if text != out {
            let path = model::ini_path(p, "GameUserSettings.ini")?;
            fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            if exists {
                fs::copy(
                    &path,
                    path.with_extension(format!("ini.cluster-{}.bak", uuid::Uuid::new_v4())),
                )
                .map_err(|e| e.to_string())?;
            }
            model::save_bytes(&path, out.as_bytes())?;
        }
        return Ok(vec![
            format!("-clusterid={}", g.id),
            format!("-ClusterDirOverride={}", dir.display()),
            "-NoTransferFromFiltering".into(),
        ]);
    }
    Ok(vec![])
}
pub fn save(
    data: &Path,
    profiles: &[Profile],
    old: &[Cluster],
    next: &[Cluster],
    expected: &str,
) -> Result<(), String> {
    validate(next, profiles)?;
    if revision(old) != expected {
        return Err("Les clusters ont changé. Rechargez avant d’enregistrer.".into());
    }
    let affected = affected(old, next);
    let mut docs = Vec::new();
    let backup = uuid::Uuid::new_v4();
    for p in profiles.iter().filter(|p| affected.contains(&p.id)) {
        model::validate_profile(p, profiles, data)?;
        let (exists, before) = config::read_file(p, "GameUserSettings.ini")?;
        let group = next.iter().find(|g| g.members.contains(&p.id));
        let after = patched(&before, group);
        let path = model::ini_path(p, "GameUserSettings.ini")?;
        if before != after {
            docs.push((path, exists, before, after));
        }
    }
    for (path, exists, _, _) in &docs {
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        if *exists {
            fs::copy(
                path,
                path.with_extension(format!("ini.cluster-{backup}.bak")),
            )
            .map_err(|e| e.to_string())?;
        }
    }
    let mut written: Vec<usize> = vec![];
    let result = (|| {
        for (i, (path, _, before, after)) in docs.iter().enumerate() {
            let current = fs::read_to_string(path).unwrap_or_default();
            if &current != before {
                return Err("Un INI a changé pendant la configuration du cluster.".into());
            }
            model::save_bytes(path, after.as_bytes())?;
            written.push(i);
        }
        model::save(&data.join("clusters.json"), &next)
    })();
    if let Err(error) = result {
        let mut failures = vec![];
        for i in written.into_iter().rev() {
            let (path, exists, before, _) = &docs[i];
            let rollback = if *exists {
                model::save_bytes(path, before.as_bytes())
            } else {
                fs::remove_file(path).map_err(|e| e.to_string())
            };
            if let Err(e) = rollback {
                failures.push(e);
            }
        }
        return Err(format!(
            "Configuration du cluster annulée : {error}. {}",
            if failures.is_empty() {
                "INI précédents restaurés.".into()
            } else {
                format!(
                    "Restauration incomplète : {}. Utilisez les copies .cluster-{backup}.bak.",
                    failures.join(", ")
                )
            }
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn unchanged_clusters_do_not_lock_or_patch_their_members() {
        let (root, profiles, first) = fixture();
        let data = root.join("data");
        let mut second = first.clone();
        second.id = uuid::Uuid::new_v4().to_string();
        second.members = vec![profiles[1].id.clone()];
        let mut first = first;
        first.members = vec![profiles[0].id.clone()];
        let old = vec![first.clone(), second.clone()];
        save(&data, &profiles, &[], &old, &revision(&[])).unwrap();
        let mut changed = first;
        changed.allow_dinos = true;
        let next = vec![changed, second];
        assert_eq!(
            affected(&old, &next),
            HashSet::from([profiles[0].id.clone()])
        );
        let untouched = model::ini_path(&profiles[1], "GameUserSettings.ini").unwrap();
        fs::write(
            &untouched,
            "[ServerSettings]\nPreventUploadDinos=False\nManual=untouched\n",
        )
        .unwrap();
        let before = fs::read(&untouched).unwrap();
        save(&data, &profiles, &old, &next, &revision(&old)).unwrap();
        assert_eq!(fs::read(untouched).unwrap(), before);
        assert!(affected(&next, &next).is_empty());
        fs::remove_dir_all(root).unwrap();
    }
    use super::*;
    fn fixture() -> (PathBuf, Vec<Profile>, Cluster) {
        let root = std::env::temp_dir().join(format!("ark-clusters-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(root.join("data")).unwrap();
        let profiles = (0..2)
            .map(|i| Profile {
                id: format!("profile{i}"),
                name: format!("World {i}"),
                directory: root.join(format!("server{i}")).to_string_lossy().into(),
                map: "TheIsland_WP".into(),
                game_port: 7777 + i * 10,
                rcon_port: 27020 + i * 10,
                mods: String::new(),
            })
            .collect::<Vec<_>>();
        for p in &profiles {
            let path = model::ini_path(p, "GameUserSettings.ini").unwrap();
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path,"[ServerSettings]\nServerAdminPassword=keep\nUnknown=abc\nPreventDownloadItems=True\n[Other]\nKey=stay\n").unwrap();
        }
        let g = Cluster {
            id: uuid::Uuid::new_v4().to_string(),
            name: "PvE".into(),
            members: profiles.iter().map(|p| p.id.clone()).collect(),
            allow_items: true,
            allow_dinos: false,
            allow_survivors: true,
        };
        (root, profiles, g)
    }
    #[test]
    fn members_share_directory_and_native_flags_and_removal_blocks_transfers() {
        let (root, p, g) = fixture();
        let data = root.join("data");
        let expected = revision(&[]);
        save(&data, &p, &[], std::slice::from_ref(&g), &expected).unwrap();
        for profile in &p {
            let text =
                fs::read_to_string(model::ini_path(profile, "GameUserSettings.ini").unwrap())
                    .unwrap();
            assert!(text.contains("PreventDownloadItems=False"));
            assert!(text.contains("PreventUploadDinos=True"));
            assert!(text.contains("ServerAdminPassword=keep"));
            assert!(text.contains("[Other]\nKey=stay"));
        }
        let args = launch_args(&data, &p[0]).unwrap();
        assert_eq!(args, launch_args(&data, &p[1]).unwrap());
        assert!(args[0].contains(&g.id));
        assert!(args[1].contains("cluster-data"));
        assert_eq!(args[2], "-NoTransferFromFiltering");
        assert!(save(&data, &p, std::slice::from_ref(&g), &[], "stale").is_err());
        save(
            &data,
            &p,
            std::slice::from_ref(&g),
            &[],
            &revision(std::slice::from_ref(&g)),
        )
        .unwrap();
        assert!(launch_args(&data, &p[0]).unwrap().is_empty());
        let text =
            fs::read_to_string(model::ini_path(&p[0], "GameUserSettings.ini").unwrap()).unwrap();
        assert!(text.contains("noTributeDownloads=True"));
        assert!(directory(&data, &g.id).exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn duplicate_members_and_unknown_profiles_are_rejected() {
        let (root, p, g) = fixture();
        let mut other = g.clone();
        other.id = uuid::Uuid::new_v4().to_string();
        assert!(validate(&[g.clone(), other], &p).is_err());
        let mut bad = g;
        bad.members.push("missing".into());
        assert!(validate(&[bad], &p).is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn metadata_failure_rolls_back_ini_changes() {
        let (root, p, g) = fixture();
        let data = root.join("data");
        fs::create_dir(data.join("clusters.json")).unwrap();
        let path = model::ini_path(&p[0], "GameUserSettings.ini").unwrap();
        let before = fs::read(&path).unwrap();
        assert!(save(&data, &p, &[], &[g], &revision(&[])).is_err());
        assert_eq!(fs::read(path).unwrap(), before);
        fs::remove_dir_all(root).unwrap();
    }
}
