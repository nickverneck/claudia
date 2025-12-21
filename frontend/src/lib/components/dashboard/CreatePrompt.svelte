<script lang="ts">
  import { ArrowUp, Paperclip, Mic, Image as ImageIcon } from 'lucide-svelte';

  export let onSubmit: (prompt: string) => void;
  let prompt = '';

  const handleKeydown = (e: KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      if (prompt.trim()) {
        onSubmit(prompt);
        prompt = '';
      }
    }
  };
</script>

<div class="w-full max-w-3xl mx-auto">
  <div class="text-center mb-8">
    <h2 class="text-4xl font-bold bg-clip-text text-transparent bg-gradient-to-r from-white to-white/70">
      Let's create, nick
    </h2>
  </div>

  <div class="relative group">
    <div class="absolute -inset-0.5 bg-gradient-to-r from-primary/30 to-purple-500/30 rounded-2xl blur opacity-30 group-hover:opacity-50 transition duration-1000"></div>
    <div class="relative bg-[#1c1c1c] rounded-2xl border border-white/10 shadow-2xl overflow-hidden">
      <textarea
        bind:value={prompt}
        on:keydown={handleKeydown}
        placeholder="Ask Claudia to create an app..."
        class="w-full bg-transparent text-lg text-white p-6 min-h-[120px] outline-none resize-none placeholder:text-white/20"
      ></textarea>

      <div class="flex items-center justify-between px-4 pb-4">
        <div class="flex items-center gap-2">
          <button class="p-2 text-white/40 hover:text-white/80 hover:bg-white/5 rounded-lg transition-colors" title="Add Image">
             <div class="w-6 h-6 border-2 border-dashed border-current rounded-full flex items-center justify-center">+</div>
          </button>
          <button class="flex items-center gap-2 px-3 py-1.5 text-sm text-white/40 hover:text-white hover:bg-white/5 rounded-lg transition-colors border border-white/5">
            <Paperclip size={14} /> Attach
          </button>
          <button class="flex items-center gap-2 px-3 py-1.5 text-sm text-white/40 hover:text-white hover:bg-white/5 rounded-lg transition-colors border border-white/5">
             Theme
          </button>
        </div>

        <div class="flex items-center gap-2">
          <button class="flex items-center gap-2 px-4 py-2 text-sm font-medium text-white/60 bg-white/5 hover:bg-white/10 rounded-full transition-colors">
            Chat
          </button>
          <button class="p-2 text-white/40 hover:text-white bg-white/5 hover:bg-white/10 rounded-full transition-colors">
            <Mic size={18} />
          </button>
          <button 
            disabled={!prompt.trim()}
            class="p-2 text-black bg-white/90 hover:bg-white disabled:opacity-30 disabled:hover:bg-white/90 rounded-full transition-all"
            on:click={() => prompt.trim() && onSubmit(prompt)}
          >
            <ArrowUp size={20} />
          </button>
        </div>
      </div>
    </div>
  </div>
</div>
