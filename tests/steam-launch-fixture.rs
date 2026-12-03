//! Fake SteamCMD: writes tiny manifests, never downloads game data.
use std::{env, fs, path::PathBuf};
fn main() {
    let root = PathBuf::from(env::var_os("ARK_PANEL_STEAM_FIXTURE").unwrap());
    let args: Vec<String> = env::args().skip(1).collect();
    let build = fs::read_to_string(root.join("public-build.txt")).unwrap();
    println!(
        "\"2430930\" {{ \"depots\" {{ \"branches\" {{ \"public\" {{ \"buildid\" \"{build}\" }} }} }} }}"
    );
    if args.iter().any(|a| a == "+app_update") {
        fs::write(root.join("update-requested"), b"true").unwrap();
        if root.join("fail-update").exists() {
            std::process::exit(1);
        }
        let at = args.iter().position(|a| a == "+force_install_dir").unwrap();
        let dir = PathBuf::from(&args[at + 1]);
        if dir.join("fail-update").exists() {
            std::process::exit(1);
        }
        fs::create_dir_all(dir.join("steamapps")).unwrap();
        fs::write(dir.join("steamapps/appmanifest_2430930.acf"),format!("\"AppState\" {{ \"appid\" \"2430930\" \"buildid\" \"{build}\" \"StateFlags\" \"4\" }}")).unwrap();
        fs::create_dir_all(dir.join("ShooterGame/Binaries/Win64")).unwrap();
        fs::copy(
            root.join("ark-fixture.exe"),
            dir.join("ShooterGame/Binaries/Win64/ArkAscendedServer.exe"),
        )
        .unwrap();
        println!("Success! App '2430930' fully installed.");
    }
}
