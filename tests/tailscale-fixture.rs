//! Stand-in for Serve; never connects to the actual daemon.
use std::{env, fs, path::PathBuf};
fn main() {
    let root =
        PathBuf::from(env::var_os("ARK_PANEL_TAILSCALE_FIXTURE").expect("fixture directory"));
    let args: Vec<String> = env::args().skip(1).collect();
    if args == ["status", "--json"] {
        println!(r#"{{"BackendState":"Running","Self":{{"DNSName":"fixture.tailtest.ts.net."}}}}"#);
        return;
    }
    let state = root.join("serve-target.txt");
    if args == ["serve", "status", "--json"] {
        let target = fs::read_to_string(&state).unwrap_or_default();
        if target.is_empty() {
            println!(
                r#"{{"TCP":{{"443":{{"HTTPS":true}}}},"Web":{{"fixture.tailtest.ts.net:443":{{"Handlers":{{"/":{{"Proxy":"http://127.0.0.1:8080"}}}}}}}}}}"#
            );
        } else {
            println!(
                r#"{{"TCP":{{"443":{{"HTTPS":true}},"8443":{{"HTTPS":true}}}},"Web":{{"fixture.tailtest.ts.net:443":{{"Handlers":{{"/":{{"Proxy":"http://127.0.0.1:8080"}}}}}},"fixture.tailtest.ts.net:8443":{{"Handlers":{{"/":{{"Proxy":"{target}"}}}}}}}},"AllowFunnel":{{}}}}"#
            );
        }
        return;
    }
    if args.first().map(String::as_str) == Some("serve") && args.iter().any(|a| a == "--https=8443")
    {
        if args.last().map(String::as_str) == Some("off") {
            let _ = fs::remove_file(state);
        } else {
            let target = args.last().unwrap();
            assert!(target.starts_with("http://127.0.0.1:"));
            fs::write(state, target).unwrap();
        }
        println!("OK");
        return;
    }
    panic!("Unexpected fixture arguments: {args:?}");
}
