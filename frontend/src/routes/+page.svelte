<script lang="ts">
  import { onMount } from 'svelte';
  import { Motion } from '@motionone/svelte';

  type Tab = 'chat' | 'terminal' | 'logs';
  type Agent = 'gemini' | 'claude' | 'codex';

  type WsEvent = {
    kind: string;
    data: string;
    ts: number;
  };

  const backendUrl = 'http://localhost:3201';

  let tab: Tab = 'chat';
  let wsStatus: 'disconnected' | 'connecting' | 'connected' | 'reconnecting' = 'disconnected';
  let events: WsEvent[] = [];
  let stream: WsEvent[] = [{ kind: 'meta', data: '(connect to backend to see agent output)', ts: Date.now() }];
  let input = '';
  let touchStartX = 0;
  let showPreview = false;
  let sessionId: string | null = null;
  let projects: { id: string; name: string; path: string; preview_port?: number | null }[] = [];
  let projectId: string | null = null;
  let newProjectName = '';
  let newProjectPort: number | null = null;
  let agent: Agent = 'gemini';
  let prompt = 'list files';
  let interactive = true;
  let isStarting = false;
  let errorMsg: string | null = null;

  let ws: WebSocket | null = null;

  import { AnsiUp } from 'ansi_up';
  const ansi = new AnsiUp();

  const addEvent = (kind: string, data: string, ts?: number, source?: string) => {
    const ev = { kind, data, ts: ts ?? Date.now(), source: source ?? kind };
    events = [...events.slice(-200), ev];
    if (kind !== 'log') {
      stream = [...stream.slice(-200), ev];
    }
  };

  const wsUrlForSession = (id: string) => backendUrl.replace(/^http/, 'ws') + `/ws/${id}`;
  const previewUrl = projectId ? `${backendUrl}/preview/${projectId}/` : `${backendUrl}/preview/00000000-0000-0000-0000-000000000000/`;

  const connectWs = (id: string) => {
    if (ws) ws.close();
    wsStatus = 'connecting';
    const socket = new WebSocket(wsUrlForSession(id));
    ws = socket;
    socket.onopen = () => {
      wsStatus = 'connected';
      addEvent('meta', `connected to session ${id}`);
    };
    socket.onclose = () => {
      wsStatus = 'reconnecting';
      addEvent('meta', 'connection closed, retrying...');
      setTimeout(() => connectWs(id), 800);
    };
    socket.onmessage = (event) => {
      try {
        const parsed = JSON.parse(event.data);
        addEvent(parsed.kind ?? 'message', parsed.data ?? event.data, parsed.ts, parsed.source);
      } catch (_err) {
        addEvent('message', event.data);
      }
    };
    socket.onerror = () => {
      wsStatus = 'reconnecting';
      addEvent('error', 'websocket error');
    };
  };

  const startSession = async () => {
    if (!prompt.trim()) {
      errorMsg = 'Prompt is required';
      return;
    }
    isStarting = true;
    errorMsg = null;
    try {
      const res = await fetch(`${backendUrl}/sessions`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          project_id: projectId,
          agent,
          prompt,
          interactive
        })
      });
      if (!res.ok) throw new Error(`Failed to start session (${res.status})`);
      const data = await res.json();
      sessionId = data.session_id;
      if (sessionId) {
        connectWs(sessionId);
      }
    } catch (err: unknown) {
      const message = err instanceof Error ? err.message : 'unknown error';
      errorMsg = message;
      addEvent('error', message);
    } finally {
      isStarting = false;
    }
  };

  const handleSend = () => {
    if (!input.trim()) return;
    if (ws && ws.readyState === WebSocket.OPEN && interactive) {
      ws.send(input);
    }
    addEvent('me', input);
    input = '';
  };

  const onTouchStart = (event: TouchEvent) => {
    touchStartX = event.touches[0].clientX;
  };

  const onTouchEnd = (event: TouchEvent) => {
    const dx = event.changedTouches[0].clientX - touchStartX;
    if (dx < -60) showPreview = true;
    if (dx > 60) showPreview = false;
  };

  onMount(() => {
    addEvent('meta', 'ready to start a session');
    loadProjects();
  });

  const loadProjects = async () => {
    try {
      const res = await fetch(`${backendUrl}/projects`);
      if (!res.ok) throw new Error('Failed to load projects');
      projects = await res.json();
      if (projects.length && !projectId) {
        projectId = projects[0].id;
      }
    } catch (err) {
      console.error(err);
    }
  };

  const createProject = async () => {
    if (!newProjectName.trim()) return;
    try {
      const res = await fetch(`${backendUrl}/projects`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name: newProjectName, preview_port: newProjectPort })
      });
      if (!res.ok) throw new Error('Failed to create project');
      const proj = await res.json();
      projects = [...projects, proj];
      projectId = proj.id;
      newProjectName = '';
      newProjectPort = null;
    } catch (err) {
      console.error(err);
    }
  };
