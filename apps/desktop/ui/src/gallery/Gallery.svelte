<!--
  Every glass component in every state, laid out over a 1280 x 720 world
  frame. The visual tests screenshot this page over each of the six HUD test
  frames, in English (left to right) and Urdu (right to left).
  URL: gallery.html?dir=rtl
-->
<script lang="ts">
  import Panel from '../glass/Panel.svelte';
  import Button from '../glass/Button.svelte';
  import Toolbar from '../glass/Toolbar.svelte';
  import Gauge from '../glass/Gauge.svelte';
  import List from '../glass/List.svelte';
  import Tooltip from '../glass/Tooltip.svelte';
  import TierRow from '../glass/TierRow.svelte';
  import Inspector from '../glass/Inspector.svelte';
  import { MATERIALS } from '../materials';
  import { T } from './strings';

  const rtl = new URLSearchParams(location.search).get('dir') === 'rtl';
  const t = rtl ? T.ur : T.en;
  document.documentElement.dir = rtl ? 'rtl' : 'ltr';
  document.documentElement.lang = rtl ? 'ur' : 'en';
  const viewport = { width: 1280, height: 720, rtl };
</script>

<main>
  <div class="a">
    <Panel title={t.build}>
      <Toolbar label={t.build}>
        <Button primary>{t.launch}</Button>
        <Button pressed={true}>{t.blur}</Button>
        <Button disabled>{t.stage}</Button>
        <Tooltip text={t.tip} open={true}><Button>{t.low}</Button></Tooltip>
      </Toolbar>
    </Panel>
  </div>

  <div class="b">
    <Panel title={t.crafts}>
      <List
        label={t.crafts}
        selected="b"
        items={[
          { id: 'a', label: t.craftA, detail: '13' },
          { id: 'b', label: t.craftB, detail: '21' },
          { id: 'c', label: t.craftC, detail: '8', disabled: true },
        ]}
      />
    </Panel>
  </div>

  <div class="c">
    <Panel title={t.flight}>
      <div class="gauges">
        <Gauge words={t.status} label={t.altitude} value={212.4} unit="km" digits={1} min={0} max={300} />
        <Gauge words={t.status} label={t.speed} value={7612} unit="m/s" min={0} max={7800} status="good" />
        <Gauge words={t.status} label={t.fuel} value={9} unit="%" min={0} max={100} status="warning" />
        <Gauge words={t.status} label={t.heat} value={1840} unit="K" min={0} max={2000} status="critical" />
        <Gauge words={t.status} label={t.low_point} value={null} unit="km" />
      </div>
    </Panel>
  </div>

  <div class="d">
    <Panel title={t.solid} solid>
      <p>{t.solidText}</p>
    </Panel>
  </div>

  <Inspector anchor={rtl ? [560, 300] : [720, 300]} title={t.inspector} {viewport}>
    <p class="name">{t.tank}</p>
    <TierRow current={MATERIALS[0]} next={MATERIALS[3]} onprev={() => {}} onnext={() => {}} labels={t.props} words={t.words} />
  </Inspector>
  <Inspector anchor={rtl ? [900, 560] : [380, 560]} visible={false} title={t.inspector} hiddenText={t.hidden} width={240} {viewport}>
    <p class="name">{t.engine}</p>
  </Inspector>
</main>

<style>
  main {
    position: relative;
    width: 1280px;
    height: 720px;
  }
  .a {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-start: 16px;
  }
  .b {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-end: 16px;
    inline-size: 240px;
  }
  .c {
    position: absolute;
    inset-block-end: 16px;
    inset-inline-start: 16px;
    inline-size: 280px;
  }
  .d {
    position: absolute;
    inset-block-end: 16px;
    inset-inline-end: 16px;
    inline-size: 240px;
  }
  .gauges {
    display: grid;
    gap: 6px;
  }
  p {
    margin: 0;
  }
  .name {
    margin-block-end: 6px;
    font-weight: 600;
  }
</style>
