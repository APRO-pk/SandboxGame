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
import BuilderDiorama from '../hud/BuilderDiorama.svelte';
import RoverScene from '../hud/RoverScene.svelte';
import TitleScene from '../hud/TitleScene.svelte';
import FlightDeck from '../hud/FlightDeck.svelte';
import ChemBench from '../hud/ChemBench.svelte';
import App from '../App.svelte';
import worldsFx from '../../tests/visual/fixtures/worlds.json';
import vehiclesFx from '../../tests/visual/fixtures/vehicles.json';

const target = document.getElementById('app');
if (!target) throw new Error('missing #app');

const view = new URLSearchParams(location.search).get('view');
// view=app: the real HUD outside the app (the title screen and toolbar).
const pages = { dashboard: DashboardPage, classroom: ClassroomPage, lab: LabPage, workshop: WorkshopPage, work: WorkPage, vehicles: VehiclesPage, worlds: WorldsPage,
  game: GamePage,
  lessons: LessonsPage, explore: ExplorePage, overlay: OverlayPage,
  // Live 3D screens (canonical):
  title: TitleScene, builder: BuilderDiorama, rover: RoverScene, vitals: FlightDeck,
  diorama: LaunchpadDiorama, orbital: OrbitalMap, map: OrbitalMap, teacher: TeacherScreen,
  chem: ChemBench,
  // Earlier flat mock-ups, kept for reference:
  title_flat: TitleScreen, builder_flat: BuilderScreen, rover_flat: RoverScreen, map_flat: MapScreen, vitals_flat: VitalsPage,
  app: App };
const page = (view && pages[view as keyof typeof pages]) || Gallery;
// The live 3D scenes read the app's data; here they get saved answers.
const props: Record<string, unknown> =
  view === 'orbital' || view === 'map' ? { view: worldsFx.solar, picked: 'mars' } : view === 'rover' ? { v: vehiclesFx.live.rover } : {};
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export default mount(page as any, { target, props });
