#!/usr/bin/env python3
"""Génère toutes les icônes de l'app depuis la source officielle `icone.png` (2048×2048).

Usage (depuis la racine du projet) :  python3 scripts/build-icons.py
Dépendances : Pillow, numpy  (pip install pillow numpy)

Sorties (public/) :
  favicon.ico (16+32+48), favicon-16.png, favicon-32.png     onglet du navigateur
  apple-touch-icon.png (180, opaque)                         écran d'accueil iOS / iPadOS
  icon-{192,256,384,512,1024}.png      purpose "any"         coins arrondis (superellipse), fond transparent
  icon-maskable-{192,384,512,1024}.png purpose "maskable"    plein cadre, logo dans la zone de sécurité (cercle de 80 %)
  logo.png (1024, opaque)                                    image de partage (og:image)
  splash/apple-splash-{w}x{h}.png                            écrans de démarrage iOS (apple-touch-startup-image)

Finition :
  - réductions Lanczos à partir de la source pleine résolution (jamais en cascade) ;
  - légère accentuation (unsharp mask) adaptée à la taille, pour les petits formats ;
  - icône maskable : le fond, la grille et les courbes de la source sont prolongés
    jusqu'aux bords (réplication des bords), sans fondu ni cadre visible une fois rognée ;
  - coins arrondis anticrénelés par suréchantillonnage ×4.
"""
from __future__ import annotations

import io
import os
import struct
import sys

import numpy as np
from PIL import Image, ImageFilter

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


def maskable(src: Image.Image, size: int) -> Image.Image:
    """Logo réduit pour tenir dans le cercle de sécurité (rayon 40 %), bords prolongés."""
    a = np.asarray(src.convert("RGB")).astype(np.int32)
    s = src.width
    ys, xs = np.nonzero(a.sum(2) < 300)  # le mot-symbole (encre sombre)
    red = (a[..., 0] > 150) & (a[..., 1] < 90)
    ry, rx = np.nonzero(red[: int(s * 0.56)])  # le « a » et le point du i
    xs, ys = np.concatenate([xs, rx]), np.concatenate([ys, ry])
    # distance max au centre des 4 coins de la boîte du texte (en fraction de la source)
    corners = [(x, y) for x in (xs.min(), xs.max()) for y in (ys.min(), ys.max())]
    dmax = max(np.hypot(x / s - 0.5, y / s - 0.5) for x, y in corners)
    k = min(0.82, 0.385 / dmax)  # marge de 1,5 % sous le rayon de 40 %
    inner = int(round(size * k))
    pad_lo = (size - inner) // 2
    pad_hi = size - inner - pad_lo
    logo = np.asarray(src.convert("RGB").resize((inner, inner), Image.LANCZOS, reducing_gap=3.0)).astype(np.float32)
    # Côtés : on prolonge chaque bord en suivant la tangente de la courbe rouge,
    # pour que les courbes continuent sans cassure jusqu'au bord de l'icône.
    left = _extend_side(logo, pad_lo, side=-1)
    right = _extend_side(logo, pad_hi, side=+1)
    band = np.concatenate([left, logo, right], axis=1)
    # Haut et bas : rangée de bord lissée horizontalement (les traits fins ne sont pas prolongés).
    def smooth_row(row: np.ndarray) -> np.ndarray:
        r = max(3, size // 6)
        padded = np.pad(row, ((r, r), (0, 0)), mode="edge")
        return np.stack([np.median(np.lib.stride_tricks.sliding_window_view(padded[:, ch], 2 * r + 1), axis=1)
                         for ch in range(3)], axis=1)
    top_row, bottom_row = smooth_row(band[0]), smooth_row(band[-1])
    fade = max(2, size // 20)  # fondu des derniers pixels vers la rangée lissée (pas de trait coupé net)
    t = np.linspace(0, 1, fade, dtype=np.float32)[:, None, None]
    band = band.copy()
    band[-fade:] = band[-fade:] * (1 - t) + bottom_row[None] * t
    band[:fade] = band[:fade] * t[::-1] + top_row[None] * (1 - t[::-1])
    top = np.repeat(top_row[None], pad_lo, axis=0)
    bottom = np.repeat(bottom_row[None], pad_hi, axis=0)
    full = np.concatenate([top, band, bottom], axis=0)
    out = np.clip(full + 0.5, 0, 255).astype(np.uint8)
    return sharpen(Image.fromarray(out, "RGB").convert("RGBA"), size)


def _red_line_y(img: np.ndarray, col: int) -> float:
    c = img[:, col, :]
    redness = c[:, 0] - (c[:, 1] + c[:, 2]) / 2
    w = np.clip(redness - 60, 0, None) ** 2
    return float((w * np.arange(len(w))).sum() / w.sum())


def _extend_side(img: np.ndarray, width: int, side: int) -> np.ndarray:
    """Colonnes ajoutées à gauche (side=-1) ou à droite (+1), cisaillées selon la pente du bord."""
    if width <= 0:
        return img[:, :0, :]
    n = img.shape[1]
    probe = max(3, n // 160)
    e, f = (0, probe) if side < 0 else (n - 1, n - 1 - probe)
    slope = (_red_line_y(img, e) - _red_line_y(img, f)) / probe  # Δy par colonne en s'éloignant
    edge = img[:, e, :]
    ys = np.arange(img.shape[0], dtype=np.float32)
    cols = []
    for d in range(1, width + 1):
        src_y = np.clip(ys - slope * d, 0, img.shape[0] - 1)
        cols.append(np.stack([np.interp(src_y, ys, edge[:, ch]) for ch in range(3)], axis=1))
    cols = np.stack(cols, axis=1)  # (h, width, 3), du plus proche au plus lointain
    return cols[:, ::-1, :] if side < 0 else cols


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
    write("favicon.ico", ico(src, [16, 32, 48]))
    write("favicon-16.png", png_bytes(rounded(src, 16)))
    write("favicon-32.png", png_bytes(rounded(src, 32)))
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
