<script lang="ts">
  import { Send } from 'lucide-svelte';
  
  export let messages: any[] = [];
  export let onSend: (text: string) => void;
  
  let input = '';
  
  const handleKeydown = (e: KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
       e.preventDefault();
       send();
    }
  };
  
  const send = () => {
    if (input.trim()) {
      onSend(input);
      input = '';
    }
  };
</script>

<div class="flex flex-col h-full bg-[#0d1117] relative">
  <div class="flex-1 overflow-y-auto p-4 space-y-6">
    {#each messages as msg}
      <div class="group flex gap-3 {msg.source === 'client' ? 'flex-row-reverse' : ''}">
        <div class="w-8 h-8 rounded-full flex items-center justify-center shrink-0 {msg.source === 'client' ? 'bg-primary/10 text-primary' : 'bg-white/5 text-white/60'}">
           {#if msg.source === 'client'}
             User
           {:else}
             AI
           {/if}
        </div>
        
        <div class="max-w-[80%] {msg.source === 'client' ? 'bg-primary/5 text-white border border-primary/20' : 'bg-white/5 text-gray-300 border border-white/5'} rounded-2xl p-4 shadow-sm">
          <p class="whitespace-pre-wrap text-sm leading-relaxed">{msg.data}</p>
        </div>
      </div>
    {/each}
  </div>

  <div class="p-4 border-t border-white/5 bg-[#161b22]">
    <div class="relative max-w-4xl mx-auto">
      <input
        class="w-full bg-[#0d1117] border border-white/10 rounded-xl pl-4 pr-12 py-3 text-sm text-white focus:outline-none focus:border-primary/50 transition-all placeholder:text-gray-600"
        placeholder="Ask Gemini to update code..."
        bind:value={input}
        on:keydown={handleKeydown}
      />
      <button 
        class="absolute right-2 top-1.5 p-1.5 text-primary hover:bg-primary/10 rounded-lg transition-colors"
        on:click={send}
      >
        <Send size={18} />
      </button>
    </div>
  </div>
</div>
