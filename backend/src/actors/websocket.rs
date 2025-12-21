use crate::models::domain::{AgentKind, SessionConfig, WsEvent};
use crate::models::state::AppState;
use actix::{Actor, ActorContext, Addr, AsyncContext, Handler, Message, StreamHandler};
use actix_web_actors::ws;
use anyhow::Context;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::Command,
    sync::mpsc,
};
use actix_web::web::Data;

#[derive(Message)]
#[rtype(result = "()")]
pub struct WsEventMsg(pub WsEvent);

pub struct AgentWs {
    session: SessionConfig,
    stdin_tx: Option<mpsc::UnboundedSender<String>>,
    last_heartbeat: Instant,
}

impl AgentWs {
    pub fn new(session: SessionConfig, _state: Data<AppState>) -> Self {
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

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

// keep simple echo for quick tests
pub struct EchoWs {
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
