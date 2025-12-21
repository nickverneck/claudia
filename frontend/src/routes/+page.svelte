<script lang="ts">
  import Sidebar from '$lib/components/dashboard/Sidebar.svelte';
  import CreatePrompt from '$lib/components/dashboard/CreatePrompt.svelte';
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';

  const backendUrl = 'http://localhost:3201';
  let projects: any[] = [];
  let isLoading = true;

  onMount(async () => {
    try {
      const res = await fetch(`${backendUrl}/projects`);
      projects = await res.json();
    } catch (e) {
      console.error(e);
    } finally {
      isLoading = false;
    }
  });

  const handleCreate = async (prompt: string) => {
    // For now, generate a random name and create project
    // In future this would start the conceptualization flow
    const name = `project-${Math.random().toString(36).substring(7)}`;
    try {
       const res = await fetch(`${backendUrl}/projects`, {
         method: 'POST',
         headers: {'Content-Type': 'application/json'},
         body: JSON.stringify({ name })
       });
       const p = await res.json();
       
       // Start session with prompt
       await fetch(`${backendUrl}/sessions`, {
           method: 'POST',
           headers: {'Content-Type': 'application/json'},
           body: JSON.stringify({
               project_id: p.id,
               agent: 'gemini',
               prompt: prompt,
               interactive: true
           })
       });
       
       goto(`/project/${p.id}`);
    } catch(err) {
        console.error(err);
    }
  };
</script>

<div class="flex min-h-screen bg-background text-white font-sans selection:bg-primary/30">
  <Sidebar />
  
  <main class="flex-1 relative overflow-hidden">
    <!-- Background gradients -->
    <div class="absolute top-0 left-0 w-full h-96 bg-gradient-to-b from-[#1a1f2e] to-transparent pointer-events-none"></div>
    <div class="absolute top-[-10%] right-[-5%] w-96 h-96 bg-primary/5 rounded-full blur-[128px] pointer-events-none"></div>
    <div class="absolute bottom-[-10%] left-[-5%] w-96 h-96 bg-purple-500/5 rounded-full blur-[128px] pointer-events-none"></div>

    <div class="relative z-10 flex flex-col h-full items-center justify-center p-6">
       <CreatePrompt onSubmit={handleCreate} />
       
       <!-- Recent projects (Mobile only fallback for now or desktop list below) -->
       {#if projects.length > 0}
         <div class="mt-16 w-full max-w-4xl">
            <h3 class="text-white/40 text-sm font-medium uppercase tracking-wider mb-4 border-b border-white/5 pb-2">Recent Projects</h3>
            <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                {#each projects.slice(0, 3) as p}
                    <a href="/project/{p.id}" class="group block p-4 rounded-xl bg-white/5 border border-white/5 hover:bg-white/10 hover:border-white/10 transition-all">
                        <div class="flex items-center justify-between mb-2">
                            <span class="font-medium text-white group-hover:text-primary transition-colors">{p.name}</span>
                            <span class="text-xs px-2 py-0.5 rounded-full bg-white/5 text-white/40">App</span>
                        </div>
                        <p class="text-sm text-white/40 truncate">{p.path}</p>
                    </a>
                {/each}
            </div>
         </div>
       {/if}
    </div>
  </main>
</div>
