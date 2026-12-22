import { mount } from 'svelte';
import '../glass/tokens.css';
import '../glass/base.css';
import Gallery from './Gallery.svelte';
import DashboardPage from './DashboardPage.svelte';
import ClassroomPage from './ClassroomPage.svelte';
import LabPage from './LabPage.svelte';
import WorkshopPage from './WorkshopPage.svelte';
import WorkPage from './WorkPage.svelte';
import VehiclesPage from './VehiclesPage.svelte';
import WorldsPage from './WorldsPage.svelte';
import GamePage from './GamePage.svelte';
import LessonsPage from './LessonsPage.svelte';
import ExplorePage from './ExplorePage.svelte';
import VitalsPage from './VitalsPage.svelte';
import OverlayPage from './OverlayPage.svelte';
import TitleScreen from '../hud/TitleScreen.svelte';
import BuilderScreen from '../hud/BuilderScreen.svelte';
import MapScreen from '../hud/MapScreen.svelte';
import RoverScreen from '../hud/RoverScreen.svelte';
import TeacherScreen from '../hud/TeacherScreen.svelte';
import LaunchpadDiorama from '../hud/LaunchpadDiorama.svelte';
import OrbitalMap from '../hud/OrbitalMap.svelte';
import App from '../App.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('missing #app');

const view = new URLSearchParams(location.search).get('view');
// view=app: the real HUD outside the app (the title screen and toolbar).
const pages = { dashboard: DashboardPage, classroom: ClassroomPage, lab: LabPage, workshop: WorkshopPage, work: WorkPage, vehicles: VehiclesPage, worlds: WorldsPage,
  game: GamePage,
  lessons: LessonsPage, explore: ExplorePage, vitals: VitalsPage, overlay: OverlayPage,
  title: TitleScreen, builder: BuilderScreen, map: MapScreen, rover: RoverScreen, teacher: TeacherScreen,
  diorama: LaunchpadDiorama, orbital: OrbitalMap, app: App };
const page = (view && pages[view as keyof typeof pages]) || Gallery;
export default mount(page, { target });
