import {useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {ChatAttachment} from './zipAttachments';
type Picture={name:string;jpeg:string;width:number;height:number};
export function ZipAssets({token,disabled,onAsset}:{token:string;disabled:boolean;onAsset:(a:{attachment?:ChatAttachment|null;picture?:Picture|null})=>void}){
 const [paths,setPaths]=useState<string[]>([]),[selected,setSelected]=useState(''),[query,setQuery]=useState(''),[status,setStatus]=useState(''),[busy,setBusy]=useState(false);
 async function load(){setBusy(true);try{const r=await invoke<{paths:string[];omitted:number}>('chat_zip_assets',{token});setPaths(r.paths);setStatus(r.omitted?'Listado limitado; '+r.omitted+' recursos omitidos.':'Elegí un recurso interno.')}catch(e){setStatus(String(e))}finally{setBusy(false)}}
 async function attach(){setBusy(true);try{onAsset(await invoke<{attachment?:ChatAttachment|null;picture?:Picture|null}>('chat_zip_asset',{token,entry:selected}));setStatus('Recurso preparado.')}catch(e){setStatus(String(e))}finally{setBusy(false)}}
 return <div><button disabled={disabled||busy} onClick={()=>void load()}>Explorar DAE e imágenes del ZIP</button>{paths.length>0&&<><input aria-label="Filtrar recursos" placeholder="Buscar recurso" value={query} disabled={disabled||busy} onChange={e=>{setQuery(e.target.value);setSelected('')}}/><select aria-label="Recurso interno" disabled={disabled||busy} value={selected} onChange={e=>setSelected(e.target.value)}><option value="">Elegir archivo</option>{paths.filter(p=>p.toLowerCase().includes(query.toLowerCase())).map(p=><option key={p}>{p}</option>)}</select><button disabled={disabled||busy||!selected} onClick={()=>void attach()}>Adjuntar recurso</button></>}<small role="status">{status}</small></div>
}
