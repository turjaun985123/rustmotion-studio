#!/usr/bin/env python3
"""Deterministic Wave 11 showcase assets (no randomness):
checker base-color (sRGB), tangent-space normal, metallic-
roughness (G=roughness, B=metallic), occlusion, emissive,
and an equirect environment map. Re-run to regenerate the
committed PNGs byte-identically (Pillow, fixed pixels)."""
import math
import os

from PIL import Image

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "assets")
os.makedirs(HERE, exist_ok=True)
SIZE = 256
CELL = 32


def checker(x, y):
    return ((x // CELL) + (y // CELL)) % 2 == 0


base = Image.new("RGB", (SIZE, SIZE))
normal = Image.new("RGB", (SIZE, SIZE))
mr = Image.new("RGB", (SIZE, SIZE))
ao = Image.new("RGB", (SIZE, SIZE))
emissive = Image.new("RGB", (SIZE, SIZE))
for y in range(SIZE):
    for x in range(SIZE):
        on = checker(x, y)
        # Warm stone / slate checker with a subtle grid line.
        edge = x % CELL == 0 or y % CELL == 0
        if edge:
            base.putpixel((x, y), (40, 42, 48))
        elif on:
            base.putpixel((x, y), (196, 164, 120))
        else:
            base.putpixel((x, y), (72, 84, 104))
        # Bevel normal: slope toward cell edges.
        fx = (x % CELL) / CELL - 0.5
        fy = (y % CELL) / CELL - 0.5
        nx, ny, nz = -fx * 0.9, fy * 0.9, 1.0
        length = math.sqrt(nx * nx + ny * ny + nz * nz)
        normal.putpixel(
            (x, y),
            (
                int((nx / length * 0.5 + 0.5) * 255),
                int((ny / length * 0.5 + 0.5) * 255),
                int((nz / length * 0.5 + 0.5) * 255),
            ),
        )
        # G=roughness (polished stone vs rough slate), B=metallic 0.
        mr.putpixel((x, y), (0, 70 if on else 220, 0))
        # AO: darker at cell borders.
        border = min(x % CELL, CELL - 1 - x % CELL, y % CELL, CELL - 1 - y % CELL)
        shade = 150 + min(border, 8) * 13
        ao.putpixel((x, y), (shade, shade, shade))
        # Emissive: thin glowing grid lines.
        emissive.putpixel((x, y), (255, 140, 40) if edge else (0, 0, 0))

base.save(os.path.join(HERE, "checker-base.png"))
normal.save(os.path.join(HERE, "checker-normal.png"))
mr.save(os.path.join(HERE, "checker-mr.png"))
ao.save(os.path.join(HERE, "checker-ao.png"))
emissive.save(os.path.join(HERE, "grid-emissive.png"))

# Equirect environment: dark studio gradient, two softboxes,
# warm floor bounce. PNG (LDR); HDR values come from the
# procedural presets.
W, H = 512, 256
env = Image.new("RGB", (W, H))
for y in range(H):
    v = y / H
    for x in range(W):
        u = x / W
        # Vertical gradient: ceiling -> horizon -> floor.
        if v < 0.5:
            t = v * 2
            r, g, b = 18 + 40 * t, 22 + 44 * t, 34 + 52 * t
        else:
            t = (v - 0.5) * 2
            r, g, b = 58 - 34 * t, 66 - 40 * t, 86 - 52 * t
        # Softboxes (gaussian blobs).
        for cu, cv, amp, tint in (
            (0.22, 0.30, 230, (1.0, 0.97, 0.9)),
            (0.72, 0.26, 170, (0.85, 0.92, 1.0)),
            (0.5, 0.78, 60, (1.0, 0.8, 0.6)),
        ):
            du = min(abs(u - cu), 1 - abs(u - cu)) * 2
            dv = (v - cv) * 2
            fall = math.exp(-(du * du * 14 + dv * dv * 22))
            r += amp * fall * tint[0]
            g += amp * fall * tint[1]
            b += amp * fall * tint[2]
        env.putpixel(
            (x, y),
            (min(255, int(r)), min(255, int(g)), min(255, int(b))),
        )
env.save(os.path.join(HERE, "studio-env.png"))

# Warm .cube LUT (size 8): slight warm lift, deterministic.
size = 8
lines = ['TITLE "material-studio warm"', f"LUT_3D_SIZE {size}"]
for bi in range(size):
    for gi in range(size):
        for ri in range(size):
            r, g, b = ri / (size - 1), gi / (size - 1), bi / (size - 1)
            r = min(1.0, r * 1.06 + 0.012)
            g = min(1.0, g * 1.01 + 0.006)
            b = max(0.0, b * 0.94)
            lines.append(f"{r:.6f} {g:.6f} {b:.6f}")
with open(os.path.join(HERE, "warm.cube"), "w") as handle:
    handle.write("\n".join(lines) + "\n")
print("assets written to", HERE)
