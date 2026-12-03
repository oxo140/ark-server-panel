//! Daily snapshots of effective guided settings, including pending values.
use crate::{
    model::{self, Profile},
    tuning_history,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;
const DAY: u64 = 86400;
#[derive(Clone, Serialize, Deserialize)]
struct Snapshot {
    id: String,
    at: u64,
    values: Value,
}
#[derive(Default, Serialize, Deserialize)]
struct Archive {
    entries: Vec<Snapshot>,
}
pub fn capture(data: &Path, p: &Profile, current: &Value) -> Result<Value, String> {
    capture_at(data, p, current, crate::now())
}
fn capture_at(data: &Path, p: &Profile, current: &Value, now: u64) -> Result<Value, String> {
    if let Some(error) = current["pendingError"].as_str() {
        return Err(error.into());
    }
    let path = data.join(format!("tuning-daily-{}.json", p.id));
    let mut archive: Archive = model::load(&path)?;
    let old_len = archive.entries.len();
    archive
        .entries
        .retain(|e| now.saturating_sub(e.at) < 10 * DAY);
    let due = archive
        .entries
        .last()
        .is_none_or(|e| now.saturating_sub(e.at) >= DAY);
    if due {
        archive.entries.push(Snapshot {
            id: uuid::Uuid::new_v4().to_string(),
            at: now,
            values: tuning_history::values(current)?,
        });
    }
    if archive.entries.len() > 10 {
        archive.entries.drain(..archive.entries.len() - 10);
    }
    if due || archive.entries.len() != old_len {
        model::save(&path, &archive)?;
    }
    Ok(json!(
        archive
            .entries
            .into_iter()
            .rev()
            .map(|e| json!({"id":e.id,"at":e.at,"before":e.values}))
            .collect::<Vec<_>>()
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn daily_snapshots_persist_expire_and_do_not_follow_each_edit() {
        let root = std::env::temp_dir().join(format!("ark-daily-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let p = Profile {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Daily".into(),
            directory: root.join("game").to_string_lossy().into(),
            map: "TheIsland_WP".into(),
            game_port: 17777,
            rcon_port: 27777,
            mods: String::new(),
        };
        let initial = crate::tuning_save::read(&root, &p).unwrap();
        let first = capture_at(&root, &p, &initial, 100).unwrap();
        let mut changed = initial.clone();
        for f in changed["fields"].as_array_mut().unwrap() {
            if f["key"] == "XPMultiplier" {
                f["value"] = json!(7);
            }
        }
        assert_eq!(
            capture_at(&root, &p, &changed, 100 + DAY - 1).unwrap(),
            first
        );
        let second = capture_at(&root, &p, &changed, 100 + DAY).unwrap();
        assert_eq!(second[0]["before"]["XPMultiplier"], 7.);
        assert_eq!(second.as_array().unwrap().len(), 2);
        for day in 2..=11 {
            capture_at(&root, &p, &changed, 100 + day * DAY).unwrap();
        }
        let retained = capture_at(&root, &p, &changed, 100 + 11 * DAY).unwrap();
        assert_eq!(retained.as_array().unwrap().len(), 10);
        assert_eq!(retained[9]["at"], 100 + 2 * DAY);
        assert!(!retained.to_string().contains("ServerAdminPassword"));
        assert_eq!(
            capture_at(&root, &p, &changed, 100 + 22 * DAY)
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let current = crate::tuning_save::read(&root, &p).unwrap();
        crate::tuning_save::save(
            &root,
            &p,
            current["revision"].as_str().unwrap(),
            &json!({"XPMultiplier":9}),
            true,
        )
        .unwrap();
        let queued = crate::tuning_save::read(&root, &p).unwrap();
        let snapshot = capture_at(&root, &p, &queued, crate::now() + DAY).unwrap();
        assert_eq!(snapshot[0]["before"]["XPMultiplier"], 9.);
        assert_eq!(
            crate::config::read(&p).unwrap()["fields"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["key"] == "XPMultiplier")
                .unwrap()["value"],
            1.
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
