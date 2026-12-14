// Usage: node tools/sensor_hand_test.js <index.html> - after calibrating by driving, measures false speed readings when the phone is picked up, shaken and tilted while fully stopped
const fs=require('fs');
const els={};const el=id=>els[id]||(els[id]={textContent:'',style:{},checked:false,value:0,disabled:false});
let gcb=null,NOW=0;
global.document={getElementById:el,addEventListener(){}};global.window={addEventListener(){}};
Object.defineProperty(globalThis,'navigator',{value:{geolocation:{watchPosition:cb=>{gcb=cb}}},configurable:true,writable:true});global.performance={now:()=>NOW};
global.requestAnimationFrame=()=>{};global.DeviceMotionEvent=undefined;global.localStorage={getItem(){return null},setItem(){}};
const code=fs.readFileSync(process.argv[2],'utf8').match(/<script>([\s\S]*)<\/script>/)[1];
(0,eval)(code+`;globalThis.T={M,onMotion,step,startGPS,get sm(){return smoothSpeed},get thr(){return 0}};`);
let seed=7;const rnd=()=>(seed=seed*16807%2147483647)/2147483647-.5;
const G=9.8, fwd=[0.6,0.8,0];
// Speed profile: 3 s stopped -> accel -> cruise -> decel to stop (~t=45) -> stopped afterwards
const seg=[[3,13,2.2],[13,20,0],[20,34.7,-1.5]];
const prof=t=>{let v=0,a=0;for(const [s,e,ac] of seg){if(t<s)break;const d=Math.min(t,e)-s;v+=ac*d;if(t<e)a=ac}return [Math.max(0,v),t>=34.7?0:a]};
function rot(v,ax,ang){const c=Math.cos(ang),s=Math.sin(ang),k=ax;const d=k[0]*v[0]+k[1]*v[1]+k[2]*v[2];const cr=[k[1]*v[2]-k[2]*v[1],k[2]*v[0]-k[0]*v[2],k[0]*v[1]-k[1]*v[0]];return v.map((x,i)=>x*c+cr[i]*s+k[i]*d*(1-c))}
T.startGPS();
let lastFix=-1,maxStill=0,sumStill=0,nStill=0,maxKmh=0;
for(let i=0;i<60*140;i++){
  const t=i/60; NOW=t*1000;
  let [v,a]=prof(t);
  let g=[1.0,-2.0,9.5], lin=[fwd[0]*a,fwd[1]*a,0];
  if(t>45){ // After stopping: every 3 s, for 0.8 s the phone is picked up, tilted and shaken (hand tremor ±3m/s², 2~4Hz, tilt up to ~30°)
    const ph=(t-45)%3.5; if(ph<0.9){const w=Math.sin(Math.PI*ph/0.9);const ax=[0.3,0.9,0.3];const n=Math.hypot(...ax);
      g=rot(g,ax.map(x=>x/n),0.5*w);
      lin=[lin[0]+3*w*Math.sin(2*Math.PI*3*t)+rnd(),lin[1]+2.5*w*Math.cos(2*Math.PI*2.3*t),lin[2]+2*w*Math.sin(2*Math.PI*4*t)];}
  }
  T.onMotion({accelerationIncludingGravity:{x:g[0]+lin[0]+rnd()*.5,y:g[1]+lin[1]+rnd()*.5,z:g[2]+lin[2]+rnd()*.5}});
  if(Math.floor(t)>lastFix&&t>=1){lastFix=Math.floor(t);const vd=prof(Math.max(0,t-0.8))[0]+rnd()*.2; gcb({coords:{speed:Math.max(0,vd),accuracy:5,latitude:0,longitude:0},timestamp:Math.round(t*1000)});}
  T.step(1/60);
  if(t>50){const k=T.sm*3.6;maxKmh=Math.max(maxKmh,k);sumStill+=k;nStill++;}
}
console.log('ready',T.M.ready,'| hand shake while stopped: max false speed ',maxKmh.toFixed(1),'km/h, mean',(sumStill/nStill).toFixed(1),'km/h');
