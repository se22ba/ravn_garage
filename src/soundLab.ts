export const clamp=(v:number,min:number,max:number)=>Math.max(min,Math.min(max,v));
export function nextRpm(rpm:number,throttle:number,idle:number,limit:number,dt:number){
 const target=idle+clamp(throttle,0,1)*(limit-idle);const rate=target>rpm?3200:2200;
 return clamp(rpm+clamp(target-rpm,-rate*clamp(dt,0,.1),rate*clamp(dt,0,.1)),idle,limit);
}
export function sampleMix(rpm:number,low:number,high:number){const x=clamp((rpm-low)/Math.max(1,high-low),0,1);return [Math.cos(x*Math.PI/2),Math.sin(x*Math.PI/2)] as const}
export function playbackRatio(rpm:number,reference:number){return clamp(rpm/Math.max(1,reference),.25,4)}
