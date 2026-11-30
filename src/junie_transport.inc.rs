fn executable() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("USERPROFILE")?);
    let base = std::env::var_os("JUNIE_DATA_DIR")
        .or_else(|| std::env::var_os("JUNIE_DATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share/junie"));
    let version = std::fs::read_to_string(base.join("current")).ok()?;
    let version = version.trim();
    if version.is_empty()
        || !version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return None;
    }
    let exe = base.join("versions").join(version).join("junie/junie.exe");
    exe.is_file().then_some(exe)
}

fn checked_callback(login: &str, received: &str) -> Option<reqwest::Url> {
    let login = reqwest::Url::parse(login).ok()?;
    let expected =
        reqwest::Url::parse(&login.query_pairs().find(|(k, _)| k == "redirect_uri")?.1).ok()?;
    let received = reqwest::Url::parse(received).ok()?;
    if expected.scheme() != "http"
        || !matches!(expected.host_str(), Some("localhost" | "127.0.0.1"))
        || expected.origin() != received.origin()
        || expected.path() != received.path()
    {
        return None;
    }
    let state = login
        .query_pairs()
        .find(|(k, _)| k == "state")?
        .1
        .into_owned();
    if !received
        .query_pairs()
        .any(|(k, v)| k == "state" && v == state)
        || !received
            .query_pairs()
            .any(|(k, v)| k == "code" && !v.is_empty())
    {
        return None;
    }
    Some(received)
}

