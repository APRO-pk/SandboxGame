# Pixelcore toolchain

Pixel art in the sandbox is made with the pixelcore skill (MIT licence). Its
engine and scripts live in the skill's own folder, which is not in this repository.

- `check-toolchain.mjs` checks Node 22 or later, Chrome or Chromium, and ffmpeg.
  With `PIXELCORE_DIR` set to the skill folder, it also runs the skill's selftest.
- `export-palette.mjs` prints the shared colour ramps as numbers, in the form a
  pixelcore plan uses. Pixel art must use only these colours.

```
node tools/pixelcore/check-toolchain.mjs
node tools/pixelcore/export-palette.mjs > palette.json
```
