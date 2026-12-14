// 사용: node tools/stop_test.js <index.html> — 주행 후 정차 때 표시 속도가 0으로 돌아오는지. 시나리오: GPS=계속 0 보고 / 정차 후 GPS 끊김 / 속도 null(위치차이)
const fs = require('fs');
const html = fs.readFileSync(process.argv[2], 'utf8');
const code0 = html.match(/<script>([\s\S]*)<\/script>/)[1];
function run(mode) {
  const els = {}; const el = id => els[id] || (els[id] = { textContent: '', style: {}, checked: false, value: 0, disabled: false });
  let gcb = null, NOW = 0;
  global.document = { getElementById: el, addEventListener() {} }; global.window = { addEventListener() {} };
  global.navigator = { geolocation: { watchPosition: cb => { gcb = cb } } }; global.performance = { now: () => NOW };
  global.requestAnimationFrame = () => {}; global.DeviceMotionEvent = undefined; global.localStorage = { getItem() { return null }, setItem() {} };
  (0, eval)(code0 + `;globalThis.T={M,onMotion,step,startGPS,get sm(){return smoothSpeed}};`);
  let seed = 1; const rnd = () => (seed = seed * 16807 % 2147483647) / 2147483647 - .5;
  const grav = [1.0, -2.0, 9.5], fwd = [0.6, 0.8, 0];
  // 0~8초 0→15m/s(가속 1.9), 8~20 유지, 20~25 급제동 -3, 25~85 정차
  const prof = mode === 'tunnel' ? (t => t < 8 ? [1.9 * t, 1.9] : [15.2, 0]) : t => t < 8 ? [1.9 * t, 1.9] : t < 20 ? [15.2, 0] : t < 25 ? [Math.max(0, 15.2 - 3 * (t - 20)), -3] : [0, 0];
  T.startGPS(); let lastFix = -1, lat = 0; const out = [];
  for (let i = 0; i < 60 * 85; i++) {
    const t = i / 60; NOW = t * 1000; const [v, a] = prof(t);
    const tilt = (t >= 20 && t < 26) ? 0.9 : 0; // 제동 때 폰이 앞으로 기울어 중력이 전방축에 섞임(약 3°) m/s²
    const na = v > 0.5 ? 1.0 : 0.06; // 센서 잡음: 주행 중 노면 진동 / 정차 중 거의 없음
    T.onMotion({ accelerationIncludingGravity: { x: grav[0] + fwd[0] * (a + tilt) + rnd() * na, y: grav[1] + fwd[1] * (a + tilt) + rnd() * na, z: grav[2] + rnd() * na } });
    if (Math.floor(t) > lastFix && t >= 1) { lastFix = Math.floor(t);
      if (!((mode === 'gpsdrop' && t > 22.5) || (mode === 'tunnel' && t > 15 && t < 60))) { lat += v;
        const jit = mode === 'nulljit' ? rnd() * 16 : 0; // 정차 중 위치 흔들림 ±8m, 정확도 10m 보고
        const c = (mode === 'null' || mode === 'nulljit') ? { speed: null, accuracy: mode === 'nulljit' ? 10 : 5, latitude: (lat + jit) / 111320, longitude: 0 } : mode === 'xxx' ? { speed: null, accuracy: 5, latitude: lat / 111320, longitude: 0 } : { speed: Math.max(0, prof(Math.max(0, t - .8))[0] + rnd() * .3), accuracy: 5, latitude: 0, longitude: 0 };
        gcb({ coords: c, timestamp: Math.round(t * 1000) }); } }
    T.step(1 / 60);
    if ([24, 26, 30, 40, 60, 85].some(s => Math.abs(t - s) < 1 / 120)) out.push(`${Math.round(t)}s:${(T.sm * 3.6).toFixed(1)}`);
  }
  console.log(mode.padEnd(8), 'ready=' + T.M.ready, out.join('  '), ' (km/h. 정차는 25초부터, tunnel 은 15~60초 GPS 없이 54km/h 계속 주행 → 유지돼야 함)');
}
for (const m of ['gps0', 'gpsdrop', 'null', 'nulljit', 'tunnel']) run(m);
