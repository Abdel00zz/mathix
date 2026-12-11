#!/usr/bin/env python3
"""Génère toutes les icônes de l'app depuis la source officielle `icone.png` (2048×2048).

Usage (depuis la racine du projet) :  python3 scripts/build-icons.py
Dépendances : Pillow, numpy  (pip install pillow numpy)

Sorties (public/) :
  favicon.ico (16+32+48), favicon-16.png, favicon-32.png     onglet du navigateur (monogramme « Ma »)
  apple-touch-icon.png (180, opaque)                         écran d'accueil iOS / iPadOS
  icon-{192,256,384,512,1024}.png      purpose "any"         coins arrondis (superellipse), fond transparent
  icon-maskable-{192,384,512,1024}.png purpose "maskable"    plein cadre, logo dans la zone de sécurité (cercle de 80 %)
  logo.png (1024, opaque)                                    image de partage (og:image)
  splash/apple-splash-{w}x{h}.png                            écrans de démarrage iOS (apple-touch-startup-image)

Finition :
  - réductions Lanczos à partir de la source pleine résolution (jamais en cascade) ;
  - légère accentuation (unsharp mask) adaptée à la taille, pour les petits formats ;
  - icône maskable : lettres ramenées dans le cercle de sécurité, fond prolongé par
    réflexion jusqu'aux bords (dégradé et lignes continus, sans cadre une fois rognée) ;
  - coins arrondis anticrénelés par suréchantillonnage ×4.
"""
from __future__ import annotations

import io
import os
import struct
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "icone.png")
OUT = os.path.join(ROOT, "public")
SPLASH_BG = (0xF6, 0xF7, 0xFB)  # = background_color du manifeste

# Écrans iOS (points CSS, densité) → images de démarrage en portrait.
IOS_SCREENS = [
    (440, 956, 3), (402, 874, 3), (430, 932, 3), (393, 852, 3), (428, 926, 3), (390, 844, 3),
    (375, 812, 3), (414, 896, 3), (414, 896, 2), (414, 736, 3), (375, 667, 2), (320, 568, 2),
    (1032, 1376, 2), (1024, 1366, 2), (834, 1210, 2), (834, 1194, 2), (820, 1180, 2),
    (834, 1112, 2), (810, 1080, 2), (768, 1024, 2), (744, 1133, 2),
]


def load_source() -> Image.Image:
    im = Image.open(SRC).convert("RGBA")
    if im.width != im.height:
        sys.exit(f"icone.png doit être carrée ({im.width}×{im.height})")
    return im


def sharpen(im: Image.Image, size: int) -> Image.Image:
    """Accentuation douce : forte sur les petites tailles, nulle au-delà de 512 px."""
    if size >= 512:
        return im
    amount = 70 if size <= 64 else 55 if size <= 256 else 35
    rgb = im.convert("RGB").filter(ImageFilter.UnsharpMask(radius=0.7, percent=amount, threshold=1))
    rgb.putalpha(im.getchannel("A"))
    return rgb


def resized(src: Image.Image, size: int) -> Image.Image:
    return sharpen(src.resize((size, size), Image.LANCZOS, reducing_gap=3.0), size)


def superellipse_mask(size: int, n: float = 5.0, ss: int = 4) -> Image.Image:
    """Masque « squircle » anticrénelé (forme des icônes iOS / Android récentes)."""
    big = size * ss
    c = (np.arange(big) + 0.5) / big * 2 - 1
    x, y = np.meshgrid(c, c)
    inside = (np.abs(x) ** n + np.abs(y) ** n) <= 1.0
    m = Image.fromarray((inside * 255).astype(np.uint8), "L")
    return m.resize((size, size), Image.LANCZOS)


def rounded(src: Image.Image, size: int) -> Image.Image:
    im = resized(src, size)
    im.putalpha(superellipse_mask(size))
    return im


