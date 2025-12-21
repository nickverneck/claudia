<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';

  const backendUrl = 'http://localhost:3201';

  let projects: { id: string; name: string; path: string; preview_port?: number | null }[] = [];
  let isLoading = true;
  let showCreateModal = false;
  let errorMsg: string | null = null;
  let isCreating = false;

  // New project form
  let newName = '';
  let newPath = '';
  let gitUrl = '';
  let previewPort: number | null = null;
  let importMethod: 'scratch' | 'github' = 'scratch';

  onMount(async () => {
    await loadProjects();
  });

  const loadProjects = async () => {
    try {
      isLoading = true;
      const res = await fetch(`${backendUrl}/projects`);
      if (!res.ok) throw new Error('Failed to load projects');
      projects = await res.json();
    } catch (err) {
      console.error(err);
      errorMsg = "Could not connect to backend";
    } finally {
      isLoading = false;
    }
  };

  const createProject = async () => {
    if (!newName.trim()) return;
    isCreating = true;
    errorMsg = null;
    try {
      const payload: any = { 
        name: newName, 
        preview_port: previewPort 
      };
      if (newPath.trim()) payload.path = newPath;
      if (importMethod === 'github' && gitUrl.trim()) payload.git_url = gitUrl;

      const res = await fetch(`${backendUrl}/projects`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload)
      });

      if (!res.ok) {
          const text = await res.text();
          throw new Error(text || 'Failed to create project');
      }
      
      const proj = await res.json();
      goto(`/project/${proj.id}`);
    } catch (err: any) {
      errorMsg = err.message || "Failed to create project";
    } finally {
      isCreating = false;
    }
  };
</script>

<svelte:head>
  <title>Dashboard | Remote AI Orchestrator</title>
</svelte:head>

