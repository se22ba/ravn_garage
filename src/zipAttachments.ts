import {invoke} from '@tauri-apps/api/core';
export type ChatAttachment={name:string;content:string;token?:string};
export async function resolveZipAttachments(files:ChatAttachment[],query:string):Promise<ChatAttachment[]>{
 const resolved:ChatAttachment[]=[];
 for(const f of files){resolved.push(f.token?await invoke<ChatAttachment>('chat_zip_evidence',{token:f.token,query}):f)}
 if(resolved.reduce((n,f)=>n+new TextEncoder().encode(f.content).length,0)>48000)throw new Error('Los extractos superan 48 KB. Quitá algún adjunto o dividí la consulta.');
 return resolved;
}
