// 사용: node tools/sensor_track_test.js <index.html> — 실제 step()/GPS 콜백/가속도계 경로로 속도 추종 오차 측정 (합성 데이터)
const fs=require('fs');
const els={};const el=id=>els[id]||(els[id]={textContent:'',style:{},checked:false,value:0,disabled:false});
let gcb=null,NOW=0;
global.document={getElementById:el,addEventListener(){}};global.window={addEventListener(){}};
global.navigator={geolocation:{watchPosition:cb=>{gcb=cb}}};global.performance={now:()=>NOW};
global.requestAnimationFrame=()=>{};global.DeviceMotionEvent=undefined;global.localStorage={getItem(){return null},setItem(){}};
const html=fs.readFileSync(process.argv[2],'utf8');
let code=html.match(/<script>([\s\S]*)<\/script>/)[1];
(0,eval)(code+`;globalThis.T={M,onMotion,step,startGPS,get sm(){return smoothSpeed}};`);
let seed=1;const rnd=()=>(seed=seed*16807%2147483647)/2147483647-.5;
const grav=[1.0,-2.0,9.5], fwd=[0.6,0.8,0];
// 진짜 속도 프로파일: 0→25m/s(가속 2), 유지, 감속, 재가속
const prof0=t=>{let v=0,a=0;const seg=[[0,10,2.2],[10,20,0],[20,30,-1.5],[30,40,0],[40,50,1.5],[50,60,0]];let vv=0;for(const [s,e,ac] of seg){const d=Math.min(Math.max(t-s,0),e-s);vv+=ac*d;if(t<e){a=ac;break}}return [Math.max(0,vv),a]};
const prof=t=>t<3?[0,0]:prof0(t-3);
T.startGPS();
const LAT=0.8; // GPS 지연(초)
let lastFixT=-1, ep=1;
const err=[],errLate=[],errBad=[];
for(let i=0;i<60*70;i++){
  const t=i/60; NOW=t*1000;
  const [v,a]=prof(t);
  T.onMotion({accelerationIncludingGravity:{x:grav[0]+fwd[0]*a+rnd()*.8,y:grav[1]+fwd[1]*a+rnd()*.8,z:grav[2]+rnd()*.8}});
  if(Math.floor(t)>lastFixT && t>=1){ lastFixT=Math.floor(t); const bad=process.env.BADGPS&&t>=20&&t<40; // BADGPS=1: 20~40초는 정확도 30m, 속도 오차 ±3m/s (터널 입구·고가 아래 등)
    const vd=prof(Math.max(0,t-LAT))[0]+rnd()*(bad?6:.4);
    gcb({coords:{speed:Math.max(0,vd),accuracy:bad?30:5,latitude:0,longitude:0},timestamp:Math.round(t*1000)}); }
  T.step(1/60);
  if(i%120===0&&process.env.DBG)console.log(t.toFixed(0),'true v',v.toFixed(1),'a',a,'| sm',T.sm.toFixed(1),'aS',T.M.aS.toFixed(2));
  if(t>5){err.push(T.sm-v)}
  if(t>5&&t<=12){errLate.push(T.sm-v)}
  if(t>=22&&t<42){errBad.push(T.sm-v)}
}
const rms=a=>Math.sqrt(a.reduce((s,x)=>s+x*x,0)/a.length), mx=a=>Math.max(...a.map(Math.abs));
console.log('ready',T.M.ready,'| 속도 오차 RMS',rms(err).toFixed(2),'m/s  최대',mx(err).toFixed(2),'m/s (=',(rms(err)*3.6).toFixed(1),'km/h RMS)');
console.log('GPS 불량 구간(20~40초) 오차 RMS',rms(errBad).toFixed(2),'m/s  최대',mx(errBad).toFixed(2),'m/s');
