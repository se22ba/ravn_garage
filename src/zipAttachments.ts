import {invoke} from '@tauri-apps/api/core';
export type ChatAttachment={name:string;content:string;token?:string};
export async function resolveZipAttachments(files:ChatAttachment[],query:string):Promise<ChatAttachment[]>{
 const resolved:ChatAttachment[]=[];
 for(const f of files){resolved.push(f.token?await invoke<ChatAttachment>('chat_zip_evidence',{token:f.token,query}):f)}
 if(resolved.reduce((n,f)=>n+new TextEncoder().encode(f.content).length,0)>48000)throw new Error('Los extractos superan 48 KB. Quitá algún adjunto o dividí la consulta.');
 return resolved;
}

/* Session-only links. Never serialize native paths or grant access after restart. */
const links=new Map<string,ChatAttachment[]>();
export function linkedZips(scope:string):ChatAttachment[]{return (links.get(scope)||[]).map(a=>({...a}));}
export function rememberZips(scope:string,files:ChatAttachment[]):void{
 if(!scope)return;const archives=files.filter(a=>!!a.token).map(a=>({...a}));
 if(archives.length)links.set(scope,archives);else links.delete(scope);
}
export function keepZips(files:ChatAttachment[]):ChatAttachment[]{return files.filter(a=>!!a.token);}
export function mergeLinked(files:ChatAttachment[],archives:ChatAttachment[]):ChatAttachment[]{
 const old=new Set(archives.map(a=>a.name));
 const merged=[...archives,...files.filter(a=>!a.token&&!old.has(a.name))];
 if(merged.length>3)throw new Error('Máximo 3 adjuntos: quitá un ZIP vinculado o un archivo del mensaje.');
 return merged;
}
