<!--
  The classroom panels as the app draws them, with mission words in the
  app's own wording: the student's class panel (a cut-off flight to resume,
  a run waiting for the server, two mission cards), the settings, and the
  teacher's mission builder beside the pad. URL: gallery.html?view=classroom
-->
<script lang="ts">
  import ClassPanel from '../class/ClassPanel.svelte';
  import Settings from '../class/Settings.svelte';
  import Teacher from '../class/Teacher.svelte';
  import type { AccessSettings, ClassState, TeacherState } from '../world/bridge';

  const settings: AccessSettings = { text_scale: 1, reduced_motion: true, captions: true, updates: false };
  const cls: ClassState = {
    server: 'http://192.168.1.10:7878',
    student: 'Ayesha Khan',
    controls: { lock_laws: false, allowed_parts: [], hazards: true, hidden: [], sharing: true },
    class_name: 'Class 9 Blue',
    queued: 1,
    restorable: 'My rocket',
    settings,
    active: null,
    missions: [
      {
        id: 1,
        title: 'First orbit',
        brief: 'Build a rocket that reaches a stable orbit 300 km above Earth.',
        goal: 'Orbit at 300 km, give or take 20 km',
        judge: 'Pass or fail',
        rules: ['Propellants: oxygen and kerosene', 'At most 80 t at launch'],
        deadline: '2027-01-15',
        hints: [],
        autopilot: true,
        source: 'server',
        art: 7,
      },
      {
        id: 2,
        title: 'High jump on a small world',
        brief: 'Gravity is half of Earth’s. How high can a sounding rocket go?',
        goal: 'Reach 150 km up',
        judge: 'Fewest parts that do it wins',
        rules: ["Gravity 0.50 × Earth's", 'No autopilot: fly it yourself'],
        deadline: null,
        hints: [],
        autopilot: false,
        source: 'pack',
        art: 3100,
      },
    ],
  };
  const teacher: TeacherState = {
    server: 'http://localhost:7878',
    classes: [{ id: 1, name: 'Class 9 Blue', code: 'K7QX4M2P', students: 30 }],
    missions: [],
  };
  // The starter kit's ids and names (crates/parts/src/kit.rs).
  const kit = [
    ['booster_kerolox', 'Kerosene booster engine'],
    ['booster_methalox', 'Methane booster engine'],
    ['upper_kerolox', 'Kerosene vacuum engine'],
    ['upper_hydrolox', 'Hydrogen vacuum engine'],
    ['small_hypergolic', 'Small hypergolic engine'],
    ['tank_short', 'Short tank'],
    ['tank_medium', 'Medium tank'],
    ['tank_long', 'Long tank'],
    ['decoupler', 'Decoupler'],
    ['fin', 'Fin'],
    ['nose_cone', 'Nose cone'],
    ['probe_core', 'Probe core'],
  ].map(([id, name]) => ({ id, name }));
  const names: Record<string, string> = {
    lox_kerosene: 'Oxygen and kerosene',
    lox_methane: 'Oxygen and methane',
    lox_lh2: 'Oxygen and hydrogen',
    n2o4_hydrazine: 'Nitrogen tetroxide and hydrazine',
  };
</script>

<div class="student">
  <ClassPanel {cls} onchange={() => {}} onstart={() => {}} onresume={() => {}} onclose={() => {}} />
</div>
<div class="settings">
  <Settings {settings} onchange={() => {}} onclose={() => {}} />
</div>
<Teacher
  connected={teacher}
  {kit}
  propellants={Object.keys(names)}
  propellantName={(p) => names[p] ?? p}
  onreplay={() => {}}
  onclose={() => {}}
/>

<style>
  .student {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-start: 16px;
    inline-size: 440px;
  }
  .settings {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-start: 472px;
    inline-size: 360px;
  }
</style>
