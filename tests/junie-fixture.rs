//! Deterministic CLI fixture, used only by junie-integration.cjs.
use std::io::{self, BufRead, Read, Write};
fn main() {
    if std::env::args().any(|s| s == "--acp") {
        for line in io::stdin().lock().lines() {
            let line = line.unwrap();
            let id = if line.contains("\"initialize\"") {
                1
            } else {
                2
            };
            let result = if id == 1 {
                r#"{"protocolVersion":1,"authMethods":[{"id":"jetbrains-account"}]}"#
            } else {
                "{}"
            };
            println!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{result}}}");
            io::stdout().flush().unwrap();
        }
    } else {
        let mut prompt = String::new();
        io::stdin().read_to_string(&mut prompt).unwrap();
        assert!(!prompt.contains("fixture-secret"));
        assert!(!prompt.contains("PRIVATE NAME"));
        std::thread::sleep(std::time::Duration::from_millis(400));
        println!(
            r#"{{"result":"{{\"summary\":\"Gentler taming\",\"changes\":[{{\"key\":\"TamingSpeedMultiplier\",\"value\":3,\"reason\":\"Shorter sessions\"}}],\"notes\":[],\"questions\":[],\"sources\":[]}}","llmUsage":[{{"model":"junie-lite"}}]}}"#
        );
    }
}
