// Usage: node tools/gear_test.js <index.html> - verifies the shift-gap limit (SHIFT_GAP) and Bluetooth latency compensation (BT_LAT) with the real step() (synthetic speed)
const fs=require('fs');
const els={};const el=id=>els[id]||(els[id]={textContent:'',style:{},checked:false,value:0,disabled:false});
let NOW=0;
global.document={getElementById:el,addEventListener(){}};global.window={addEventListener(){}};
Object.defineProperty(globalThis,'navigator',{value:{geolocation:{watchPosition(){}}},configurable:true,writable:true});global.performance={now:()=>NOW};
global.requestAnimationFrame=()=>{};global.DeviceMotionEvent=undefined;global.localStorage={getItem(k){return k==='shift'?process.env.SHIFT||null:k==='engine'?process.env.ENGINE||null:null},setItem(){}};
const src=fs.readFileSync(process.argv[2],'utf8').match(/<script>([\s\S]*)<\/script>/)[1];
function load(code){
  (0,eval)(code+`;globalThis.T={step,set speed(v){target=v;smoothSpeed=v},get gear(){return gear},get rpm(){return rpm},set bt(v){btComp=v},
    boot(){eng='on';ctx={currentTime:0};shiftG={gain:{value:1,cancelScheduledValues(){},setValueAtTime(){},linearRampToValueAtTime(){}}};pop=()=>{};updateAudio=(r,t)=>{T.played=r}},get BT_LAT(){return BT_LAT}};`);
  T.boot();
}
let seed=7;const rnd=()=>(seed=seed*16807%2147483647)/2147483647-.5;
// 1) Shift hunting: number of shifts over 20 s at fixed 20~150km/h with speed noise ±4km/h (poor GPS assumed). Worst speed range
function shifts(code){
  let worst=0,at=0;
  for(let v=20;v<=150;v+=2){ load(code); let n=0,g=T.gear;
    for(let i=0;i<60*20;i++){ NOW=i/60*1000; T.speed=Math.max(0,v+rnd()*8)/3.6; T.step(1/60); if(T.gear!==g){n++;g=T.gear} }
    if(n>worst){worst=n;at=v} }
  return [worst,at];
}
const [withGap,vg]=shifts(src), [noGap,vn]=shifts(src.replace(/const SHIFT_GAP = [\d.]+;/,'const SHIFT_GAP = 0;'));
console.log(`Shift count (fixed speed 20 s, speed noise ±4km/h, worst speed): with gap limit ${withGap} (${vg}km/h) / without ${noGap} (${vn}km/h)`);
// 2) Bluetooth compensation: during acceleration, check playback rpm leads rpm by rpmDot*BT_LAT and stays within range
function lead(on){
  load(src); T.bt=on; let maxLead=-1e9, minLead=1e9, over=0;
  for(let i=0;i<60*30;i++){ NOW=i/60*1000; T.speed=Math.min(40,i/60*3)/3.6; T.step(1/60);
    if(i>60*3){const d=T.played-T.rpm; maxLead=Math.max(maxLead,d); minLead=Math.min(minLead,d); if(T.played>9000||T.played<0)over++} }
  return {maxLead:maxLead.toFixed(0),minLead:minLead.toFixed(0),over};
}
const a=lead(false), b=lead(true);
console.log('Bluetooth compensation off: playback rpm - current rpm range',a.minLead,'~',a.maxLead,'| on:',b.minLead,'~',b.maxLead,'| out of range',b.over);
const ok = withGap<noGap && +a.maxLead===0 && +a.minLead===0 && +b.maxLead>0 && b.over===0 && withGap<=Math.ceil(20/1.5);
console.log(ok?'PASS':'FAIL'); process.exit(ok?0:1);
