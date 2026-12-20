import { mount } from 'svelte';
import '../glass/tokens.css';
import '../glass/base.css';
import Gallery from './Gallery.svelte';
import DashboardPage from './DashboardPage.svelte';
import ClassroomPage from './ClassroomPage.svelte';
import App from '../App.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('missing #app');

const view = new URLSearchParams(location.search).get('view');
// view=app: the real HUD outside the app (the title screen and toolbar).
const page = view === 'dashboard' ? DashboardPage : view === 'classroom' ? ClassroomPage : view === 'app' ? App : Gallery;
export default mount(page, { target });
