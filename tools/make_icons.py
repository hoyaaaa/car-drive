"""Generate PWA icons (numpy only): python3 tools/make_icons.py - tachometer + V8 lettering. Output: 4 PNGs in the project root."""
import numpy as np, zlib, struct, os
def png(path, a):
    h, w, _ = a.shape; raw = b''.join(b'\x00' + a[y].tobytes() for y in range(h))
    ck = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + ck(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ck(b'IDAT', zlib.compress(raw, 9)) + ck(b'IEND', b''))
def icon(n, safe):
    ss = 3; N = n * ss; y, x = np.mgrid[0:N, 0:N].astype(float); c = (N - 1) / 2; R = N * safe / 2
    dx, dy = x - c, y - (c + R * 0.06); r = np.hypot(dx, dy); ang = np.degrees(np.arctan2(dy, dx)) % 360
    # background: radial, slightly brighter in the center
    bg = 17 + 14 * np.clip(1 - np.hypot(x - c, y - c) / (N * 0.7), 0, 1)
    img = np.stack([bg, bg, bg + 3], -1)
    t = ((ang - 135) % 360) / 270; inarc = t <= 1
    ring = (r > R * 0.74) & (r < R * 0.9) & inarc
    img[ring & (t <= 0.78)] = (235, 235, 235); img[ring & (t > 0.78)] = (238, 68, 68)
    # 9 ticks: short bars inside the ring
    for i in range(9):
        a = np.radians(135 + 270 * i / 8); u = dx * np.cos(a) + dy * np.sin(a); v = np.abs(-dx * np.sin(a) + dy * np.cos(a))
        m = (u > R * 0.58) & (u < R * 0.70) & (v < N * 0.008 * (1.6 if i % 2 == 0 else 1))
        img[m] = (238, 68, 68) if i >= 7 else (150, 150, 150)
    # Centered "V8" lettering (geometric shapes: V = 2 slanted bars, 8 = 2 rings). Coordinates in R units
    X, Y = dx / R + 0.03, (dy - R * 0.0) / R
    def seg(x0, y0, x1, y1, w):
        vx, vy = x1 - x0, y1 - y0; t = np.clip(((X - x0) * vx + (Y - y0) * vy) / (vx * vx + vy * vy), 0, 1)
        return np.hypot(X - (x0 + t * vx), Y - (y0 + t * vy)) < w
    def ring(cx, cy, rr, w): return np.abs(np.hypot(X - cx, Y - cy) - rr) < w
    g = seg(-0.36, -0.17, -0.20, 0.20, 0.034) | seg(-0.04, -0.17, -0.20, 0.20, 0.034) | ring(0.19, -0.075, 0.075, 0.031) | ring(0.19, 0.095, 0.095, 0.031)
    img[g] = (245, 245, 245)
    return img.reshape(n, ss, n, ss, 3).mean((1, 3)).astype(np.uint8)
d = os.path.join(os.path.dirname(__file__), '..')
png(f'{d}/icon-192.png', icon(192, 0.92)); png(f'{d}/icon-512.png', icon(512, 0.92))
png(f'{d}/icon-maskable-512.png', icon(512, 0.66)); png(f'{d}/apple-touch-icon.png', icon(180, 0.92))
