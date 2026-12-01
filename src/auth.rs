//! Single administrator account, Argon2id passwords and opaque HTTP-only sessions.
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    net::IpAddr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
const TTL: u64 = 12 * 60 * 60;
#[derive(Clone, Serialize, Deserialize)]
struct Account {
    username: String,
    hash: String,
}
#[derive(Clone, Serialize, Deserialize)]
struct Session {
    digest: String,
    expires: u64,
    #[serde(default)]
    secure: bool,
}
#[derive(Default, Serialize, Deserialize)]
struct SavedSessions {
    account: String,
    sessions: Vec<Session>,
}
#[derive(Default)]
struct State {
    account: Option<Account>,
    sessions: Vec<Session>,
    attempts: HashMap<IpAddr, (u32, u64)>,
    global: (u32, u64),
}
pub struct Auth {
    data: PathBuf,
    state: Mutex<State>,
    work: tokio::sync::Semaphore,
}
fn fingerprint(a: &Account) -> String {
    crate::config::hash(format!("{}:{}", a.username, a.hash).as_bytes())
}
fn cookie_token(cookie: &str) -> &str {
    cookie
        .split(';')
        .filter_map(|s| s.trim().split_once('='))
        .find(|(k, _)| *k == "ark_session")
        .map(|(_, v)| v)
        .filter(|v| v.len() == 64 && v.bytes().all(|c| c.is_ascii_hexdigit()))
        .unwrap_or("")
}
fn verify(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|h| {
        Argon2::default()
            .verify_password(password.as_bytes(), &h)
            .is_ok()
    })
}
fn hash(password: &str) -> Result<String, String> {
    let salt =
        SaltString::encode_b64(uuid::Uuid::new_v4().as_bytes()).map_err(|e| e.to_string())?;
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}
fn credentials(username: &str, password: &str) -> Result<(), String> {
    if !(3..=64).contains(&username.len())
        || !username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(
            "Identifiant : 3 à 64 lettres, chiffres, points, tirets ou underscores.".into(),
        );
    }
    if !(12..=256).contains(&password.chars().count()) || password.len() > 1024 {
        return Err("Le mot de passe doit contenir entre 12 et 256 caractères.".into());
    }
    Ok(())
}
impl Auth {
    pub fn new(data: &Path) -> Result<Self, String> {
        let account = match std::fs::read(data.join("admin-account.json")) {
            Ok(b) => {
                let a: Account = serde_json::from_slice(&b)
                    .map_err(|_| "Compte administrateur illisible. Aucun compte réinitialisé.")?;
                if PasswordHash::new(&a.hash).is_err() {
                    return Err("Hachage du compte administrateur invalide.".into());
                }
                Some(a)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.to_string()),
        };
        let saved: SavedSessions = crate::model::load(&data.join("auth-sessions.json"))?;
        let sessions = if account
            .as_ref()
            .is_some_and(|a| fingerprint(a) == saved.account)
        {
            saved
                .sessions
                .into_iter()
                .filter(|s| s.expires > crate::now() && s.digest.len() == 64)
                .take(64)
                .collect()
        } else {
            vec![]
        };
        Ok(Self {
            data: data.into(),
            state: Mutex::new(State {
                account,
                sessions,
                ..Default::default()
            }),
            work: tokio::sync::Semaphore::new(2),
        })
    }
    pub fn info(&self, private: bool) -> Value {
        let s = self.state.lock().unwrap();
        json!({"configured":s.account.is_some(),"username":if private{s.account.as_ref().map(|a|a.username.as_str())}else{None},"sessionHours":TTL/3600})
    }
    pub fn session(&self, cookie: &str) -> bool {
        self.session_transport(cookie, false)
    }
    pub fn session_https(&self, cookie: &str) -> bool {
        self.session_transport(cookie, true)
    }
    fn session_transport(&self, cookie: &str, secure: bool) -> bool {
        let token = cookie_token(cookie);
        if token.is_empty() {
            return false;
        }
        let digest = crate::config::hash(token.as_bytes());
        let mut s = self.state.lock().unwrap();
        s.sessions.retain(|s| s.expires > crate::now());
        s.sessions
            .iter()
            .any(|s| s.digest == digest && s.secure == secure)
    }
    fn persist(&self, s: &State) -> Result<(), String> {
        crate::model::save(
            &self.data.join("auth-sessions.json"),
            &SavedSessions {
                account: s.account.as_ref().map(fingerprint).unwrap_or_default(),
                sessions: s.sessions.clone(),
            },
        )
    }
    pub async fn login(
        self: &Arc<Self>,
        ip: IpAddr,
        username: String,
        password: String,
    ) -> Result<String, String> {
        self.login_transport(ip, username, password, false).await
    }
    pub async fn login_https(
        self: &Arc<Self>,
        ip: IpAddr,
        username: String,
        password: String,
    ) -> Result<String, String> {
        self.login_transport(ip, username, password, true).await
    }
    async fn login_transport(
        self: &Arc<Self>,
        ip: IpAddr,
        username: String,
        password: String,
        secure: bool,
    ) -> Result<String, String> {
        if username.len() > 64 || password.len() > 1024 {
            return Err("Identifiant ou mot de passe incorrect.".into());
        }
        let account = {
            let mut s = self.state.lock().unwrap();
            let now = crate::now();
            s.attempts
                .retain(|_, (_, at)| now.saturating_sub(*at) < 300);
            if s.global.1 + 60 <= now {
                s.global = (0, now)
            }
            if s.global.0 >= 20 {
                return Err("Trop d’essais. Réessayez dans quelques minutes.".into());
            }
            let a = s.attempts.entry(ip).or_insert((0, now));
            if a.0 >= 5 {
                return Err("Trop d’essais. Réessayez dans cinq minutes.".into());
            }
            a.0 += 1;
            s.global.0 += 1;
            s.account
                .clone()
                .ok_or("Créez le compte administrateur depuis le raccourci local du panneau.")?
        };
        let _permit = self
            .work
            .try_acquire()
            .map_err(|_| "Connexion occupée. Réessayez dans quelques secondes.")?;
        let hash = account.hash.clone();
        let valid = tokio::task::spawn_blocking(move || verify(&password, &hash))
            .await
            .map_err(|e| e.to_string())?;
        let mut s = self.state.lock().unwrap();
        if !valid
            || username != account.username
            || s.account
                .as_ref()
                .is_none_or(|a| fingerprint(a) != fingerprint(&account))
        {
            return Err("Identifiant ou mot de passe incorrect.".into());
        }
        s.attempts.remove(&ip);
        s.sessions.retain(|s| s.expires > crate::now());
        if s.sessions.len() >= 64 {
            s.sessions.remove(0);
        }
        let token = format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        let digest = crate::config::hash(token.as_bytes());
        s.sessions.push(Session {
            digest: digest.clone(),
            expires: crate::now() + TTL,
            secure,
        });
        if let Err(e) = self.persist(&s) {
            s.sessions.retain(|s| s.digest != digest);
            return Err(e);
        }
        Ok(format!(
            "ark_session={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={TTL}{}",
            if secure { "; Secure" } else { "" }
        ))
    }
    pub async fn save_account(
        self: &Arc<Self>,
        username: String,
        password: String,
        current: String,
    ) -> Result<Value, String> {
        let username = username.trim().to_string();
        credentials(&username, &password)?;
        if current.len() > 1024 {
            return Err("Mot de passe actuel incorrect.".into());
        }
        let old = self.state.lock().unwrap().account.clone();
        let old_for_hash = old.clone();
        let _permit = self
            .work
            .try_acquire()
            .map_err(|_| "Connexion occupée. Réessayez dans quelques secondes.")?;
        let hash = tokio::task::spawn_blocking(move || {
            if old_for_hash
                .as_ref()
                .is_some_and(|a| !verify(&current, &a.hash))
            {
                return Err("Mot de passe actuel incorrect.".into());
            }
            hash(&password)
        })
        .await
        .map_err(|e| e.to_string())??;
        let mut s = self.state.lock().unwrap();
        if s.account.as_ref().map(fingerprint) != old.as_ref().map(fingerprint) {
            return Err("Le compte a changé. Rechargez les paramètres.".into());
        }
        let account = Account { username, hash };
        crate::model::save(&self.data.join("admin-account.json"), &account)?;
        s.account = Some(account);
        s.sessions.clear();
        s.attempts.clear();
        s.global = (0, 0);
        self.persist(&s)?;
        Ok(
            json!({"message":"Compte enregistré. Les anciennes sessions sont déconnectées. Reconnectez-vous avec le nouveau compte."}),
        )
    }
    pub fn logout(&self, cookie: &str) -> Result<(), String> {
        let digest = crate::config::hash(cookie_token(cookie).as_bytes());
        let mut s = self.state.lock().unwrap();
        s.sessions.retain(|s| s.digest != digest);
        self.persist(&s)
    }
}
pub const CLEAR_COOKIE: &str = "ark_session=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0";

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (PathBuf, Arc<Auth>) {
        let root = std::env::temp_dir().join(format!("ark-auth-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let auth = Arc::new(Auth::new(&root).unwrap());
        (root, auth)
    }
    #[tokio::test]
    async fn account_sessions_survive_restart_logout_and_password_rotation() {
        let (root, a) = fixture();
        assert_eq!(a.info(false)["configured"], false);
        assert!(
            a.save_account("admin".into(), "short".into(), "".into())
                .await
                .is_err()
        );
        a.save_account("admin".into(), "fixture-password-123".into(), "".into())
            .await
            .unwrap();
        let stored = std::fs::read_to_string(root.join("admin-account.json")).unwrap();
        assert!(!stored.contains("fixture-password-123"));
        assert!(stored.contains("argon2id"));
        let ip = "127.0.0.1".parse().unwrap();
        assert!(a.login(ip, "admin".into(), "wrong".into()).await.is_err());
        let cookie = a
            .login(ip, "admin".into(), "fixture-password-123".into())
            .await
            .unwrap();
        assert!(cookie.contains("HttpOnly; SameSite=Strict"));
        assert!(a.session(&cookie));
        let b = Arc::new(Auth::new(&root).unwrap());
        assert!(b.session(&cookie));
        b.logout(&cookie).unwrap();
        assert!(!b.session(&cookie));
        let cookie = b
            .login(ip, "admin".into(), "fixture-password-123".into())
            .await
            .unwrap();
        assert!(
            b.save_account("admin".into(), "other-password-123".into(), "wrong".into())
                .await
                .is_err()
        );
        assert!(b.session(&cookie));
        b.save_account(
            "admin".into(),
            "other-password-123".into(),
            "fixture-password-123".into(),
        )
        .await
        .unwrap();
        assert!(!b.session(&cookie));
        assert!(!Auth::new(&root).unwrap().session(&cookie));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[tokio::test]
    async fn expired_sessions_and_repeated_failures_are_rejected() {
        let (root, a) = fixture();
        a.save_account("admin".into(), "fixture-password-123".into(), "".into())
            .await
            .unwrap();
        let ip = "127.0.0.2".parse().unwrap();
        for _ in 0..5 {
            assert!(a.login(ip, "admin".into(), "wrong".into()).await.is_err());
        }
        assert!(
            a.login(ip, "admin".into(), "fixture-password-123".into())
                .await
                .unwrap_err()
                .contains("cinq minutes")
        );
        let ip = "127.0.0.3".parse().unwrap();
        let cookie = a
            .login(ip, "admin".into(), "fixture-password-123".into())
            .await
            .unwrap();
        a.state.lock().unwrap().sessions[0].expires = crate::now() - 1;
        assert!(!a.session(&cookie));
        std::fs::remove_dir_all(root).unwrap();
    }
}