struct Rpc {
    child: Child,
    input: ChildStdin,
    output: tokio::io::Lines<BufReader<ChildStdout>>,
    id: u64,
    _job: ProcessJob,
}
impl Rpc {
    async fn send(&mut self, value: Value) -> Result<(), String> {
        self.input
            .write_all(format!("{value}\n").as_bytes())
            .await
            .map_err(|e| e.to_string())
    }
    async fn request(
        &mut self,
        method: &str,
        params: Value,
        seconds: u64,
    ) -> Result<(Value, String), String> {
        self.id += 1;
        let id = self.id;
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
            .await?;
        let future = async {
            let mut text = String::new();
            loop {
                let line = self
                    .output
                    .next_line()
                    .await
                    .map_err(|e| e.to_string())?
                    .ok_or("Junie s’est arrêté. Reconnecter le compte.".to_string())?;
                if line.len() > 2_000_000 {
                    return Err("Réponse Junie trop volumineuse.".into());
                }
                let Ok(message) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                if message["id"] == id && message.get("method").is_none() {
                    if let Some(error) = message.get("error") {
                        return Err(error["message"]
                            .as_str()
                            .unwrap_or("Erreur Junie. Vérifier la connexion et l’accès Junie Lite.")
                            .to_string());
                    }
                    return Ok((message["result"].clone(), text));
                }
                if message.get("id").is_some() && message["method"].is_string() {
                    if message["method"] == "session/request_permission" {
                        self.send(json!({"jsonrpc":"2.0","id":message["id"],"result":{"outcome":{"outcome":"cancelled"}}})).await?;
                    } else {
                        self.send(json!({"jsonrpc":"2.0","id":message["id"],"error":{"code":-32601,"message":"ARK Server Panel ne fournit aucun accès aux fichiers ou au terminal."}})).await?;
                    }
                }
                if message["method"] == "session/update"
                    && message["params"]["update"]["sessionUpdate"] == "agent_message_chunk"
                    && message["params"]["update"]["content"]["type"] == "text"
                {
                    text.push_str(
                        message["params"]["update"]["content"]["text"]
                            .as_str()
                            .unwrap_or(""),
                    );
                    if text.len() > 100_000 {
                        return Err("Réponse Junie trop longue.".into());
                    }
                }
            }
        };
        tokio::time::timeout(Duration::from_secs(seconds), future)
            .await
            .map_err(|_| "Délai Junie dépassé. Reconnecter le compte pour réessayer.".to_string())?
    }
}
fn login_url(log: &str) -> Option<String> {
    log.lines()
        .rev()
        .filter_map(|line| line.split("ACP[authenticate]: ").nth(1))
        .find_map(|value| {
            let url = reqwest::Url::parse(value.trim()).ok()?;
            (url.scheme() == "https"
                && matches!(
                    url.host_str(),
                    Some(
                        "junie.jetbrains.com"
                            | "account.jetbrains.com"
                            | "oauth.account.jetbrains.com"
                    )
                ))
            .then(|| url.to_string())
        })
}
async fn run(
    exe: PathBuf,
    dir: PathBuf,
    mut receiver: mpsc::Receiver<Job>,
    state: Arc<Mutex<Status>>,
) -> Result<(), String> {
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| e.to_string())?;
    let mut command = tokio::process::Command::new(&exe);
    command
        .args([
            "--acp",
            "true",
            "--skip-update-check",
            "--model",
            "junie-lite",
            "--config-default-locations=false",
            "--mcp-default-locations=false",
            "--skill-default-locations=false",
            "--model-default-locations=false",
            "--command-default-location=false",
            "--agent-default-location=false",
        ])
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // Do not inherit API keys that could override account billing or load another provider.
    for key in [
        "JUNIE_API_KEY",
        "JUNIE_MODEL",
        "JUNIE_PROVIDER",
        "JUNIE_AGENT",
        "JUNIE_PROXY_CONFIG",
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "GOOGLE_API_KEY",
        "OPENROUTER_API_KEY",
    ] {
        command.env_remove(key);
    }
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    restrict_environment(&mut command);
    let mut child = command
        .spawn()
        .map_err(|e| format!("Impossible de lancer Junie : {e}"))?;
    let job = ProcessJob::attach(child.id().ok_or("Processus Junie indisponible")?)
        .map_err(|e| format!("Protection du processus Junie : {e}"))?;
    let stderr = child.stderr.take().ok_or("Sortie Junie indisponible")?;
    let log_path = Arc::new(Mutex::new(None::<PathBuf>));
    let path_for_task = log_path.clone();
    let reader = tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(path) = line.split("log file: ").nth(1) {
                *path_for_task.lock().await = Some(PathBuf::from(path.trim()));
            }
        }
    });
    let mut rpc = Rpc {
        input: child.stdin.take().ok_or("Entrée Junie indisponible")?,
        output: BufReader::new(child.stdout.take().ok_or("Sortie Junie indisponible")?).lines(),
        child,
        id: 0,
        _job: job,
    };
    let result=async {
        let (init,_)=rpc.request("initialize",json!({"protocolVersion":1,"clientInfo":{"name":"ark-server-panel","version":env!("CARGO_PKG_VERSION")},"clientCapabilities":{"fs":{"readTextFile":false,"writeTextFile":false},"terminal":false}}),30).await?;
        if init["protocolVersion"]!=1 || !init["authMethods"].as_array().is_some_and(|methods|methods.iter().any(|m|m["id"]=="jetbrains-account")){return Err("Cette version Junie ne fournit pas la connexion au compte attendue. Mettre Junie à jour.".into());}
        {let mut s=state.lock().await;s.phase="login".into();s.message="Valider la connexion officielle Junie si elle est demandée.".into();}
        let watcher_state=state.clone();let watcher_path=log_path.clone();
        let watcher=tokio::spawn(async move {loop {
            if watcher_state.lock().await.phase!="login" { break; }
            if let Some(path)=watcher_path.lock().await.clone()
                && let Ok(log)=tokio::fs::read_to_string(path).await
                && let Some(url)=login_url(&log) {
                watcher_state.lock().await.login_url=Some(url);
            }
            tokio::time::sleep(Duration::from_millis(700)).await;
        }});
        let auth=rpc.request("authenticate",json!({"methodId":"jetbrains-account"}),300).await;watcher.abort();auth?;
        {let mut s=state.lock().await;s.phase="ready".into();s.message="Compte Junie connecté · Junie Lite".into();s.login_url=None;}
        while let Some(job)=receiver.recv().await {
            {let mut s=state.lock().await;s.phase="busy".into();s.message="Junie prépare la réponse…".into();}
            let response=run_recipe(&exe,&dir,&job.prompt).await;
            let failed=response.is_err();let _=job.reply.send(response);
            if failed{let mut s=state.lock().await;s.phase="ready".into();s.message="Dernière demande échouée. Junie reste connecté ; vous pouvez réessayer.".into();continue;}
            let mut s=state.lock().await;s.phase="ready".into();s.message="Compte Junie connecté · Junie Lite".into();
        }
        Ok(())
    }.await;
    let _ = rpc.child.kill().await;
    reader.abort();
    result
}

