use std::{
    collections::HashMap,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use actix::{Actor, ActorContext, Addr, AsyncContext, Handler, Message, StreamHandler};
use actix_web::{
    get,
    middleware::Logger,
    post,
    web::{self, Data, Json, Path as ActixPath},
    App, Error, HttpRequest, HttpResponse, HttpServer, Responder,
};
use actix_web_actors::ws;
use actix_cors::Cors;
use anyhow::Context;
use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::Command,
    sync::mpsc,
};
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

#[derive(Clone, Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse { status: "ok" })
}

// ---------- State & Models ----------

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AgentKind {
    Gemini,
    Claude,
    Codex,
}

#[derive(Clone, Serialize, Deserialize)]
struct Project {
    id: Uuid,
    name: String,
    path: PathBuf,
    preview_port: Option<u16>,
}

#[derive(Clone, Serialize, Deserialize)]
#[allow(dead_code)]
struct SessionConfig {
    id: Uuid,
    project: Option<Uuid>,
    agent: AgentKind,
    prompt: String,
    interactive: bool,
    cwd: PathBuf,
}

#[derive(Clone, Default)]
struct AppState {
    projects: Arc<parking_lot::Mutex<HashMap<Uuid, Project>>>,
    sessions: Arc<parking_lot::Mutex<HashMap<Uuid, SessionConfig>>>,
    storage: Arc<Storage>,
}

#[derive(Clone, Default)]
struct Storage {
    base: PathBuf,
}

impl Storage {
    fn new(base: PathBuf) -> Self {
        Self { base }
    }

    fn projects_path(&self) -> PathBuf {
        self.base.join("projects.json")
    }
    fn sessions_path(&self) -> PathBuf {
        self.base.join("sessions.json")
    }

    fn load_projects(&self) -> anyhow::Result<Vec<Project>> {
        let path = self.projects_path();
        if !path.exists() {
            return Ok(vec![]);
        }
        let bytes = std::fs::read(path)?;
        let items: Vec<Project> = serde_json::from_slice(&bytes)?;
        Ok(items)
    }

    fn save_projects(&self, items: &[Project]) -> anyhow::Result<()> {
        let path = self.projects_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_vec_pretty(items)?;
        std::fs::write(path, data)?;
        Ok(())
    }

    fn load_sessions(&self) -> anyhow::Result<Vec<SessionConfig>> {
        let path = self.sessions_path();
        if !path.exists() {
            return Ok(vec![]);
        }
        let bytes = std::fs::read(path)?;
        let items: Vec<SessionConfig> = serde_json::from_slice(&bytes)?;
        Ok(items)
    }

    fn save_sessions(&self, items: &[SessionConfig]) -> anyhow::Result<()> {
        let path = self.sessions_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_vec_pretty(items)?;
        std::fs::write(path, data)?;
        Ok(())
    }
}

// ---------- REST: Projects ----------

#[derive(Deserialize)]
struct CreateProjectRequest {
    name: String,
    path: Option<String>,
    git_url: Option<String>,
    preview_port: Option<u16>,
}

#[derive(Serialize)]
struct ProjectResponse {
    id: Uuid,
    name: String,
    path: String,
    preview_port: Option<u16>,
}

#[post("/projects")]
async fn create_project(
    state: Data<AppState>,
    body: Json<CreateProjectRequest>,
) -> actix_web::Result<Json<ProjectResponse>> {
    let req = body.into_inner();
    let base = req
        .path
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("workspaces").join(&req.name));
    
    if !base.exists() {
        std::fs::create_dir_all(&base).map_err(actix_web::error::ErrorInternalServerError)?;
    }

    if let Some(git_url) = req.git_url {
        // Simple git clone - in a production app we might want to check if dir is empty etc.
        let status = Command::new("git")
            .args(["clone", &git_url, "."])
            .current_dir(&base)
            .status()
            .await
            .map_err(actix_web::error::ErrorInternalServerError)?;
        
        if !status.success() {
            return Err(actix_web::error::ErrorInternalServerError("Git clone failed"));
        }
    }

    let project = Project {
        id: Uuid::new_v4(),
        name: req.name,
        path: base.clone(),
        preview_port: req.preview_port,
    };
    {
        let mut guard = state.projects.lock();
        guard.insert(project.id, project.clone());
    }
    // persist
    {
        let guard = state.projects.lock();
        let list: Vec<Project> = guard.values().cloned().collect();
        if let Err(err) = state.storage.save_projects(&list) {
            tracing::warn!("failed to save projects: {err}");
        }
    }

    Ok(Json(ProjectResponse {
        id: project.id,
        name: project.name,
        path: base.display().to_string(),
        preview_port: project.preview_port,
    }))
}

