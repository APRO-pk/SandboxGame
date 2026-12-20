<!--
  One assignment's results: a row per student, a quiet flag on students who
  are stuck, students not started, and the range of designs as small renders
  of the finished crafts. Drawn on the teacher's solid glass, and by the
  visual tests from a class's worth of real runs.
-->
<script lang="ts">
  import Button from '../glass/Button.svelte';
  import type { Dashboard } from '../world/bridge';

  let {
    dash,
    thumbs,
    onwatch,
  }: { dash: Dashboard; thumbs: Record<string, string>; onwatch?: (run: number) => void } = $props();

  const designs = $derived.by(() => {
    const counts = new Map<string, { count: number; passed: number; student: string }>();
    for (const r of dash.rows) {
      if (!r.design) continue;
      const c = counts.get(r.design) ?? { count: 0, passed: 0, student: r.student };
      c.count += 1;
      if (r.passed) c.passed += 1;
      counts.set(r.design, c);
    }
    return [...counts.entries()].sort((a, b) => b[1].count - a[1].count);
  });

  const num = (v: number, digits: number) =>
    v.toLocaleString(undefined, { minimumFractionDigits: digits, maximumFractionDigits: digits });
  const range = (r: [number, number, number] | null, unit: string, digits = 0) =>
    r ? `${num(r[0], digits)} to ${num(r[2], digits)}${unit ? ` ${unit}` : ''}, middle ${num(r[1], digits)}` : '—';
  const score = (v: number | null) => (v === null ? '—' : num(v, Number.isInteger(v) ? 0 : 1));
  const stages = (n: string) => `${n} stage${n === '1' ? '' : 's'}`;
  const stuck = $derived(dash.rows.filter((r) => r.stuck).map((r) => r.student));
  const unverified = $derived(dash.rows.filter((r) => r.unverified > 0).map((r) => r.student));
  /** "2026-12-20 14:31" as "20 Dec 14:31". */
  function when(stamp: string): string {
    const m = stamp.match(/^(\d{4})-(\d{2})-(\d{2}) (\d{2}:\d{2})$/);
    if (!m) return stamp;
    const month = new Date(Date.UTC(+m[1], +m[2] - 1, 1)).toLocaleString('en-GB', { month: 'short', timeZone: 'UTC' });
    return `${+m[3]} ${month} ${m[4]}`;
  }
  /** The run's result without the goal, which the heading already says. */
  const outcome = (summary: string) => {
    const i = summary.indexOf(': ');
    const rest = i < 0 ? summary : summary.slice(i + 2);
    return rest.charAt(0).toUpperCase() + rest.slice(1);
  };
  const label = $derived(dash.score_label ? dash.score_label[0].toUpperCase() + dash.score_label.slice(1) : 'Best');
</script>

<p class="figures">
  <strong>{dash.title}</strong>: {dash.goal}{dash.deadline ? `, by ${dash.deadline}` : ''}.
  {dash.passed} of {dash.students} passed{dash.stuck ? `, ${dash.stuck} stuck` : ''}{dash.not_started.length ? `, ${dash.not_started.length} not started` : ''}.
</p>
{#if stuck.length || unverified.length || dash.not_started.length}
  <p class="hint">
    {#if stuck.length}Stuck after three tries: {stuck.join(', ')}. {/if}
    {#if unverified.length}A run did not verify: {unverified.join(', ')}. {/if}
    {#if dash.not_started.length}Not started: {dash.not_started.join(', ')}.{/if}
  </p>
{/if}
<div class="grid">
  <table aria-label="Results per student">
    <thead>
      <tr><th>Student</th><th>Result</th><th>{label}</th><th>Tries</th><th>Last</th><th>Latest run</th><th></th></tr>
    </thead>
    <tbody>
      {#each dash.rows as r (r.student)}
        <tr>
          <td>{r.student}{#if r.stuck}<span class="quiet">{' · stuck'}</span>{/if}</td>
          <td class={r.passed ? 'good' : ''}>{r.passed ? 'Passed' : 'Not yet'}{#if r.unverified}<span class="quiet">{` · ${r.unverified} unverified`}</span>{/if}</td>
          <td>{score(r.best)}</td>
          <td>{r.attempts}</td>
          <td class="when">{when(r.last)}</td>
          <td class="summary" title={r.summary}>{outcome(r.summary)}</td>
          <td>{#if r.run !== null && onwatch}<Button small label="Watch {r.student}'s run" onclick={() => onwatch?.(r.run!)}>Watch</Button>{/if}</td>
        </tr>
      {/each}
      {#each dash.not_started as n (n)}
        <tr class="quiet"><td>{n}</td><td colspan="6">Not started</td></tr>
      {/each}
    </tbody>
  </table>
  <section class="spread" aria-label="Range of designs">
    <h3>Range of designs</h3>
    <p class="hint">
      {designs.length} different rocket{designs.length === 1 ? '' : 's'} among {dash.spread.designs} students{dash.spread.distinct ? `; ${dash.spread.distinct} built one nobody else did` : ''}.
    </p>
    <ul class="thumbs">
      {#each designs as [design, d] (design)}
        <li>
          {#if thumbs[design]}<img src={thumbs[design]} alt="{d.student}'s rocket" width="80" height="120" />{:else}<span class="blank"></span>{/if}
          <span class="hint">{d.count} built it{d.passed ? `, ${d.passed} passed` : ''}</span>
        </li>
      {/each}
    </ul>
    <dl>
      <dt>Mass</dt><dd>{range(dash.spread.mass_t, 't', 1)}</dd>
      <dt>Parts</dt><dd>{range(dash.spread.parts, '')}</dd>
      <dt>Stages</dt><dd>{dash.spread.stages.map((c) => `${stages(c.name)}: ${c.count}`).join(', ') || '—'}</dd>
      <dt>Propellants</dt><dd>{dash.spread.propellants.map((c) => `${c.name}: ${c.count}`).join(', ') || '—'}</dd>
    </dl>
  </section>
</div>

<style>
  :global(:root) {
    --solid-edge: rgba(20, 32, 46, 0.3);
  }
  .figures,
  .hint {
    margin: 6px 0 0;
    font-size: 13px;
  }
  .hint,
  .quiet,
  th,
  dt {
    color: var(--text-solid-secondary);
  }
  .good {
    color: var(--status-solid-good);
    font-weight: 600;
  }
  .grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 300px;
    gap: 16px;
    margin-block-start: 10px;
    align-items: start;
  }
  table {
    inline-size: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  th {
    text-align: start;
    font-weight: 600;
    padding: 4px 6px;
    border-block-end: 1px solid var(--solid-edge);
  }
  td {
    padding: 3px 6px;
    border-block-end: 1px solid rgba(20, 32, 46, 0.1);
    vertical-align: middle;
  }
  td.summary {
    max-inline-size: 320px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  td {
    white-space: nowrap;
  }
  tr.quiet td {
    color: var(--text-solid-secondary);
  }
  h3 {
    margin: 0;
    font-size: 13px;
  }
  .thumbs {
    list-style: none;
    margin: 8px 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }
  .thumbs li {
    display: grid;
    justify-items: center;
    gap: 2px;
    text-align: center;
  }
  .thumbs img,
  .blank {
    display: block;
    inline-size: 80px;
    block-size: 120px;
    border-radius: 6px;
    background: rgba(20, 32, 46, 0.08);
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 10px;
    font-size: 13px;
  }
  dd {
    margin: 0;
  }
</style>