</script>

<svelte:head>
  <title>Remote AI Orchestrator</title>
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="anonymous" />
  <link
    href="https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@400;500;600&display=swap"
    rel="stylesheet"
  />
</svelte:head>

<div class="page" on:touchstart={onTouchStart} on:touchend={onTouchEnd}>
  <header class="topbar">
    <div>
      <p class="eyebrow">AI CLI Orchestrator</p>
      <h1>Chat left · Preview right</h1>
    </div>
    <div class="status-dot" data-state={wsStatus}></div>
  </header>

  <main class="grid">
    <section class="chat-card glass">
      <div class="session-bar glass-strong">
        <div class="field">
          <label for="agent">Agent</label>
          <select id="agent" bind:value={agent}>
            <option value="gemini">Gemini</option>
            <option value="claude">Claude</option>
            <option value="codex">Codex</option>
          </select>
        </div>
        <div class="field">
          <label for="mode">Mode</label>
          <button id="mode" class:active={interactive} on:click={() => (interactive = !interactive)}>
            {interactive ? 'Interactive' : 'One-shot'}
          </button>
        </div>
        <div class="field">
          <label for="project">Project</label>
          <select id="project" bind:value={projectId}>
            {#if !projects.length}
              <option value={null}>No projects</option>
            {:else}
              {#each projects as proj}
                <option value={proj.id}>{proj.name} ({proj.preview_port ?? '4173'})</option>
              {/each}
            {/if}
          </select>
        </div>
        <div class="field prompt">
          <label for="prompt">Prompt</label>
          <input id="prompt" placeholder='e.g. "gemini: list files"' bind:value={prompt} />
        </div>
        <button class="start" on:click={startSession} disabled={isStarting}>
          {isStarting ? 'Starting...' : sessionId ? 'Restart Session' : 'Start Session'}
        </button>
      </div>

      {#if errorMsg}
        <div class="error-banner glass-strong">{errorMsg}</div>
      {/if}

      <div class="tabs">
        <button class:active={tab === 'chat'} on:click={() => (tab = 'chat')}>Chat</button>
        <button class:active={tab === 'terminal'} on:click={() => (tab = 'terminal')}>Terminal</button>
        <button class:active={tab === 'logs'} on:click={() => (tab = 'logs')}>Logs</button>
      </div>

      {#if tab === 'chat'}
        <div class="messages">
          {#each events as msg, idx}
            <Motion
              tag="div"
              initial={{ opacity: 0, y: 12 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ delay: idx * 0.02, duration: 0.2 }}
            >
              <article class="bubble" data-kind={msg.kind}>
                <div class="bubble-meta">
                  <span class="role">{msg.kind}</span>
                  <span class="time">{new Date(msg.ts).toLocaleTimeString()}</span>
                </div>
                {#if msg.kind === 'diff'}
                  <pre class="diff">{msg.data}</pre>
                {:else}
                  <p>{msg.data}</p>
                {/if}
              </article>
            </Motion>
          {/each}
        </div>
      {:else if tab === 'terminal'}
        <div class="stream">
          {#each stream as line}
            <p class={`line ${line.kind}`}>
              {@html ansi.ansi_to_html(line.data)}
            </p>
          {/each}
        </div>
      {:else}
        <div class="stream">
          <p>Logs feed will appear here.</p>
        </div>
      {/if}

      <div class="input-row glass-strong">
        <input
          placeholder="Instruct the swarm..."
          bind:value={input}
          on:keydown={(e) => e.key === 'Enter' && handleSend()}
        />
        <button on:click={handleSend} aria-label="Send">
          ➤
        </button>
      </div>
    </section>

    <section class="preview-card glass">
      <div class="preview-header">
        <div>
          <p class="eyebrow">Live Preview</p>
          <h3>Embedded dev server</h3>
        </div>
        <span class="pill">iframe</span>
      </div>
      <div class="preview-frame">
        <iframe src={previewUrl} title="App preview"></iframe>
      </div>
    </section>
  </main>

  <div class="mobile-preview {showPreview ? 'open' : ''}">
    <div class="preview-frame">
      <iframe src={previewUrl} title="App preview (mobile swipe)"></iframe>
    </div>
  </div>

  <nav class="mobile-nav glass-strong">
    <div class="nav-buttons">
      <button class:active={tab === 'chat'} on:click={() => (tab = 'chat')}>
        <span class="dot"></span> Chat
      </button>
      <button class:active={tab === 'terminal'} on:click={() => (tab = 'terminal')}>Terminal</button>
      <button class:active={tab === 'logs'} on:click={() => (tab = 'logs')}>Logs</button>
    </div>
    <div class="input-shell">
      <input
        placeholder="Instruct the swarm..."
        bind:value={input}
        on:keydown={(e) => e.key === 'Enter' && handleSend()}
      />
      <button on:click={handleSend}>➤</button>
    </div>
  </nav>
</div>

<style>
  :global(body) {
    margin: 0;
    font-family: 'Space Grotesk', 'Inter', system-ui, -apple-system, sans-serif;
    background: radial-gradient(circle at 20% 20%, #1f2c33, #0a0f14 40%),
      radial-gradient(circle at 80% 0%, #1d2b38, transparent 35%),
      #0a0f14;
    color: #f3f7fb;
    min-height: 100vh;
  }

  .page {
    padding: 20px clamp(12px, 3vw, 32px) 120px;
    max-width: 1400px;
    margin: 0 auto;
    position: relative;
    overflow-x: hidden;
  }

  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 14px;
  }

  .eyebrow {
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #9fb5c9;
    font-size: 12px;
    margin: 0;
  }

  h1 {
    margin: 4px 0 0;
    font-size: clamp(20px, 3vw, 28px);
  }

  .status-dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    box-shadow: 0 0 12px #6fff7a;
  }
  .status-dot[data-state='disconnected'] {
    background: #ff6b6b;
    box-shadow: 0 0 8px #ff6b6b;
  }
  .status-dot[data-state='connected'] {
    background: #6fff7a;
  }
  .status-dot[data-state='reconnecting'],
  .status-dot[data-state='connecting'] {
    background: #f4d35e;
    box-shadow: 0 0 8px #f4d35e;
  }

  .grid {
    display: grid;
    grid-template-columns: minmax(320px, 1.1fr) minmax(360px, 1.4fr);
    gap: 16px;
  }

  .glass {
    background: linear-gradient(145deg, rgba(255, 255, 255, 0.06), rgba(255, 255, 255, 0.02));
    border: 1px solid rgba(255, 255, 255, 0.08);
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.32);
    border-radius: 20px;
    backdrop-filter: blur(12px);
  }

  .glass-strong {
    background: rgba(17, 24, 39, 0.72);
    border: 1px solid rgba(255, 255, 255, 0.1);
    backdrop-filter: blur(18px);
  }

  .chat-card {
    padding: 14px;
    display: flex;
    flex-direction: column;
    min-height: 70vh;
    gap: 10px;
  }

  .session-bar {
    display: grid;
    grid-template-columns: repeat(4, minmax(120px, 1fr));
    gap: 8px;
    align-items: end;
    padding: 10px;
    border-radius: 14px;
  }
  .field label {
    display: block;
    font-size: 12px;
    color: #9fb5c9;
    margin-bottom: 4px;
  }
  .field select,
  .field input {
    width: 100%;
    padding: 8px 10px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    color: #f8fbff;
  }
  .field button {
    width: 100%;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.08);
    color: #dbe7f5;
    cursor: pointer;
    transition: 0.2s ease;
  }
  .field button.active {
    background: #52ff7d;
    color: #041009;
    box-shadow: 0 8px 20px rgba(82, 255, 125, 0.5);
  }
  .field.prompt {
    grid-column: span 2;
  }
  .start {
    align-self: stretch;
    border: none;
    background: linear-gradient(120deg, #52ff7d, #29d17a);
    color: #041009;
    font-weight: 800;
    border-radius: 12px;
    cursor: pointer;
    padding: 12px;
    box-shadow: 0 12px 24px rgba(82, 255, 125, 0.45);
  }
  .start:disabled {
    opacity: 0.7;
    cursor: not-allowed;
  }

  .error-banner {
    padding: 10px;
    border-radius: 12px;
    color: #ffb4b4;
    border: 1px solid rgba(255, 100, 100, 0.4);
  }

  .tabs {
    display: inline-flex;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.04);
    padding: 4px;
    gap: 6px;
  }
  .tabs button {
    border: none;
    background: transparent;
    color: #dbe7f5;
    padding: 8px 12px;
    border-radius: 10px;
    cursor: pointer;
    transition: 0.2s ease;
    font-weight: 600;
  }
  .tabs button.active {
    background: #52ff7d;
    color: #041009;
    box-shadow: 0 8px 20px rgba(82, 255, 125, 0.5);
  }

  .messages {
    flex: 1;
    margin: 4px 0 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow-y: auto;
    padding-right: 4px;
  }

  .bubble {
    padding: 14px;
    border-radius: 16px;
    background: linear-gradient(160deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.02));
    border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .bubble[data-kind='stderr'] {
    border-color: rgba(255, 120, 120, 0.5);
  }
  .bubble[data-kind='diff'] {
    border-color: rgba(82, 255, 125, 0.6);
  }
  .bubble-meta {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 6px;
    color: #9fb5c9;
    font-size: 12px;
  }
  .role {
    text-transform: uppercase;
    letter-spacing: 0.08em;
    font-weight: 700;
    color: #8fe6ab;
  }
  .bubble p {
    margin: 0;
    line-height: 1.5;
  }
  .diff {
    margin: 0;
    padding: 10px;
    border-radius: 12px;
    background: rgba(0, 0, 0, 0.35);
    font-family: 'SFMono-Regular', Menlo, Consolas, monospace;
    white-space: pre-wrap;
  }

  .stream {
    flex: 1;
    margin: 12px 0;
    padding: 12px;
    border-radius: 14px;
    background: rgba(0, 0, 0, 0.35);
    font-family: 'SFMono-Regular', Menlo, Consolas, monospace;
    color: #c0d1e5;
    overflow-y: auto;
  }
  .stream p {
    margin: 0 0 6px;
    white-space: pre-wrap;
  }
  .stream .stderr {
    color: #ffb4b4;
  }
  .stream .exit {
    color: #8fe6ab;
  }
  .stream .meta {
    color: #9fb5c9;
  }
  .ansi-bold {
    font-weight: 700;
  }
  .ansi-red {
    color: #ffb4b4;
  }
  .ansi-green {
    color: #8fe6ab;
  }
  .ansi-yellow {
    color: #f4d35e;
  }
  .ansi-blue {
    color: #8bbcff;
  }
  .ansi-dim {
    color: #9fb5c9;
  }

  .input-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: 14px;
  }
  .input-row input {
    flex: 1;
    background: transparent;
    border: none;
    color: #f8fbff;
    font-size: 15px;
    outline: none;
  }
  .input-row button {
    width: 42px;
    height: 42px;
    border-radius: 50%;
    border: none;
    background: #52ff7d;
    color: #041009;
    font-weight: 800;
    cursor: pointer;
    box-shadow: 0 10px 24px rgba(82, 255, 125, 0.45);
  }

  .preview-card {
    padding: 14px;
    min-height: 70vh;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .preview-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .pill {
    padding: 6px 10px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .preview-frame {
    flex: 1;
    border-radius: 16px;
    overflow: hidden;
    background: #0d141b;
    border: 1px solid rgba(255, 255, 255, 0.08);
  }
  iframe {
    width: 100%;
    height: 100%;
    border: none;
    background: #0d141b;
  }

  .mobile-nav {
    display: none;
  }
  .mobile-preview {
    display: none;
  }

  @media (max-width: 960px) {
    .grid {
      grid-template-columns: 1fr;
    }
    .preview-card {
      display: none;
    }
    .session-bar {
      grid-template-columns: repeat(2, minmax(140px, 1fr));
    }
    .field.prompt {
      grid-column: span 2;
    }

    .mobile-preview {
      display: block;
      position: fixed;
      inset: 0;
      background: rgba(0, 0, 0, 0.6);
      backdrop-filter: blur(10px);
      transform: translateX(100%);
      transition: transform 0.35s ease;
      z-index: 8;
    }
    .mobile-preview.open {
      transform: translateX(0);
    }
    .mobile-preview .preview-frame {
      height: 100%;
      border-radius: 0;
    }

    .mobile-nav {
      display: flex;
      flex-direction: column;
      gap: 12px;
      position: fixed;
      left: 50%;
      bottom: 18px;
      transform: translateX(-50%);
      width: min(420px, 94vw);
      padding: 14px;
      border-radius: 20px;
      z-index: 9;
      box-shadow: 0 24px 50px rgba(0, 0, 0, 0.4);
    }
    .nav-buttons {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 8px;
    }
    .nav-buttons button {
      border: 1px solid rgba(255, 255, 255, 0.1);
      border-radius: 14px;
      padding: 10px;
      background: rgba(255, 255, 255, 0.06);
      color: #dbe7f5;
      font-weight: 700;
      cursor: pointer;
      transition: 0.2s ease;
    }
    .nav-buttons button.active {
      background: #52ff7d;
      color: #041009;
      box-shadow: 0 10px 22px rgba(82, 255, 125, 0.4);
    }
    .nav-buttons .dot {
      width: 10px;
      height: 10px;
      background: currentColor;
      display: inline-block;
      border-radius: 50%;
      margin-right: 6px;
    }
    .input-shell {
      display: flex;
      align-items: center;
      background: rgba(255, 255, 255, 0.06);
      border: 1px solid rgba(255, 255, 255, 0.1);
      border-radius: 14px;
      padding: 10px;
      gap: 10px;
    }
    .input-shell input {
      flex: 1;
      border: none;
      background: transparent;
      color: #f8fbff;
      font-size: 15px;
      outline: none;
    }
    .input-shell button {
      width: 42px;
      height: 42px;
      border-radius: 50%;
      border: none;
      background: #52ff7d;
      color: #041009;
      font-weight: 800;
      cursor: pointer;
    }
  }
</style>
      <div class="project-create glass-strong">
        <div class="field">
          <label for="newname">New project name</label>
          <input id="newname" placeholder="demo-app" bind:value={newProjectName} />
        </div>
        <div class="field">
          <label for="newport">Preview port (optional)</label>
          <input
            id="newport"
            type="number"
            min="1"
            max="65535"
            placeholder="4173"
            bind:value={newProjectPort}
          />
        </div>
        <button class="start secondary" on:click={createProject}>Create & select</button>
      </div>
