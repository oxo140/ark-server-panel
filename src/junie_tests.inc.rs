#[cfg(test)]
mod junie_tests {
    use super::*;
    fn fixture() -> (PathBuf, Profile) {
        let root = std::env::temp_dir().join(format!("ark-junie-{}", uuid::Uuid::new_v4()));
        let p = Profile {
            id: "fixture".into(),
            name: "private-server-name".into(),
            directory: root.to_string_lossy().into(),
            map: "TheIsland_WP".into(),
            game_port: 7777,
            rcon_port: 27020,
            mods: "12345".into(),
        };
        let ini = crate::model::ini_path(&p, "GameUserSettings.ini").unwrap();
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(
            ini,
            "[ServerSettings]\nServerAdminPassword=private-password\nTamingSpeedMultiplier=1\n",
        )
        .unwrap();
        (root, p)
    }
    fn answer() -> Value {
        json!({"summary":"A gentler PvE pace","changes":[{"key":"TamingSpeedMultiplier","value":3,"reason":"Shorter taming sessions"}],"notes":[],"questions":[],"sources":[]})
    }
    #[test]
    fn context_contains_only_guided_values_and_public_map() {
        let (root, p) = fixture();
        let current = config::read(&p).unwrap();
        let prompt = build_prompt(&p, &current, Language::Es, "Explain taming");
        for secret in [
            "private-password",
            "private-server-name",
            &p.directory,
            "12345",
            "27020",
        ] {
            assert!(!prompt.contains(secret), "leaked {secret}");
        }
        assert!(prompt.contains("TheIsland_WP"));
        assert!(prompt.contains("\"language\":\"es\""));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn response_rejects_unknown_duplicate_out_of_range_and_secret_settings() {
        let (root, p) = fixture();
        let current = config::read(&p).unwrap();
        assert!(validate_answer(&answer().to_string(), &current).is_ok());
        for key in [
            "ServerAdminPassword",
            "OverrideOfficialDifficulty",
            "DifficultyOffset",
            "MaxDifficulty",
            "Unknown",
        ] {
            let mut a = answer();
            a["changes"][0]["key"] = json!(key);
            assert!(validate_answer(&a.to_string(), &current).is_err());
        }
        for value in [json!(-1), json!(1000000), json!("3"), json!(true)] {
            let mut a = answer();
            a["changes"][0]["value"] = value;
            assert!(validate_answer(&a.to_string(), &current).is_err());
        }
        let mut a = answer();
        let duplicate = a["changes"][0].clone();
        a["changes"]
            .as_array_mut()
            .unwrap()
            .push(duplicate);
        assert!(validate_answer(&a.to_string(), &current).is_err());
        for url in [
            "javascript:alert(1)",
            "http://example.com",
            "https://user:password@example.com",
        ] {
            let mut a = answer();
            a["sources"] = json!([{"label":"source","url":url}]);
            assert!(validate_answer(&a.to_string(), &current).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test]
    async fn preparing_draft_never_writes_and_rejects_stale_profile_or_ini() {
        let (root, p) = fixture();
        let current = config::read(&p).unwrap();
        let bridge = Bridge::new();
        let answer = validate_answer(&answer().to_string(), &current).unwrap();
        bridge.request.lock().await.proposal = Some(Proposal {
            id: "proposal".into(),
            profile_id: p.id.clone(),
            fingerprint: profile_hash(&p),
            hashes: current["hashes"].clone(),
            language: Language::En,
            answer,
            preview: json!({}),
        });
        let draft = bridge.draft(&p, "proposal").await.unwrap();
        assert_eq!(draft["changes"]["TamingSpeedMultiplier"], 3);
        assert_eq!(config::read(&p).unwrap()["hashes"], current["hashes"]);
        let mut changed = p.clone();
        changed.map = "ScorchedEarth_WP".into();
        assert!(bridge.draft(&changed, "proposal").await.is_err());
        let ini = crate::model::ini_path(&p, "GameUserSettings.ini").unwrap();
        std::fs::write(ini, "[ServerSettings]\nTamingSpeedMultiplier=2\n").unwrap();
        assert!(bridge.draft(&p, "proposal").await.is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn callback_and_model_validation_are_strict() {
        let login = "https://oauth.account.jetbrains.com/auth?redirect_uri=http%3A%2F%2Flocalhost%3A54321%2Fcallback&state=expected";
        assert!(
            checked_callback(
                login,
                "http://localhost:54321/callback?code=x&state=expected"
            )
            .is_some()
        );
        for url in [
            "http://localhost:54321/callback?code=x&state=wrong",
            "http://example.com:54321/callback?code=x&state=expected",
            "http://localhost:54322/callback?code=x&state=expected",
        ] {
            assert!(checked_callback(login, url).is_none());
        }
        assert!(
            parse_recipe_result(&json!({"result":"ok","llmUsage":[{"model":"junie-lite"}]}))
                .is_ok()
        );
        assert!(
            parse_recipe_result(&json!({"result":"ok","llmUsage":[{"model":"other"}]})).is_err()
        );
        assert!(login_url("ACP[authenticate]: https://evil.example/auth").is_none());
    }
}
