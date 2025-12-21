<script lang="ts">
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import ChatInterface from '$lib/components/workspace/ChatInterface.svelte';
  import TerminalLog from '$lib/components/workspace/TerminalLog.svelte';
  import SwipeContainer from '$lib/components/mobile/SwipeContainer.svelte';
  // import CodeBrowser from '$lib/components/workspace/CodeBrowser.svelte'; 
  import { Split, Play, Square, Smartphone, Monitor } from 'lucide-svelte';

  const backendUrl = 'http://localhost:3201';
  let projectId = page.params.id;
  
  let tab: 'chat' | 'terminal' = 'chat';
  let isMobile = false;
  let activeMobileIndex = 0; // 0=Chat, 1=Terminal, 2=Preview
  
  // State
  let messages: any[] = [];
  let logs: any[] = [];
  let isRunning = true;
  let ws: WebSocket;

  // Tabs for right pane
  let rightTab: 'preview' | 'code' = 'preview';

  onMount(() => {
    checkMobile();
    window.addEventListener('resize', checkMobile);
    
    // Auto-connect to existing session if possible, else create new
    // For now assuming session exists or auto-creating not implemented in UI flow logic above
    // Just connecting to a hardcoded session workflow for demo
    
    return () => window.removeEventListener('resize', checkMobile);
  });
  
  const checkMobile = () => {
    isMobile = window.innerWidth < 768;
  };
  
  const handleSend = async (text: string) => {
      // Connect WS if not
      if (!ws) {
          // create session first logic here
          const res = await fetch(`${backendUrl}/sessions`, {
             method: 'POST',
             headers: {'Content-Type': 'application/json'},
             body: JSON.stringify({
                 project_id: projectId,
                 agent: 'gemini',
                 prompt: text, // Initial prompt
                 interactive: true
             })
          });
          const data = await res.json();
          connectWs(data.session_id);
          return;
      }
      
      ws.send(text);
      messages = [...messages, { source: 'client', data: text, ts: Date.now() }];
  };
  
  const connectWs = (sid: string) => {
      ws = new WebSocket(backendUrl.replace(/^http/, 'ws') + `/ws/${sid}`);
      ws.onmessage = (e) => {
          const msg = JSON.parse(e.data);
          if (msg.kind === 'stdout' || msg.kind === 'stderr') {
              logs = [...logs, msg];
          } else {
              messages = [...messages, msg];
          }
      };
  };

  const getPreviewUrl = (id: string) => `${backendUrl}/preview/${id}/`;
</script>

