# Remote AI CLI Orchestrator - Plan

## Goal
Build a Rust backend that can spawn/stream output from CLI AI subagents and surface it in a Svelte (desktop + mobile) UI. Desktop shows Chat + live preview side‑by‑side; mobile uses bottom nav (Chat/Terminal/Logs) with framer-motion gestures to reveal the preview. Initial phase runs directly on a project folder; later isolates projects via docker/claudebox.

## High-Level Architecture
- **Backend (Rust, Tokio, Axum or Actix, WebSockets):** 
  - Spawn CLI tools/subagents (likely via `tokio::process::Command`), capture STDOUT/STDERR, stream over websockets.
  - Provide HTTP APIs for project management (list/create/pull projects), session state, and serving preview proxy.
  - File-system watcher to trigger preview reloads (e.g., `notify` crate).
  - Auth (basic token at first).
- **Frontend (SvelteKit):**
  - Desktop layout: **Chat left, Preview right** (confirmed).
  - Mobile layout: full-screen chat with bottom nav; framer-motion-like animations (use `@motionone/svelte` for Svelte).
  - Websocket client for streamed logs and chat events.
  - Terminal and Logs tabs reuse stream feed; preview shown via embedded iframe pointing to backend preview proxy.
- **Preview Delivery:** 
  - Option A: Static file server + reverse proxy to running dev server per project (http://localhost:PORT) exposed through backend and framed in the UI.
  - Option B: Headless browser screenshot stream (heavier; keep as stretch).

## Research Notes
- **Web preview from local code:** 
  - Most straightforward: start the target project’s dev server inside its folder (or container) on an assigned port; backend reverse-proxies `/preview/{project}` to that port and sets `X-Frame-Options` to allow iframe embedding.
  - Security: sandbox preview origin; consider same-site cookies; enable CSRF protection for state-changing routes.
- **Streaming CLI output:** 
  - Use `tokio::process::Command` with `Stdio::piped()`, spawn tasks reading `BufReader::lines()` and forward to websocket sink.
  - Consider multiplexing channels: use structured events `{source: stdout/stderr, ts, line}`.
- **Mobile gestures:** 
  - Svelte + `@motionone/svelte` supports swipe/drag; implement horizontal swipe to toggle preview overlay.
- **Project isolation (future):**
  - Each project mapped to a Claudebox-managed docker container. Backend requests container start/stop; websocket attaches to process inside container (via `docker exec` or `nsenter`).
  - Volume mount for user repo; network namespace per project.

## Data Model (early)
- Project { id, name, path, repo_url?, status }
- Session { id, project_id, agent_cmd, start_time }
- StreamEvent { session_id, kind: stdout|stderr|meta, message, ts }

## Early Milestones
1) **Scaffold** Rust service with websocket streaming + simple REST.
2) **Svelte** UI skeleton desktop + mobile navigation + websocket hook.
3) **Preview proxy** to existing dev server, iframe in UI.
4) **Project picker**: create folder or git clone; persist in simple JSON store.
5) **Auth & settings** (token env var).
6) **Stretch:** docker/claudebox isolation.

## Task Backlog (atomic, subagent-friendly)
Backend
- [ ] Scaffold Actix Web service with health check.
- [ ] Implement websocket endpoint that echos test stream; add heartbeat.
- [ ] Build `ProcessRunner`: spawn CLI command, read stdout/stderr, send structured events to channel.
- [ ] Wire websocket to `ProcessRunner` output (start command on connect with params).
- [ ] Command presets for agents (gemini/claude/codex) supporting interactive/non-interactive variants; validate user selection.
- [ ] Add REST: list/create project (path), start session (command + cwd), list sessions.
- [ ] File watcher service to broadcast change events (for preview reload).
- [ ] Preview reverse-proxy: map project->port, forward HTTP to port, set headers to allow iframe.
- [ ] Auth middleware (token from env).

Frontend
- [ ] SvelteKit project scaffold with Tailwind or custom tokens.
- [ ] Desktop layout: chat pane (left) + preview iframe (right); resizable splitter; glassmorphism theme.
- [ ] Websocket client store; render streamed lines in chat/log panes.
- [ ] Mobile layout: glassy bottom nav (Chat/Terminal/Logs) matching provided reference; swipe to preview overlay with motion animations.
- [ ] Terminal view component with ANSI support (use xterm.js or lightweight parser).
- [ ] Project picker screen: create folder or git clone form.
- [ ] Settings page for auth token/backend URL.
- [ ] Chat UI styling inspired by reference (no avatar), bubble glassmorphism, timestamp chips.
- [ ] Chat diff viewer: render unified diffs posted by agent; syntax highlighting + copy button.

Infrastructure / Future
- [ ] Define Claudebox integration interface (start/stop container, exec, port map).
- [ ] Write docs for security considerations and cross-origin framing.

## Open Questions
- Clarify desktop layout sides (chat vs preview) per user preference.
- Should agent commands be preconfigured or arbitrary shell? (Security implications.)
- Do we need persistence (SQLite) vs JSON file for now?

## Next Steps
- Confirm layout preference with user.
- Decide Axum vs Actix; proceed to scaffold backend and SvelteKit frontend.
