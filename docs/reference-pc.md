# Reference PC

No lab survey is run, so every frame-rate, memory, install and HUD test uses one
reference PC built from the hardware floor in the product spec
([docs/spec/concept.md](spec/concept.md), "Performance on school hardware" and the
technical specs).

| Item | Reference PC |
| --- | --- |
| Operating system | Windows 10 22H2 or Windows 11, x64 |
| Memory | 4 GB |
| Graphics | Integrated graphics only |
| Screen | 1366 × 768 at 100 % scaling |
| Network | None during tests; installers must work offline |
| Account | Standard user with no admin rights |
| WebView2 | Whatever the installer brings: the offline runtime from the MSI or NSIS installer |

Targets on this PC, from the spec:

- At least 30 frames per second with the HUD open.
- Under 1.5 GB of memory for the whole app.
- Under 15 seconds to the build screen.
- First lift-off within two minutes of opening the app.

Also tested:

- A per-user install and a portable build with no installer, both as the standard user.
- One machine slower than the floor runs the nightly performance job, so a margin is known.

The app first meets a real Bahria PC on install day in phase 8. Each PC's frame rate is
checked then, before the first lesson.

Status: **to be set up.** Record the machine's exact CPU, GPU and driver here once it exists.
