<script lang="ts">
  import { LayoutGrid, Download, Home, AppWindow, Code } from 'lucide-svelte';
  
  export let activeTab: 'home' | 'apps' = 'home';
</script>

<aside class="w-64 border-r border-white/5 bg-[#0e1216] flex flex-col p-4 gap-4 hidden md:flex h-screen sticky top-0">
  <div class="flex items-center gap-3 px-2 mb-4">
    <div class="w-8 h-8 rounded-lg bg-gradient-to-br from-primary to-primary/50"></div>
    <span class="font-bold text-lg tracking-tight">Claudia</span>
  </div>

  <button class="w-full bg-white/5 hover:bg-white/10 border border-white/10 rounded-lg p-3 text-left transition-all group">
    <div class="flex items-center gap-3 justify-center text-primary font-medium">
      <span class="text-xl leading-none">+</span> Create App
    </div>
  </button>
  
  <button class="w-full bg-transparent hover:bg-white/5 border border-white/10 rounded-lg p-3 text-left text-sm text-secondary transition-all flex items-center justify-center gap-2">
    <Download size={16} /> Icon Import code or design
  </button>

  <nav class="flex flex-col gap-1 mt-4">
    <button 
      class="flex items-center gap-3 p-3 rounded-lg text-sm font-medium transition-all {activeTab === 'home' ? 'bg-white/10 text-white' : 'text-gray-400 hover:text-white hover:bg-white/5'}"
    >
      <Home size={18} /> Home
    </button>
    
    <button 
      class="flex items-center gap-3 p-3 rounded-lg text-sm font-medium transition-all {activeTab === 'apps' ? 'bg-white/10 text-white' : 'text-gray-400 hover:text-white hover:bg-white/5'}"
    >
      <AppWindow size={18} /> Apps
    </button>
    
    <button class="flex items-center gap-3 p-3 rounded-lg text-sm font-medium text-gray-500 cursor-not-allowed">
      <LayoutGrid size={18} /> Published apps
    </button>
    
    <button class="flex items-center gap-3 p-3 rounded-lg text-sm font-medium text-gray-500 cursor-not-allowed">
      <Code size={18} /> Developer Frameworks
    </button>
  </nav>
</aside>
