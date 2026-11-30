mod trash_tests {
    use super::*;
    fn fixture() -> (PathBuf, Profile) {
        let root = std::env::temp_dir().join(format!("ark-trash-{}", uuid::Uuid::new_v4()));
        let p = Profile {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Server".into(),
            directory: root.join("server").to_string_lossy().into(),
            map: "TheIsland_WP".into(),
            game_port: 7777,
            rcon_port: 27020,
            mods: String::new(),
        };
        fs::create_dir_all(root.join("data")).unwrap();
        fs::create_dir_all(&p.directory).unwrap();
        fs::write(Path::new(&p.directory).join("world.ark"), [1u8; 1024]).unwrap();
        (root, p)
    }
    #[test]
    fn soft_delete_preserves_files_and_empty_removes_only_owned_data() {
        let (root, p) = fixture();
        let data = root.join("data");
        let backup = data.join("backups").join(&p.id);
        fs::create_dir_all(&backup).unwrap();
        fs::write(backup.join("save.ark"), [2u8; 2048]).unwrap();
        fs::create_dir_all(data.join("backups/other")).unwrap();
        fs::write(data.join("backups/other/keep"), b"safe").unwrap();
        let mut store = Store::default();
        store.add(&p).unwrap();
        store.persist(&data).unwrap();
        assert!(Path::new(&p.directory).exists());
        let loaded = Store::load(&data).unwrap();
        assert!(loaded.reserved(&p).is_err());
        assert_eq!(scan_profile(&data, &p).unwrap().bytes, 3072);
        let bytes = erase(&loaded.entries[0], &data, &[]).unwrap();
        assert_eq!(bytes, 3072);
        assert!(!Path::new(&p.directory).exists());
        assert!(!backup.exists());
        assert!(data.join("backups/other/keep").exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn changed_directory_identity_and_active_overlap_prevent_erasure() {
        let (root, p) = fixture();
        let data = root.join("data");
        let mut s = Store::default();
        s.add(&p).unwrap();
        assert!(erase(&s.entries[0], &data, std::slice::from_ref(&p)).is_err());
        let old = root.join("old-server");
        fs::rename(&p.directory, &old).unwrap();
        fs::create_dir_all(&p.directory).unwrap();
        fs::write(
            Path::new(&p.directory).join("foreign.txt"),
            b"do not delete",
        )
        .unwrap();
        assert!(erase(&s.entries[0], &data, &[]).is_err());
        assert!(Path::new(&p.directory).join("foreign.txt").exists());
        assert!(old.join("world.ark").exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn interrupted_deletion_remains_visible_and_cannot_look_restorable() {
        let (root, p) = fixture();
        let data = root.join("data");
        let mut s = Store::default();
        s.add(&p).unwrap();
        s.entries[0].phase = "deleting".into();
        s.persist(&data).unwrap();
        let recovered = Store::load(&data).unwrap();
        assert_eq!(recovered.entries[0].phase, "failed");
        assert!(recovered.entries[0].error.is_some());
        assert!(Path::new(&p.directory).exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[cfg(windows)]
    #[test]
    fn links_cannot_escape_the_server_tree() {
        use std::os::windows::fs::symlink_dir;
        let (root, p) = fixture();
        let external = root.join("external");
        fs::create_dir_all(&external).unwrap();
        fs::write(external.join("keep.txt"), b"safe").unwrap();
        let link = Path::new(&p.directory).join("linked");
        if symlink_dir(&external, &link).is_ok() {
            assert!(scan(&p.directory).is_err());
            let mut store = Store::default();
            store.add(&p).unwrap();
            assert!(erase(&store.entries[0], &root.join("data"), &[]).is_err());
            assert!(external.join("keep.txt").exists());
            fs::remove_dir(&link).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }
}
