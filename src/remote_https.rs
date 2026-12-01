//! Private HTTPS is terminated by Tailscale Serve, on a dedicated loopback ingress.
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    pub dns: String,
    pub port: u16,
    pub proxy_port: u16,
}
impl Config {
    pub fn authority(&self) -> String {
        if self.port == 443 {
            self.dns.clone()
        } else {
            format!("{}:{}", self.dns, self.port)
        }
    }
    pub fn url(&self) -> String {
        format!("https://{}", self.authority())
    }
    fn target(&self) -> String {
        format!("http://127.0.0.1:{}", self.proxy_port)
    }
}
async fn cli(args: &[String]) -> Result<String, String> {
    let exe = std::env::var_os("ARK_PANEL_TAILSCALE_EXE")
        .unwrap_or_else(|| std::ffi::OsString::from(r"C:\Program Files\Tailscale\tailscale.exe"));
    let mut command = tokio::process::Command::new(exe);
    command.args(args).kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let output = tokio::time::timeout(std::time::Duration::from_secs(30), command.output())
        .await.map_err(|_| "Tailscale : délai dépassé. Activez HTTPS dans l’administration Tailscale puis réessayez.".to_string())?
        .map_err(|e| format!("Tailscale indisponible : {e}"))?;
    if !output.status.success() {
        // Do not return CLI output: it can contain account names or authorization URLs.
        return Err("Tailscale Serve indisponible. Connectez Tailscale et activez les certificats HTTPS dans l’administration du tailnet, puis réessayez depuis le panneau local.".into());
    }
    String::from_utf8(output.stdout).map_err(|_| "Réponse Tailscale invalide.".into())
}
async fn status() -> Result<Value, String> {
    serde_json::from_str(&cli(&["serve".into(), "status".into(), "--json".into()]).await?)
        .map_err(|_| "Configuration Tailscale Serve illisible.".into())
}
pub fn owned(value: &Value, cfg: &Config) -> bool {
    value["Web"][format!("{}:{}", cfg.dns, cfg.port)]["Handlers"]["/"]["Proxy"]
        .as_str()
        .is_some_and(|s| s.trim_end_matches('/') == cfg.target())
}
fn funnel(value: &Value, port: u16) -> bool {
    value["AllowFunnel"].as_object().is_some_and(|m| {
        m.iter()
            .any(|(k, v)| v == true && k.ends_with(&format!(":{port}")))
    })
}
pub async fn prepare(previous: Option<&Config>, proxy_port: u16) -> Result<Config, String> {
    let node: Value = serde_json::from_str(&cli(&["status".into(), "--json".into()]).await?)
        .map_err(|_| "État Tailscale illisible.".to_string())?;
    let dns = node["Self"]["DNSName"]
        .as_str()
        .unwrap_or("")
        .trim_end_matches('.');
    if node["BackendState"] != "Running"
        || !dns.ends_with(".ts.net")
        || dns.len() > 253
        || !dns
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'))
    {
        return Err("Connectez Tailscale et activez MagicDNS / HTTPS dans votre tailnet.".into());
    }
    let current = status().await?;
    let port = previous
        .filter(|p| p.dns == dns && owned(&current, p) && !funnel(&current, p.port))
        .map(|p| p.port)
        .or_else(|| {
            [443u16, 8443, 10000].into_iter().find(|p| {
                current["TCP"][p.to_string()].is_null()
                    && !current["Web"]
                        .as_object()
                        .is_some_and(|m| m.keys().any(|k| k.ends_with(&format!(":{p}"))))
                    && !funnel(&current, *p)
            })
        })
        .ok_or(
            "Les ports HTTPS Tailscale sont déjà utilisés. Aucun service existant n’a été modifié.",
        )?;
    Ok(Config {
        dns: dns.into(),
        port,
        proxy_port,
    })
}
pub async fn enable(cfg: &Config) -> Result<(), String> {
    cli(&[
        "serve".into(),
        "--bg".into(),
        "--yes".into(),
        format!("--https={}", cfg.port),
        cfg.target(),
    ])
    .await?;
    let current = status().await?;
    if !owned(&current, cfg)
        || funnel(&current, cfg.port)
        || current["TCP"][cfg.port.to_string()]["HTTPS"] != true
    {
        return Err(
            "La route HTTPS privée n’a pas pu être vérifiée. Aucun accès HTTP distant autorisé."
                .into(),
        );
    }
    Ok(())
}
pub async fn disable(cfg: &Config) -> Result<(), String> {
    let current = status().await?;
    if !owned(&current, cfg) {
        return Ok(());
    }
    let handlers = &current["Web"][format!("{}:{}", cfg.dns, cfg.port)]["Handlers"];
    if handlers.as_object().is_none_or(|m| m.len() != 1) {
        return Err("Ce port Tailscale héberge aussi un autre service. Retirez uniquement la route du panneau dans Tailscale Serve.".into());
    }
    cli(&[
        "serve".into(),
        format!("--https={}", cfg.port),
        "off".into(),
    ])
    .await?;
    Ok(())
}
