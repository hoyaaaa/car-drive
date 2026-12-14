// Usage: node tools/stop_test.js <index.html> - checks the displayed speed returns to 0 after stopping. Scenarios: GPS keeps reporting 0 / GPS lost after stop / speed null (position delta)
const fs = require('fs');
const html = fs.readFileSync(process.argv[2], 'utf8');
const code0 = html.match(/<script>([\s\S]*)<\/script>/)[1];
function run(mode) {
  const els = {}; const el = id => els[id] || (els[id] = { textContent: '', style: {}, checked: false, value: 0, disabled: false });
  let gcb = null, NOW = 0;
  global.document = { getElementById: el, addEventListener() {} }; global.window = { addEventListener() {} };
  Object.defineProperty(globalThis, 'navigator', { value: { geolocation: { watchPosition: cb => { gcb = cb } } }, configurable: true, writable: true }); global.performance = { now: () => NOW };
  global.requestAnimationFrame = () => {}; global.DeviceMotionEvent = undefined; global.localStorage = { getItem() { return null }, setItem() {} };
  (0, eval)(code0 + `;globalThis.T={M,onMotion,step,startGPS,get sm(){return smoothSpeed}};`);
  let seed = 1; const rnd = () => (seed = seed * 16807 % 2147483647) / 2147483647 - .5;
  const grav = [1.0, -2.0, 9.5], fwd = [0.6, 0.8, 0];
  // 0~8 s 0->15m/s (accel 1.9), 8~20 hold, 20~25 hard braking -3, 25~85 stopped
  const prof = mode === 'tunnel' ? (t => t < 8 ? [1.9 * t, 1.9] : [15.2, 0]) : t => t < 8 ? [1.9 * t, 1.9] : t < 20 ? [15.2, 0] : t < 25 ? [Math.max(0, 15.2 - 3 * (t - 20)), -3] : [0, 0];
  T.startGPS(); let lastFix = -1, lat = 0; const out = [];
  for (let i = 0; i < 60 * 85; i++) {
    const t = i / 60; NOW = t * 1000; const [v, a] = prof(t);
    const tilt = (t >= 20 && t < 26) ? 0.9 : 0; // when braking the phone tilts forward and gravity leaks into the forward axis (~3°) m/s²
    const na = v > 0.5 ? 1.0 : 0.06; // sensor noise: road vibration while driving / almost none when stopped
    T.onMotion({ accelerationIncludingGravity: { x: grav[0] + fwd[0] * (a + tilt) + rnd() * na, y: grav[1] + fwd[1] * (a + tilt) + rnd() * na, z: grav[2] + rnd() * na } });
    if (Math.floor(t) > lastFix && t >= 1) { lastFix = Math.floor(t);
      if (!((mode === 'gpsdrop' && t > 22.5) || (mode === 'tunnel' && t > 15 && t < 60))) { lat += v;
        const jit = mode === 'nulljit' ? rnd() * 16 : 0; // position jitter ±8m while stopped, reported accuracy 10m
        const c = (mode === 'null' || mode === 'nulljit') ? { speed: null, accuracy: mode === 'nulljit' ? 10 : 5, latitude: (lat + jit) / 111320, longitude: 0 } : mode === 'xxx' ? { speed: null, accuracy: 5, latitude: lat / 111320, longitude: 0 } : { speed: Math.max(0, prof(Math.max(0, t - .8))[0] + rnd() * .3), accuracy: 5, latitude: 0, longitude: 0 };
        gcb({ coords: c, timestamp: Math.round(t * 1000) }); } }
    T.step(1 / 60);
    if ([24, 26, 30, 40, 60, 85].some(s => Math.abs(t - s) < 1 / 120)) out.push(`${Math.round(t)}s:${(T.sm * 3.6).toFixed(1)}`);
  }
  console.log(mode.padEnd(8), 'ready=' + T.M.ready, out.join('  '), ' (km/h. stop begins at 25 s; tunnel = 15~60 s without GPS while continuing at 54km/h -> must hold)');
}
for (const m of ['gps0', 'gpsdrop', 'null', 'nulljit', 'tunnel']) run(m);
