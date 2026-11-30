mod autosave_tests {
    use super::*;
    fn fixture() -> (PathBuf, Profile) {
        let root = std::env::temp_dir().join(format!("ark-autosave-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        let p = Profile {
            id: "fixture".into(),
            name: "Server".into(),
            directory: root.join("server").to_string_lossy().into(),
            map: "TheIsland_WP".into(),
            game_port: 7777,
            rcon_port: 27020,
            mods: String::new(),
        };
        let ini = model::ini_path(&p, "GameUserSettings.ini").unwrap();
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(ini,"[ServerSettings]\nServerAdminPassword=keep-secret\nTamingSpeedMultiplier=1\nUnknown=preserve\n").unwrap();
        (root, p)
    }
    #[test]
    fn pending_changes_survive_reload_and_apply_without_changing_revision() {
        let (root, p) = fixture();
        let data = root.join("data");
        let before = read(&data, &p).unwrap();
        let ini = model::ini_path(&p, "GameUserSettings.ini").unwrap();
        let bytes = std::fs::read(&ini).unwrap();
        let result = save(
            &data,
            &p,
            before["revision"].as_str().unwrap(),
            &json!({"TamingSpeedMultiplier":3}),
            true,
        )
        .unwrap();
        assert_eq!(std::fs::read(&ini).unwrap(), bytes);
        let saved = read(&data, &p).unwrap();
        assert_eq!(saved["pending"], true);
        assert!(
            !std::fs::read_to_string(path(&data, &p))
                .unwrap()
                .contains("keep-secret")
        );
        let rev = saved["revision"].as_str().unwrap();
        save(
            &data,
            &p,
            rev,
            &json!({"BabyMatureSpeedMultiplier":20}),
            true,
        )
        .unwrap();
        let desired = read(&data, &p).unwrap();
        apply(&data, &p).unwrap();
        let after = read(&data, &p).unwrap();
        assert_eq!(desired["revision"], after["revision"]);
        assert_eq!(after["pending"], false);
        assert_eq!(result["tuning"]["pending"], true);
        let text = std::fs::read_to_string(ini).unwrap();
        assert!(text.contains("TamingSpeedMultiplier=3"));
        assert!(text.contains("Unknown=preserve"));
        assert!(text.contains("keep-secret"));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn external_changes_are_not_overwritten_and_secrets_cannot_be_queued() {
        let (root, p) = fixture();
        let data = root.join("data");
        let current = read(&data, &p).unwrap();
        assert!(
            save(
                &data,
                &p,
                current["revision"].as_str().unwrap(),
                &json!({"ServerAdminPassword":"bad"}),
                true
            )
            .is_err()
        );
        save(
            &data,
            &p,
            current["revision"].as_str().unwrap(),
            &json!({"TamingSpeedMultiplier":3}),
            true,
        )
        .unwrap();
        let ini = model::ini_path(&p, "GameUserSettings.ini").unwrap();
        std::fs::write(&ini, "[ServerSettings]\nTamingSpeedMultiplier=8\n").unwrap();
        assert!(read(&data, &p).unwrap()["pendingError"].is_string());
        assert!(apply(&data, &p).is_err());
        assert!(std::fs::read_to_string(&ini).unwrap().contains("=8"));
        discard(&data, &p).unwrap();
        assert_eq!(read(&data, &p).unwrap()["pending"], false);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn stopped_save_is_immediate_and_retries_are_idempotent() {
        let (root, p) = fixture();
        let data = root.join("data");
        let before = read(&data, &p).unwrap();
        let rev = before["revision"].as_str().unwrap();
        let changes = json!({"MaxWildDinoLevel":180});
        save(&data, &p, rev, &changes, false).unwrap();
        assert!(!exists(&data, &p));
        assert!(save(&data, &p, rev, &changes, false).is_ok());
        assert!(save(&data, &p, rev, &json!({"MaxWildDinoLevel":200}), false).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
