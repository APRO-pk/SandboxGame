# Visual references

The owner's reference board ("all visuals I want in the game") holds 11 pictures.
The pictures themselves are not in this repository: several are other people's
work, and the repository is public. This page records what each one asks for, which
screen takes it, and whether it is built.

Several pictures are screenshots of existing games. We take only general patterns
from them (thin-line panels, labels on leader lines, hotspots on a model, big light
numerals). No names, logos, ships, layouts or colours of any existing game are
copied; see "Not allowed" in [ART_BIBLE.md](ART_BIBLE.md).

## The direction in one line

Mission control over a stylised world: dark slate and navy backdrops, clean
stylised 3D models on a grid floor, thin one-pixel cyan lines, corner brackets and
leader-line labels, big light numerals for the readings that matter, and a bright
pixel-art lab for chemistry.

## What the pictures ask for

| # | Picture (described) | Patterns we take | Screen |
| --- | --- | --- | --- |
| 1 | Factory and launch-site "digital twin" dashboards: a stylised 3D site on a dark grid, cyan-edged panels of charts and tables round it, hot parts glowing orange, a clock and tabs along the top | Dark panels with thin cyan edges and small charts round a live 3D scene; a hot part glows from its real temperature; tab row and clock at the top | Teacher dashboard; launch pad view |
| 2 | Tablet rover app over a desert photo with a parked rocket | Faint grid over the scene; corner handles on the selected object; a small context menu beside it (go here, analyse, zoom); mini-map top right; a round camera dial bottom right; a row of readings along the bottom | Ground vehicles; selection in every 3D view |
| 3 | A star-system route planner | Orbits as thin ellipses; bodies labelled on leader lines; a route list panel; a filter list (labels, orbits, routes); a timeline along the bottom | Map view; Solar System |
| 4, 7 | Spaceship designer: the craft on a soft blue-grey gradient over a grid floor, a palette of module icons on top, stats top right, round hotspots on the model, actions in the bottom corners | Builder backdrop and floor; part palette as an icon grid; stats panel with small bars; round hotspots on parts that open the inspector; Close and Build buttons in the corners | Builder |
| 5 | Warehouse robots: schematic map with glowing paths, a line chart panel, rounded tabs, vehicle cards with pictures | Schematic with glowing paths and nodes; chart panels; picture cards for choosing a vehicle or template | Template picker; subassembly library; classroom project bank |
| 6 | A game's main menu: a ringed station before a large planet, thin outlined text buttons | Title screen as a calm 3D space scene with thin-line buttons | Title screen |
| 8 | A rocket cutaway in white lines on black with red inner parts, numbered callouts on leader lines, huge light-weight figures, a side panel of notes | Blueprint view: the craft as a line drawing with tanks, engines and loads in an accent colour, numbered callouts, big figures for mass and thrust | Builder "Blueprint" view; codex pages |
| 9 | Equipment monitoring: dark panels with red accents, a 3D machine in the middle, big numerals, an event table, a sparkline | Big numerals with small units; event table; sparkline under a reading | Flight recorder; "What broke" card |
| 10 | A pixel-art science lab: pale teal walls, benches, glass tanks, monitors, server racks | The chemistry bench sits inside a pixel-art lab room: back wall, benches, shelves, a monitor showing the instruments | Chemistry lab |
| 11 | An airliner flight display: pitch ladder, heading tape, compass dial with a mini globe, status cards on the left, thin coloured bars along the top | Pitch ladder and heading tape; compass dial; status cards (engines, structure, power); top bars for fuel, altitude and speed | Aircraft and rocket flight HUD |

## Changes to the plan

- **The lab room is pixel art, not 3D.** Picture 10 shows the room the bench
  should sit in. It is drawn by the pixel pass around the 320 × 180 bench, so the
  chemistry screen is one picture at one pixel scale.
- **A new HUD line style** joins the glass kit: one-pixel rules, corner brackets,
  leader-line labels, tick tapes and big light numerals. Panels keep their tinted
  backing so they still read with blur off.
- **A Blueprint view** joins the builder (picture 8).
- **Hotspots** on parts in the builder (pictures 4 and 7) and a context menu by the
  selection (picture 2).
- **Flight instruments**: pitch ladder, heading tape and compass (picture 11), shared
  by rockets and aircraft.
- **Map view** gets leader-line labels, a filter list and a timeline (picture 3).
- **Title screen** becomes a 3D space scene with thin-line buttons (picture 6); the
  pixel-art launch loop moves to mission cards.
- **Teacher dashboard** takes the digital-twin layout (pictures 1, 5 and 9).

## Where each is built

| Visual | Track | Status |
| --- | --- | --- |
| Pixel-art lab room around the bench | Chemistry | To build now |
| HUD line style in the glass kit | Vehicles (first track to use it) | To build |
| Builder backdrop, part palette, hotspots, stats, Blueprint view | Vehicles | To build |
| Selection brackets and context menu | Vehicles | To build |
| Pitch ladder, heading tape, compass, status cards | Vehicles (aircraft) | To build |
| Rover readings row, camera dial, mini-map | Vehicles (ground) | To build |
| Map view labels, filter list, timeline; Solar System | Worlds and laws | To build |
| Title screen space scene | Worlds and laws | To build |
| Codex blueprint pages, mission cards | Goals and game | To build |
| Teacher dashboard, project bank cards | Classroom | To build |
| Glowing hot parts from real temperatures | Already built (renderer glow) | Done |
| Big numerals, sparklines, event table | Flight recorder (phase 3) restyled in Vehicles | Partly done |
