# Software in Sandbox

This page lists the software the Sandbox app is made of, the software you need to build it,
and the software a school needs to run it.

## The app in one picture

```
┌──────────────────────────────────────────────┐
│  Glass panels (Svelte 5, TypeScript)         │  ← buttons, readings, charts
├──────────────────────────────────────────────┤
│  3D world and pixel bench (wgpu)             │  ← rockets, planets, lab bench
├──────────────────────────────────────────────┤
│  Desktop shell (Tauri 2)                     │  ← the window, menus, files
├──────────────────────────────────────────────┤
│  Simulation core (Rust)                      │  ← physics, chemistry, orbits
└──────────────────────────────────────────────┘
        talks over the school network to
┌──────────────────────────────────────────────┐
│  School server (Rust, axum, SQLite)          │  ← classes, marks, library
└──────────────────────────────────────────────┘
```

Everything that decides a result (a flight, a reaction, a mark) runs in the Rust simulation core.
It gives the same answer on Windows, macOS and Linux, which CI checks on every push.

## What the app is made of

### Languages

| Language | Used for |
| --- | --- |
| Rust 1.97.0 (pinned in `rust-toolchain.toml`) | The simulation, the 3D renderer, the desktop shell and the school server |
| TypeScript 5.9 | The glass panels |
| Svelte 5 | The glass panels' components |
| Python 3 | Build-time tools only (`tools/tablegen` makes the chemistry tables) |

### Main libraries

| Library | Version | What it does |
| --- | --- | --- |
| Tauri | 2 | Turns the app into a desktop program: the window, file access and installers |
| wgpu | 31 | Draws the 3D world and the pixel-art lab bench on the graphics card |
| serde, serde_json | 1 | Reads and writes craft, mission, replay and save files |
| libm | 0.2 | Maths functions that give identical results on every computer |
| wasmi | 2 | Runs plug-ins safely, with no access to files or the network |
| axum | 0.8 | The school server's web API |
| tokio | 1 | Lets the school server handle many students at once |
| rusqlite (with SQLite bundled) | 0.44 | The school server's database, in one file |
| ed25519-dalek | 2 | Signs and checks results and data packs so they can't be faked |
| ureq | 3 | The app's connection to the school server |
| @tauri-apps/api | 2.13 | Lets the panels call the Rust side |

### The project's own parts

| Crate | What it does |
| --- | --- |
| `core` | Deterministic maths, state hashes, the seeded random numbers, the rocket simulation |
| `orbits` | Orbits, time warp, the Earth–Moon system and the Solar System |
| `chem` | Substances, reactions, equilibrium, cells and propellant performance |
| `bench` | The pixel chemistry bench |
| `parts` | The parts catalogue |
| `sim` | Joins parts, physics and failure into one flight |
| `vehicles` | Satellites, docking, aircraft, rovers and survival bases |
| `formats` | Craft, mission, replay and data pack files |
| `class` | Goals, the judge, mark checking and the design coach |
| `game` | Career, codex, badges, block programs and the idea bank |
| `script` | The text language and plug-ins |
| `explore` | The dream list tools: gravity, galaxy, radiation, fluids, light, test stand, industry and the imaginary lab |
| `render` | The 3D world and the pixel pass |
| `tokens` | The shared colour palette |
| `server` | The school server |

## What you need to build it on your laptop (Windows)

Check each one first. If it prints a version, it's already installed and you can skip it.

| Software | Check | Why |
| --- | --- | --- |
| Git | `git --version` | Gets the code |
| Rust (rustup) | `cargo --version` | Builds the app. rustup installs 1.97.0 by itself from `rust-toolchain.toml` |
| Visual Studio C++ Build Tools | Needed if a build fails with a "linker" error | Rust on Windows needs its linker |
| Node.js (with npm) | `node --version` | Builds the glass panels |
| WebView2 | Already part of Windows 10 and 11 | Shows the glass panels inside the window |

Then, in PowerShell, one line at a time:

```bash
cd apps\desktop\ui
```

```bash
npm install
```

```bash
npx tauri dev
```

`npm install` fetches the project's own JavaScript tools (Vite, Svelte, Playwright and the Tauri command line) into that folder only.

## Tools used while building (you don't run these by hand)

| Tool | What it does |
| --- | --- |
| Cargo, clippy, rustfmt | Builds, checks and formats the Rust code |
| Vite 8 | Bundles the panels |
| svelte-check | Type-checks the panels |
| Playwright 1.63 with Chromium | Takes the screenshot tests of every panel |
| criterion | Speed benchmarks |
| GitHub Actions | Builds and tests every push on Windows, macOS (ARM and Intel) and Linux, and checks that replays match across all of them |
| `tools/depcheck.sh` | Stops the simulation from using anything that could differ between computers |
| `tools/replaycheck` | Replays flights recorded on each system |
| `tools/tablegen` | Makes the chemistry and propellant tables |
| `tools/pixelcore` | Makes the pixel art (title screen, posters, codex art) |

## What a school needs to run it

| Machine | Needs |
| --- | --- |
| Student and teacher computers | Windows 10 or 11 (64-bit), with WebView2, which Windows already includes. No internet. The spec assumes 4 GB of memory and integrated graphics |
| School server | One computer on the school network. It runs the `server` program, which keeps everything in one SQLite file. No internet |

The app is English only. No accounts, cloud services or internet connection are needed.
