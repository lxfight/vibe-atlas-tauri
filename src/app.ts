import { mount } from 'svelte';
import App from './App.svelte';
import '@mdi/font/css/materialdesignicons.min.css';
import './styles/global.css';

const target = document.getElementById('app');
if (!target) {
  throw new Error('Root element #app not found');
}

const app = mount(App, { target });

export default app;
