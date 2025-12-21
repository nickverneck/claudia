<script lang="ts">
  import { onMount } from 'svelte';
  import gsap from 'gsap';
  
  export let activeIndex = 0;
  export let onSwipe: (direction: 'left' | 'right') => void;
  
  let container: HTMLDivElement;
  let track: HTMLDivElement;
  let startX = 0;
  let currentX = 0;
  let isDragging = false;
  
  const handleTouchStart = (e: TouchEvent) => {
    startX = e.touches[0].clientX;
    isDragging = true;
    gsap.killTweensOf(track);
  };
  
  const handleTouchMove = (e: TouchEvent) => {
    if (!isDragging) return;
    currentX = e.touches[0].clientX;
    const diff = currentX - startX;
    // adding resistance
    const x = -(activeIndex * 100) + (diff / window.innerWidth) * 100;
    gsap.set(track, { xPercent: x });
  };

  const handleTouchEnd = () => {
    if (!isDragging) return;
    isDragging = false;
    const diff = currentX - startX;
    const threshold = 50; // px
    
    if (Math.abs(diff) > threshold) {
        if (diff > 0 && activeIndex > 0) {
             onSwipe('right'); // Prev
        } else if (diff < 0) {
             onSwipe('left'); // Next
        } else {
             animateToActive();
        }
    } else {
        animateToActive();
    }
  };
  
  const animateToActive = () => {
      gsap.to(track, {
          xPercent: -(activeIndex * 100),
          duration: 0.3,
          ease: 'power2.out'
      });
  };
  
  $: if (track && !isDragging) {
      animateToActive();
  }
</script>

<div 
  bind:this={container}
  class="w-full h-full overflow-hidden relative"
  on:touchstart={handleTouchStart}
  on:touchmove={handleTouchMove}
  on:touchend={handleTouchEnd}
>
   <div 
     bind:this={track}
     class="flex h-full w-full will-change-transform"
   >
     <slot />
   </div>
</div>