#[get("/projects")]
async fn list_projects(state: Data<AppState>) -> Json<Vec<ProjectResponse>> {
    let guard = state.projects.lock();
    let items = guard
        .values()
        .map(|p| ProjectResponse {
            id: p.id,
            name: p.name.clone(),
            path: p.path.display().to_string(),
            preview_port: p.preview_port,
        })
        .collect();
    Json(items)
}

// ---------- REST: Sessions ----------

#[derive(Deserialize)]
struct StartSessionRequest {
    project_id: Option<Uuid>,
    agent: AgentKind,
    prompt: String,
    interactive: Option<bool>,
}

#[derive(Serialize)]
struct StartSessionResponse {
    session_id: Uuid,
}

#[post("/sessions")]
async fn start_session(
    state: Data<AppState>,
    body: Json<StartSessionRequest>,
) -> actix_web::Result<Json<StartSessionResponse>> {
    let req = body.into_inner();
    let interactive = req.interactive.unwrap_or(false);

    let cwd = if let Some(pid) = req.project_id {
        let guard = state.projects.lock();
        guard
            .get(&pid)
            .map(|p| p.path.clone())
            .ok_or_else(|| actix_web::error::ErrorBadRequest("project not found"))?
    } else {
        std::env::current_dir().map_err(actix_web::error::ErrorInternalServerError)?
    };

    let id = Uuid::new_v4();
    let session = SessionConfig {
        id,
        project: req.project_id,
        agent: req.agent,
        prompt: req.prompt,
        interactive,
        cwd,
    };
    {
        let mut guard = state.sessions.lock();
        guard.insert(id, session);
    }
    // persist
    {
        let guard = state.sessions.lock();
        let list: Vec<SessionConfig> = guard.values().cloned().collect();
        if let Err(err) = state.storage.save_sessions(&list) {
            tracing::warn!("failed to save sessions: {err}");
        }
    }

    Ok(Json(StartSessionResponse { session_id: id }))
}

// ---------- Agent command builder ----------

fn build_command(config: &SessionConfig) -> anyhow::Result<Command> {
    let mut cmd = Command::new(match config.agent {
        AgentKind::Gemini => "gemini",
        AgentKind::Claude => "claude",
        AgentKind::Codex => "codex",
    });

    match config.agent {
        AgentKind::Gemini => {
            cmd.arg(&config.prompt);
            if config.interactive {
                cmd.arg("-i");
            }
        }
        AgentKind::Claude => {
            cmd.arg(&config.prompt);
            if !config.interactive {
                cmd.arg("-p");
            }
        }
        AgentKind::Codex => {
            if config.interactive {
                cmd.arg(&config.prompt);
            } else {
                cmd.args(["exec", &config.prompt]);
            }
        }
    }

    cmd.current_dir(&config.cwd);
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    if config.interactive {
        cmd.stdin(std::process::Stdio::piped());
    }
    Ok(cmd)
}

// ---------- WS messages ----------

#[derive(Serialize)]
struct WsEvent {
    kind: String,
    ts: i64,
    data: String,
    source: String,
}

#[derive(Message)]
#[rtype(result = "()")]
struct WsEventMsg(pub WsEvent);

// ---------- Session WS Actor ----------

struct AgentWs {
    session: SessionConfig,
    stdin_tx: Option<mpsc::UnboundedSender<String>>,
    last_heartbeat: Instant,
}

