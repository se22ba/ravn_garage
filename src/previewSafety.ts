
// Only local fragment references are allowed in the geometry graph. Material images are
// handled separately and never passed through to a network or filesystem URL.
function colladaDocument(text:string){
 if(/<!DOCTYPE|<!ENTITY/i.test(text))throw new Error('XML con entidades no permitido');
 const doc=new DOMParser().parseFromString(text,'application/xml');
 if(doc.getElementsByTagName('parsererror').length||doc.documentElement.localName!=='COLLADA')throw new Error('COLLADA inválido');
 for(const el of Array.from(doc.getElementsByTagName('*'))){
  for(const a of Array.from(el.attributes)){
   const v=a.value.trim();
   if(a.localName==='url'||a.localName==='source'){
    if(!v.startsWith('#')||v.length<2||v.slice(1).includes('#'))throw new Error('Referencia geométrica externa no permitida');
   }else if(a.localName==='target'&&((v.includes('#')&&!v.startsWith('#'))||/^(?:[a-z][a-z0-9+.-]*:|\/|\\)/i.test(v)))throw new Error('Referencia externa no permitida');
  }
 }
 return doc;
}
export function checkCollada(text:string){const doc=colladaDocument(text);if(Array.from(doc.getElementsByTagName('*')).some(e=>e.localName==='image'||e.localName==='texture'))throw new Error('DAE con texturas: utilizar preparación segura de materiales');}
function elements(root:Document|Element,tag:string){return Array.from(root.getElementsByTagName('*')).filter(e=>e.localName===tag)}
// Resolve only conventional BeamNG project-root paths and relative image paths.
// No drive letters, UNC, URI schemes, escapes, query strings or ambiguous filenames.
export function resolveTexturePath(modelPath:string,reference:string,files:string[]):string|undefined{
 const ref=reference.trim().replace(/\\/g,'/');
 if(!ref||/[:%?#\u0000-\u001f]/.test(ref)||ref.startsWith('//'))return;
 const root=/^\/?vehicles\//i.test(ref);
 if(ref.startsWith('/')&&!root)return;
 const parts=root?[]:modelPath.split('/').slice(0,-1);
 for(const p of ref.replace(/^\//,'').split('/')){if(!p||p==='.')continue;if(p==='..'){if(!parts.length)return;parts.pop()}else parts.push(p)}
 const path=parts.join('/');
 if(!/\.(png|jpe?g|webp)$/i.test(path))return;
 const matches=files.filter(f=>f.toLowerCase()===path.toLowerCase());
 return matches.length===1?matches[0]:undefined;
}
function replaceTexture(texture:Element){
 const parent=texture.parentElement;if(!parent){texture.remove();return}
 // Preserve the shading property when a map is unavailable. Bump/extension
 // maps are optional and removed instead of creating unknown color properties.
 if(['diffuse','ambient','emission','specular','transparent','reflective'].includes(parent.localName)){
  const color=texture.ownerDocument.createElementNS(texture.namespaceURI,'color');
  color.textContent=parent.localName==='diffuse'?'0.58 0.62 0.66 1':parent.localName==='transparent'?'1 1 1 1':'0 0 0 1';
  texture.replaceWith(color);
 }else texture.remove();
}
export type PreparedCollada={text:string;loaded:number;missing:number;urls:string[]};
export async function prepareCollada(text:string,modelPath:string,files:string[],read:(path:string)=>Promise<Uint8Array>,geometryOnly=false):Promise<PreparedCollada>{
 const doc=colladaDocument(text);const images=elements(doc,'image');const valid=new Set<string>();const urls:string[]=[];let loaded=0,missing=0,budget=64*1024*1024;
 try{
  for(const image of images){
   const id=image.getAttribute('id')||'';const init=elements(image,'init_from')[0];
   const path=!geometryOnly&&init?resolveTexturePath(modelPath,init.textContent||'',files):undefined;
   if(!id||!path||loaded>=32||budget<=0){missing++;image.remove();continue}
   try{
    const data=await read(path);if(!data.length||data.length>budget)throw new Error('Presupuesto de texturas excedido');
    const mime=/\.png$/i.test(path)?'image/png':/\.webp$/i.test(path)?'image/webp':'image/jpeg';
    const url=URL.createObjectURL(new Blob([Uint8Array.from(data)],{type:mime}));urls.push(url);budget-=data.length;
    init!.textContent=url;valid.add(id);loaded++;
   }catch{missing++;image.remove();}
  }
  for(const texture of elements(doc,'texture')){
   const profile=(()=>{let e=texture.parentElement;while(e&&e.localName!=='profile_COMMON')e=e.parentElement;return e})();
   const sid=texture.getAttribute('texture')||'';
   const params=profile?elements(profile,'newparam'):[];
   const sampler=params.find(p=>p.getAttribute('sid')===sid);
   const source=sampler?elements(sampler,'source')[0]?.textContent?.trim():undefined;
   const surface=params.find(p=>p.getAttribute('sid')===source);
   const image=surface?elements(surface,'init_from')[0]?.textContent?.trim():sid;
   if(!image||!valid.has(image)){replaceTexture(texture);missing++;}
  }
  // Any remaining image element contains a blob created above. The loader's
  // URL modifier also enforces this exact allowlist at the point of use.
  return {text:new XMLSerializer().serializeToString(doc),loaded,missing,urls};
 }catch(e){urls.forEach(u=>URL.revokeObjectURL(u));throw e;}
}
export function checkGlb(bytes:Uint8Array){if(bytes.length<20)throw new Error('GLB incompleto');const d=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);if(d.getUint32(0,true)!==0x46546c67||d.getUint32(4,true)!==2||d.getUint32(8,true)!==bytes.length||d.getUint32(16,true)!==0x4e4f534a)throw new Error('Cabecera GLB inválida');const n=d.getUint32(12,true);if(n>bytes.length-20)throw new Error('JSON GLB inválido');const j=JSON.parse(new TextDecoder().decode(bytes.subarray(20,20+n)));for(const group of [j.buffers,j.images])if(Array.isArray(group))for(const item of group)if(item.uri!==undefined)throw new Error('GLB con referencias externas no permitido');}