def ink_mask(src: Image.Image) -> np.ndarray:
    """Pixels de lettre : rouge vif, ou très contrastés avec le fond (clair ou sombre)."""
    a = np.asarray(src.convert("RGB")).astype(np.int32)
    lum = a.mean(axis=2)
    bg = float(np.median(lum))
    red = (a[..., 0] > 150) & (a[..., 1] < 90) & (a[..., 2] < 100)
    return red | (np.abs(lum - bg) > 100)


def glyph_extent(src: Image.Image) -> float:
    """Rayon (fraction du côté) du pixel de lettre le plus éloigné du centre."""
    s = src.width
    ys, xs = np.nonzero(ink_mask(src))
    return float(np.hypot((xs + 0.5) / s - 0.5, (ys + 0.5) / s - 0.5).max())


def monogram(src: Image.Image) -> Image.Image:
    """Source des favicons : le mot entier est illisible en 16–48 px ; on garde le
    monogramme « Ma » (première lettre + lettre rouge), seul sur un fond uni, centré dans un carré."""
    a = np.asarray(src.convert("RGB")).astype(np.int32)
    red = (a[..., 0] > 150) & (a[..., 1] < 90) & (a[..., 2] < 100)
    ink = ink_mask(src)
    if not red.any():
        return src
    # Première lettre rouge seulement (le point du « i » peut aussi être rouge).
    cols = np.nonzero(red.any(axis=0))[0]
    gaps = np.nonzero(np.diff(cols) > 2)[0]
    a_end = cols[gaps[0]] if len(gaps) else cols[-1]
    red[:, a_end + 1:] = False
    ry, rx = np.nonzero(red)
    y0, y1 = ry.min(), ry.max()
    # Lettre(s) à gauche de la lettre rouge, sur la même ligne (dépassant au-dessus).
    band = ink[: y1 + 1, : rx.min()] & ~red[: y1 + 1, : rx.min()]
    cols = np.nonzero(band[y0:y1 + 1].any(axis=0))[0]
    if not len(cols):
        return src
    x0 = cols.max()
    while x0 > 0 and band[:, x0 - 1].any():
        x0 -= 1
    ys = np.nonzero(band[:, x0:].any(axis=1))[0]
    top = min(ys.min(), y0)
    l, r, t, b = x0, rx.max() + 1, top, y1 + 1
    # Seules ces deux lettres sont recopiées sur un fond uni (couleur médiane de la source) :
    # ni la lettre suivante ni le sous-titre ne débordent dans le carré.
    keep = np.zeros(ink.shape, bool)
    keep[t:b, l:rx.min()] = True
    a_zone = Image.fromarray((red * 255).astype(np.uint8), "L").filter(ImageFilter.MaxFilter(7))
    keep |= np.asarray(a_zone) > 0
    soft = Image.fromarray((keep * 255).astype(np.uint8), "L").filter(ImageFilter.GaussianBlur(1))
    rgb = src.convert("RGB")
    bg = tuple(int(v) for v in np.median(a.reshape(-1, 3), axis=0))
    src = Image.composite(rgb, Image.new("RGB", rgb.size, bg), soft).convert("RGBA")
    side = int(round(max(r - l, b - t) / 0.84))
    cx, cy = (l + r) / 2, (t + b) / 2
    box = (int(round(cx - side / 2)), int(round(cy - side / 2)))
    return src.crop((box[0], box[1], box[0] + side, box[1] + side))


