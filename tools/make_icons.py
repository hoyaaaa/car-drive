"""Generate PWA icons (numpy only): python3 tools/make_icons.py - tachometer (bezel, glowing gradient arc, needle, hub) + V8 lettering. Output: 4 PNGs in the project root."""
import numpy as np, zlib, struct, os
def png(path, a):
    h, w, _ = a.shape; raw = b''.join(b'\x00' + a[y].tobytes() for y in range(h))
    ck = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + ck(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ck(b'IDAT', zlib.compress(raw, 9)) + ck(b'IEND', b''))
def icon(n, safe):
    ss = 4 if n >= 400 else 5; N = n * ss; y, x = np.mgrid[0:N, 0:N].astype(float); c = (N - 1) / 2; R = N * safe / 2
    dx, dy = x - c, y - c; X, Y = dx / R, dy / R; r = np.hypot(X, Y); ang = np.degrees(np.arctan2(Y, X)) % 360
    # background: deep radial vignette with a faint top highlight
    bg = 6 + 20 * np.clip(1 - np.hypot(x - c, y - c) / (N * 0.75), 0, 1) ** 1.5 + 6 * np.clip(1 - y / N * 1.6, 0, 1)
    img = np.stack([bg, bg + 1.5, bg + 4], -1)
    # metal bezel (brushed gradient that follows the angle) + dark face
    bez = (r > 0.90) & (r < 0.985); lum = 95 + 70 * np.cos(np.radians(ang - 300)) ** 2
    img[bez] = np.stack([lum, lum + 3, lum + 8], -1)[bez]
    edge = (r > 0.885) & (r <= 0.90); img[edge] = (18, 20, 24)
    face = r <= 0.885; fv = 13 + 10 * (1 - r / 0.885) ** 2
    img[face] = np.stack([fv, fv + 1.5, fv + 4], -1)[face]
    # gauge: 270 degree sweep, lit up to the needle with a green -> amber -> red gradient, dim redline beyond
    t = ((ang - 135) % 360) / 270; inarc = t <= 1; TN = 0.76
    def ramp(u):
        g, am, rd = np.array([53, 208, 127.]), np.array([255, 176, 32.]), np.array([255, 70, 70.])
        u = u[..., None]; return np.where(u < .55, g + (am - g) * (u / .55), am + (rd - am) * np.clip((u - .55) / .3, 0, 1))
    arc = (r > 0.68) & (r < 0.79) & inarc; lit = arc & (t <= TN)
    col = ramp(np.clip(t, 0, 1)); img[lit] = col[lit]
    img[arc & ~lit] = np.where((t > 0.84)[..., None], np.array([92, 30, 32.]), np.array([36, 42, 50.]))[arc & ~lit]
    glow = np.exp(-((r - 0.735) / 0.07) ** 2) * inarc * (t <= TN) * 0.30; img += col * glow[..., None]
    # ticks: 9 majors + minor ticks between, inside the arc
    for i in range(41):
        major = i % 5 == 0; a = np.radians(135 + 270 * i / 40); u = X * np.cos(a) + Y * np.sin(a); v = np.abs(-X * np.sin(a) + Y * np.cos(a))
        m = (u > (0.54 if major else 0.585) ) & (u < 0.645) & (v < (0.016 if major else 0.007))
        img[m] = (225, 230, 236) if i / 40 <= TN else ((200, 70, 70) if i / 40 > 0.84 else (95, 104, 116))
    # needle: tapered, red, with a short counter-weight tail; metallic hub on top
    an = np.radians(135 + 270 * TN); u = X * np.cos(an) + Y * np.sin(an); v = np.abs(-X * np.sin(an) + Y * np.cos(an))
    wid = 0.030 * np.clip(1 - np.clip(u, 0, None) / 0.72, 0, 1) + 0.004
    nd = (u > -0.14) & (u < 0.70) & (v < wid); img[nd] = (255, 72, 72)
    nglow = np.exp(-(v / 0.05) ** 2) * (u > 0) * (u < 0.7) * 0.18; img += np.array([255, 60, 60.]) * nglow[..., None]
    hub = r < 0.105; hv = 150 + 90 * np.clip(1 - np.hypot(X + 0.03, Y + 0.03) / 0.1, 0, 1); img[hub] = np.stack([hv, hv + 3, hv + 8], -1)[hub]
    img[r < 0.04] = (20, 22, 26)
    # "V8" below the hub (V = 2 slanted bars, 8 = 2 rings), scaled
    sc, oy = 0.62, 0.46; GX, GY = (X + 0.03 * sc) / sc, (Y - oy) / sc
    def seg(x0, y0, x1, y1, w):
        vx, vy = x1 - x0, y1 - y0; q = np.clip(((GX - x0) * vx + (GY - y0) * vy) / (vx * vx + vy * vy), 0, 1)
        return np.hypot(GX - (x0 + q * vx), GY - (y0 + q * vy)) < w
    def ring(cx, cy, rr, w): return np.abs(np.hypot(GX - cx, GY - cy) - rr) < w
    g = seg(-0.36, -0.17, -0.20, 0.20, 0.036) | seg(-0.04, -0.17, -0.20, 0.20, 0.036) | ring(0.19, -0.075, 0.075, 0.033) | ring(0.19, 0.095, 0.095, 0.033)
    img[g] = (240, 244, 248)
    img = np.clip(img, 0, 255)
    return img.reshape(n, ss, n, ss, 3).mean((1, 3)).astype(np.uint8)
d = os.path.join(os.path.dirname(__file__), '..')
png(f'{d}/icon-192.png', icon(192, 0.92)); png(f'{d}/icon-512.png', icon(512, 0.92))
png(f'{d}/icon-maskable-512.png', icon(512, 0.66)); png(f'{d}/apple-touch-icon.png', icon(180, 0.92))
