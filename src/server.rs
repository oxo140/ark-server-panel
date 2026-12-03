use crate::{
    manager::{Manager, copy_tree, hash_tree},
    model::{self, Profile, Settings},
    updates::{self, UpdateStatus},
};
use axum::{
    Extension, Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::sync::{Mutex, Notify};

pub struct Core {
    trash: crate::trash::Store,
    trash_operation: Value,
    settings: Settings,
    manager: Manager,
    operations: HashMap<String, Value>,
    updates: UpdateStatus,
    steam_install: Value,
    health: HashMap<String, Value>,
}
pub struct App {
    bulk: Mutex<Value>,
    bulk_busy: AtomicBool,
    public_version: Mutex<()>,
    auth: Arc<crate::auth::Auth>,
    remote: RemoteAccess,
    junie: Arc<crate::junie::Bridge>,
    core: Mutex<Core>,
    data: PathBuf,
    token: String,
    host: String,
    shutdown: Notify,
    update_busy: AtomicBool,
    steam_busy: AtomicBool,
    metrics: crate::metrics::Metrics,
}
#[derive(Default)]
struct RemoteAccess {
    tasks: Mutex<Vec<tokio::task::JoinHandle<()>>>,
    hosts: std::sync::RwLock<Vec<String>>,
    enabled: AtomicBool,
    https: std::sync::RwLock<Option<crate::remote_https::Config>>,
}
#[derive(Clone, Copy, Default)]
struct HttpsIngress(bool);
type Shared = Arc<App>;
fn failure(message: impl ToString) -> (StatusCode, Json<Value>) {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({"error":message.to_string()})),
    )
}
fn field<'a>(value: &'a Value, name: &str) -> Result<&'a str, String> {
    value[name]
        .as_str()
        .ok_or_else(|| format!("Champ manquant : {name}"))
}
fn equal(a: &str, b: &str) -> bool {
    use sha2::{Digest, Sha256};
    let a = Sha256::digest(a.as_bytes());
    let b = Sha256::digest(b.as_bytes());
    a.iter()
        .zip(b.iter())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}
