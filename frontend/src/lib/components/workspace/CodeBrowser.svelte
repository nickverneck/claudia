<script lang="ts">
  import { Folder, FileCode, ChevronRight, ChevronDown } from 'lucide-svelte';
  
  let expanded = true;
</script>

<div class="h-full bg-[#0d1117] border-r border-white/5 flex flex-col">
  <div class="p-3 border-b border-white/5 flex items-center justify-between">
    <span class="text-xs font-medium text-gray-400 uppercase tracking-wider">Explorer</span>
  </div>
  
  <div class="flex-1 overflow-y-auto p-2">
    <!-- Mock file tree for now -->
    <div>
        <button class="flex items-center gap-1.5 w-full text-left px-2 py-1 text-sm text-gray-300 hover:bg-white/5 rounded" on:click={() => expanded = !expanded}>
            {#if expanded}
                <ChevronDown size={14} />
            {:else}
                <ChevronRight size={14} />
            {/if}
            <Folder size={14} class="text-blue-400" />
            src
        </button>
        
        {#if expanded}
            <div class="pl-6 flex flex-col gap-0.5 mt-0.5">
                <button class="flex items-center gap-2 w-full text-left px-2 py-1 text-sm text-gray-400 hover:text-white hover:bg-white/5 rounded">
                    <FileCode size={14} class="text-yellow-400" /> main.rs
                </button>
                <button class="flex items-center gap-2 w-full text-left px-2 py-1 text-sm text-gray-400 hover:text-white hover:bg-white/5 rounded">
                    <FileCode size={14} class="text-orange-400" /> lib.rs
                </button>
            </div>
        {/if}
    </div>
  </div>
</div>
