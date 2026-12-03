mod ark_admin_tests {
    use super::*;
    #[test]
    fn launch_prepares_rcon_once_and_keeps_existing_credentials() {
        let root=std::env::temp_dir().join(format!("ark-managed-rcon-{}",uuid::Uuid::new_v4()));
        let p=Profile{id:"managed".into(),name:"Server".into(),directory:root.to_string_lossy().into(),map:"TheIsland_WP".into(),game_port:7777,rcon_port:27020,mods:String::new()};
        ensure(&p).unwrap();let password=model::admin_password(&p).unwrap();assert_eq!(password.len(),64);
        let path=model::ini_path(&p,"GameUserSettings.ini").unwrap();let before=std::fs::read(&path).unwrap();ensure(&p).unwrap();assert_eq!(std::fs::read(&path).unwrap(),before);
        let current=read(&p).unwrap();save(&p,current["revision"].as_str().unwrap(),false,"custom-secret-123").unwrap();ensure(&p).unwrap();assert_eq!(model::admin_password(&p).unwrap(),"custom-secret-123");
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn admin_form_enables_rcon_preserves_ini_and_never_returns_password() {
        let root = std::env::temp_dir().join(format!("ark-admin-{}", uuid::Uuid::new_v4()));
        let p = Profile {
            id: "admin-fixture".into(),
            name: "Server".into(),
            directory: root.to_string_lossy().into(),
            map: "TheIsland_WP".into(),
            game_port: 7777,
            rcon_port: 27030,
            mods: String::new(),
        };
        let path = model::ini_path(&p, "GameUserSettings.ini").unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path,"[ServerSettings]\nUnknown=keep\nServerAdminPassword=old ; comment\n[Other]\nKey=value\n").unwrap();
        let before = read(&p).unwrap();
        let secret = "new-admin-secret!";
        let result = save(&p, before["revision"].as_str().unwrap(), true, secret).unwrap();
        assert!(!result.to_string().contains(secret));
        assert_eq!(result["admin"]["passwordSet"], true);
        assert_eq!(model::admin_password(&p).unwrap(), secret);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("RCONPort=27030"));
        assert!(text.contains("Unknown=keep"));
        assert!(text.contains("[Other]\nKey=value"));
        assert!(save(&p, before["revision"].as_str().unwrap(), false, "").is_err());
        let revision = result["admin"]["revision"].as_str().unwrap();
        for invalid in ["short", "bad\nRCONEnabled=True", "12345678 ;comment"] {
            assert!(save(&p, revision, true, invalid).is_err());
        }
        save(&p, revision, false, "").unwrap();
        assert!(!read(&p).unwrap()["enabled"].as_bool().unwrap());
        assert!(std::fs::read_to_string(path).unwrap().contains(secret));
        std::fs::remove_dir_all(root).unwrap();
    }
}
