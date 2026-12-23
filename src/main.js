import { mount } from 'svelte';
import './app.css';
import { loadLanguage } from './i18n.js';
// The language first, then the screens: their texts are fixed once they are loaded.
await loadLanguage();
const { default: App } = await import('./App.svelte');
mount(App, { target: document.getElementById('app') });