impl AgentWs {
    fn new(session: SessionConfig, _state: Data<AppState>) -> Self {
        Self {
            session,
            stdin_tx: None,
            last_heartbeat: Instant::now(),
        }
    }

    fn start_process(&mut self, ctx: &mut ws::WebsocketContext<Self>) -> anyhow::Result<()> {
        let mut command = build_command(&self.session)?;
        let mut child = command.spawn().context("failed to spawn agent process")?;

        // Handle stdin channel if interactive
        if let Some(stdin) = child.stdin.take() {
            let (tx, mut rx) = mpsc::unbounded_channel::<String>();
            tokio::spawn(async move {
                let mut stdin = stdin;
                while let Some(line) = rx.recv().await {
                    let _ = stdin.write_all(line.as_bytes()).await;
                    let _ = stdin.write_all(b"\n").await;
                    let _ = stdin.flush().await;
                }
            });
            self.stdin_tx = Some(tx);
        }

        let addr = ctx.address();

        // stdout
        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            let mut lines = reader.lines();
            let addr_clone: Addr<AgentWs> = addr.clone();
            actix::spawn(async move {
                while let Ok(Some(line)) = lines.next_line().await {
                    let is_diff = line.starts_with("diff ")
                        || line.starts_with("---")
                        || line.starts_with("+++");
                    let _ = addr_clone.do_send(WsEventMsg(WsEvent {
                        kind: if is_diff {
                            "diff".into()
                        } else {
                            "stdout".into()
                        },
                        ts: now_millis(),
                        data: line,
                        source: "stdout".into(),
                    }));
                }
            });
        }

        if let Some(stderr) = child.stderr.take() {
            let reader = BufReader::new(stderr);
            let mut lines = reader.lines();
            let addr_clone: Addr<AgentWs> = addr.clone();
            actix::spawn(async move {
                while let Ok(Some(line)) = lines.next_line().await {
                    let _ = addr_clone.do_send(WsEventMsg(WsEvent {
                        kind: "stderr".into(),
                        ts: now_millis(),
                        data: line,
                        source: "stderr".into(),
                    }));
                }
            });
        }

        // wait for completion
        let addr_clone: Addr<AgentWs> = addr.clone();
        actix::spawn(async move {
            if let Ok(status) = child.wait().await {
                let code = status
                    .code()
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "terminated".into());
                let _ = addr_clone.do_send(WsEventMsg(WsEvent {
                    kind: "exit".into(),
                    ts: now_millis(),
                    data: code,
                    source: "process".into(),
                }));
            }
        });

        Ok(())
    }

    fn hb(&self, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.run_interval(Duration::from_secs(10), |act, ctx| {
            if Instant::now().duration_since(act.last_heartbeat) > Duration::from_secs(25) {
                ctx.close(None);
                ctx.stop();
                return;
            }
            ctx.ping(b"ping");
        });
    }
}

impl Actor for AgentWs {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        self.hb(ctx);
        if let Err(err) = self.start_process(ctx) {
            ctx.text(
                serde_json::to_string(&WsEvent {
                    kind: "error".into(),
                    ts: now_millis(),
                    data: err.to_string(),
                    source: "server".into(),
                })
                .unwrap(),
            );
            ctx.close(None);
        }
    }

    fn stopping(&mut self, _ctx: &mut Self::Context) -> actix::Running {
        actix::Running::Stop
    }
}

impl Handler<WsEventMsg> for AgentWs {
    type Result = ();
    fn handle(&mut self, msg: WsEventMsg, ctx: &mut Self::Context) -> Self::Result {
        if let Ok(json) = serde_json::to_string(&msg.0) {
            ctx.text(json);
        }
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for AgentWs {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => {
                self.last_heartbeat = Instant::now();
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.last_heartbeat = Instant::now();
            }
            Ok(ws::Message::Text(text)) => {
                if let Some(tx) = &self.stdin_tx {
                    let _ = tx.send(text.to_string());
                }
                let _ = ctx.text(
                    serde_json::to_string(&WsEvent {
                        kind: "me".into(),
                        ts: now_millis(),
                        data: text.to_string(),
                        source: "client".into(),
                    })
                    .unwrap_or_else(|_| text.to_string()),
                );
            }
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            _ => {}
        }
    }
}

