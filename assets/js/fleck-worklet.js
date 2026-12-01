// Self-hosted CSS Houdini Paint Worklet: paint(fleck)
// Inspired by @georgedoescode/houdini-fleck ("Ship Of Fools" painterly mineral speckles)

class FleckPainter {
  static get inputProperties() {
    return [
      '--fleck-seed',
      '--fleck-count',
      '--fleck-size-base',
      '--fleck-color-1',
      '--fleck-color-2',
      '--fleck-color-3',
      '--fleck-color-4',
      '--fleck-color-5',
      '--fleck-color-6',
    ];
  }

  paint(ctx, size, props) {
    const width = size.width;
    const height = size.height;
    if (width <= 0 || height <= 0) return;

    const readNum = (name, fallback) => {
      const raw = props.get(name);
      if (!raw) return fallback;
      const n = parseFloat(String(raw).trim());
      return Number.isFinite(n) ? n : fallback;
    };

    const seedInit = Math.floor(readNum('--fleck-seed', 123456)) || 123456;
    const count = Math.max(12, Math.min(900, Math.round(readNum('--fleck-count', 150))));
    const baseSize = Math.max(1.2, Math.min(18, readNum('--fleck-size-base', 4.5)));

    const colors = [];
    for (let i = 1; i <= 6; i++) {
      const raw = props.get(`--fleck-color-${i}`);
      const c = raw ? String(raw).trim() : '';
      if (c && c !== 'initial' && c !== 'none' && c !== 'transparent') {
        colors.push(c);
      }
    }
    if (colors.length === 0) {
      colors.push('#ffb5d7', '#a6bfeb', '#cce0ee', '#ebaedc');
    }

    // Deterministic Mulberry32 PRNG
    let state = seedInit >>> 0;
    const rand = () => {
      state = (state + 0x6d2b79f5) >>> 0;
      let t = Math.imul(state ^ (state >>> 15), 1 | state);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };

    for (let i = 0; i < count; i++) {
      const x = rand() * width;
      const y = rand() * height;
      // Power-law size distribution: fine mineral dust + occasional bold painterly dabs
      const r = baseSize * (0.24 + Math.pow(rand(), 2.25) * 1.48);
      const stretch = 0.72 + rand() * 0.68;
      const angle = rand() * Math.PI * 2;
      const color = colors[Math.floor(rand() * colors.length)];
      const alpha = 0.58 + rand() * 0.36;

      ctx.save();
      ctx.translate(x, y);
      ctx.rotate(angle);
      ctx.scale(stretch, 1);
      ctx.globalAlpha = alpha;
      ctx.fillStyle = color;

      const ptsCount = 5 + Math.floor(rand() * 3);
      const pts = [];
      for (let p = 0; p < ptsCount; p++) {
        const theta = (p / ptsCount) * Math.PI * 2 + (rand() - 0.5) * 0.42;
        const rad = r * (0.58 + rand() * 0.62);
        pts.push([Math.cos(theta) * rad, Math.sin(theta) * rad]);
      }

      ctx.beginPath();
      const last = pts[ptsCount - 1];
      const first = pts[0];
      ctx.moveTo((last[0] + first[0]) * 0.5, (last[1] + first[1]) * 0.5);
      for (let p = 0; p < ptsCount; p++) {
        const cur = pts[p];
        const next = pts[(p + 1) % ptsCount];
        ctx.quadraticCurveTo(cur[0], cur[1], (cur[0] + next[0]) * 0.5, (cur[1] + next[1]) * 0.5);
      }
      ctx.closePath();
      ctx.fill();
      ctx.restore();
    }
  }
}

if (typeof registerPaint === 'function') {
  try {
    registerPaint('fleck', FleckPainter);
  } catch {
    // Already registered in this PaintWorkletGlobalScope
  }
}
