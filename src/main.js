import { mount } from 'svelte';
import './app.css';
import { laadTaal } from './i18n.js';
// Eerst de taal, dan pas de schermen: hun teksten liggen vast zodra ze geladen zijn.
await laadTaal();
const { default: App } = await import('./App.svelte');
mount(App, { target: document.getElementById('app') });
