export type VideoPicture={name:string;jpeg:string;width:number;height:number};
export function sampleTimes(duration:number):number[]{
 if(!Number.isFinite(duration)||duration<=0||duration>120)throw new Error('Elegí un video de hasta 120 segundos.');
 return [0.1,0.35,0.65,0.9].map(f=>duration*f);
}
function eventOnce(video:HTMLVideoElement,event:string,action:()=>void):Promise<void>{
 return new Promise((resolve,reject)=>{
 let timer:ReturnType<typeof setTimeout>;
 const cleanup=()=>{clearTimeout(timer);video.removeEventListener(event,done);video.removeEventListener('error',fail)};
 const done=()=>{cleanup();resolve()};
 const fail=()=>{cleanup();reject(new Error('No se pudo decodificar el video. Probá MP4 H.264 o WebM compatible con Windows.'))};
 video.addEventListener(event,done,{once:true});video.addEventListener('error',fail,{once:true});
 timer=setTimeout(fail,15000);try{action()}catch{fail()}
 });
}
export async function videoContactSheet(file:File):Promise<VideoPicture>{
 if(!/\.(mp4|webm|mov)$/i.test(file.name)||file.size<=0||file.size>100*1024*1024)throw new Error('Video MP4, WebM o MOV de hasta 100 MiB.');
 const video=document.createElement('video');video.muted=true;video.preload='auto';video.playsInline=true;
 const url=URL.createObjectURL(file);
 try{
 await eventOnce(video,'loadeddata',()=>{video.src=url});
 const times=sampleTimes(video.duration);
 if(!video.videoWidth||!video.videoHeight||video.videoWidth>4096||video.videoHeight>4096)throw new Error('Resolución de video no admitida (máximo 4096 por lado).');
 const canvas=document.createElement('canvas');canvas.width=1280;canvas.height=800;
 const ctx=canvas.getContext('2d');if(!ctx)throw new Error('Canvas no disponible');
 ctx.fillStyle='#111111';ctx.fillRect(0,0,1280,800);
 for(let i=0;i<times.length;i++){
 const time=times[i];if(Math.abs(video.currentTime-time)>.00001)await eventOnce(video,'seeked',()=>{video.currentTime=time});
 if(video.readyState<2)throw new Error('Fotograma no disponible.');
 const x=(i%2)*640,y=Math.floor(i/2)*400;
 const scale=Math.min(640/video.videoWidth,360/video.videoHeight);
 const w=video.videoWidth*scale,h=video.videoHeight*scale;
 ctx.drawImage(video,x+(640-w)/2,y+(360-h)/2,w,h);
 ctx.fillStyle='#ffffff';ctx.font='20px sans-serif';ctx.fillText('Fotograma '+(i+1)+' · '+video.currentTime.toFixed(2)+' s',x+12,y+385);
 }
 const jpeg=canvas.toDataURL('image/jpeg',.78).split(',')[1];
 if(!jpeg||jpeg.length>900000)throw new Error('Vista previa demasiado grande; probá un clip más corto.');
 const base=file.name.replace(/[^a-zA-Z0-9._-]/g,'_').slice(0,100);
 return {name:'video-'+base+'-fotogramas.jpg',jpeg,width:1280,height:800};
 }finally{video.pause();video.removeAttribute('src');video.load();URL.revokeObjectURL(url)}
}
export function videoPrompt(prompt:string,picture:VideoPicture|undefined):string{
 return picture?.name.startsWith('video-')&&picture.name.endsWith('-fotogramas.jpg')?prompt+'\n[Adjunto: mosaico de cuatro fotogramas muestreados de un video, en orden de lectura y con tiempos visibles. No se incluye audio ni movimiento continuo. Describí únicamente lo observable, citá los tiempos y distinguí hipótesis de hechos.]':prompt;
}
