<!-- The Lessons screen with saved data (lessons_fixture). URL: gallery.html?view=lessons&tab=library (or projects, gallery, report) -->
<script lang="ts">
  import LessonsScreen from '../lessons/LessonsScreen.svelte';
  import fixture from '../../tests/visual/fixtures/lessons.json';
  import type { GalleryRow, LessonsState } from '../world/bridge';

  const tab = (new URLSearchParams(location.search).get('tab') ?? 'library') as 'library' | 'projects' | 'gallery' | 'report';
  const gallery: GalleryRow[] = [
    { id: 3, student: 'Ayesha Khan', name: 'Falcon 2', note: 'Two stages, hydrogen on top. Reached 310 km.', shared: '2026-10-05 10:42', hidden: false, parts: 9 },
    { id: 2, student: 'Bilal Ahmed', name: 'Light hopper', note: 'Lightest rocket to 100 km so far.', shared: '2026-10-05 10:31', hidden: false, parts: 5 },
    { id: 1, student: 'Sara Malik', name: 'Rehbar replica', note: '', shared: '2026-10-04 14:08', hidden: false, parts: 6 },
  ];
</script>

<div class="page"><LessonsScreen initialTab={tab} fixture={fixture as unknown as LessonsState} {gallery} joined flying onerror={() => {}} /></div>

<style>
  .page { position: absolute; top: 24px; left: 16px; right: 16px; }
</style>