def maskable(src: Image.Image, size: int) -> Image.Image:
    """Plein cadre : l'image est réduite pour que les lettres tiennent dans le cercle
    de sécurité (rayon 40 %), puis le fond est prolongé par réflexion jusqu'aux
    bords : dégradé et lignes topographiques continuent sans cassure ni cadre."""
    k = min(0.9, 0.385 / glyph_extent(src))  # marge de 1,5 % sous le rayon de 40 %
    inner = int(round(size * k))
    pad_lo = (size - inner) // 2
    pad_hi = size - inner - pad_lo
    logo = np.asarray(src.convert("RGB").resize((inner, inner), Image.LANCZOS, reducing_gap=3.0))
    full = Image.fromarray(np.pad(logo, ((pad_lo, pad_hi), (pad_lo, pad_hi), (0, 0)), mode="symmetric"), "RGB")
    # Le reflet est adouci (flou progressif) pour que l'effet miroir ne se lise pas.
    soft = full.filter(ImageFilter.GaussianBlur(size * 0.012))
    keep = Image.new("L", (size, size), 0)
    ImageDraw.Draw(keep).rectangle((pad_lo, pad_lo, pad_lo + inner - 1, pad_lo + inner - 1), fill=255)
    keep = keep.filter(ImageFilter.GaussianBlur(max(1.0, pad_lo * 0.6)))
    return sharpen(Image.composite(full, soft, keep).convert("RGBA"), size)


def png_bytes(im: Image.Image) -> bytes:
    buf = io.BytesIO()
    im.save(buf, "PNG", optimize=True)
    return buf.getvalue()


def write(name: str, data: bytes) -> None:
    path = os.path.join(OUT, name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
    print(f"  {name:<34} {len(data) // 1024:>5} Ko")


def ico(src: Image.Image, sizes: list[int]) -> bytes:
    pngs = [png_bytes(rounded(src, s)) for s in sizes]
    out = struct.pack("<HHH", 0, 1, len(sizes))
    off = 6 + 16 * len(sizes)
    for s, p in zip(sizes, pngs):
        out += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(p), off)
        off += len(p)
    return out + b"".join(pngs)


def splash(src: Image.Image, w: int, h: int) -> Image.Image:
    """Écran de démarrage iOS : icône arrondie centrée, ombre douce, fond = background_color."""
    icon = int(round(min(w, h) * 0.34))
    canvas = Image.new("RGBA", (w, h), SPLASH_BG + (255,))
    cx, cy = (w - icon) // 2, (h - icon) // 2 - int(h * 0.02)
    # ombre portée diffuse
    sh_mask = superellipse_mask(icon, ss=2)
    shadow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    shadow_layer = Image.new("RGBA", (icon, icon), (20, 28, 56, 40))
    shadow_layer.putalpha(sh_mask.point(lambda v: v * 40 // 255))
    shadow.paste(shadow_layer, (cx, cy + icon // 24), shadow_layer)
    shadow = shadow.filter(ImageFilter.GaussianBlur(icon / 18))
    canvas = Image.alpha_composite(canvas, shadow)
    canvas = Image.alpha_composite(canvas, _place(rounded(src, icon), (w, h), (cx, cy)))
    return canvas.convert("RGB")


def _place(im: Image.Image, size: tuple[int, int], at: tuple[int, int]) -> Image.Image:
    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    layer.paste(im, at, im)
    return layer


def main() -> None:
    src = load_source()
    print(f"Icônes générées depuis icone.png ({src.width}×{src.height}) :")
    fav = monogram(src)
    write("favicon.ico", ico(fav, [16, 32, 48]))
    write("favicon-16.png", png_bytes(rounded(fav, 16)))
    write("favicon-32.png", png_bytes(rounded(fav, 32)))
    write("apple-touch-icon.png", png_bytes(resized(src, 180).convert("RGB")))
    for s in (192, 256, 384, 512, 1024):
        write(f"icon-{s}.png", png_bytes(rounded(src, s)))
    for s in (192, 384, 512, 1024):
        write(f"icon-maskable-{s}.png", png_bytes(maskable(src, s)))
    write("logo.png", png_bytes(resized(src, 1024).convert("RGB")))
    for cw, ch, d in IOS_SCREENS:
        w, h = cw * d, ch * d
        write(f"splash/apple-splash-{w}x{h}.png", png_bytes(splash(src, w, h)))


if __name__ == "__main__":
    main()
