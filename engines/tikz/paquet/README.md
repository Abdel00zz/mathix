# mathix-scene

Manim scenes in the middle of a web page. You write Python, the reader's browser compiles it and draws every image.
No server, no video file, no Python installation.

```html
<script type="module" src="mathix-scene.js"></script>

<mathix-scene autoplay>
  <script type="text/python">
    from manim import *

    class Square2Circle(Scene):
        def construct(self):
            square = Square(color=BLUE, fill_opacity=0.6)
            self.play(Create(square))
            self.play(Transform(square, Circle(color=RED, fill_opacity=0.6)))
  </script>
</mathix-scene>
```

Keep `mathix-scene.js` and `manim_engine.wasm` in the same folder and serve them over HTTP. Open `examples/index.html`
through a local server, for instance `npx serve`.

## The tag

It behaves like `<video>`.

| Attribute | Meaning |
|---|---|
| `src="scene.py"` | reads the scene from a file instead of the page |
| `autoplay` | plays as soon as it is ready, unless the reader prefers reduced motion |
| `theme="light"`, `"dark"`, `"auto"` | `auto` follows the system; it is the default |
| `start="3"` | opens at the third second |
| `controls="none"` | the image alone |
| `transparent` | lets the page show through the ordinary background |
| `loading="eager"` | opens at once; by default a scene waits until the reader gets close |
| `lang="en"`, `"fr"`, `"ar"` | language of the buttons |

```js
const scene = document.querySelector('mathix-scene');
await scene.ready;               // rejects, with a line number, when the scene does not compile
scene.currentTime = 2.5;         // any instant, forwards or backwards
await scene.play();
scene.source = newCode;          // recompiles in place
const svg = await scene.toSVG(); // vector image of the current instant
```

Events: `loadeddata`, `play`, `pause`, `timeupdate`, `ended`, `error` (`event.detail.line`, `event.detail.message`).

## Without the tag

```js
import { mount, renderSVG } from 'mathix-scene';
const player = await mount(element, code, { theme: 'dark', autoplay: true });
const svg = await renderSVG(code, { time: 2 }); // works in Node too
```

A scene reads no file. To let it show a picture with `ImageMobject("cat.webp")`, hand it over by name:
`mount(element, code, { images: { 'cat.webp': '/img/cat.webp' } })`.

## What it reads

The Python of Manim Community scenes, a large part of numpy, `math`, `random`, `itertools`, and symbolic calculation.
A seed gives the same random numbers as numpy and Python. Real simulations come as ordinary objects: `NBody`, `HardGas`,
`Cloth`, `WaveField`, `HeatField`, `ReactionField`, `QuantumField`, `FluidField`.

Every scene is a function of time: you can jump to any instant and always get the same image. A loop without end is
stopped. Films that need a very long calculation start with the line `#! calcul long`.

## Limits

- It is a reading of Manim, not Manim itself. What is missing is reported with its line.
- Error messages are in French for now.
- Formulas in the sentence under the image need KaTeX on the page. Formulas in the image need nothing.
- No access to files, network or packages from a scene.

## Security

A scene runs inside WebAssembly, with its own memory. It cannot read the page, the disk or the network. With a strict
content policy, allow `script-src 'self' 'wasm-unsafe-eval'`. No inline style is used by the tag itself.

## Browsers

WebGPU when the browser has it, an ordinary canvas otherwise. The image is the same, except for the light on smooth
surfaces, which is computed per facet on a canvas.
