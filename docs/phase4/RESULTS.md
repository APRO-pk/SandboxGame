# Phase 4: classroom features

Phase 4 adds the teacher's side: set a mission, collect every run, and mark
it by replaying it, with no hand checking. Everything below is on the
`claude/lucid-galileo-m46p0e` branch and tested in CI.

## The check

The plan's check: run the school server and the app on your laptop, create a
mission as the teacher, fly it as a student, and see the run verified and
marked on the dashboard. The dashboard must read clearly with a class's worth
of runs in it.

| Check | Result | Where |
| --- | --- | --- |
| A teacher makes a class and a mission, a class of 30 joins, flies and hands in | 28 students handed in 34 runs, all re-flown by the server and marked: 22 passed, 2 flagged stuck after three failures, 2 shown as not started | `apps/desktop/src-tauri/tests/phase4.rs` |
| An edited run is caught, and nobody is called a cheat | Marked "unverified" with the reason; the student's real run still counts | same |
| The server goes down mid-lesson | The hand-in fails as offline, waits in the app's queue, and is sent and marked when the server is back on the same database | same |
| "Check it can be done" | The server flies sample builds under the mission's rules and says if the goal is reachable, with an example build | same, and `crates/class/src/feasible.rs` |
| 60 students hand in at once | All 60 marked in 3.4 s; the whole test process peaked near 505 MB (debug build) | `crates/server/tests/school.rs` |
| A mission pack on USB | Signed by the server; an edited pack is refused | `crates/server/tests/school.rs`, `apps/desktop/src-tauri/src/classroom.rs` tests |
| A flight cut off by a crash or power cut | Saved every 5 s; it resumes as the same flight, tick for tick | `crates/sim/tests/session.rs` |
| The dashboard reads clearly with a class in it | Every word passes contrast over the brightest frame; 30 rows, 6 design thumbnails rendered by the app | `apps/desktop/ui/tests/visual/glass.spec.ts` |
| The student, settings and builder panels read clearly | Over the brightest and the darkest frames | same |
| The whole thing on your laptop | **Your laptop.** Steps below | |

![The results dashboard with 30 students' real runs](dashboard.png)

![The student's class panel, the settings and the teacher's mission builder](classroom.png)

## What was built

### Mission rules (`crates/formats`, `crates/class`)

- Missions now carry their laws (gravity and air as multiples of Earth's),
  a deadline, and whether the autopilot is allowed. The flight uses the laws.
- A run file holds the craft, the seed and every input. The server flies it
  again and must reach the same end state; if not, the run is "not verified"
  with the reason, for the teacher to look at.
- The judge marks pass or fail, lightest rocket, fewest parts, or within a
  time, the same way in the app and on the server.

### The school server (`crates/server`)

- One program with its database in one file. Classes with eight-letter codes,
  missions, assignments and runs. Students join with the class code and their
  name; teachers use a key the server prints on first start.
- Every run handed in is flown again before it is marked. A run sent twice is
  stored once.
- Mission packs for USB, signed so a student's app opens only packs from a
  server it has joined.
- Results as a summary per assignment and as CSV.

### The app (`apps/desktop`)

- **Class** (students): join, mission cards with their pixel art, the goal
  live in flight, hints one at a time, hand in, a queue for when the server
  cannot be reached, and resume after a crash.
- **Teacher**: the mission builder beside the launch pad, classes and codes,
  pack export, and the results dashboard on solid glass. **Watch** opens any
  student's run as a replay with the recorder and graphs, and a banner back
  to the results.
- **Settings**: text size (80 % to 160 %), reduced motion (skips the build
  animation and stills the pixel art), captions for the game's sounds, and
  the updates switch (off unless a school turns it on).
- Missions that forbid the autopilot refuse it in the app, and the server
  fails a run whose file says the autopilot flew it. The autopilot's inputs
  look like a student's, so an edited file could hide it; nothing else can
  tell them apart.

## Not done in this phase

- **The updater itself.** The switch is stored, but the updater needs a
  signing key that only you should make. It belongs to phase 8, when the app
  is packaged for deployment.
- **Captions are words for sounds the game does not make yet.** There is no
  audio; the captions are ready for when there is.
- **Two app copies on one laptop share one data folder.** Do the teacher and
  student parts in the same window, as in the steps below.
- **The panels are still English only.** Urdu words are in the glossary.

## On your laptop

Run each command on its own line in PowerShell, from the project folder.

1. Get the latest code:

```bash
git pull
```

2. Start the school server. It prints a **teacher key**; copy it:

```bash
cargo run -p sandbox-server -- serve
```

3. In a second PowerShell window, start the app:

```bash
cd apps\desktop\ui
```

```bash
npm install
```

```bash
npx tauri dev
```

4. In the app, as the teacher:
   - Click **Teacher**, type `localhost` and paste the teacher key, then **Connect**.
   - Under **Classes**, make a class and note its code.
   - Under **Missions**, give it a title, press **Check it can be done**, pick
     the class under **Set it for**, and press **Save the mission**.
5. As a student, in the same window:
   - Click **Class**, type `localhost`, the class code and a name, then **Join the class**.
   - Press **Start** on the mission card, **Launch**, then **Autopilot to orbit**.
   - Once in orbit, press **Hand in this run**.
6. Back as the teacher: **Teacher**, then **Results**, pick the class and the
   mission. Your run is there, verified and marked. **Watch** replays it.

To try the queue, stop the server with Ctrl+C before handing in, then start
it again: the **Class** button shows the run waiting, and it is sent within
30 seconds.