fn restrict_environment(command: &mut tokio::process::Command) {
    for key in [
        "JUNIE_API_KEY",
        "JUNIE_MODEL",
        "JUNIE_LLM_PROVIDER",
        "JUNIE_PROVIDER",
        "JUNIE_AGENT",
        "JUNIE_TASK",
        "JUNIE_PROMPT",
        "JUNIE_SYSTEM_PROMPT",
        "JUNIE_PROJECT",
        "JUNIE_PROXY_CONFIG",
        "JUNIE_CONFIG_LOCATION",
        "JUNIE_MCP_LOCATIONS",
        "JUNIE_MODEL_LOCATIONS",
        "JUNIE_SKILL_LOCATIONS",
        "JUNIE_COMMAND_LOCATIONS",
        "JUNIE_AGENT_LOCATIONS",
        "JUNIE_GUIDELINES_FILENAME",
        "JUNIE_OPENAI_API_KEY",
        "JUNIE_ANTHROPIC_API_KEY",
        "JUNIE_GOOGLE_API_KEY",
        "JUNIE_OPENROUTER_API_KEY",
        "JUNIE_GROK_API_KEY",
        "JUNIE_META_API_KEY",
        "JUNIE_LITELLM_URL",
        "JUNIE_LITELLM_API_KEY",
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "GOOGLE_API_KEY",
        "OPENROUTER_API_KEY",
    ] {
        command.env_remove(key);
    }
}
async fn run_recipe(exe: &Path, dir: &Path, prompt: &str) -> Result<String, String> {
    let agents = dir.join("agents");
    tokio::fs::create_dir_all(&agents)
        .await
        .map_err(|e| e.to_string())?;
    tokio::fs::write(agents.join("ark-guide.md"), include_str!("ark-guide.md"))
        .await
        .map_err(|e| e.to_string())?;
    let mut command = tokio::process::Command::new(exe);
    command
        .args([
            "--input-format",
            "text",
            "--output-format",
            "json",
            "--model",
            "junie-lite",
            "--agent",
            "ark-guide",
            "--agent-location",
        ])
        .arg(&agents)
        .args([
            "--max-steps",
            "8",
            "--skip-update-check",
            "--config-default-locations=false",
            "--mcp-default-locations=false",
            "--skill-default-locations=false",
            "--model-default-locations=false",
            "--agent-default-location=false",
            "--command-default-location=false",
        ])
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    restrict_environment(&mut command);
    command.env("JAVA_TOOL_OPTIONS","-Dfile.encoding=UTF-8 -Dstdout.encoding=UTF-8 -Dstderr.encoding=UTF-8 -Dsun.stdout.encoding=UTF-8 -Dsun.stderr.encoding=UTF-8");
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let _job = ProcessJob::attach(child.id().ok_or("Processus Junie indisponible")?)
        .map_err(|e| e.to_string())?;
    let mut input = child.stdin.take().ok_or("Entrée Junie indisponible")?;
    input
        .write_all(prompt.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    input.shutdown().await.map_err(|e| e.to_string())?;
    drop(input);
    let stdout = child.stdout.take().ok_or("Sortie Junie indisponible")?;
    let text = tokio::time::timeout(Duration::from_secs(180), async {
        let mut bytes = Vec::new();
        stdout
            .take(2_000_001)
            .read_to_end(&mut bytes)
            .await
            .map_err(|e| e.to_string())?;
        if bytes.len() > 2_000_000 {
            return Err("Réponse Junie trop volumineuse.".to_string());
        }
        let status = child.wait().await.map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(
                "Junie n’a pas pu terminer la demande. Vérifier la connexion au compte."
                    .to_string(),
            );
        }
        String::from_utf8(bytes)
            .map_err(|_| "Junie a renvoyé un encodage non pris en charge.".to_string())
    })
    .await
    .map_err(|_| "Junie a dépassé le délai de réponse.".to_string())??;
    let result=text.lines().rev().filter_map(|line|serde_json::from_str::<Value>(line).ok()).find(|v|v.get("result").is_some()).ok_or("Junie n’a pas renvoyé de réponse JSON. Vérifier sa connexion au compte et la version installée.")?;
    parse_recipe_result(&result)
}
fn parse_recipe_result(result: &Value) -> Result<String, String> {
    if result["errors"]
        .as_array()
        .is_some_and(|errors| !errors.is_empty())
    {
        return Err(
            "Junie n’a pas pu terminer la réponse. Réessayer avec une question plus courte.".into(),
        );
    }
    if !result["llmUsage"].as_array().is_some_and(|usage| {
        !usage.is_empty()
            && usage.iter().all(|u| {
                u["model"]
                    .as_str()
                    .is_some_and(|m| m == "junie-lite" || m.starts_with("junie-lite/"))
            })
    }) {
        return Err(
            "Junie n’a pas confirmé l’utilisation exclusive de Junie Lite. Réponse refusée.".into(),
        );
    }
    result["result"]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 100_000)
        .map(str::to_string)
        .ok_or("Junie n’a pas renvoyé de texte utilisable.".into())
}

#[cfg(windows)]
struct ProcessJob(usize);
#[cfg(windows)]
impl ProcessJob {
    fn attach(pid: u32) -> std::io::Result<Self> {
        use windows_sys::Win32::{
            Foundation::CloseHandle,
            System::{JobObjects::*, Threading::*},
        };
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let process = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid);
            let ok = !process.is_null()
                && SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &limits as *const _ as *const _,
                    std::mem::size_of_val(&limits) as u32,
                ) != 0
                && AssignProcessToJobObject(job, process) != 0;
            let error = std::io::Error::last_os_error();
            if !process.is_null() {
                CloseHandle(process);
            }
            if !ok {
                CloseHandle(job);
                return Err(error);
            }
            Ok(Self(job as usize))
        }
    }
}
#[cfg(windows)]
impl Drop for ProcessJob {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0 as *mut _);
        }
    }
}
#[cfg(not(windows))]
struct ProcessJob;
#[cfg(not(windows))]
impl ProcessJob {
    fn attach(_: u32) -> std::io::Result<Self> {
        Ok(Self)
    }
}
