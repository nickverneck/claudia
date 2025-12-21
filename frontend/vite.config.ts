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
	ssr: {
		noExternal: ['@motionone/svelte']
	}
});