async fn ws_session_handler(
    path: ActixPath<Uuid>,
    req: HttpRequest,
    stream: web::Payload,
    state: Data<AppState>,
) -> Result<HttpResponse, Error> {
    let session_id = path.into_inner();
    let session = {
        let guard = state.sessions.lock();
        guard
            .get(&session_id)
            .cloned()
            .ok_or_else(|| actix_web::error::ErrorNotFound("session not found"))?
    };
    ws::start(AgentWs::new(session, state.clone()), &req, stream)
}

// Placeholder preview proxy; to be replaced with reverse proxy to dev server per project.
async fn preview_proxy(
    _req: HttpRequest,
    path: ActixPath<(Uuid, String)>,
    state: Data<AppState>,
) -> actix_web::Result<HttpResponse> {
    let (project_id, tail) = path.into_inner();
    let guard = state.projects.lock();
    let project = guard
        .get(&project_id)
        .ok_or_else(|| actix_web::error::ErrorNotFound("project not found"))?;
    let port = project.preview_port.unwrap_or_else(|| {
        std::env::var("DEFAULT_PREVIEW_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(4173)
    });
    drop(guard);

    let uri_tail = if tail.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", tail)
    };
    let target = format!("http://127.0.0.1:{port}{uri_tail}");

    Ok(HttpResponse::TemporaryRedirect()
        .append_header((actix_web::http::header::LOCATION, target))
        .finish())
}

fn now_millis() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

// keep simple echo for quick tests
struct EchoWs {
    last_heartbeat: Instant,
}
impl Default for EchoWs {
    fn default() -> Self {
        Self {
            last_heartbeat: Instant::now(),
        }
    }
}
impl Actor for EchoWs {
    type Context = ws::WebsocketContext<Self>;
    fn started(&mut self, ctx: &mut Self::Context) {
        ctx.run_interval(Duration::from_secs(5), |act, ctx| {
            if Instant::now().duration_since(act.last_heartbeat) > Duration::from_secs(15) {
                ctx.close(None);
                ctx.stop();
                return;
            }
            ctx.ping(b"ping");
        });
    }
}
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for EchoWs {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => {
                self.last_heartbeat = Instant::now();
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.last_heartbeat = Instant::now();
            }
            Ok(ws::Message::Text(text)) => ctx.text(text),
            Ok(ws::Message::Binary(bin)) => ctx.binary(bin),
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            _ => {}
        }
    }
}

async fn ws_echo(req: HttpRequest, stream: web::Payload) -> Result<HttpResponse, Error> {
    ws::start(EchoWs::default(), &req, stream)
}

// ---------- main ----------

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3201".into())
        .parse()
        .unwrap_or(3201);

    let storage_dir = std::env::var("STATE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".state"));
    let storage = Storage::new(storage_dir);

    let state = AppState {
        projects: Arc::new(parking_lot::Mutex::new(HashMap::new())),
        sessions: Arc::new(parking_lot::Mutex::new(HashMap::new())),
        storage: Arc::new(storage),
    };

    // load persisted
    if let Ok(projects) = state.storage.load_projects() {
        let mut guard = state.projects.lock();
        for p in projects {
            guard.insert(p.id, p);
        }
    }
    if let Ok(sessions) = state.storage.load_sessions() {
        let mut guard = state.sessions.lock();
        for s in sessions {
            guard.insert(s.id, s);
        }
    }

    let state = Data::new(state);

    println!("Starting server on 0.0.0.0:{port}");

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .app_data(state.clone())
            .wrap(cors)
            .wrap(Logger::default())
            .service(health)
            .service(create_project)
            .service(list_projects)
            .service(start_session)
            .route("/ws/echo", web::get().to(ws_echo))
            .route("/ws/{session_id}", web::get().to(ws_session_handler))
            .route(
                "/preview/{project_id}/{tail:.*}",
                web::get().to(preview_proxy),
            )
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
