import {useWorkshop} from './WorkshopContext';
import {useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import * as THREE from 'three';
import {OrbitControls} from 'three/addons/controls/OrbitControls.js';
import {ColladaLoader} from 'three/addons/loaders/ColladaLoader.js';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {OBJLoader} from 'three/addons/loaders/OBJLoader.js';
import {prepareCollada,checkGlb} from './previewSafety';
type Part={id:string;name:string;visible:boolean;material:string;triangles:number};
type Assembly={config:string;parts:string[];meshes:string[];assets:string[];warnings:string[]};
type Entry={path:string;bytes:number};
function dispose(root:THREE.Object3D){const geometries=new Set<THREE.BufferGeometry>();const materials=new Set<THREE.Material>();const textures=new Set<THREE.Texture>();root.traverse(o=>{if(o instanceof THREE.Mesh){geometries.add(o.geometry);for(const m of Array.isArray(o.material)?o.material:[o.material]){materials.add(m);for(const v of Object.values(m))if(v instanceof THREE.Texture)textures.add(v);}}});textures.forEach(t=>t.dispose());materials.forEach(m=>m.dispose());geometries.forEach(g=>g.dispose());}
export function StudioPanel({initialProject=''}:{initialProject?:string}){const workshop=useWorkshop();const [projects,setProjects]=useState<string[]>([]),[name,setName]=useState(''),[paths,setPaths]=useState<string[]>([]),[path,setPath]=useState(''),[parts,setParts]=useState<Part[]>([]),[busy,setBusy]=useState(false),[status,setStatus]=useState('Seleccioná un modelo del vehículo.'),[append,setAppend]=useState(false),[wire,setWire]=useState(false),[geometryOnly,setGeometryOnly]=useState(false),[phase,setPhase]=useState(''),[configs,setConfigs]=useState<string[]>([]),[config,setConfig]=useState(''),[assembly,setAssembly]=useState< {matched:string[];missing:string[];warnings:string[]} >();const assetUrls=useRef<string[]>([]);const host=useRef<HTMLDivElement>(null);const state=useRef<{scene:THREE.Scene;camera:THREE.PerspectiveCamera;controls:OrbitControls;model:THREE.Object3D|null}|null>(null);const generation=useRef(0);
useEffect(()=>{const el=host.current;if(!el)return;let renderer:THREE.WebGLRenderer;try{renderer=new THREE.WebGLRenderer({antialias:true})}catch(e){setStatus('WebGL no disponible: '+String(e));return;}const scene=new THREE.Scene();scene.background=new THREE.Color(0x171b22);const camera=new THREE.PerspectiveCamera(45,1,0.01,10000);camera.position.set(6,4,6);const controls=new OrbitControls(camera,renderer.domElement);controls.enableDamping=true;scene.add(new THREE.HemisphereLight(0xffffff,0x545b65,2.1));const light=new THREE.DirectionalLight(0xffffff,2.5);light.position.set(4,8,5);scene.add(light);const grid=new THREE.GridHelper(20,20,0x59616e,0x303640);scene.add(grid);el.appendChild(renderer.domElement);renderer.setPixelRatio(Math.min(window.devicePixelRatio,2));const resize=()=>{const w=Math.max(el.clientWidth,1),h=Math.max(el.clientHeight,1);renderer.setSize(w,h);camera.aspect=w/h;camera.updateProjectionMatrix()};const observer=new ResizeObserver(resize);observer.observe(el);resize();state.current={scene,camera,controls,model:null};renderer.setAnimationLoop(()=>{controls.update();renderer.render(scene,camera)});return()=>{generation.current++;assetUrls.current.forEach(u=>URL.revokeObjectURL(u));assetUrls.current=[];state.current=null;observer.disconnect();renderer.setAnimationLoop(null);controls.dispose();dispose(scene);grid.geometry.dispose();(grid.material as THREE.Material).dispose();renderer.dispose();renderer.forceContextLoss();renderer.domElement.remove()}},[]);
useEffect(()=>{if(initialProject){setName(initialProject);setProjects([initialProject]);void run(async()=>{setProjects(await invoke<string[]>('project_list'));await listAssets(initialProject)})}},[initialProject]);
useEffect(()=>{void run(async()=>setProjects(await invoke<string[]>('project_list')))},[]);
async function listAssets(n:string){const entries=await invoke<Entry[]>('project_files',{name:n});setPaths(entries.filter(f=>/\.(dae|obj|glb|fbx)$/i.test(f.path)).map(f=>f.path));const pc=entries.filter(f=>/\.pc$/i.test(f.path)).map(f=>f.path).sort();setConfigs(pc);setConfig(pc.length===1?pc[0]:'');setAssembly(undefined)}
async function run(fn:()=>Promise<void>){setBusy(true);try{await fn()}catch(e){setStatus(String(e))}finally{setBusy(false)}}
function frame(direction=new THREE.Vector3(1,.65,1)){const s=state.current;if(!s?.model)return;const box=new THREE.Box3().setFromObject(s.model);if(box.isEmpty())return;const center=box.getCenter(new THREE.Vector3());const radius=Math.max(box.getSize(new THREE.Vector3()).length()/2,.01);const vfov=THREE.MathUtils.degToRad(s.camera.fov);const hfov=2*Math.atan(Math.tan(vfov/2)*s.camera.aspect);const distance=radius/Math.sin(Math.min(vfov,hfov)/2)*1.25;s.camera.near=Math.max(radius/1000,.0001);s.camera.far=distance+radius*100;s.camera.updateProjectionMatrix();s.controls.target.copy(center);s.camera.position.copy(center).addScaledVector(direction.normalize(),distance);s.controls.update();}
async function load(convert=false){
 const epoch=++generation.current;let newUrls:string[]=[];let model:THREE.Object3D|undefined;let materialNote='';let committed=false;
 try{
 setPhase(convert?'Convirtiendo con Blender…':'Leyendo archivo 3D…');
 const raw=await invoke<number[]>(convert?'blender_convert':'preview_asset',{name,path});const bytes=Uint8Array.from(raw);
 const manager=new THREE.LoadingManager();const ext=convert?'glb':path.split('.').pop()?.toLowerCase();
 manager.setURLModifier(url=>{if(ext==='dae'?newUrls.includes(url):url.startsWith('blob:'))return url;throw new Error('Recurso externo bloqueado: '+url.slice(0,100))});
 if(ext==='dae'){
  setPhase('Preparando geometría y materiales locales…');
  const inventory=geometryOnly?[]:await invoke<Entry[]>('project_files',{name});
  const prepared=await prepareCollada(new TextDecoder().decode(bytes),path,inventory.map(f=>f.path),async p=>Uint8Array.from(await invoke<number[]>('preview_asset',{name,path:p})),geometryOnly);
  newUrls=prepared.urls;
  if(epoch!==generation.current)return;
  let decoded=0;manager.onProgress=()=>{decoded++;if(epoch===generation.current)setPhase('Cargando imágenes locales ('+decoded+')…')};
  model=new ColladaLoader(manager).parse(prepared.text,'').scene;
  materialNote=geometryOnly?' Vista de geometría sin texturas.':(' Imágenes locales preparadas: '+prepared.loaded+'; referencias omitidas: '+prepared.missing+'. Los mapas no compatibles usan materiales neutros.');
 }else if(ext==='obj'){model=new OBJLoader(manager).parse(new TextDecoder().decode(bytes));}
 else if(ext==='glb'){checkGlb(bytes);model=(await new GLTFLoader(manager).parseAsync(bytes.buffer,'')).scene;}
 else throw new Error('Formato no admitido');
 const st=state.current;if(!st||epoch!==generation.current)return;
 let count=0;model.traverse(o=>{if(o instanceof THREE.Mesh)count++});if(!count)throw new Error('No se encontraron mallas en el archivo');
 if(!append||!st.model){if(st.model){st.scene.remove(st.model);dispose(st.model)}assetUrls.current.forEach(u=>URL.revokeObjectURL(u));assetUrls.current=[];st.model=new THREE.Group();st.scene.add(st.model)}
 st.model.add(model);assetUrls.current.push(...newUrls);committed=true;setWire(false);st.model.traverse(o=>{if(o instanceof THREE.Mesh)for(const m of Array.isArray(o.material)?o.material:[o.material])if('wireframe' in m)m.wireframe=false});refreshParts();frame();setStatus('Modelo cargado: '+count+' mallas.'+materialNote+' La vista no reproduce exactamente los materiales de BeamNG.');
 }finally{if(!committed){if(model)dispose(model);newUrls.forEach(u=>URL.revokeObjectURL(u));}if(epoch===generation.current)setPhase('')}
}
async function assemble(){
 const epoch=++generation.current;const group=new THREE.Group();const matched=new Set<string>();const warnings:string[]=[];let committed=false;
 try{
 setPhase('Interpretando configuración y referencias JBeam…');
 const plan=await invoke<Assembly>('assembly_plan',{name,config});warnings.push(...plan.warnings);
 if(!plan.meshes.length)throw new Error('No se encontraron referencias explícitas de mallas en esta configuración.');
 const wanted=new Set(plan.meshes);let totalBytes=0;const entries=await invoke<Entry[]>('project_files',{name});const sizes=new Map(entries.map(e=>[e.path,e.bytes]));
 for(let i=0;i<plan.assets.length;i++){
 if(epoch!==generation.current)return;
 const asset=plan.assets[i];const size=sizes.get(asset)||0;if(totalBytes+size>128*1024*1024){warnings.push('Límite total de lectura DAE alcanzado.');break}totalBytes+=size;
 setPhase('Buscando mallas · '+(i+1)+' / '+plan.assets.length+' · '+matched.size+' referencias encontradas');
 let root:THREE.Object3D|undefined;
 try{
 const raw=await invoke<number[]>('preview_asset',{name,path:asset});
 const prepared=await prepareCollada(new TextDecoder().decode(Uint8Array.from(raw)),asset,[],async()=>{throw new Error('Texturas deshabilitadas')},true);
 const manager=new THREE.LoadingManager();manager.setURLModifier(()=>{throw new Error('Recurso externo bloqueado')});
 root=new ColladaLoader(manager).parse(prepared.text,'').scene;root.updateMatrixWorld(true);
 const candidates:THREE.Mesh[]=[];root.traverse(o=>{if(o instanceof THREE.Mesh)candidates.push(o)});
 for(const mesh of candidates){
 let ancestor:THREE.Object3D|null=mesh;let ref:string|undefined;
 while(ancestor&&ancestor!==root){if(wanted.has(ancestor.name)){ref=ancestor.name;break}ancestor=ancestor.parent}
 if(!ref)continue;
 // Preserve authored world transform, not simulated node deformation or prop animation.
 const copy=new THREE.Mesh(mesh.geometry.clone(),new THREE.MeshStandardMaterial({color:0x929ba5,roughness:.8,side:THREE.DoubleSide}));
 copy.name=ref;copy.matrixAutoUpdate=false;copy.matrix.copy(mesh.matrixWorld);group.add(copy);matched.add(ref);
 if(group.children.length>=4096)throw new Error('Límite de mallas del ensamblaje alcanzado');
 }
 }catch(e){warnings.push(asset+': '+String(e));}finally{if(root)dispose(root)}
 if(group.children.length>=4096)break;
 }
 const missing=plan.meshes.filter(m=>!matched.has(m));const st=state.current;if(!st||epoch!==generation.current)return;
 setAssembly({matched:[...matched].sort(),missing,warnings});
 if(!group.children.length)throw new Error('Ninguna referencia JBeam coincidió con nombres de mallas DAE locales.');
 if(st.model){st.scene.remove(st.model);dispose(st.model)}assetUrls.current.forEach(u=>URL.revokeObjectURL(u));assetUrls.current=[];
 st.model=group;st.scene.add(group);committed=true;setWire(false);refreshParts();frame();
 setStatus('Ensamblaje estático aproximado: '+matched.size+' / '+plan.meshes.length+' referencias encontradas. No reproduce deformaciones, ruedas generadas ni física de BeamNG.');
 }finally{if(!committed)dispose(group);if(epoch===generation.current)setPhase('')}
}
function refreshParts(){const found:Part[]=[];state.current?.model?.traverse(o=>{if(o instanceof THREE.Mesh){const mats=Array.isArray(o.material)?o.material:[o.material];found.push({id:o.uuid,name:o.name||'Componente '+(found.length+1),visible:o.visible,material:mats.map(m=>m.name||m.type).join(', '),triangles:Math.floor((o.geometry.index?.count||o.geometry.attributes.position?.count||0)/3)})}});setParts(found)}
function isolate(id?:string){state.current?.model?.traverse(o=>{if(o instanceof THREE.Mesh)o.visible=!id||o.uuid===id});refreshParts()}
function wireframe(){const next=!wire;state.current?.model?.traverse(o=>{if(o instanceof THREE.Mesh)for(const m of Array.isArray(o.material)?o.material:[o.material])if('wireframe' in m)m.wireframe=next});setWire(next)}
function toggle(id:string){const o=state.current?.model?.getObjectByProperty('uuid',id);if(!o)return;o.visible=!o.visible;setParts(p=>p.map(x=>x.id===id?{...x,visible:o.visible}:x));}
return <section><h2>Vista previa del vehículo</h2><p>Arrastrá para girar, rueda para zoom, botón derecho para desplazar. DAE, OBJ y GLB directos. Las imágenes PNG, JPEG y WebP del proyecto se intentan cargar automáticamente; si faltan o son incompatibles, la geometría permanece visible. Blender es opcional para conversiones. Usá únicamente modelos de confianza.</p><div className="actions"><button disabled={busy} onClick={()=>run(async()=>setProjects(await invoke<string[]>('project_list')))}>Actualizar vehículos</button><select disabled={busy} value={name} onChange={e=>{const n=e.target.value;generation.current++;assetUrls.current.forEach(u=>URL.revokeObjectURL(u));assetUrls.current=[];setName(n);if(n)workshop.select(n);setPath('');setPaths([]);setConfigs([]);setConfig('');setAssembly(undefined);setAppend(false);const s=state.current;if(s?.model){s.scene.remove(s.model);dispose(s.model);s.model=null;setParts([])}if(n)run(()=>listAssets(n))}}><option value="">{projects.length?'Elegí un vehículo':'No hay vehículos: importá uno en Garage'}</option>{projects.map(p=><option key={p}>{p}</option>)}</select><select disabled={busy} value={path} onChange={e=>setPath(e.target.value)}><option value="">{!name?'Elegí un vehículo primero':paths.length?'Elegí un modelo 3D':'No se encontraron modelos compatibles'}</option>{paths.map(p=><option key={p}>{p}</option>)}</select><button disabled={busy||!path||/\.fbx$/i.test(path)} onClick={()=>run(()=>load())}>Visualizar modelo</button><button disabled={busy} onClick={()=>run(async()=>setStatus(await invoke<string>('blender_status')))}>Comprobar Blender</button><button disabled={busy||!path} onClick={()=>run(()=>load(true))}>Convertir con Blender</button><label><input type="checkbox" checked={geometryOnly} disabled={busy} onChange={e=>setGeometryOnly(e.target.checked)}/> Solo geometría (sin texturas)</label><label><input type="checkbox" checked={append} disabled={busy} onChange={e=>setAppend(e.target.checked)}/>Agregar al ensamblaje</label></div>{/\.fbx$/i.test(path)&&<p>FBX requiere Blender. Si falta, instalalo desde Configuración.</p>}{!parts.length&&<p>Seleccioná y cargá un modelo para habilitar los controles de cámara.</p>}<h3>Ensamblaje según configuración</h3><p>Vista estática aproximada de las mallas locales seleccionadas explícitamente en un archivo PC. No simula nodos, deformaciones ni ruedas generadas.</p><select disabled={busy} value={config} onChange={e=>{setConfig(e.target.value);setAssembly(undefined)}}><option value="">{configs.length?'Elegí una configuración':'No hay configuraciones PC locales'}</option>{configs.map(p=><option key={p}>{p}</option>)}</select><button disabled={busy||!name||!config} onClick={()=>run(assemble)}>Visualizar configuración completa (aproximada)</button>{assembly&&<details><summary>{assembly.matched.length} referencias encontradas · {assembly.missing.length} pendientes · {assembly.warnings.length} avisos</summary><p>Encontradas: {assembly.matched.join(', ')||'Ninguna'}</p><p>No encontradas: {assembly.missing.join(', ')||'Ninguna'}</p>{assembly.warnings.map((w,i)=><p key={i}>{w}</p>)}</details>}<div className="actions">{[['Perspectiva',1,.65,1],['Frente',0,0,1],['Lateral',1,0,0],['Superior',0,1,.001],['Trasera',0,0,-1]].map(([label,x,y,z])=><button key={String(label)} disabled={!parts.length||busy} onClick={()=>frame(new THREE.Vector3(Number(x),Number(y),Number(z)))}>{label}</button>)}</div><div className="actions"><button disabled={!parts.length||busy} onClick={()=>isolate()}>Mostrar todas las piezas</button><button disabled={!parts.length||busy} onClick={wireframe}>{wire?'Materiales':'Malla alámbrica'}</button></div><div className="viewport" ref={host}/><details><summary>Componentes ({parts.length})</summary><div className="parts">{parts.map(p=><div key={p.id}><label><input type="checkbox" checked={p.visible} onChange={()=>toggle(p.id)}/>{p.name}</label><small> · {p.material} · {p.triangles} triángulos</small><button onClick={()=>isolate(p.id)}>Aislar</button></div>)}</div></details><p role="status" aria-live="polite">{busy?(phase||'Operación en curso…'):status}</p></section>}