<div class="h-screen flex bg-background text-white overflow-hidden">
  <!-- Desktop Layout -->
  {#if !isMobile}
    <!-- Left Pane: Agent Interaction -->
    <div class="w-[450px] flex flex-col border-r border-white/5 bg-surface/50">
        <header class="h-12 border-b border-white/5 flex items-center justify-between px-4 bg-[#0e1216]">
            <div class="flex gap-2">
                <button 
                  class="px-3 py-1 rounded text-xs font-medium transition-colors {tab === 'chat' ? 'bg-primary/20 text-primary' : 'text-gray-400 hover:text-white'}"
                  on:click={() => tab = 'chat'}
                >
                    Chat
                </button>
                <button 
                  class="px-3 py-1 rounded text-xs font-medium transition-colors {tab === 'terminal' ? 'bg-primary/20 text-primary' : 'text-gray-400 hover:text-white'}"
                  on:click={() => tab = 'terminal'}
                >
                    Terminal
                </button>
            </div>
            <div class="flex items-center gap-2">
                <div class="w-2 h-2 rounded-full {isRunning ? 'bg-green-500 shadow-[0_0_8px_rgba(34,197,94,0.5)]' : 'bg-red-500'}"></div>
                <span class="text-xs text-gray-400">{isRunning ? 'Running' : 'Stopped'}</span>
            </div>
        </header>
        
        <div class="flex-1 overflow-hidden relative">
            {#if tab === 'chat'}
                <ChatInterface {messages} onSend={handleSend} />
            {:else}
                <TerminalLog {logs} />
            {/if}
        </div>
    </div>
    
    <!-- Right Pane: Preview & Code -->
    <div class="flex-1 flex flex-col bg-[#1c2128]">
        <header class="h-12 border-b border-white/5 flex items-center justify-between px-4 bg-[#0e1216]">
            <div class="flex gap-4">
                <button 
                    class="flex items-center gap-2 text-sm font-medium transition-colors {rightTab === 'preview' ? 'text-white' : 'text-gray-500 hover:text-gray-300'}"
                    on:click={() => rightTab = 'preview'}
                >
                    <Monitor size={16} /> Preview
                </button>
                <button 
                    class="flex items-center gap-2 text-sm font-medium transition-colors {rightTab === 'code' ? 'text-white' : 'text-gray-500 hover:text-gray-300'}"
                    on:click={() => rightTab = 'code'}
                >
                    <Split size={16} /> Code
                </button>
            </div>
            
            <div class="flex items-center gap-2">
                <button class="p-1.5 text-gray-400 hover:text-white bg-white/5 rounded">
                    {#if isRunning}
                        <Square size={14} />
                    {:else}
                        <Play size={14} />
                    {/if}
                </button>
                <div class="h-4 w-[1px] bg-white/10 mx-2"></div>
                <button class="text-xs text-secondary hover:text-white flex items-center gap-1">
                    localhost:3200 <span class="opacity-50">↗</span>
                </button>
            </div>
        </header>
        
        <div class="flex-1 relative">
            {#if rightTab === 'preview'}
                <iframe src={getPreviewUrl(projectId)} title="Preview" class="w-full h-full border-none bg-white"></iframe>
            {:else}
                <div class="flex h-full">
                    <!-- <CodeBrowser class="w-64" /> -->
                    <!-- Code Editor Placeholder -->
                    <div class="flex-1 flex items-center justify-center text-gray-500">
                        Select a file to edit
                    </div>
                </div>
            {/if}
        </div>
    </div>
  {:else}
    <!-- Mobile Layout -->
    <div class="h-full flex flex-col">
        <!-- Mobile Header -->
        <header class="h-14 border-b border-white/5 flex items-center justify-between px-4 bg-[#0e1216] shrink-0 z-20">
            <div class="flex items-center gap-3">
               <div class="w-8 h-8 rounded-lg bg-gradient-to-br from-primary to-primary/50 flex items-center justify-center font-bold text-black text-xs">AI</div>
               <span class="font-medium text-sm">Project {projectId?.substring(0,4)}...</span>
            </div>
            <div class="flex gap-1">
                 <!-- Indicator Dots -->
                 <div class="flex gap-1.5 items-center">
                    <div class="w-1.5 h-1.5 rounded-full {activeMobileIndex === 0 ? 'bg-primary' : 'bg-white/20'} transition-colors"></div>
                    <div class="w-1.5 h-1.5 rounded-full {activeMobileIndex === 1 ? 'bg-primary' : 'bg-white/20'} transition-colors"></div>
                    <div class="w-1.5 h-1.5 rounded-full {activeMobileIndex === 2 ? 'bg-primary' : 'bg-white/20'} transition-colors"></div>
                 </div>
            </div>
        </header>

        <div class="flex-1 overflow-hidden relative">
            <SwipeContainer 
                activeIndex={activeMobileIndex} 
                onSwipe={(dir) => {
                    if (dir === 'left' && activeMobileIndex < 2) activeMobileIndex++;
                    if (dir === 'right' && activeMobileIndex > 0) activeMobileIndex--;
                }}
            >
                <!-- Slide 1: Chat -->
                <div class="w-full h-full shrink-0 flex flex-col">
                    <ChatInterface {messages} onSend={handleSend} />
                </div>
                
                <!-- Slide 2: Terminal -->
                <div class="w-full h-full shrink-0 bg-[#0d1117] flex flex-col">
                    <div class="p-2 border-b border-white/5 text-xs text-gray-400 font-mono">Terminal Output</div>
                    <div class="flex-1 overflow-hidden">
                       <TerminalLog {logs} />
                    </div>
                </div>
                
                <!-- Slide 3: Preview -->
                <div class="w-full h-full shrink-0 bg-white">
                    <iframe src={getPreviewUrl(projectId)} title="Mobile Preview" class="w-full h-full border-none"></iframe>
                </div>
            </SwipeContainer>
        </div>
    </div>
  {/if}
</div>
