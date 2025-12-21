import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

import path from 'node:path';

export default defineConfig({
	plugins: [sveltekit()],
	resolve: {
		alias: {
			'@motionone/svelte': path.resolve('./node_modules/@motionone/svelte/dist/index.js')
		}
	},
	server: {
		port: 3200,
		strictPort: true
	},
	preview: {
		port: 3200,
		strictPort: true
	},
	ssr: {
		noExternal: ['@motionone/svelte']
	}
});


