import { mount } from 'svelte';
import '../glass/tokens.css';
import '../glass/base.css';
import Gallery from './Gallery.svelte';
import DashboardPage from './DashboardPage.svelte';
import ClassroomPage from './ClassroomPage.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('missing #app');

const view = new URLSearchParams(location.search).get('view');
const page = view === 'dashboard' ? DashboardPage : view === 'classroom' ? ClassroomPage : Gallery;
export default mount(page, { target });