<div class="dashboard">
  <header class="hero">
    <div class="hero">
      <p class="eyebrow">Cloud Workspace</p>
      <h1>Select a project to begin</h1>
    </div>
  </header>

  <main class="content">
    <div class="project-grid">
      <!-- Create New Card -->
      <button class="card create-card glass" on:click={() => showCreateModal = true}>
        <div class="plus-icon">+</div>
        <h3>New Project</h3>
        <p>Start from scratch or import from Git</p>
      </button>

      <!-- Existing Projects -->
      {#each projects as project}
        <a href="/project/{project.id}" class="card project-card glass">
          <div class="card-header">
            <span class="folder-icon">📁</span>
            <span class="port-pill">Port {project.preview_port || 3200}</span>
          </div>
          <h3>{project.name}</h3>
          <p class="path">{project.path}</p>
          <div class="card-footer">
             <span>Open Workspace →</span>
          </div>
        </a>
      {/each}
    </div>

    {#if isLoading && projects.length === 0}
      <div class="loading-state">
        <div class="spinner"></div>
        <p>Scanning workspaces...</p>
      </div>
    {/if}

    {#if !isLoading && projects.length === 0 && !showCreateModal}
      <Motion initial={{ opacity: 0 }} animate={{ opacity: 1 }}>
        <div class="empty-state">
          <p>No projects found. Create your first one to get started.</p>
        </div>
      </Motion>
    {/if}
  </main>

  <!-- Create Project Modal -->
  {#if showCreateModal}
    <div class="modal-overlay" on:click|self={() => showCreateModal = false}>
      <div class="modal-content glass-strong">
        <header>
          <h2>Initialize Project</h2>
          <button class="close" on:click={() => showCreateModal = false}>×</button>
        </header>

        <div class="form">
          <div class="tabs-mini">
            <button class:active={importMethod === 'scratch'} on:click={() => importMethod = 'scratch'}>New Workspace</button>
            <button class:active={importMethod === 'github'} on:click={() => importMethod = 'github'}>Import Github</button>
          </div>

          <div class="field">
            <label for="name">Project Name</label>
            <input id="name" placeholder="my-awesome-app" bind:value={newName} />
          </div>

          {#if importMethod === 'github'}
            <div class="field">
                <label for="git">GitHub Repository URL</label>
                <input id="git" placeholder="https://github.com/user/repo" bind:value={gitUrl} />
            </div>
          {:else}
            <div class="field">
                <label for="path">Custom Path (Optional)</label>
                <input id="path" placeholder="workspaces/my-app" bind:value={newPath} />
            </div>
          {/if}

          <div class="field">
            <label for="port">Preview Port</label>
            <input id="port" type="number" placeholder="3200" bind:value={previewPort} />
          </div>

          {#if errorMsg}
            <p class="error">{errorMsg}</p>
          {/if}

          <footer>
            <button class="cancel" on:click={() => showCreateModal = false}>Cancel</button>
            <button class="submit" on:click={createProject} disabled={isCreating || !newName}>
              {isCreating ? 'Creating...' : 'Launch Project'}
            </button>
          </footer>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .dashboard {
    min-height: 100vh;
    padding: 60px 20px;
    max-width: 1200px;
    margin: 0 auto;
  }

  .hero {
    text-align: center;
    margin-bottom: 60px;
  }

  .eyebrow {
    text-transform: uppercase;
    letter-spacing: 0.2em;
    font-size: 14px;
    color: #52ff7d;
    font-weight: 600;
    margin-bottom: 12px;
  }

  h1 {
    font-size: clamp(32px, 5vw, 48px);
    margin: 0;
    background: linear-gradient(to right, #fff, #9fb5c9);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
  }

  .project-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 24px;
  }

  .card {
    border-radius: 20px;
    padding: 32px;
    text-decoration: none;
    color: inherit;
    transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
    display: flex;
    flex-direction: column;
    text-align: left;
    border: 1px solid rgba(255, 255, 255, 0.08);
  }

  .glass {
    background: rgba(255, 255, 255, 0.03);
    backdrop-filter: blur(10px);
  }

  .card:hover {
    transform: translateY(-8px);
    background: rgba(255, 255, 255, 0.06);
    border-color: rgba(82, 255, 125, 0.3);
    box-shadow: 0 20px 40px rgba(0, 0, 0, 0.4);
  }

  .create-card {
    border: 2px dashed rgba(255, 255, 255, 0.1);
    background: transparent;
    cursor: pointer;
    align-items: center;
    justify-content: center;
    text-align: center;
  }

  .create-card:hover {
      border-style: solid;
      border-color: #52ff7d;
  }

  .plus-icon {
    font-size: 48px;
    color: #52ff7d;
    margin-bottom: 16px;
    line-height: 1;
  }

  .project-card h3 {
      font-size: 22px;
      margin: 16px 0 8px;
  }

  .path {
      font-size: 14px;
      color: #9fb5c9;
      margin: 0;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
  }

  .card-header {
      display: flex;
      justify-content: space-between;
      align-items: center;
  }

  .folder-icon {
      font-size: 24px;
  }

  .port-pill {
      font-size: 11px;
      background: rgba(82, 255, 125, 0.1);
      color: #52ff7d;
      padding: 4px 10px;
      border-radius: 999px;
      font-weight: 600;
  }

  .card-footer {
      margin-top: 32px;
      font-size: 14px;
      font-weight: 600;
      color: #52ff7d;
      opacity: 0;
      transform: translateX(-10px);
      transition: 0.3s;
  }

  .card:hover .card-footer {
      opacity: 1;
      transform: translateX(0);
  }

  /* Modal */
  .modal-overlay {
      position: fixed;
      inset: 0;
      background: rgba(0, 0, 0, 0.8);
      backdrop-filter: blur(8px);
      display: flex;
      align-items: center;
      justify-content: center;
      z-index: 100;
      padding: 20px;
  }

  .modal-content {
      width: 100%;
      max-width: 500px;
      padding: 32px;
      border-radius: 24px;
  }

  .glass-strong {
      background: #111827;
      border: 1px solid rgba(255, 255, 255, 0.1);
      box-shadow: 0 30px 60px rgba(0, 0, 0, 0.5);
  }

  header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      margin-bottom: 24px;
  }

  .close {
      background: none;
      border: none;
      color: #9fb5c9;
      font-size: 28px;
      cursor: pointer;
  }

  .tabs-mini {
      display: flex;
      background: rgba(255, 255, 255, 0.05);
      padding: 4px;
      border-radius: 12px;
      margin-bottom: 24px;
  }

  .tabs-mini button {
      flex: 1;
      border: none;
      background: transparent;
      color: #9fb5c9;
      padding: 8px;
      border-radius: 10px;
      cursor: pointer;
      font-weight: 500;
      transition: 0.2s;
  }

  .tabs-mini button.active {
      background: #52ff7d;
      color: #041009;
  }

  .field {
      margin-bottom: 20px;
  }

  .field label {
      display: block;
      font-size: 13px;
      color: #9fb5c9;
      margin-bottom: 8px;
  }

  .field input {
      width: 100%;
      background: rgba(255, 255, 255, 0.06);
      border: 1px solid rgba(255, 255, 255, 0.1);
      border-radius: 12px;
      padding: 12px 16px;
      color: #fff;
      font-size: 16px;
      outline: none;
  }

  .field input:focus {
      border-color: #52ff7d;
  }

  .error {
      color: #ff6b6b;
      font-size: 14px;
      margin-bottom: 20px;
  }

  footer {
      display: flex;
      gap: 12px;
      margin-top: 32px;
  }

  footer button {
      flex: 1;
      padding: 14px;
      border-radius: 14px;
      font-weight: 700;
      cursor: pointer;
      transition: 0.2s;
  }

  .cancel {
      background: rgba(255, 255, 255, 0.05);
      border: 1px solid rgba(255, 255, 255, 0.1);
      color: #9fb5c9;
  }

  .submit {
      background: #52ff7d;
      border: none;
      color: #041009;
  }

  .submit:disabled {
      opacity: 0.5;
      cursor: not-allowed;
  }

  .loading-state, .empty-state {
      text-align: center;
      padding: 100px 0;
      color: #9fb5c9;
  }

  .spinner {
      width: 40px;
      height: 40px;
      border: 3px solid rgba(82, 255, 125, 0.1);
      border-top-color: #52ff7d;
      border-radius: 50%;
      animation: spin 1s linear infinite;
      margin: 0 auto 20px;
  }

  @keyframes spin {
      to { transform: rotate(360deg); }
  }
</style>
