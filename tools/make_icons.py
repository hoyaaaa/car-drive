"""PWA 아이콘 생성 (numpy만 사용): python3 tools/make_icons.py — 타코미터 모양. 결과는 프로젝트 루트의 PNG 4개."""
import numpy as np, zlib, struct, os
def png(path, a):
    h, w, _ = a.shape; raw = b''.join(b'\x00' + a[y].tobytes() for y in range(h))
    ck = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + ck(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ck(b'IDAT', zlib.compress(raw, 9)) + ck(b'IEND', b''))
def icon(n, safe):
    ss = 3; N = n * ss; y, x = np.mgrid[0:N, 0:N].astype(float); c = (N - 1) / 2; R = N * safe / 2
    dx, dy = x - c, y - (c + R * 0.06); r = np.hypot(dx, dy); ang = np.degrees(np.arctan2(dy, dx)) % 360
    # 배경: 중앙이 살짝 밝은 방사형
    bg = 17 + 14 * np.clip(1 - np.hypot(x - c, y - c) / (N * 0.7), 0, 1)
    img = np.stack([bg, bg, bg + 3], -1)
    t = ((ang - 135) % 360) / 270; inarc = t <= 1
    ring = (r > R * 0.74) & (r < R * 0.9) & inarc
    img[ring & (t <= 0.78)] = (235, 235, 235); img[ring & (t > 0.78)] = (238, 68, 68)
    # 눈금 9개: 링 안쪽으로 짧은 막대
    for i in range(9):
        a = np.radians(135 + 270 * i / 8); u = dx * np.cos(a) + dy * np.sin(a); v = np.abs(-dx * np.sin(a) + dy * np.cos(a))
        m = (u > R * 0.58) & (u < R * 0.70) & (v < N * 0.008 * (1.6 if i % 2 == 0 else 1))
        img[m] = (238, 68, 68) if i >= 7 else (150, 150, 150)
    # 바늘(꼬리 포함) + 허브
    th = np.radians(135 + 0.66 * 270); u = dx * np.cos(th) + dy * np.sin(th); v = np.abs(-dx * np.sin(th) + dy * np.cos(th))
    img[(v < N * 0.014 * np.clip(1 - u / (R * 0.95), 0.25, 1)) & (u > -R * 0.16) & (u < R * 0.86)] = (238, 68, 68)
    img[r < N * 0.055] = (235, 235, 235); img[r < N * 0.022] = (30, 30, 30)
    return img.reshape(n, ss, n, ss, 3).mean((1, 3)).astype(np.uint8)
d = os.path.join(os.path.dirname(__file__), '..')
png(f'{d}/icon-192.png', icon(192, 0.92)); png(f'{d}/icon-512.png', icon(512, 0.92))
png(f'{d}/icon-maskable-512.png', icon(512, 0.66)); png(f'{d}/apple-touch-icon.png', icon(180, 0.92))
