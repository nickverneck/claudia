<script lang="ts">
  import { AnsiUp } from 'ansi_up';
  
  export let logs: any[] = [];
  const ansi = new AnsiUp();
</script>

<div class="h-full bg-[#0d1117] p-2 font-mono text-xs overflow-y-auto">
  {#each logs as log}
    <div class="mb-1 break-words">
      <span class="text-gray-500 select-none mr-2">
         {new Date(log.ts).toLocaleTimeString()}
      </span>
      <span class="text-gray-300">
        {@html ansi.ansi_to_html(log.data)}
      </span>
    </div>
  {/each}
</div>