fn trusted_origin(app: &App, headers: &HeaderMap) -> Result<(), String> {
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if host != app.host
        && !app
            .remote
            .hosts
            .read()
            .map_err(|e| e.to_string())?
            .iter()
            .any(|h| h == host)
    {
        return Err("Adresse du panneau refusée.".into());
    }
    if let Some(origin) = headers.get(header::ORIGIN)
        && origin.to_str().ok() != Some(&format!("http://{host}"))
    {
        return Err("Origine de requête refusée.".into());
    }
    if headers
        .get("sec-fetch-site")
        .is_some_and(|v| v == "cross-site")
    {
        return Err("Origine de requête refusée.".into());
    }
    Ok(())
}
fn local_key(app: &App, headers: &HeaderMap, peer: std::net::SocketAddr) -> bool {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    peer.ip().is_loopback() && equal(bearer, &app.token)
}
fn cookie(headers: &HeaderMap) -> &str {
    headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
}
fn has_origin(headers: &HeaderMap) -> bool {
    headers.contains_key(header::ORIGIN)
}
fn authorized(app: &App, headers: &HeaderMap, peer: std::net::SocketAddr) -> Result<(), String> {
    trusted_origin(app, headers)?;
    if local_key(app, headers, peer) || (has_origin(headers) && app.auth.session(cookie(headers))) {
        return Ok(());
    }
    Err("Connexion requise. Saisissez votre identifiant et votre mot de passe.".into())
}
fn secure(response: impl IntoResponse, content_type: Option<&'static str>) -> Response {
    let mut response = response.into_response();
    let headers = response.headers_mut();
    headers.insert("x-content-type-options", "nosniff".parse().unwrap());
    headers.insert("referrer-policy", "no-referrer".parse().unwrap());
    headers.insert("cache-control", "no-store".parse().unwrap());
    headers.insert("content-security-policy","default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'".parse().unwrap());
    if let Some(value) = content_type {
        headers.insert(header::CONTENT_TYPE, value.parse().unwrap());
    }
    response
}
async fn api(
    State(app): State<Shared>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    Extension(ingress): Extension<HttpsIngress>,
    headers: HeaderMap,
    Json(input): Json<Value>,
) -> Response {
    let authority = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let https_config = app.remote.https.read().unwrap().clone();
    let secure_proxy = ingress.0
        && peer.ip().is_loopback()
        && https_config
            .as_ref()
            .is_some_and(|c| c.authority() == authority);
    let origin_ok = if ingress.0 {
        secure_proxy
            && headers
                .get(header::ORIGIN)
                .is_none_or(|o| o.to_str().ok() == Some(&format!("https://{authority}")))
            && !headers
                .get("sec-fetch-site")
                .is_some_and(|v| v == "cross-site")
    } else {
        trusted_origin(&app, &headers).is_ok()
    };
    if !origin_ok {
        return secure(
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error":"Origine de requête refusée."})),
            ),
            None,
        );
    }
    let local_http = !ingress.0
        && peer.ip().is_loopback()
        && authority.split(':').next().is_some_and(|h| {
            h.parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback())
        });
    let login_allowed = secure_proxy || local_http;
    if input["action"] == "authStatus" {
        let mut info = app.auth.info(false);
        info["language"] = serde_json::to_value(app.core.lock().await.settings.language).unwrap();
        info["loginAllowed"] = json!(login_allowed);
        info["httpsUrl"] = json!(https_config.map(|c| c.url()));
        return secure(Json(info), None);
    }
    if !login_allowed {
        return secure(
            (
                StatusCode::UPGRADE_REQUIRED,
                Json(
                    json!({"error":"HTTPS requis pour l’accès distant. Ouvrez le lien HTTPS Tailscale depuis les paramètres du panneau local."}),
                ),
            ),
            None,
        );
    }
    if input["action"] == "login" {
        if !has_origin(&headers) {
            return secure(
                (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"error":"Origine de connexion requise."})),
                ),
                None,
            );
        }
        let result = async {
            let username = field(&input, "username")?.to_string();
            let password = field(&input, "password")?.to_string();
            if secure_proxy {
                app.auth.login_https(peer.ip(), username, password).await
            } else {
                app.auth.login(peer.ip(), username, password).await
            }
        }
        .await;
        return match result {
            Ok(cookie) => {
                let mut r = secure(Json(json!({"message":"Connexion réussie."})), None);
                r.headers_mut()
                    .insert(header::SET_COOKIE, cookie.parse().unwrap());
                r
            }
            Err(e) => secure((StatusCode::UNAUTHORIZED, Json(json!({"error":e}))), None),
        };
    }
    let access = if secure_proxy {
        if has_origin(&headers) && app.auth.session_https(cookie(&headers)) {
            Ok(())
        } else {
            Err("Connexion requise. Saisissez votre identifiant et votre mot de passe.".into())
        }
    } else {
        authorized(&app, &headers, peer)
    };
    if let Err(e) = access {
        return secure((StatusCode::UNAUTHORIZED, Json(json!({"error":e}))), None);
    }
    if input["action"] == "authInfo" {
        return secure(Json(app.auth.info(true)), None);
    }
    if input["action"] == "logout" {
        let result = app.auth.logout(cookie(&headers));
        let mut r = secure(
            result
                .map(|_| Json(json!({"message":"Déconnexion effectuée."})))
                .map_err(failure),
            None,
        );
        r.headers_mut().insert(
            header::SET_COOKIE,
            crate::auth::CLEAR_COOKIE.parse().unwrap(),
        );
        return r;
    }
    if input["action"] == "saveAccount" {
        if app.update_busy.load(Ordering::SeqCst) {
            return secure(failure("Mise à jour du panneau en cours."), None);
        }
        let result = async {
            app.auth
                .save_account(
                    field(&input, "username")?.into(),
                    field(&input, "password")?.into(),
                    input["currentPassword"].as_str().unwrap_or("").into(),
                )
                .await
        }
        .await;
        let ok = result.is_ok();
        let mut r = secure(result.map(Json).map_err(failure), None);
        if ok {
            r.headers_mut().insert(
                header::SET_COOKIE,
                crate::auth::CLEAR_COOKIE.parse().unwrap(),
            );
        }
        return r;
    }
    let result = dispatch(app, input).await.map(Json).map_err(failure);
    secure(result, None)
}
pub fn router(app: Shared) -> Router {
    router_ingress(app, HttpsIngress(false))
}
fn router_ingress(app: Shared, ingress: HttpsIngress) -> Router {
    Router::new()
        .route("/trash.js",get(||async{secure(include_str!("../web/trash.js"),Some("application/javascript; charset=utf-8"))}))
        .route("/clusters.js",get(||async{secure(include_str!("../web/clusters.js"),Some("application/javascript; charset=utf-8"))}))
        .route("/junie.js",get(||async{secure(include_str!("../web/junie.js"),Some("application/javascript; charset=utf-8"))}))
        .route("/i18n.js",get(||async{secure(format!("window.ARK_TRANSLATIONS={};\n{}",include_str!("../web/translations.json"),include_str!("../web/i18n.js")),Some("application/javascript; charset=utf-8"))}))
        .route("/tailscale-qr.svg",get(||async{secure(crate::tailscale::download_qr(),Some("image/svg+xml; charset=utf-8"))}))
        .route("/",get(||async{secure(Html(include_str!("../web/index.html")),None)}))
        .route("/bulk.js",get(||async{secure(include_str!("../web/bulk.js"),Some("application/javascript; charset=utf-8"))}))
        .route("/library.js",get(||async{secure(include_str!("../web/library.js"),Some("application/javascript; charset=utf-8"))}))
        .route("/transfer.js",get(||async{secure(include_str!("../web/transfer.js"),Some("application/javascript; charset=utf-8"))}))
        .route("/app.js",get(||async{secure(include_str!("../web/app.js"),Some("application/javascript; charset=utf-8"))}))
        .route("/history.js",get(||async{secure(include_str!("../web/history.js"),Some("application/javascript; charset=utf-8"))}))
        .route("/style.css",get(||async{secure(include_str!("../web/style.css"),Some("text/css; charset=utf-8"))}))
        .route("/health",get(||async{secure(Json(json!({"ok":true,"revision":updates::REVISION,"boot":std::env::var("ARK_PANEL_BOOT").unwrap_or_default()})),None)}))
        .route("/api",post(api)).layer(DefaultBodyLimit::max(2*1024*1024)).layer(Extension(ingress)).with_state(app)
}
pub async fn serve() -> Result<(), String> {
    let bind = std::env::var("ARK_PANEL_BIND").unwrap_or("127.0.0.1".into());
    let address: std::net::Ipv4Addr = bind
        .parse()
        .map_err(|_| "ARK_PANEL_BIND doit être une IPv4 explicite.".to_string())?;
    if !address.is_loopback()
        && !(address.octets()[0] == 100 && (64..=127).contains(&address.octets()[1]))
    {
        return Err(
            "La V1 écoute uniquement sur loopback ou une IP Tailscale 100.64.0.0/10.".into(),
        );
    }
    let port = std::env::var("ARK_PANEL_PORT")
        .unwrap_or("3080".into())
        .parse::<u16>()
        .map_err(|e| e.to_string())?;
    let listener = tokio::net::TcpListener::bind((address, port))
        .await
        .map_err(|e| format!("Impossible d’ouvrir le panneau : {e}"))?;
    let data = model::data_dir();
    fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    let key = data.join("access-key.txt");
    let token = match fs::read_to_string(&key) {
        Ok(t) => t.trim().to_string(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let t = format!(
                "{}{}",
                uuid::Uuid::new_v4().simple(),
                uuid::Uuid::new_v4().simple()
            );
            fs::write(&key, &t).map_err(|e| e.to_string())?;
            t
        }
        Err(e) => return Err(e.to_string()),
    };
    if token.len() < 32 {
        return Err("Clé d’accès locale invalide.".into());
    }
    let settings: Settings = model::load(&data.join("settings.json"))?;
    let app = Arc::new(App {
        bulk: Mutex::new(Value::Null),
        bulk_busy: AtomicBool::new(false),
        public_version: Mutex::new(()),
        auth: Arc::new(crate::auth::Auth::new(&data)?),
        remote: RemoteAccess::default(),
        junie: Arc::new(crate::junie::Bridge::new()),
        core: Mutex::new(Core {
            settings,
            manager: Manager::new(data.clone())?,
            operations: HashMap::new(),
            updates: UpdateStatus {
                current_version: updates::VERSION.into(),
                current_sha: updates::REVISION.into(),
                ..Default::default()
            },
            steam_install: Value::Null,
            health: HashMap::new(),
            trash: crate::trash::Store::load(&data)?,
            trash_operation: Value::Null,
        }),
        data: data.clone(),
        token,
        host: format!("{address}:{port}"),
        shutdown: Notify::new(),
        update_busy: AtomicBool::new(false),
        steam_busy: AtomicBool::new(false),
        metrics: crate::metrics::start(data),
    });
    if !address.is_loopback() {
        let local = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|e| e.to_string())?;
        app.remote
            .hosts
            .write()
            .unwrap()
            .push(format!("127.0.0.1:{port}"));
        let service = router(app.clone());
        tokio::spawn(async move {
            let _ = axum::serve(
                local,
                service.into_make_service_with_connect_info::<std::net::SocketAddr>(),
            )
            .await;
        });
    }
    app.junie.resume(app.data.clone());
    let version_app = app.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        loop {
            let _ = automatic_versions(&version_app).await;
            tokio::time::sleep(std::time::Duration::from_secs(600)).await;
        }
    });
    let network: Value = model::load(&app.data.join("network.json"))?;
    if network["tailscale"] == true {
        let remote_app = app.clone();
        tokio::spawn(async move {
            if let Err(e) = configure_remote(remote_app, true).await {
                eprintln!("Accès Tailscale : {e}");
            }
        });
    }
    let background = app.clone();
    let health_app = app.clone();
    tokio::spawn(async move {
        loop {
            refresh_health(&health_app).await;
            tokio::time::sleep(std::time::Duration::from_secs(15)).await;
        }
    });
    let scheduled = app.clone();
    let daily = app.clone();
    tokio::spawn(async move {
        loop {
            {
                let c = daily.core.lock().await;
                for p in &c.settings.profiles {
                    let result = crate::tuning_save::read(&daily.data, p).and_then(|current| {
                        crate::tuning_backups::capture(&daily.data, p, &current)
                    });
                    if let Err(e) = result {
                        eprintln!("Sauvegarde quotidienne des réglages : {e}");
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
    });
    let autosaved = app.clone();
    tokio::spawn(async move {
        loop {
            apply_tuning_pending(&autosaved).await;
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        }
    });
    tokio::spawn(async move {
        loop {
            if let Err(e) = schedule_tick(&scheduled).await {
                eprintln!("Planification : {e}");
            }
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        }
    });
    tokio::spawn(async move {
        loop {
            let _ = update_check(&background).await;
            tokio::time::sleep(std::time::Duration::from_secs(12 * 60 * 60)).await;
        }
    });
    let shutdown = app.clone();
    if std::env::var("ARK_PANEL_NO_TRAY").is_err() {
        let tray_app = app.clone();
        let runtime = tokio::runtime::Handle::current();
        crate::tray::start(
            format!("http://127.0.0.1:{port}/#{}", app.token),
            Arc::new(move || {
                let app = tray_app.clone();
                runtime.spawn(async move {
                    if let Err(e) = dispatch(app, json!({"action":"quitPanel"})).await {
                        eprintln!("Fermeture refusée : {e}");
                    }
                });
            }),
        );
    }
    let cleanup = app.clone();
    axum::serve(
        listener,
        router(app).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown.shutdown.notified().await;
    })
    .await
    .map_err(|e| e.to_string())?;
    if cleanup.remote.enabled.load(Ordering::SeqCst) {
        let _ = configure_remote(cleanup, false).await;
    }
    std::process::exit(75)
}
async fn update_check(app: &Shared) -> Result<Value, String> {
    let repo = app.core.lock().await.settings.repository.clone();
    match updates::check(&repo).await {
        Ok(mut status) => {
            status.pending = app.data.join("pending-update.json").is_file();
            let value = serde_json::to_value(&status).unwrap();
            app.core.lock().await.updates = status;
            Ok(value)
        }
        Err(e) => {
            let mut core = app.core.lock().await;
            core.updates.error = Some(e.clone());
            core.updates.checked_at = Some(crate::now());
            core.updates.available = false;
            Err(e)
        }
    }
}
fn profile(core: &Core, id: &str) -> Result<Profile, String> {
    core.settings
        .profiles
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .ok_or("Profil introuvable.".into())
}
fn idle(core: &mut Core, p: &Profile) -> Result<(), String> {
    core.manager.discover(p);
    if core.manager.running(&p.id)
        || core.manager.busy(&p.id)
        || core
            .operations
            .get(&p.id)
            .and_then(|v| v["running"].as_bool())
            .unwrap_or(false)
    {
        return Err("Arrêter le serveur et attendre la fin des opérations.".into());
    }
    Ok(())
}
async fn dispatch(app: Shared, input: Value) -> Result<Value, String> {
    let action = field(&input, "action")?;
    if action == "listTuningPresets" {
        return crate::tuning_presets::list(&app.data);
    }
    if action == "saveTuningPreset" || action == "deleteTuningPreset" {
        if app.update_busy.load(Ordering::SeqCst) {
            return Err("Mise à jour du panneau en cours.".into());
        }
        let _guard = app.core.lock().await;
        if action == "saveTuningPreset" {
            return crate::tuning_presets::save(
                &app.data,
                input["presetId"].as_str(),
                field(&input, "name")?,
                &input["values"],
            );
        }
        return crate::tuning_presets::delete(&app.data, field(&input, "presetId")?);
    }
    if action == "bulkUpdateStatus" {
        return Ok(app.bulk.lock().await.clone());
    }
    if action == "reviewAllUpdates" || action == "updateAllServers" {
        if app.update_busy.load(Ordering::SeqCst)
            || app.steam_busy.load(Ordering::SeqCst)
            || app.bulk_busy.load(Ordering::SeqCst)
        {
            return Err("Une mise à jour groupée ou une installation est déjà en cours.".into());
        }
        let latest = latest_public(&app, 60).await?;
        let mut c = app.core.lock().await;
        if app.update_busy.load(Ordering::SeqCst) || app.steam_busy.load(Ordering::SeqCst) {
            return Err("Une installation est en cours.".into());
        }
        let (review, profiles) = bulk_plan(&mut c, &latest)?;
        if action == "reviewAllUpdates" {
            return Ok(review);
        }
        if review["token"].as_str() != Some(field(&input, "token")?) {
            return Err("La liste des serveurs ou des builds a changé. Rechargez l’aperçu.".into());
        }
        if profiles.is_empty() {
            return Err("Aucun serveur disponible à mettre à jour.".into());
        }
        if app.bulk_busy.swap(true, Ordering::SeqCst) {
            return Err("Une mise à jour groupée est déjà en cours.".into());
        }
        for p in &profiles {
            c.operations.insert(p.id.clone(),json!({"running":true,"kind":"bulkUpdate","message":"En attente de la mise à jour groupée…"}));
        }
        drop(c);
        *app.bulk.lock().await = json!({"running":true,"total":profiles.len(),"completed":0,"results":[],"message":"Mise à jour groupée en cours…"});
        let background = app.clone();
        let build = latest["buildId"].as_str().unwrap().to_string();
        tokio::spawn(async move {
            for p in profiles {
                background.core.lock().await.operations.insert(p.id.clone(),json!({"running":true,"kind":"bulkUpdate","message":"Sauvegarde / mise à jour du serveur…"}));
                let result = bulk_update_one(&background, &p, &build).await;
                let success = result.is_ok();
                let message = result.unwrap_or_else(|e| e);
                background.core.lock().await.operations.insert(p.id.clone(),json!({"running":false,"kind":"bulkUpdate","success":success,"message":message}));
                let mut status = background.bulk.lock().await;
                status["results"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"name":p.name,"success":success,"message":message}));
                status["completed"] = json!(status["results"].as_array().unwrap().len());
            }
            let mut status = background.bulk.lock().await;
            status["running"] = json!(false);
            status["message"] =
                json!("Mise à jour groupée terminée. Consultez le résultat de chaque serveur.");
            background.bulk_busy.store(false, Ordering::SeqCst);
        });
        return Ok(json!({"message":"Mise à jour groupée confirmée."}));
    }
    if action == "prepareStart" || action == "launchDecision" {
        let id = field(&input, "id")?;
        let mut c = app.core.lock().await;
        if app.update_busy.load(Ordering::SeqCst) || app.steam_busy.load(Ordering::SeqCst) {
            return Err("Une mise à jour est en cours.".into());
        }
        let p = c
            .settings
            .profiles
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or("Profil introuvable.")?;
        idle(&mut c, &p)?;
        if c.manager.running(id) {
            return Err("Le serveur est déjà actif.".into());
        }
        let decision = if action == "launchDecision" {
            let pending = c.operations.get(id).ok_or("Aucun lancement en attente.")?;
            if pending["needsDecision"] != true
                || pending["decisionToken"].as_str() != input["decisionToken"].as_str()
            {
                return Err("La proposition a changé. Relancez la vérification.".into());
            }
            let choice = field(&input, "choice")?;
            if !["installed", "update"].contains(&choice) {
                return Err("Choix de lancement invalide.".into());
            }
            if choice == "update" && pending["checkedBuild"].as_str().is_none() {
                return Err("Build public non vérifié. Réessayez le lancement.".into());
            }
            Some((choice.to_string(), pending["checkedBuild"].clone()))
        } else {
            None
        };
        c.operations.insert(id.into(),json!({"running":true,"kind":"prepareStart","message":if decision.as_ref().is_some_and(|(s,_)|s=="update"){"Mise à jour avant lancement…"}else{"Vérification automatique avant lancement…"}}));
        drop(c);
        let background = app.clone();
        tokio::spawn(async move {
            let result = launch_checked(&background, &p, decision).await;
            let mut c = background.core.lock().await;
            match result {
                Ok(value) => {
                    c.operations.insert(p.id.clone(), value);
                }
                Err(e) => {
                    c.operations.insert(
                        p.id.clone(),
                        json!({"running":false,"kind":"prepareStart","success":false,"message":e}),
                    );
                }
            }
        });
        return Ok(json!({"message":"Préparation du lancement en arrière-plan."}));
    }
    if action == "remoteStatus" {
        return Ok(remote_status(&app));
    }
    if action == "setRemoteAccess" {
        let enabled = input["enabled"]
            .as_bool()
            .ok_or("Choisir activer ou désactiver l’accès distant.")?;
        configure_remote(app.clone(), enabled).await?;
        model::save(&app.data.join("network.json"), &{
            let mut network: Value = model::load(&app.data.join("network.json"))?;
            network["tailscale"] = json!(enabled);
            network
        })?;
        return Ok(remote_status(&app));
    }
    match action {
        "junieStatus" => return Ok(app.junie.status().await),
        "junieConnect" => return app.junie.connect(&app.data).await,
        "junieDisconnect" => return app.junie.disconnect(&app.data).await,
        "junieInstall" => return app.junie.install(app.data.clone()).await,
        "junieCallback" => return app.junie.callback(field(&input, "url")?).await,
        "junieSuggest" | "junieDraft" => {
            let (p, language) = {
                let c = app.core.lock().await;
                (profile(&c, field(&input, "id")?)?, c.settings.language)
            };
            return if action == "junieSuggest" {
                app.junie.suggest(p, language, field(&input, "goal")?).await
            } else {
                let mut result = app.junie.draft(&p, field(&input, "proposalId")?).await?;
                result["tuning"] = crate::tuning_save::read(&app.data, &p)?;
                Ok(result)
            };
        }
        _ => {}
    }
    if action == "setLanguage" {
        let language: model::Language = serde_json::from_value(input["language"].clone())
            .map_err(|_| "Language must be en, fr or es.".to_string())?;
        let mut core = app.core.lock().await;
        let mut next = core.settings.clone();
        next.language = language;
        model::save(&app.data.join("settings.json"), &next)?;
        core.settings = next;
        return Ok(json!({"language":language}));
    }
    if action == "tailscaleStatus" {
        let addresses: Vec<_> = crate::connections::candidates()
            .into_iter()
            .filter(|a| a["rank"] == 0)
            .collect();
        return Ok(
            json!({"detected":!addresses.is_empty(),"addresses":addresses,"downloadUrl":crate::tailscale::DOWNLOAD_URL}),
        );
    }
    if action == "startupStatus" {
        let mut value = crate::startup::status();
        value["trayActive"] = json!(crate::tray::active());
        return Ok(value);
    }
    if action == "setStartup" {
        return crate::startup::configure(
            &app.data,
            input["enabled"]
                .as_bool()
                .ok_or("Choix de démarrage requis")?,
        );
    }
    if action == "quitPanel" {
        let mut core = app.core.lock().await;
        if app.update_busy.load(Ordering::SeqCst)
            || app.steam_busy.load(Ordering::SeqCst)
            || core.manager.any_busy()
            || core.operations.values().any(|v| v["running"] == true)
        {
            return Err(
                "Une opération est en cours. Attendez sa fin pour quitter le panneau.".into(),
            );
        }
        let cleanup = app.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            if cleanup.remote.enabled.load(Ordering::SeqCst) {
                let _ = configure_remote(cleanup, false).await;
            }
            crate::tray::stop();
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            std::process::exit(0);
        });
        return Ok(json!({"message":"Fermeture du panneau. Les serveurs ARK restent actifs."}));
    }
    if action == "metrics" {
        return Ok(app
            .metrics
            .read()
            .map_err(|_| "Mesures indisponibles")?
            .clone());
    }
    if action == "browseDirectory" {
        let initial = input["initial"].as_str().unwrap_or("").to_string();
        let selected =
            tokio::task::spawn_blocking(move || crate::steamcmd::pick_directory(&initial))
                .await
                .map_err(|e| e.to_string())??;
        return Ok(json!({"directory":selected,"cancelled":selected.is_none()}));
    }
    if action == "catalog" {
        return Ok(json!({"maps":crate::catalog::MAPS,"mapCatalogDate":"2026-11-23"}));
    }
    if action == "steamcmdStatus" {
        let mut core = app.core.lock().await;
        let configured = input["path"].as_str().unwrap_or(&core.settings.steamcmd);
        let mut result = crate::steamcmd::status(configured, &app.data);
        let init_job = core.manager.job_status("_steamcmd");
        result["installing"] =
            json!(app.steam_busy.load(Ordering::SeqCst) || init_job["running"] == true);
        result["installation"] = if (core.steam_install["phase"] == "init"
            || core.steam_install.is_null())
            && init_job.is_object()
            && !app.steam_busy.load(Ordering::SeqCst)
        {
            init_job
        } else {
            core.steam_install.clone()
        };
        result["logs"] = json!(crate::console::tail(
            &crate::manager::steam_log_path(&app.data, "_steamcmd"),
            64 * 1024
        ));
        result["progress"] = crate::progress::progress(
            result["logs"].as_str().unwrap_or(""),
            &result["installation"],
        );
        return Ok(result);
    }
    if action == "installSteamcmd" {
        if app.update_busy.load(Ordering::SeqCst) {
            return Err("Attendre la fin de la mise à jour du panneau.".into());
        }
        let directory = if let Some(dir) = input["directory"].as_str() {
            PathBuf::from(dir)
        } else {
            crate::steamcmd::managed_path(&app.data)
                .parent()
                .unwrap()
                .to_path_buf()
        };
        crate::steamcmd::validate_directory(&directory)?;
        let app_data = app.data.canonicalize().unwrap_or(app.data.clone());
        let chosen = directory.canonicalize().unwrap_or(directory.clone());
        if chosen == app_data || app_data.starts_with(&chosen) {
            return Err("Choisissez un sous-dossier dédié à SteamCMD, distinct de la racine des données du panneau.".into());
        }
        let visible = false;
        if app.steam_busy.swap(true, Ordering::SeqCst) {
            return Err("SteamCMD est déjà en cours de téléchargement.".into());
        }
        {
            let mut core = app.core.lock().await;
            if core.manager.any_busy() {
                app.steam_busy.store(false, Ordering::SeqCst);
                return Err(
                    "Attendre la fin des installations de serveurs avant de modifier SteamCMD."
                        .into(),
                );
            }
            let normalized = |p: &Path| p.to_string_lossy().replace('/', "\\").to_lowercase();
            let chosen = PathBuf::from(normalized(&directory));
            if core.settings.profiles.iter().any(|p| {
                let server = PathBuf::from(normalized(Path::new(&p.directory)));
                chosen.starts_with(&server) || server.starts_with(&chosen)
            }) {
                app.steam_busy.store(false, Ordering::SeqCst);
                return Err(
                    "Le dossier SteamCMD doit être distinct des dossiers de serveurs.".into(),
                );
            }
            core.steam_install = json!({"running":true,"phase":"download","message":"Téléchargement de SteamCMD depuis Valve…"});
        }
        let background = app.clone();
        tokio::spawn(async move {
            let result = crate::steamcmd::download_to(&directory).await;
            let mut core = background.core.lock().await;
            let result = result.and_then(|path| {
                let mut next = core.settings.clone();
                next.steamcmd = path.to_string_lossy().into();
                model::save(&background.data.join("settings.json"), &next)?;
                core.settings = next;
                core.manager.steam_job(
                    "_steamcmd",
                    "init",
                    &path.to_string_lossy(),
                    None,
                    visible,
                )?;
                Ok(())
            });
            core.steam_install = json!({"running":result.is_ok(),"phase":if result.is_ok(){"init"}else{"failed"},"success":if result.is_ok(){Value::Null}else{json!(false)},"message":result.map(|_|"SteamCMD téléchargé. Initialisation en cours : consultez le terminal.".to_string()).unwrap_or_else(|e|e)});
            background.steam_busy.store(false, Ordering::SeqCst);
        });
        return Ok(
            json!({"message":"Téléchargement de SteamCMD démarré. Aucun serveur ARK ne sera installé sans votre confirmation."}),
        );
    }
    if action == "checkUpdates" {
        return update_check(&app).await;
    }
    if action == "installUpdate" {
        if std::env::var("ARK_PANEL_BOOT").is_err() {
            return Err("Relancer avec Ouvrir ARK Panel.vbs pour activer les mises à jour.".into());
        }
        if app.update_busy.swap(true, Ordering::SeqCst) {
            return Err("Une mise à jour est déjà en cours.".into());
        }
        let repo = {
            let mut core = app.core.lock().await;
            if app.steam_busy.load(Ordering::SeqCst)
                || core.manager.any_busy()
                || core.operations.values().any(|v| v["running"] == true)
            {
                app.update_busy.store(false, Ordering::SeqCst);
                return Err(
                    "Attendre la fin des opérations avant la mise à jour du panneau.".into(),
                );
            }
            core.settings.repository.clone()
        };
        let result = updates::prepare(&repo, &app.data).await;
        match result {
            Ok(_) => {
                app.core.lock().await.updates.pending = true;
                // Keep mutations locked until the supervised restart. The response is
                // delivered before shutting down HTTP; ARK processes are left running.
                app.update_busy.store(true, Ordering::SeqCst);
                let restarting = app.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    restarting.shutdown.notify_one();
                });
                Ok(
                    json!({"message":"Version téléchargée et vérifiée. Redémarrage automatique du panneau ; les serveurs ARK restent actifs.","restarting":true}),
                )
            }
            Err(e) => {
                app.update_busy.store(false, Ordering::SeqCst);
                Err(e)
            }
        }
    } else if action == "restartPanel" {
        let mut core = app.core.lock().await;
        if app.update_busy.load(Ordering::SeqCst)
            || app.steam_busy.load(Ordering::SeqCst)
            || core.manager.any_busy()
            || core.operations.values().any(|v| v["running"] == true)
        {
            return Err("Une opération est en cours.".into());
        }
        if !app.data.join("pending-update.json").is_file() {
            return Err("Aucune mise à jour préparée.".into());
        }
        let app = app.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            app.shutdown.notify_one();
        });
        Ok(json!({"message":"Redémarrage du panneau ; les processus ARK restent en cours."}))
    } else {
        let mut core = app.core.lock().await;
        if action == "status" {
            let connections = crate::connections::load(&app.data)?;
            let candidates = crate::connections::candidates();
            let profiles = core.settings.profiles.clone();
            let mut rows = vec![];
            for p in profiles {
                core.manager.discover(&p);
                let running = core.manager.running(&p.id);
                let resources = core.manager.identities.get(&p.id).and_then(|identity| {
                    let metrics = app.metrics.read().ok()?;
                    let entry = &metrics["processes"][identity.pid.to_string()];
                    (running && entry["startTime"].as_u64() == Some(identity.start))
                        .then(|| entry.clone())
                });
                let job = core.manager.job_status(&p.id);
                let progress = crate::progress::progress(
                    &if job["running"] == true {
                        crate::console::tail(
                            &crate::manager::steam_log_path(&app.data, &p.id),
                            64 * 1024,
                        )
                    } else {
                        String::new()
                    },
                    &job,
                );
                let connection = crate::connections::effective(
                    connections.get(&p.id).cloned().unwrap_or_default(),
                    &candidates,
                );
                let version = crate::versions::view(&app.data, &p, &job);
                let operation = core.operations.get(&p.id).cloned();
                let health = core
                    .health
                    .get(&p.id)
                    .filter(|h| {
                        core.manager
                            .identities
                            .get(&p.id)
                            .is_some_and(|i| h["pid"] == i.pid && h["started"] == i.start)
                    })
                    .cloned()
                    .unwrap_or(Value::Null);
                rows.push(json!({"profile":p,"storage":core.trash.active_sizes.get(&p.id).filter(|s|s.directory==p.directory),"running":running,"resources":resources,"health":health,"job":job,"progress":progress,"connection":connection,"operation":operation,"serverVersion":version,"executablePresent":crate::manager::executable(&p).is_file()}));
            }
            return Ok(
                json!({"version":updates::VERSION,"revision":updates::REVISION,"profiles":rows,"settings":{"repository":core.settings.repository,"branch":core.settings.branch,"steamcmd":core.settings.steamcmd,"language":core.settings.language},"updates":core.updates,"updateBusy":app.update_busy.load(Ordering::SeqCst),"steamInstalling":app.steam_busy.load(Ordering::SeqCst),"dataDirectory":app.data,"lastUpdate":model::load::<Value>(&app.data.join("last-update.json")).unwrap_or(Value::Null)}),
            );
        }
        if app.update_busy.load(Ordering::SeqCst) {
            return Err("Mise à jour du panneau en cours.".into());
        }
        if action == "saveSettings" {
            if app.steam_busy.load(Ordering::SeqCst)
                || core.manager.any_busy()
                || core.operations.values().any(|v| v["running"] == true)
            {
                return Err(
                    "Attendre la fin de l’installation SteamCMD avant de modifier son chemin."
                        .into(),
                );
            }
            let repo = field(&input, "repository")?.trim();
            model::validate_repo(repo, "main")?;
            let steamcmd = field(&input, "steamcmd")?.trim();
            if !steamcmd.is_empty() && !crate::steamcmd::valid_executable(Path::new(steamcmd)) {
                return Err("SteamCMD : fichier introuvable ou exécutable Windows invalide. Vérifiez le chemin ou utilisez Télécharger SteamCMD.".into());
            }
            let mut next = core.settings.clone();
            next.repository = repo.into();
            next.steamcmd = steamcmd.into();
            model::save(&app.data.join("settings.json"), &next)?;
            core.settings = next;
            core.updates = UpdateStatus {
                current_version: updates::VERSION.into(),
                current_sha: updates::REVISION.into(),
                ..Default::default()
            };
            return Ok(json!({"message":"Paramètres enregistrés."}));
        }
        if action == "saveProfile" {
            let mut p: Profile = serde_json::from_value(input["profile"].clone())
                .map_err(|_| "Profil incomplet ou ports invalides.".to_string())?;
            if p.id.is_empty() {
                p.id = uuid::Uuid::new_v4().to_string();
            } else {
                let old = profile(&core, &p.id)?;
                idle(&mut core, &old)?;
                if old.directory != p.directory
                    && crate::cluster::load(&app.data)?
                        .iter()
                        .any(|g| g.members.contains(&p.id))
                {
                    return Err(
                        "Retirez le serveur de son cluster avant de changer son dossier.".into(),
                    );
                }
            }
            model::validate_profile(&p, &core.settings.profiles, &app.data)?;
            core.trash.reserved(&p)?;
            let mut next = core.settings.clone();
            next.profiles.retain(|o| o.id != p.id);
            next.profiles.push(p.clone());
            model::save(&app.data.join("settings.json"), &next)?;
            core.settings = next;
            core.operations.remove(&p.id);
            return Ok(
                json!({"message":"Profil enregistré. Aucun fichier de serveur existant n’a été modifié.","profile":p}),
            );
        }
        if action == "trashState" {
            let profiles = core.settings.profiles.clone();
            let active:Vec<_>=profiles.iter().map(|p|{let busy=core.manager.running(&p.id)||core.manager.busy(&p.id)||core.operations.get(&p.id).is_some_and(|v|v["running"]==true);json!({"profile":p,"busy":busy,"size":core.trash.active_sizes.get(&p.id).filter(|s|s.directory==p.directory)})}).collect();
            let volumes = app
                .metrics
                .read()
                .ok()
                .map(|m| m["disks"].clone())
                .unwrap_or(json!([]));
            return Ok(
                json!({"entries":core.trash.entries,"active":active,"receipts":core.trash.receipts,"operation":core.trash_operation,"volumes":volumes}),
            );
        }
        if action == "trashScan" {
            if core.trash_operation["running"] == true {
                return Err("Une opération de stockage est déjà en cours.".into());
            }
            core.trash_operation =
                json!({"running":true,"kind":"scan","message":"Calcul des tailles des serveurs…"});
            let next = app.clone();
            drop(core);
            tokio::spawn(async move {
                scan_storage(&next).await;
            });
            return Ok(json!({"message":"Calcul des tailles démarré en arrière-plan."}));
        }
        if action == "restoreTrash" {
            if core.trash_operation["running"] == true {
                return Err("Attendez la fin de l’opération de stockage.".into());
            }
            let id = field(&input, "trashId")?;
            let entry = core
                .trash
                .entries
                .iter()
                .find(|e| e.id == id)
                .cloned()
                .ok_or("Serveur absent de la corbeille.")?;
            if entry.phase != "ready" {
                return Err("Une suppression a été commencée. Vérifiez le dossier avant toute restauration.".into());
            }
            crate::trash::validate(&entry, &app.data, &core.settings.profiles)?;
            if entry.root_id.is_some()
                && crate::trash::root_id(Path::new(&entry.profile.directory))?.is_none()
            {
                return Err("Le dossier du serveur n’existe plus sur disque. Ses fichiers ne peuvent pas être restaurés.".into());
            }
            model::validate_profile(&entry.profile, &core.settings.profiles, &app.data)?;
            let mut next = core.settings.clone();
            next.profiles.push(entry.profile.clone());
            model::save(&app.data.join("settings.json"), &next)?;
            core.settings = next;
            core.trash.entries.retain(|e| e.id != id);
            if let Some(size) = entry.size {
                core.trash.active_sizes.insert(entry.profile.id, size);
            }
            core.trash.persist(&app.data)?;
            return Ok(
                json!({"message":"Serveur restauré. Ses fichiers et ses réglages sont conservés."}),
            );
        }
        if action == "emptyTrash" {
            if core.trash_operation["running"] == true {
                return Err("Attendez la fin de l’opération de stockage.".into());
            }
            if input["confirm"] != true {
                return Err("Confirmez la suppression définitive des fichiers et sauvegardes des serveurs de la corbeille.".into());
            }
            let ids: Vec<String> = serde_json::from_value(input["ids"].clone())
                .map_err(|_| "Liste de serveurs à supprimer invalide.")?;
            if ids.is_empty() {
                return Err("La corbeille est vide.".into());
            }
            let mut entries = vec![];
            for id in &ids {
                let entry = core
                    .trash
                    .entries
                    .iter()
                    .find(|e| &e.id == id)
                    .cloned()
                    .ok_or("La corbeille a changé. Rechargez la liste.")?;
                if entries
                    .iter()
                    .any(|e: &crate::trash::Entry| e.id == entry.id)
                {
                    return Err("Serveur répété dans la demande.".into());
                }
                idle(&mut core, &entry.profile)?;
                crate::trash::validate(&entry, &app.data, &core.settings.profiles)?;
                entries.push(entry);
            }
            let previous = core.trash.clone();
            for entry in &mut core.trash.entries {
                if ids.contains(&entry.id) {
                    entry.phase = "deleting".into();
                    entry.error = None;
                }
            }
            if let Err(e) = core.trash.persist(&app.data) {
                core.trash = previous;
                return Err(e);
            }
            core.trash_operation = json!({"running":true,"kind":"empty","message":"Suppression définitive des fichiers…","done":0,"total":entries.len()});
            let active = core.settings.profiles.clone();
            let next = app.clone();
            drop(core);
            tokio::spawn(async move {
                empty_storage(&next, entries, active).await;
            });
            return Ok(
                json!({"message":"Vidage de la corbeille démarré. Les fichiers seront supprimés définitivement."}),
            );
        }
        if action == "clusters" {
            return crate::cluster::view(&app.data);
        }
        if action == "saveClusters" {
            let next: Vec<crate::cluster::Cluster> =
                serde_json::from_value(input["clusters"].clone())
                    .map_err(|_| "Configuration de clusters invalide.")?;
            let old = crate::cluster::load(&app.data)?;
            crate::cluster::validate(&next, &core.settings.profiles)?;
            let affected = crate::cluster::affected(&old, &next);
            for id in affected {
                let p = profile(&core, &id)?;
                idle(&mut core, &p)?;
            }
            crate::cluster::save(
                &app.data,
                &core.settings.profiles,
                &old,
                &next,
                field(&input, "revision")?,
            )?;
            return Ok(
                json!({"message":"Clusters enregistrés. Les transferts et le regroupement seront actifs au prochain lancement des serveurs.","state":crate::cluster::view(&app.data)?}),
            );
        }
        let id = field(&input, "id")?;
        let p = profile(&core, id)?;
        if action == "stop" || action == "forceStop" {
            core.manager.discover(&p);
            let operation = core.operations.get(id).cloned();
            if core.manager.busy(id)
                || operation.is_some_and(|op| {
                    op["running"] == true && !(action == "forceStop" && op["kind"] == "stop")
                })
            {
                return Err("Une opération est en cours sur ce profil.".into());
            }
            if !core.manager.running(id) {
                return Err("Ce serveur est déjà arrêté.".into());
            }
            let identity = core
                .manager
                .identities
                .get(id)
                .cloned()
                .ok_or("Identité du processus ARK indisponible.")?;
            let password = if action == "stop" {
                Some(model::admin_password(&p).map_err(|_| {
                    "Arrêt propre indisponible : ce serveur a été lancé sans RCON configuré. RCON sera préparé automatiquement avant son prochain lancement. Un redémarrage est nécessaire pour l’activer dans ARK ; aucun arrêt forcé automatique.".to_string()
                })?)
            } else {
                None
            };
            if action == "forceStop" {
                if input["confirm"] != true {
                    return Err(
                        "Confirmez l’arrêt forcé : la progression non sauvegardée sera perdue."
                            .into(),
                    );
                }
                core.manager.force_stop(&p)?;
            }
            let token = uuid::Uuid::new_v4().to_string();
            core.operations.insert(id.into(),json!({"running":true,"kind":action,"token":token,"message":if action=="stop"{"Sauvegarde puis arrêt propre en cours…"}else{"Arrêt forcé transmis à Windows ; confirmation en cours…"}}));
            drop(core);
            let app2 = app.clone();
            let forced = action == "forceStop";
            tokio::spawn(async move {
                let result =
                    stop_server(&app2, &p, &identity, &token, password.as_deref(), forced).await;
                let mut c = app2.core.lock().await;
                if c.operations.get(&p.id).is_some_and(|v| v["token"] == token) {
                    c.operations.insert(p.id.clone(),json!({"running":false,"kind":if forced{"forceStop"}else{"stop"},"success":result.is_ok(),"message":result.unwrap_or_else(|e|e)}));
                }
            });
            return Ok(
                json!({"message":"Demande d’arrêt acceptée. Suivez le résultat sur la carte du serveur."}),
            );
        }
        if action == "connectionInfo" || action == "setConnection" {
            let mut connections = crate::connections::load(&app.data)?;
            let candidates = crate::connections::candidates();
            let mut entry = crate::connections::effective(
                connections.get(id).cloned().unwrap_or_default(),
                &candidates,
            );
            if action == "setConnection" {
                if let Some(host) = input["host"].as_str() {
                    entry.host = crate::connections::connection_host(host, p.game_port)?;
                    entry.automatic = false;
                }
                if let Some(favorite) = input["favorite"].as_bool() {
                    entry.favorite = favorite;
                }
                connections.insert(id.into(), entry.clone());
                model::save(&app.data.join("connections.json"), &connections)?;
            }
            let address = if entry.host.is_empty() {
                String::new()
            } else {
                crate::connections::endpoint(&entry.host, p.game_port)
            };
            return Ok(
                json!({"connection":entry,"address":address,"gamePort":p.game_port,"candidates":if action=="connectionInfo"{candidates}else{vec![]},"message":"Adresse et favori enregistrés."}),
            );
        }
        model::validate_profile(&p, &core.settings.profiles, &app.data)?;
        if action == "readSchedule" || action == "saveSchedule" {
            let path = app.data.join(format!("schedule-{id}.json"));
            let previous: crate::schedule::Schedule = model::load(&path)?;
            if action == "readSchedule" {
                return Ok(serde_json::to_value(previous).unwrap());
            }
            if core
                .operations
                .get(id)
                .is_some_and(|v| v["running"] == true)
            {
                return Err(
                    "Attendez la fin de la maintenance avant de modifier sa programmation.".into(),
                );
            }
            let mut next: crate::schedule::Schedule =
                serde_json::from_value(input["schedule"].clone()).map_err(|e| e.to_string())?;
            next.validate()?;
            next.last_backup = if !previous.backup_enabled && next.backup_enabled {
                crate::now()
            } else {
                previous.last_backup
            };
            next.last_restart_day = previous.last_restart_day;
            next.last_update_day = previous.last_update_day;
            next.last_result = previous.last_result;
            model::save(&path, &next)?;
            return Ok(
                json!({"message":"Planification enregistrée. Le panneau doit rester ouvert dans la zone de notification."}),
            );
        }
        if action == "serverStats" {
            core.manager.discover(&p);
            let mut system = sysinfo::System::new();
            if let Some(identity) = core.manager.identities.get(id) {
                system.refresh_processes_specifics(
                    sysinfo::ProcessesToUpdate::Some(&[sysinfo::Pid::from_u32(identity.pid)]),
                    true,
                    sysinfo::ProcessRefreshKind::nothing().with_memory(),
                );
            }
            let process = core.manager.identities.get(id).and_then(|i| {
                system
                    .process(sysinfo::Pid::from_u32(i.pid))
                    .filter(|p| p.start_time() == i.start)
            });
            let running = core.manager.running(id);
            drop(core);
            let health = assess_health(
                &app,
                &p,
                running,
                process.map(|p| p.pid().as_u32()).unwrap_or(0),
                process.map(|p| p.start_time()).unwrap_or(0),
            )
            .await;
            app.core
                .lock()
                .await
                .health
                .insert(p.id.clone(), health.clone());
            return Ok(
                json!({"running":running,"ready":health["ready"],"health":health,"probeError":health["error"],"players":health["players"],"pid":process.map(|p|p.pid().as_u32()),"memoryBytes":process.map(|p|p.memory()),"uptimeSeconds":process.map(|p|p.run_time()),"sampledAt":crate::now()}),
            );
        }

        if action == "previewCopyTuning" || action == "copyTuning" {
            let target = profile(&core, field(&input, "targetId")?)?;
            let copy = crate::tuning_copy::prepare(&app.data, &p, &target)?;
            core.manager.discover(&target);
            let defer = core.manager.running(&target.id)
                || core.manager.busy(&target.id)
                || core
                    .operations
                    .get(&target.id)
                    .is_some_and(|o| o["running"] == true);
            if action == "previewCopyTuning" {
                let mut preview = copy.preview;
                preview["deferred"] = json!(defer);
                return Ok(preview);
            }
            if field(&input, "token")? != copy.token {
                return Err("Les réglages ont changé depuis l’aperçu. Rechargez la copie avant de confirmer.".into());
            }
            if copy.preview["count"] == 0 {
                return Ok(
                    json!({"message":"Les réglages sont déjà identiques.","deferred":false}),
                );
            }
            let result =
                crate::tuning_save::save(&app.data, &target, &copy.revision, &copy.changes, defer)?;
            return Ok(
                json!({"message":result["message"],"deferred":defer,"count":copy.preview["count"]}),
            );
        }
        if action == "exportTuning" {
            let tuning = crate::tuning_save::read(&app.data, &p)?;
            let values: serde_json::Map<String, Value> = tuning["fields"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|f| f["configured"] == true && f["warning"].is_null())
                .map(|f| (f["key"].as_str().unwrap().to_string(), f["value"].clone()))
                .collect();
            return Ok(json!({"format":"ark-panel-tuning-v1","values":values}));
        }
        if action == "logs" {
            let text = core.manager.logs(&p)?;
            let job = core.manager.job_status(&p.id);
            let steam =
                crate::console::tail(&crate::manager::steam_log_path(&app.data, &p.id), 64 * 1024);
            return Ok(json!({"text":text,"progress":crate::progress::progress(&steam,&job)}));
        }
        if action == "readConfig" {
            let file = model::ini_path(&p, field(&input, "file")?)?;
            let bytes = match fs::read(&file) {
                Ok(b) => b,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
                Err(e) => return Err(e.to_string()),
            };
            if bytes.len() > 1024 * 1024 {
                return Err("Fichier trop volumineux pour cet éditeur.".into());
            }
            let text=String::from_utf8(bytes).map_err(|_|"Cet éditeur accepte UTF-8 uniquement. Convertir une copie du fichier avant modification.".to_string())?;
            use sha2::{Digest, Sha256};
            let hash = format!("{:x}", Sha256::digest(text.as_bytes()));
            return Ok(json!({"text":text,"hash":hash}));
        }
        if action == "readTuning" {
            return crate::tuning_save::read(&app.data, &p);
        }
        if action == "autoSaveTuning" {
            core.manager.discover(&p);
            let defer = core.manager.running(id)
                || core.manager.busy(id)
                || core
                    .operations
                    .get(id)
                    .is_some_and(|v| v["running"] == true);
            return crate::tuning_save::save(
                &app.data,
                &p,
                field(&input, "revision")?,
                &input["changes"],
                defer,
            );
        }
        if action == "listTuningBackups" {
            let current = crate::tuning_save::read(&app.data, &p)?;
            return crate::tuning_backups::capture(&app.data, &p, &current);
        }
        if action == "listTuningHistory" {
            let current = crate::tuning_save::read(&app.data, &p)?;
            return crate::tuning_history::list(&app.data, &p, &current);
        }
        if action == "reviewTuning" || action == "confirmTuning" {
            let current = crate::tuning_save::read(&app.data, &p)?;
            let review = crate::tuning_history::review(
                &current,
                field(&input, "revision")?,
                &input["changes"],
            )?;
            core.manager.discover(&p);
            let defer = core.manager.running(id)
                || core.manager.busy(id)
                || core
                    .operations
                    .get(id)
                    .is_some_and(|v| v["running"] == true);
            if action == "reviewTuning" {
                let mut review = review;
                review["deferred"] = json!(defer);
                return Ok(review);
            }
            if review["token"].as_str() != Some(field(&input, "token")?) {
                return Err("L’aperçu a changé. Vérifiez à nouveau les changements.".into());
            }
            return crate::tuning_save::save(
                &app.data,
                &p,
                field(&input, "revision")?,
                &input["changes"],
                defer,
            );
        }
        if action == "discardPendingTuning" {
            crate::tuning_save::discard(&app.data, &p)?;
            return crate::tuning_save::read(&app.data, &p);
        }
        if action == "readArkAdmin" {
            return crate::ark_admin::read(&p);
        }
        if action == "saveArkAdmin" {
            idle(&mut core, &p)?;
            crate::tuning_save::apply(&app.data, &p)?;
            return crate::ark_admin::save(
                &p,
                field(&input, "revision")?,
                input["enabled"].as_bool().ok_or("État RCON invalide.")?,
                input["password"].as_str().unwrap_or(""),
            );
        }
        if action == "previewTuning" {
            return crate::simulation::preview(&p, &input["values"], &input["reference"]);
        }
        if action == "checkServerVersion" {
            if app.steam_busy.load(Ordering::SeqCst)
                || core.manager.busy(id)
                || core
                    .operations
                    .get(id)
                    .is_some_and(|v| v["running"] == true)
            {
                return Err("Attendre la fin de l’opération SteamCMD en cours.".into());
            }
            let detected = crate::steamcmd::status(&core.settings.steamcmd, &app.data);
            let steam = detected["path"]
                .as_str()
                .ok_or("Installez SteamCMD avant de vérifier la version.")?;
            core.manager.steam_job(id, "check", steam, None, false)?;
            return Ok(
                json!({"message":"Vérification du dernier build public Steam ASA. Les fichiers du serveur ne seront pas mis à jour."}),
            );
        }
        if action == "rcon" {
            core.manager.discover(&p);
            if core.manager.busy(id)
                || core
                    .operations
                    .get(id)
                    .is_some_and(|v| v["running"] == true)
            {
                return Err("Une opération est en cours sur ce profil.".into());
            }
            let password = model::admin_password(&p)?;
            let text = field(&input, "command")?;
            if text.is_empty() || text.len() > 4096 || text.contains('\0') {
                return Err("Commande RCON invalide.".into());
            }
            drop(core);
            let output = crate::rcon::command(p.rcon_port, &password, text).await?;
            return Ok(json!({"message":output}));
        }
        if action != "listBackups" {
            idle(&mut core, &p)?;
        }
        match action {
            "deleteProfile" => {
                if core.trash_operation["running"] == true {
                    return Err("Attendez la fin de l’opération de stockage.".into());
                }
                if crate::cluster::load(&app.data)?
                    .iter()
                    .any(|g| g.members.contains(&p.id))
                {
                    return Err(
                        "Retirez ce serveur de son cluster avant de supprimer son profil.".into(),
                    );
                }
                let mut next = core.settings.clone();
                next.profiles.retain(|o| o.id != id);
                let mut trash = core.trash.clone();
                trash.add(&p)?;
                let active: Vec<_> = core
                    .settings
                    .profiles
                    .iter()
                    .filter(|other| other.id != p.id)
                    .cloned()
                    .collect();
                crate::trash::validate(trash.entries.last().unwrap(), &app.data, &active)?;
                trash.persist(&app.data)?;
                if let Err(e) = model::save(&app.data.join("settings.json"), &next) {
                    let _ = core.trash.persist(&app.data);
                    return Err(e);
                }
                core.trash = trash;
                core.settings = next;
                Ok(
                    json!({"message":"Serveur placé dans la corbeille. Ses fichiers restent sur disque jusqu’au vidage définitif."}),
                )
            }
            "start" => {
                core.manager.start(&p)?;
                Ok(
                    json!({"message":"Processus lancé. Attendre la disponibilité du serveur dans ses journaux."}),
                )
            }
            "install" => {
                if app.steam_busy.load(Ordering::SeqCst)
                    || core
                        .operations
                        .get(id)
                        .is_some_and(|v| v["running"] == true)
                {
                    return Err("Attendre la fin du téléchargement SteamCMD.".into());
                }
                let detected = crate::steamcmd::status(&core.settings.steamcmd, &app.data);
                let steam=detected["path"].as_str().ok_or("SteamCMD introuvable : télécharger SteamCMD ou sélectionner un chemin valide dans les paramètres.")?.to_string();
                if core.settings.steamcmd != steam {
                    let mut next = core.settings.clone();
                    next.steamcmd = steam.clone();
                    model::save(&app.data.join("settings.json"), &next)?;
                    core.settings = next;
                }
                core.manager.install(&p, &steam, false)?;
                Ok(
                    json!({"message":"SteamCMD lancé. Consultez les journaux pour suivre le téléchargement."}),
                )
            }
            "confirmServerUpdate" => {
                if app.steam_busy.load(Ordering::SeqCst)
                    || core.manager.busy(id)
                    || core
                        .operations
                        .get(id)
                        .is_some_and(|v| v["running"] == true)
                {
                    return Err("Une opération SteamCMD est déjà en cours.".into());
                }
                let checked = model::load::<Value>(&crate::versions::cache_path(&app.data, id))?;
                if checked["buildId"].as_str() != input["checkedBuild"].as_str()
                    || checked["buildId"].is_null()
                    || crate::now().saturating_sub(checked["checkedAt"].as_u64().unwrap_or(0))
                        > 1800
                {
                    return Err("Vérifiez de nouveau la version du serveur avant de confirmer la mise à jour.".into());
                }
                let detected = crate::steamcmd::status(&core.settings.steamcmd, &app.data);
                let steam = detected["path"].as_str().ok_or("SteamCMD introuvable.")?;
                fs::create_dir_all(&p.directory).map_err(|e| e.to_string())?;
                core.manager.steam_job(
                    id,
                    "update",
                    steam,
                    Some(Path::new(&p.directory)),
                    false,
                )?;
                Ok(
                    json!({"message":"Mise à jour du serveur confirmée et démarrée. Consultez le terminal."}),
                )
            }
            "saveConfig" => {
                let name = field(&input, "file")?;
                let file = model::ini_path(&p, name)?;
                let text = field(&input, "text")?;
                if text.len() > 1024 * 1024 {
                    return Err("Configuration trop volumineuse.".into());
                }
                use sha2::{Digest, Sha256};
                let previous = match fs::read(&file) {
                    Ok(v) => v,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
                    Err(e) => return Err(e.to_string()),
                };
                if format!("{:x}", Sha256::digest(&previous)) != field(&input, "hash")? {
                    return Err(
                        "Le fichier a changé depuis son ouverture. Rechargez-le avant de modifier."
                            .into(),
                    );
                }
                fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
                if file.exists() {
                    fs::copy(
                        &file,
                        file.with_extension(format!("ini.{}.bak", uuid::Uuid::new_v4())),
                    )
                    .map_err(|e| e.to_string())?;
                }
                // save() writes JSON; INI content uses the same atomic replace primitive through save_bytes.
                let before = crate::tuning_save::read(&app.data, &p)?;
                let history = crate::tuning_history::begin_raw(&app.data, &p, &before)?;
                crate::tuning_backups::capture(&app.data, &p, &before)?;
                if let Err(error) = model::save_bytes(&file, text.as_bytes()) {
                    if let Ok(now) = crate::tuning_save::read(&app.data, &p) {
                        let _ = crate::tuning_history::recover(&app.data, &p, &now);
                    }
                    return Err(error);
                }
                let after = crate::tuning_save::read(&app.data, &p)?;
                crate::tuning_history::complete_raw(&app.data, &p, history, &after)?;
                Ok(
                    json!({"message":"Configuration enregistrée ; copie précédente conservée à côté du fichier."}),
                )
            }
            "saveTuning" => {
                let current = crate::tuning_save::read(&app.data, &p)?;
                if current["hashes"] != input["hashes"] {
                    return Err(
                        "Les fichiers INI ont changé. Rechargez avant d’enregistrer.".into(),
                    );
                }
                crate::tuning_save::save(
                    &app.data,
                    &p,
                    current["revision"].as_str().unwrap(),
                    &input["changes"],
                    false,
                )?;
                Ok(
                    json!({"message":"Réglages enregistrés. Les autres paramètres sont conservés et les fichiers précédents ont été sauvegardés."}),
                )
            }
            "importTuning" => {
                if input["preset"]["format"] != "ark-panel-tuning-v1" {
                    return Err("Format de profil incompatible.".into());
                }
                let current = crate::tuning_save::read(&app.data, &p)?;
                if current["hashes"] != input["hashes"] {
                    return Err("Les fichiers INI ont changé. Rechargez avant d’importer.".into());
                }
                crate::tuning_save::save(
                    &app.data,
                    &p,
                    current["revision"].as_str().unwrap(),
                    &input["preset"]["values"],
                    false,
                )?;
                Ok(
                    json!({"message":"Profil de réglages importé. Les adresses, mots de passe et ports restent propres au serveur."}),
                )
            }
            "listBackups" => {
                let dir = app.data.join("backups").join(id);
                let mut items = vec![];
                if let Ok(entries) = fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        if entry.path().join("complete.json").is_file() {
                            items.push(entry.file_name().to_string_lossy().to_string());
                        }
                    }
                }
                items.sort();
                items.reverse();
                Ok(json!({"backups":items}))
            }
            "backup" | "restore" => {
                let restore = action == "restore";
                let backup = if restore {
                    Some(field(&input, "backup")?.to_string())
                } else {
                    None
                };
                if let Some(name) = &backup
                    && (name.is_empty()
                        || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'))
                {
                    return Err("Nom de sauvegarde invalide.".into());
                }
                core.operations.insert(id.into(),json!({"running":true,"message":if restore{"Restauration en cours"}else{"Sauvegarde en cours"}}));
                let app2 = app.clone();
                let p = p.clone();
                tokio::spawn(async move {
                    let data = app2.data.clone();
                    let id = p.id.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        backup_operation(&p, &data, backup.as_deref())
                    })
                    .await
                    .map_err(|e| e.to_string())
                    .and_then(|r| r);
                    let mut core = app2.core.lock().await;
                    core.operations.insert(id,json!({"running":false,"success":result.is_ok(),"message":result.unwrap_or_else(|e|e)}));
                });
                Ok(
                    json!({"message":"Opération démarrée. Le serveur doit rester arrêté pendant le traitement."}),
                )
            }
            _ => Err("Action inconnue.".into()),
        }
    }
}
async fn scan_storage(app: &Shared) {
    let jobs = {
        let c = app.core.lock().await;
        let mut jobs: Vec<_> = c
            .settings
            .profiles
            .iter()
            .cloned()
            .map(|p| (None, p))
            .collect();
        jobs.extend(
            c.trash
                .entries
                .iter()
                .map(|e| (Some(e.id.clone()), e.profile.clone())),
        );
        jobs
    };
    let total = jobs.len();
    for (index, (trash_id, p)) in jobs.into_iter().enumerate() {
        let data = app.data.clone();
        let profile = p.clone();
        let result =
            tokio::task::spawn_blocking(move || crate::trash::scan_profile(&data, &profile))
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r);
        let size = result.unwrap_or_else(|e| crate::trash::Size {
            directory: p.directory.clone(),
            measured_at: crate::now(),
            error: Some(e),
            ..Default::default()
        });
        let mut c = app.core.lock().await;
        if let Some(id) = trash_id {
            if let Some(e) = c.trash.entries.iter_mut().find(|e| e.id == id) {
                if e.phase == "ready" {
                    e.error = size.error.clone();
                }
                e.size = Some(size);
            }
        } else if c
            .settings
            .profiles
            .iter()
            .any(|old| old.id == p.id && old.directory == p.directory)
        {
            c.trash.active_sizes.insert(p.id, size);
        }
        c.trash_operation = json!({"running":true,"kind":"scan","done":index+1,"total":total,"message":"Calcul des tailles des serveurs…"});
    }
    let mut c = app.core.lock().await;
    let result = c.trash.persist(&app.data);
    c.trash_operation = json!({"running":false,"kind":"scan","success":result.is_ok(),"message":result.err().unwrap_or("Tailles actualisées.".into())});
}
async fn empty_storage(app: &Shared, entries: Vec<crate::trash::Entry>, active: Vec<Profile>) {
    let before = tokio::task::spawn_blocking(crate::trash::volumes)
        .await
        .unwrap_or_default();
    let total = entries.len();
    let mut bytes = 0u64;
    let mut count = 0u64;
    let mut errors = vec![];
    for (index, entry) in entries.into_iter().enumerate() {
        let profile = entry.clone();
        let data = app.data.clone();
        let active = active.clone();
        let result =
            tokio::task::spawn_blocking(move || crate::trash::erase(&profile, &data, &active))
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r);
        let mut c = app.core.lock().await;
        match result {
            Ok(removed) => {
                bytes = bytes.saturating_add(removed);
                count += 1;
                c.trash.entries.retain(|e| e.id != entry.id);
                c.manager.identities.remove(&entry.profile.id);
                let _ = c.manager.persist();
            }
            Err(error) => {
                errors.push(format!("{} : {error}", entry.profile.name));
                if let Some(e) = c.trash.entries.iter_mut().find(|e| e.id == entry.id) {
                    e.phase = "failed".into();
                    e.error = Some(error);
                }
            }
        }
        if let Err(e) = c.trash.persist(&app.data) {
            errors.push(e);
        }
        c.trash_operation = json!({"running":true,"kind":"empty","done":index+1,"total":total,"message":"Suppression définitive des fichiers…"});
    }
    let after = tokio::task::spawn_blocking(crate::trash::volumes)
        .await
        .unwrap_or_default();
    let receipt = crate::trash::receipt(&before, &after, bytes, count, errors.clone());
    let mut c = app.core.lock().await;
    c.trash.receipts.insert(0, receipt);
    c.trash.receipts.truncate(5);
    let persist = c.trash.persist(&app.data);
    if let Err(e) = persist {
        errors.push(e);
    }
    c.trash_operation = json!({"running":false,"kind":"empty","success":errors.is_empty(),"message":if errors.is_empty(){"Corbeille vidée. Les fichiers ont été supprimés définitivement.".into()}else{format!("Vidage terminé avec des erreurs : {}",errors.join(" · "))}});
}
async fn apply_tuning_pending(app: &Shared) {
    if app.update_busy.load(Ordering::SeqCst) || app.steam_busy.load(Ordering::SeqCst) {
        return;
    }
    let mut c = app.core.lock().await;
    for p in c.settings.profiles.clone() {
        if crate::tuning_save::exists(&app.data, &p) && idle(&mut c, &p).is_ok() {
            let _ = crate::tuning_save::apply(&app.data, &p);
        }
    }
}
fn remote_status(app: &App) -> Value {
    let cfg = app.remote.https.read().unwrap().clone();
    json!({"enabled":app.remote.enabled.load(Ordering::SeqCst),"urls":cfg.iter().map(|c|c.url()).collect::<Vec<_>>(),"message":if cfg.is_some(){"HTTPS privé actif via Tailscale. Connectez-vous avec votre compte administrateur."}else{"Accès distant HTTP bloqué. Activez HTTPS privé via Tailscale depuis ce panneau local."}})
}
async fn configure_remote(app: Shared, enabled: bool) -> Result<(), String> {
    let mut tasks = app.remote.tasks.lock().await;
    let path = app.data.join("network.json");
    let mut network: Value = model::load(&path)?;
    let previous =
        serde_json::from_value::<crate::remote_https::Config>(network["https"].clone()).ok();
    if !enabled {
        if let Some(cfg) = &previous {
            crate::remote_https::disable(cfg).await?;
        }
        for task in tasks.drain(..) {
            task.abort();
        }
        *app.remote.https.write().unwrap() = None;
        app.remote.enabled.store(false, Ordering::SeqCst);
        return Ok(());
    }
    if app.remote.enabled.load(Ordering::SeqCst) {
        return Ok(());
    }
    let preferred = previous.as_ref().map(|c| c.proxy_port).unwrap_or(0);
    let listener =
        match tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, preferred)).await {
            Ok(listener) => listener,
            Err(_) => tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
                .await
                .map_err(|e| e.to_string())?,
        };
    let cfg = crate::remote_https::prepare(
        previous.as_ref(),
        listener.local_addr().map_err(|e| e.to_string())?.port(),
    )
    .await?;
    // Persist ownership before configuring Serve, so a failed restart can recover the same route.
    network["https"] = serde_json::to_value(&cfg).map_err(|e| e.to_string())?;
    network["tailscale"] = json!(true);
    model::save(&path, &network)?;
    *app.remote.https.write().unwrap() = Some(cfg.clone());
    let service = router_ingress(app.clone(), HttpsIngress(true));
    let task = tokio::spawn(async move {
        let _ = axum::serve(
            listener,
            service.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await;
    });
    if let Err(e) = crate::remote_https::enable(&cfg).await {
        task.abort();
        *app.remote.https.write().unwrap() = None;
        let _ = crate::remote_https::disable(&cfg).await;
        return Err(e);
    }
    tasks.push(task);
    app.remote.enabled.store(true, Ordering::SeqCst);
    Ok(())
}
async fn stop_server(
    app: &Shared,
    p: &Profile,
    identity: &crate::manager::Identity,
    token: &str,
    password: Option<&str>,
    forced: bool,
) -> Result<String, String> {
    if let Some(password) = password {
        crate::rcon::command(p.rcon_port,password,"SaveWorld").await.map_err(|e|format!("Sauvegarde RCON non confirmée : {e} Serveur conservé actif ; vérifiez RCON ou utilisez l’arrêt forcé en dernier recours."))?;
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        {
            let mut c = app.core.lock().await;
            if c.operations.get(&p.id).is_none_or(|v| v["token"] != token) {
                return Err("Demande remplacée.".into());
            }
            if !c.manager.running(&p.id) {
                return Ok("Serveur arrêté.".into());
            }
            if c.manager
                .identities
                .get(&p.id)
                .is_none_or(|i| i.pid != identity.pid || i.start != identity.start)
            {
                return Err("Le processus a changé. Arrêt annulé.".into());
            }
        }
        crate::rcon::exit(p.rcon_port, password).await?;
    }
    for _ in 0..150 {
        {
            let mut c = app.core.lock().await;
            if c.operations.get(&p.id).is_none_or(|v| v["token"] != token) {
                return Err("Demande remplacée.".into());
            }
            let running = c.manager.running(&p.id);
            if !running {
                return Ok(if forced{"Processus ARK arrêté de force. La progression non sauvegardée peut être perdue."}else{"Serveur arrêté proprement."}.into());
            }
            if c.manager
                .identities
                .get(&p.id)
                .is_none_or(|i| i.pid != identity.pid || i.start != identity.start)
            {
                return Err(
                    "Un autre processus ARK est actif. Aucun arrêt supplémentaire envoyé.".into(),
                );
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
    Err("Le processus ne s’est pas arrêté dans les 5 minutes. Aucun arrêt forcé automatique ; consultez les journaux ou utilisez Stop forcé.".into())
}
async fn assess_health(app: &Shared, p: &Profile, running: bool, pid: u32, started: u64) -> Value {
    let probe = if running {
        match model::admin_password(p) {
            Ok(pass) => crate::rcon::command(p.rcon_port, &pass, "ListPlayers").await,
            Err(e) => Err(e),
        }
    } else {
        Err("Serveur arrêté".into())
    };
    let previous = app
        .core
        .lock()
        .await
        .health
        .get(&p.id)
        .cloned()
        .unwrap_or(Value::Null);
    let advertised = running
        && (crate::readiness::advertised(p, started)
            || (previous["pid"] == pid
                && previous["started"] == started
                && previous["advertised"] == true));
    let game_port = running && crate::readiness::game_port_bound(pid, p.game_port);
    let ready = running && game_port && (advertised || probe.is_ok());
    let state = if !running {
        "offline"
    } else if ready {
        "ready"
    } else if crate::now().saturating_sub(started) < 900 {
        "starting"
    } else {
        "unreachable"
    };
    json!({"pid":pid,"started":started,"state":state,"ready":ready,"checkedAt":crate::now(),"rconReady":probe.is_ok(),"advertised":advertised,"gamePortBound":game_port,"remoteVerified":false,"error":probe.as_ref().err(),"players":probe.as_ref().ok(),"message":if ready {"Serveur opérationnel localement : port UDP détenu par ARK et disponibilité confirmée. L’accès depuis un autre PC Tailscale reste à tester."}else if !running {"Serveur arrêté."}else {"Démarrage ou disponibilité du port de jeu non confirmé."}})
}
async fn refresh_health(app: &Shared) {
    let profiles = app.core.lock().await.settings.profiles.clone();
    for p in profiles {
        let (running, pid, started) = {
            let mut c = app.core.lock().await;
            c.manager.discover(&p);
            let running = c.manager.running(&p.id);
            let identity = c.manager.identities.get(&p.id);
            (
                running,
                identity.map(|i| i.pid).unwrap_or(0),
                identity.map(|i| i.start).unwrap_or(0),
            )
        };
        let health = assess_health(app, &p, running, pid, started).await;
        app.core.lock().await.health.insert(p.id, health);
    }
}
fn bulk_plan(c: &mut Core, latest: &Value) -> Result<(Value, Vec<Profile>), String> {
    let mut rows = vec![];
    let mut selected = vec![];
    let mut identities = vec![];
    for p in c.settings.profiles.clone() {
        let installed = crate::versions::installed(Path::new(&p.directory));
        if !installed["buildId"].is_string() || installed["buildId"] == latest["buildId"] {
            continue;
        }
        c.manager.discover(&p);
        let running = c.manager.running(&p.id);
        let busy = c.manager.busy(&p.id)
            || c.operations
                .get(&p.id)
                .is_some_and(|o| o["running"] == true);
        let reason = if busy {
            Some("Serveur occupé : ignoré.")
        } else if running && model::admin_password(&p).is_err() {
            Some("RCON requis pour l’arrêt propre : ignoré.")
        } else {
            None
        };
        if reason.is_none() {
            selected.push(p.clone());
        }
        identities.push(
            json!({"profile":p,"installed":installed["buildId"],"running":running,"reason":reason}),
        );
        rows.push(json!({"id":p.id,"name":p.name,"installedBuild":installed["buildId"],"latestBuild":latest["buildId"],"running":running,"eligible":reason.is_none(),"reason":reason}));
    }
    let token = crate::config::hash(
        json!({"build":latest["buildId"],"servers":identities})
            .to_string()
            .as_bytes(),
    );
    Ok((
        json!({"token":token,"servers":rows,"count":selected.len()}),
        selected,
    ))
}
async fn bulk_update_one(app: &Shared, p: &Profile, build: &str) -> Result<String, String> {
    let was_running = app.core.lock().await.manager.running(&p.id);
    if was_running {
        let password = model::admin_password(p)?;
        crate::rcon::command(p.rcon_port, &password, "SaveWorld").await?;
        crate::rcon::exit(p.rcon_port, &password).await?;
        let mut stopped = false;
        for _ in 0..150 {
            if !app.core.lock().await.manager.running(&p.id) {
                stopped = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }
        if !stopped {
            return Err("Arrêt propre non confirmé : mise à jour annulée pour ce serveur. Aucun arrêt forcé.".into());
        }
    }
    let profile = p.clone();
    let data = app.data.clone();
    tokio::task::spawn_blocking(move || {
        let saved = Path::new(&profile.directory).join("ShooterGame/Saved");
        if saved.exists() && !hash_tree(&saved)?.is_empty() {
            backup_operation(&profile, &data, None)?;
        }
        Ok::<(), String>(())
    })
    .await
    .map_err(|e| e.to_string())??;
    {
        let mut c = app.core.lock().await;
        let steam = crate::steamcmd::status(&c.settings.steamcmd, &app.data)["path"]
            .as_str()
            .ok_or("SteamCMD introuvable.")?
            .to_string();
        c.manager.steam_job(
            &p.id,
            "update",
            &steam,
            Some(Path::new(&p.directory)),
            false,
        )?;
    }
    wait_steam(app, &p.id).await?;
    let installed = crate::versions::installed(Path::new(&p.directory));
    if installed["complete"] != true || installed["buildId"] != build {
        return Err("Build installé non confirmé : serveur conservé à l’arrêt.".into());
    }
    if was_running {
        app.core.lock().await.manager.start(p)?;
    }
    Ok(if was_running {
        "Mise à jour vérifiée ; serveur relancé."
    } else {
        "Mise à jour vérifiée ; serveur conservé à l’arrêt."
    }
    .into())
}
async fn latest_public(app: &Shared, freshness: u64) -> Result<Value, String> {
    let _guard = app.public_version.lock().await;
    let path = crate::versions::cache_path(&app.data, "_public_version");
    let mut latest: Value = model::load(&path)?;
    if !latest["buildId"].is_string()
        || crate::now().saturating_sub(latest["checkedAt"].as_u64().unwrap_or(0)) >= freshness
    {
        {
            let mut c = app.core.lock().await;
            let steam = crate::steamcmd::status(&c.settings.steamcmd, &app.data)["path"]
                .as_str()
                .ok_or("SteamCMD introuvable.")?
                .to_string();
            c.manager
                .steam_job("_public_version", "check", &steam, None, false)?;
        }
        wait_steam(app, "_public_version").await?;
        latest = model::load(&path)?;
    }
    if !latest["buildId"].is_string() {
        return Err("Build public non vérifié.".into());
    }
    let profiles = app.core.lock().await.settings.profiles.clone();
    for profile in profiles {
        model::save(
            &crate::versions::cache_path(&app.data, &profile.id),
            &latest,
        )?;
    }
    Ok(latest)
}
async fn automatic_versions(app: &Shared) -> Result<(), String> {
    {
        let mut c = app.core.lock().await;
        if c.settings.profiles.is_empty()
            || app.update_busy.load(Ordering::SeqCst)
            || app.steam_busy.load(Ordering::SeqCst)
            || c.manager.any_busy()
            || c.operations
                .values()
                .any(|o| o["running"] == true || o["needsDecision"] == true)
        {
            return Ok(());
        }
    }
    latest_public(app, 600).await?;
    Ok(())
}
async fn wait_steam(app: &Shared, id: &str) -> Result<(), String> {
    for _ in 0..7200 {
        let job = app.core.lock().await.manager.job_status(id);
        if job["running"] != true {
            if job["kind"] == "check"
                && job["success"] == true
                && job["publicBuild"]["buildId"].is_string()
            {
                model::save(
                    &crate::versions::cache_path(&app.data, id),
                    &job["publicBuild"],
                )?;
            }
            return if job["success"] == true {
                Ok(())
            } else {
                Err(job["message"].as_str().unwrap_or("Échec SteamCMD").into())
            };
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
    Err("Délai SteamCMD dépassé ; serveur conservé à l’arrêt.".into())
}
async fn launch_checked(
    app: &Shared,
    p: &Profile,
    decision: Option<(String, Value)>,
) -> Result<Value, String> {
    let mut latest = Value::Null;
    if let Some((choice, build)) = decision {
        if choice == "update" {
            let cached: Value = model::load(&crate::versions::cache_path(&app.data, &p.id))?;
            if cached["buildId"] != build
                || crate::now().saturating_sub(cached["checkedAt"].as_u64().unwrap_or(0)) > 1800
            {
                return Err("Vérification périmée. Relancez le serveur pour obtenir une nouvelle proposition.".into());
            }
            {
                let mut c = app.core.lock().await;
                let steam = crate::steamcmd::status(&c.settings.steamcmd, &app.data)["path"]
                    .as_str()
                    .ok_or("SteamCMD introuvable.")?
                    .to_string();
                fs::create_dir_all(&p.directory).map_err(|e| e.to_string())?;
                c.manager.steam_job(
                    &p.id,
                    "update",
                    &steam,
                    Some(Path::new(&p.directory)),
                    false,
                )?;
            }
            wait_steam(app, &p.id).await?;
            let installed = crate::versions::installed(Path::new(&p.directory));
            if installed["complete"] != true || installed["buildId"] != build {
                return Err("Mise à jour non confirmée. Serveur conservé à l’arrêt.".into());
            }
        }
    } else {
        let check = match latest_public(app, 60).await {
            Ok(value) => {
                latest = value;
                Ok(())
            }
            Err(error) => Err(error),
        };
        let installed = crate::versions::installed(Path::new(&p.directory));
        if check.is_err()
            || installed["complete"] != true
            || installed["buildId"] != latest["buildId"]
        {
            return Ok(
                json!({"running":false,"kind":"prepareStart","needsDecision":true,"decisionToken":uuid::Uuid::new_v4().to_string(),"checkedBuild":latest["buildId"],"installedBuild":installed["buildId"],"checkError":check.err(),"message":"Choisissez comment lancer ce serveur."}),
            );
        }
    }
    let mut c = app.core.lock().await;
    crate::tuning_save::apply(&app.data, p)?;
    c.manager.start(p)?;
    Ok(
        json!({"running":false,"kind":"prepareStart","success":true,"message":"Processus lancé. Vérification automatique de la disponibilité en cours…"}),
    )
}
async fn maintenance(
    app: &Shared,
    p: &Profile,
    s: &crate::schedule::Schedule,
    backup: bool,
    restart: bool,
    update: bool,
) -> Result<String, String> {
    let mut changed = false;
    if update {
        {
            let mut c = app.core.lock().await;
            let steam = crate::steamcmd::status(&c.settings.steamcmd, &app.data)["path"]
                .as_str()
                .ok_or("SteamCMD introuvable")?
                .to_string();
            c.manager.steam_job(&p.id, "check", &steam, None, false)?;
        }
        wait_steam(app, &p.id).await?;
        let latest: Value = model::load(&crate::versions::cache_path(&app.data, &p.id))?;
        let installed = crate::versions::installed(Path::new(&p.directory));
        if latest["buildId"].as_str().is_none() {
            return Err("Build public non vérifié.".into());
        }
        changed = latest["buildId"] != installed["buildId"] || installed["complete"] != true;
    }
    if !backup && !restart && !changed {
        return Ok("Vérification automatique : serveur à jour.".into());
    }
    let was_running = app.core.lock().await.manager.running(&p.id);
    if was_running {
        let password = model::admin_password(p)?;
        for remaining in (1..=s.warning_minutes).rev() {
            let message = s.message.replace("{minutes}", &remaining.to_string());
            crate::rcon::command(p.rcon_port, &password, &format!("Broadcast {message}")).await?;
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
        crate::rcon::command(p.rcon_port, &password, "SaveWorld").await?;
        crate::rcon::exit(p.rcon_port, &password).await?;
        let mut stopped = false;
        for _ in 0..150 {
            if !app.core.lock().await.manager.running(&p.id) {
                stopped = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }
        if !stopped {
            return Err("Arrêt non confirmé : maintenance annulée, aucun arrêt forcé.".into());
        }
    }
    // Keep a verified copy before every scheduled update as well as requested backups.
    let result:Result<(),String>=async {
        if backup || changed {
            let p=p.clone();let data=app.data.clone();
            tokio::task::spawn_blocking(move||backup_operation(&p,&data,None)).await.map_err(|e|e.to_string())??;
        }
        if changed {
            {
                let mut c=app.core.lock().await;
                let steam=crate::steamcmd::status(&c.settings.steamcmd,&app.data)["path"].as_str().ok_or("SteamCMD introuvable")?.to_string();
                c.manager.steam_job(&p.id,"update",&steam,Some(Path::new(&p.directory)),false)?;
            }
            wait_steam(app,&p.id).await?;
            let latest:Value=model::load(&crate::versions::cache_path(&app.data,&p.id))?;
            let installed=crate::versions::installed(Path::new(&p.directory));
            if installed["complete"]!=true || installed["buildId"]!=latest["buildId"] {
                return Err("Le build installé ne correspond pas au build vérifié. Serveur conservé à l’arrêt.".into());
            }
        }
        Ok(())
    }.await;
    // A failed update may leave incomplete binaries. Never restart those automatically.
    if was_running && (result.is_ok() || !changed) {
        app.core.lock().await.manager.start(p)?;
    }
    result?;
    Ok("Maintenance terminée : sauvegarde / mise à jour vérifiée, serveur relancé s’il était actif.".into())
}
async fn schedule_tick(app: &Shared) -> Result<(), String> {
    let profiles = app.core.lock().await.settings.profiles.clone();
    for p in profiles {
        let path = app.data.join(format!("schedule-{}.json", p.id));
        let mut s: crate::schedule::Schedule = model::load(&path)?;
        s.validate()?;
        let (day, minute) = crate::schedule::local_clock();
        let (backup, restart, update) = s.due(crate::now(), day, minute);
        if !backup && !restart && !update {
            continue;
        }
        {
            let mut c = app.core.lock().await;
            if app.update_busy.load(Ordering::SeqCst)
                || app.steam_busy.load(Ordering::SeqCst)
                || c.manager.busy(&p.id)
                || c.operations
                    .get(&p.id)
                    .is_some_and(|v| v["running"] == true)
            {
                continue;
            }
            model::validate_profile(&p, &c.settings.profiles, &app.data)?;
            if backup {
                s.last_backup = crate::now();
            }
            if restart {
                s.last_restart_day = day;
            }
            if update {
                s.last_update_day = day;
            }
            s.last_result = "Maintenance en cours".into();
            model::save(&path, &s)?;
            c.operations.insert(p.id.clone(),json!({"running":true,"message":"Maintenance programmée en cours (préavis inclus)"}));
        }
        let result = maintenance(app, &p, &s, backup, restart, update).await;
        s.last_result = format!(
            "{} : {}",
            crate::now(),
            result
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or_else(|e| e.as_str())
        );
        let saved = model::save(&path, &s);
        app.core.lock().await.operations.insert(
            p.id.clone(),
            json!({"running":false,"success":result.is_ok(),"message":s.last_result}),
        );
        saved?;
    }
    Ok(())
}
pub fn backup_operation(p: &Profile, data: &Path, restore: Option<&str>) -> Result<String, String> {
    let saved = Path::new(&p.directory).join("ShooterGame/Saved");
    let base = data.join("backups").join(&p.id);
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    if let Some(name) = restore {
        let from = base.join(name);
        let expected: Vec<(String, String)> = model::load(&from.join("complete.json"))?;
        if expected.is_empty() || hash_tree(&from.join("Saved"))? != expected {
            return Err("Sauvegarde absente, vide ou corrompue. Restauration annulée.".into());
        }
        let staging = saved.with_file_name(format!("Saved-restore-{}", uuid::Uuid::new_v4()));
        copy_tree(&from.join("Saved"), &staging)?;
        if hash_tree(&staging)? != expected {
            return Err("Échec de vérification après copie.".into());
        }
        let previous =
            saved.with_file_name(format!("Saved-before-restore-{}", uuid::Uuid::new_v4()));
        let existed = saved.exists();
        if existed {
            fs::rename(&saved, &previous).map_err(|e| e.to_string())?;
        }
        if let Err(e) = fs::rename(&staging, &saved) {
            if existed {
                let _ = fs::rename(&previous, &saved);
            }
            return Err(e.to_string());
        }
        Ok("Sauvegarde restaurée et vérifiée. L’ancien dossier Saved est conservé à côté du nouveau.".into())
    } else {
        let target = base.join(format!("{}-{}", crate::now(), uuid::Uuid::new_v4()));
        copy_tree(&saved, &target.join("Saved"))?;
        let hashes = hash_tree(&saved)?;
        if hashes.is_empty() || hash_tree(&target.join("Saved"))? != hashes {
            return Err(
                "Les fichiers ont changé pendant la copie ou la sauvegarde est vide.".into(),
            );
        }
        model::save(&target.join("complete.json"), &hashes)?;
        Ok(
            "Sauvegarde vérifiée. Les archives restent conservées jusqu’à suppression manuelle."
                .into(),
        )
    }
}

#[cfg(test)]
mod http_tests {
    use super::*;
    fn fixture() -> (Shared, Profile, PathBuf) {
        let root = std::env::temp_dir().join(format!("ark-schedule-test-{}", uuid::Uuid::new_v4()));
        let data = root.join("panel");
        fs::create_dir_all(&data).unwrap();
        let p = Profile {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Test".into(),
            directory: root.join("server").to_string_lossy().into(),
            map: "TheIsland_WP".into(),
            game_port: 17777,
            rcon_port: 17778,
            mods: String::new(),
        };
        let app = Arc::new(App {
            bulk: Mutex::new(Value::Null),
            bulk_busy: AtomicBool::new(false),
            public_version: Mutex::new(()),
            core: Mutex::new(Core {
                settings: Settings {
                    profiles: vec![p.clone()],
                    ..Default::default()
                },
                manager: Manager::new(data.clone()).unwrap(),
                operations: HashMap::new(),
                updates: UpdateStatus::default(),
                steam_install: Value::Null,
                health: HashMap::new(),
                trash: crate::trash::Store::default(),
                trash_operation: Value::Null,
            }),
            data,
            token: "test".into(),
            host: "localhost".into(),
            shutdown: Notify::new(),
            update_busy: AtomicBool::new(false),
            steam_busy: AtomicBool::new(false),
            metrics: crate::metrics::empty(),
            auth: Arc::new(crate::auth::Auth::new(&root).unwrap()),
            remote: RemoteAccess::default(),
            junie: Arc::new(crate::junie::Bridge::new()),
        });
        (app, p, root)
    }
    #[tokio::test]
    async fn scheduled_backup_is_verified_and_not_repeated_after_reload() {
        let (app, p, root) = fixture();
        let saved = Path::new(&p.directory).join("ShooterGame/Saved");
        fs::create_dir_all(&saved).unwrap();
        fs::write(saved.join("world.ark"), b"world fixture").unwrap();
        let path = app.data.join(format!("schedule-{}.json", p.id));
        model::save(
            &path,
            &crate::schedule::Schedule {
                backup_enabled: true,
                ..Default::default()
            },
        )
        .unwrap();
        schedule_tick(&app).await.unwrap();
        let backups = app.data.join("backups").join(&p.id);
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 1);
        let archive = fs::read_dir(&backups)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert!(archive.join("complete.json").is_file());
        assert_eq!(
            fs::read(archive.join("Saved/world.ark")).unwrap(),
            b"world fixture"
        );
        schedule_tick(&app).await.unwrap();
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 1);
        let s: crate::schedule::Schedule = model::load(&path).unwrap();
        assert!(s.last_backup > 0);
        assert!(
            !app.core.lock().await.operations[&p.id]["running"]
                .as_bool()
                .unwrap()
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test]
    async fn tuning_transfer_excludes_secrets_and_preserves_target_identity() {
        let (app, p, root) = fixture();
        let file = model::ini_path(&p, "GameUserSettings.ini").unwrap();
        model::save_bytes(
            &file,
            b"[ServerSettings]\nServerAdminPassword=secret\nRCONPort=17778\nXPMultiplier=3\n",
        )
        .unwrap();
        let exported = dispatch(app.clone(), json!({"action":"exportTuning","id":p.id}))
            .await
            .unwrap();
        assert_eq!(exported["values"]["XPMultiplier"], 3.0);
        assert!(!exported.to_string().contains("secret"));
        let read = crate::config::read(&p).unwrap();
        let mut preset = exported.clone();
        preset["values"]["XPMultiplier"] = json!(5);
        dispatch(
            app.clone(),
            json!({"action":"importTuning","id":p.id,"preset":preset,"hashes":read["hashes"]}),
        )
        .await
        .unwrap();
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains("XPMultiplier=5"));
        assert!(text.contains("RCONPort=17778"));
        assert!(text.contains("ServerAdminPassword=secret"));
        assert!(
            dispatch(
                app,
                json!({"action":"importTuning","id":p.id,"preset":exported,"hashes":read["hashes"]})
            )
            .await
            .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test]
    async fn direct_tuning_copy_resets_defaults_preserves_secrets_and_rejects_stale_review() {
        let (app, source, root) = fixture();
        let mut target = source.clone();
        target.id = uuid::Uuid::new_v4().to_string();
        target.name = "Target".into();
        target.directory = root.join("target").to_string_lossy().into();
        target.game_port += 10;
        target.rcon_port += 10;
        app.core.lock().await.settings.profiles.push(target.clone());
        let source_ini = model::ini_path(&source, "GameUserSettings.ini").unwrap();
        let target_ini = model::ini_path(&target, "GameUserSettings.ini").unwrap();
        model::save_bytes(
            &source_ini,
            b"[ServerSettings]\nServerAdminPassword=source-secret\nXPMultiplier=3\n",
        )
        .unwrap();
        model::save_bytes(&target_ini,b"[ServerSettings]\nServerAdminPassword=target-secret\nRCONPort=29999\nTamingSpeedMultiplier=9\nUnknown=preserve\n").unwrap();
        let preview = dispatch(
            app.clone(),
            json!({"action":"previewCopyTuning","id":source.id,"targetId":target.id}),
        )
        .await
        .unwrap();
        assert!(!preview.to_string().contains("secret"));
        assert!(
            preview["differences"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["key"] == "TamingSpeedMultiplier" && d["after"] == 1.)
        );
        dispatch(app.clone(),json!({"action":"copyTuning","id":source.id,"targetId":target.id,"token":preview["token"]})).await.unwrap();
        let text = fs::read_to_string(&target_ini).unwrap();
        assert!(
            text.contains("ServerAdminPassword=target-secret")
                && text.contains("RCONPort=29999")
                && text.contains("Unknown=preserve")
                && text.contains("XPMultiplier=3")
                && text.contains("TamingSpeedMultiplier=1")
        );
        assert!(!text.contains("source-secret"));
        assert!(dispatch(app.clone(),json!({"action":"copyTuning","id":source.id,"targetId":target.id,"token":preview["token"]})).await.is_err());
        assert!(
            dispatch(
                app,
                json!({"action":"previewCopyTuning","id":source.id,"targetId":source.id})
            )
            .await
            .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test]
    async fn api_requires_key_and_rejects_cross_site_requests() {
        let data = std::env::temp_dir().join(format!("ark-http-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&data).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Arc::new(App {
            bulk: Mutex::new(Value::Null),
            bulk_busy: AtomicBool::new(false),
            public_version: Mutex::new(()),
            core: Mutex::new(Core {
                settings: Settings::default(),
                manager: Manager::new(data.clone()).unwrap(),
                operations: HashMap::new(),
                updates: UpdateStatus::default(),
                steam_install: Value::Null,
                health: HashMap::new(),
                trash: crate::trash::Store::default(),
                trash_operation: Value::Null,
            }),
            data: data.clone(),
            token: "test-key-only-not-real".into(),
            host: address.to_string(),
            shutdown: Notify::new(),
            update_busy: AtomicBool::new(false),
            steam_busy: AtomicBool::new(false),
            metrics: crate::metrics::empty(),
            auth: Arc::new(crate::auth::Auth::new(&data).unwrap()),
            remote: RemoteAccess::default(),
            junie: Arc::new(crate::junie::Bridge::new()),
        });
        let service = tokio::spawn(async move {
            axum::serve(
                listener,
                router(app).into_make_service_with_connect_info::<std::net::SocketAddr>(),
            )
            .await
            .unwrap()
        });
        let client = reqwest::Client::new();
        let url = format!("http://{address}/api");
        let anonymous = client
            .post(&url)
            .json(&json!({"action":"status"}))
            .send()
            .await
            .unwrap();
        assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
        let cross_site = client
            .post(&url)
            .bearer_auth("test-key-only-not-real")
            .header("Origin", "https://evil.example")
            .json(&json!({"action":"status"}))
            .send()
            .await
            .unwrap();
        assert_eq!(cross_site.status(), StatusCode::UNAUTHORIZED);
        let rebinding = client
            .post(&url)
            .bearer_auth("test-key-only-not-real")
            .header("Host", "evil.example")
            .json(&json!({"action":"status"}))
            .send()
            .await
            .unwrap();
        assert_eq!(rebinding.status(), StatusCode::UNAUTHORIZED);
        let good = client
            .post(&url)
            .bearer_auth("test-key-only-not-real")
            .json(&json!({"action":"status"}))
            .send()
            .await
            .unwrap();
        assert_eq!(good.status(), StatusCode::OK);
        let status: Value = good.json().await.unwrap();
        assert_eq!(status["profiles"], json!([]));
        service.abort();
        let _ = fs::remove_dir_all(data);
    }
    #[test]
    fn bootstrap_key_requires_a_loopback_tcp_peer() {
        let (app, _, root) = fixture();
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, app.host.parse().unwrap());
        headers.insert(
            header::AUTHORIZATION,
            format!("Bearer {}", app.token).parse().unwrap(),
        );
        assert!(authorized(&app, &headers, "127.0.0.1:12345".parse().unwrap()).is_ok());
        assert!(authorized(&app, &headers, "100.64.1.2:12345".parse().unwrap()).is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test]
    async fn remote_http_cannot_submit_credentials_or_spoof_https() {
        let (app, _, root) = fixture();
        app.remote
            .hosts
            .write()
            .unwrap()
            .push("100.64.1.2:3080".into());
        let mut h = HeaderMap::new();
        h.insert(header::HOST, "100.64.1.2:3080".parse().unwrap());
        h.insert(header::ORIGIN, "http://100.64.1.2:3080".parse().unwrap());
        h.insert("x-forwarded-proto", "https".parse().unwrap());
        h.insert(header::AUTHORIZATION, "Bearer test".parse().unwrap());
        for action in ["login", "status", "saveAccount"] {
            let r=api(State(app.clone()),ConnectInfo("100.64.4.5:9999".parse().unwrap()),Extension(HttpsIngress(false)),h.clone(),Json(json!({"action":action,"username":"admin","password":"never-send-real-secrets"}))).await;
            assert_eq!(r.status(), StatusCode::UPGRADE_REQUIRED);
        }
        let r = api(
            State(app),
            ConnectInfo("127.0.0.1:9999".parse().unwrap()),
            Extension(HttpsIngress(false)),
            h,
            Json(json!({"action":"login"})),
        )
        .await;
        assert_eq!(
            r.status(),
            StatusCode::UPGRADE_REQUIRED,
            "loopback reverse proxy cannot turn a remote HTTP Host into local setup"
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test]
    async fn https_ingress_requires_account_and_issues_transport_bound_secure_cookies() {
        let (app, _, root) = fixture();
        *app.remote.https.write().unwrap() = Some(crate::remote_https::Config {
            dns: "fixture.tailtest.ts.net".into(),
            port: 443,
            proxy_port: 12345,
        });
        app.auth
            .save_account("admin".into(), "fixture-long-password".into(), "".into())
            .await
            .unwrap();
        let mut h = HeaderMap::new();
        h.insert(header::HOST, "fixture.tailtest.ts.net".parse().unwrap());
        h.insert(
            header::ORIGIN,
            "https://fixture.tailtest.ts.net".parse().unwrap(),
        );
        h.insert(header::AUTHORIZATION, "Bearer test".parse().unwrap());
        let peer = "127.0.0.1:9999".parse().unwrap();
        let r = api(
            State(app.clone()),
            ConnectInfo(peer),
            Extension(HttpsIngress(true)),
            h.clone(),
            Json(json!({"action":"status"})),
        )
        .await;
        assert_eq!(
            r.status(),
            StatusCode::UNAUTHORIZED,
            "local bootstrap key forbidden on HTTPS ingress"
        );
        let r = api(
            State(app.clone()),
            ConnectInfo(peer),
            Extension(HttpsIngress(true)),
            h.clone(),
            Json(json!({"action":"login","username":"admin","password":"fixture-long-password"})),
        )
        .await;
        assert_eq!(r.status(), StatusCode::OK);
        let cookie = r.headers()[header::SET_COOKIE].to_str().unwrap();
        assert!(
            cookie.contains("; Secure")
                && cookie.contains("HttpOnly")
                && cookie.contains("SameSite=Strict")
        );
        assert!(!app.auth.session(cookie));
        assert!(app.auth.session_https(cookie));
        h.insert(header::COOKIE, cookie.parse().unwrap());
        let r = api(
            State(app.clone()),
            ConnectInfo(peer),
            Extension(HttpsIngress(true)),
            h.clone(),
            Json(json!({"action":"authInfo"})),
        )
        .await;
        assert_eq!(r.status(), StatusCode::OK);
        let r = api(
            State(app),
            ConnectInfo("100.64.3.4:9999".parse().unwrap()),
            Extension(HttpsIngress(true)),
            h,
            Json(json!({"action":"authInfo"})),
        )
        .await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
        fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test]
    async fn launch_check_failure_requires_explicit_choice_and_tokens_cannot_be_forged() {
        let (app, p, root) = fixture();
        let result = launch_checked(&app, &p, None).await.unwrap();
        assert_eq!(result["needsDecision"], true);
        assert!(result["checkError"].is_string());
        app.core
            .lock()
            .await
            .operations
            .insert(p.id.clone(), result);
        assert!(dispatch(app.clone(),json!({"action":"launchDecision","id":p.id,"choice":"installed","decisionToken":"wrong"})).await.is_err());
        assert!(!app.core.lock().await.manager.running(&p.id));
        fs::remove_dir_all(root).unwrap();
    }
}
