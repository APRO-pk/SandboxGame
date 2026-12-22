<!-- Teacher control room (references 1, 5, 9): a wall of student-craft tiles, a
     class summary with dials, and an activity table. A monitoring wall, not a
     marketing dashboard. -->
<script lang="ts">
  import Screen from './Screen.svelte';
  import Bezel from './Bezel.svelte';
  import Stat from './Stat.svelte';
  import SegBar from './SegBar.svelte';
  import Dial from './Dial.svelte';

  const thumbs = ['/scenes/pad.png', '/scenes/busy.png', '/scenes/orbit.png', '/scenes/pad_dusk.png', '/scenes/space.png'];
  type S = 'good' | 'warning' | 'critical' | 'off';
  const names = ['Ava', 'Ben', 'Cho', 'Dai', 'Eve', 'Fin', 'Gus', 'Hana', 'Ivo', 'Jin', 'Kit', 'Lea'];
  const tiles = names.map((n, i) => ({
    name: n, thumb: thumbs[i % thumbs.length],
    status: (['good', 'good', 'good', 'warning', 'good', 'good', 'critical', 'good', 'good', 'warning', 'good', 'good'][i] as S),
    score: [92, 78, 85, 61, 88, 74, 40, 95, 81, 66, 90, 83][i],
  }));
  const log = [
    ['12:41', 'Hana', 'Reached orbit', 'good'], ['12:39', 'Gus', 'Broke up in ascent', 'critical'],
    ['12:36', 'Ava', 'Submitted design', 'good'], ['12:34', 'Dai', 'Stall warning', 'warning'],
    ['12:31', 'Kit', 'Reached orbit', 'good'],
  ] as [string, string, string, S][];
</script>

<Screen title="MISSION CONTROL" sub={['CLASSROOM', 'PERIOD 3', '30 STUDENTS', 'FIRST ORBIT']} grid>
  <Bezel label="CLASS" style="position:absolute; top:84px; left:10px; width:214px;">
    <div class="sum"><Stat label="Launched" value="24" size="md" /><Stat label="Passed" value="19" size="md" status="good" /></div>
    <SegBar label="Completion" value={63} max={100} unit="%" />
    <div class="dials">
      <Dial label="Avg score" value={79} max={100} unit="" size={96} />
      <Dial label="On target" value={63} max={100} unit="%" size={96} status="good" />
    </div>
  </Bezel>

  <div class="wall">
    {#each tiles as t (t.name)}
      <figure class="tile">
        <img src={t.thumb} alt="" />
        <div class="mini"><span style:inline-size="{t.score}%" data-status={t.status}></span></div>
        <figcaption>
          <span class="dot" data-status={t.status}></span>
          <span class="nm">{t.name}</span>
          <span class="sc">{t.score}</span>
        </figcaption>
      </figure>
    {/each}
  </div>

  <Bezel label="ACTIVITY" style="position:absolute; bottom:12px; left:10px; width:360px;">
    <table>
      <tbody>
        {#each log as [time, who, what, s] (time)}
          <tr><td class="t">{time}</td><td class="w">{who}</td><td>{what}</td><td class="s" data-status={s}>{s === 'good' ? 'ok' : s === 'warning' ? 'warn' : 'fault'}</td></tr>
        {/each}
      </tbody>
    </table>
  </Bezel>
</Screen>

<style>
  .sum { display: flex; gap: 20px; }
  .dials { display: flex; gap: 14px; justify-content: space-between; }

  .wall { position: absolute; inset-block-start: 84px; inset-inline-end: 10px; inline-size: calc(100% - 248px); display: grid; grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); gap: 8px; }
  .tile { margin: 0; background: rgba(7, 12, 21, 0.82); outline: 1px solid rgba(120, 150, 190, 0.2); outline-offset: -1px; display: grid; }
  .tile img { inline-size: 100%; block-size: 58px; object-fit: cover; display: block; }
  figcaption { display: flex; align-items: center; gap: 6px; padding: 4px 6px; }
  .dot { inline-size: 8px; block-size: 8px; flex: none; }
  .dot[data-status='good'] { background: var(--status-good); } .dot[data-status='warning'] { background: var(--status-warning); } .dot[data-status='critical'] { background: var(--status-critical); }
  .nm { font-size: 12px; } .sc { margin-inline-start: auto; font-size: 12px; color: var(--text-secondary); font-variant-numeric: tabular-nums; }
  .mini { block-size: 3px; background: rgba(140, 160, 190, 0.14); }
  .mini span { display: block; block-size: 100%; background: var(--accent-sky-blue); }
  .mini span[data-status='warning'] { background: var(--status-warning); } .mini span[data-status='critical'] { background: var(--status-critical); }

  table { inline-size: 100%; border-collapse: collapse; font-size: 12px; }
  td { padding: 3px 6px; border-block-end: 1px solid rgba(120, 150, 190, 0.1); }
  .t { color: var(--text-secondary); font-variant-numeric: tabular-nums; } .w { color: var(--text-primary); }
  .s { text-align: end; text-transform: uppercase; letter-spacing: 0.08em; font-size: 10px; }
  .s[data-status='good'] { color: var(--status-good); } .s[data-status='warning'] { color: var(--status-warning); } .s[data-status='critical'] { color: var(--status-critical); }
</style>
