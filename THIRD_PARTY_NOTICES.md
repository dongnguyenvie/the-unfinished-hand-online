# Third-party notices

## procedural-rpg (Brushwild)

The pen-and-pencil look and HUD (`?world`) are ported from [procedural-rpg](https://github.com/kevintngo/procedural-rpg)
at commit `941a4008cf7bc64f50de5932458c148a7cbf927d`, under the MIT License below.

- Copied with small changes (renamed files, typed edges, in-place writes): `packages/renderer-three/src/pencil/vendor`
  (the reference `src/gfx`, `src/world`, `src/core` and `src/config.js`).
- Copied as-is: `apps/web/src/features/world/styles/ui.css` and `game.css` (the reference `src/ui/*.css`).
- Ported to TypeScript: `packages/renderer-three/src/pencil/*.ts` and `apps/web/src/features/world/*` (the HUD,
  title, icons, plates, input, loop and a stand-in for the game rules).

[docs/specs/look-port.md](docs/specs/look-port.md) maps each reference file to its copy.

```
MIT License

Copyright (c) 2026 kevintngo

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
