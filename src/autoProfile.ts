export type LocalProfile={model:string;context:number};
export type HardwareInfo={vram_mib:number|null;recommended_model:string;context:number};
type Request={installed:string[];hardware?:HardwareInfo;benchmark?:LocalProfile;manual:LocalProfile;automatic:boolean;technical:boolean;vision:boolean;text:string;attachments:{name:string;content:string}[];output:number;workshop:boolean};
const allowed=['qwen3.5:4b','qwen3.5:9b','qwen2.5-coder:7b'];
const contexts=[2048,4096,8192,16384,32768];
export function selectProfile(r:Request):LocalProfile{
 if(!r.automatic)return r.manual;
 const installed=r.installed.filter(m=>allowed.includes(m));
 const vram=r.hardware?.vram_mib||0;
 const large=vram>=11000;
 const general=large?['qwen3.5:9b','qwen3.5:4b']:['qwen3.5:4b','qwen3.5:9b'];
 const measured=r.benchmark&&installed.includes(r.benchmark.model)&&(!r.vision||r.benchmark.model.startsWith('qwen3.5:'))?r.benchmark:undefined;
 const candidates=r.vision?general:r.technical?[...(measured?[measured.model]:[]),'qwen2.5-coder:7b',...general]:[...general,...(measured?[measured.model]:[]),'qwen2.5-coder:7b'];
 const model=candidates.find(m=>installed.includes(m))||'';
 const bytes=new TextEncoder().encode(JSON.stringify({text:r.text,attachments:r.attachments})).length;
 const reserve=r.workshop?1700:Math.max(r.output,1024)+476;
 const minimum=Math.max(r.vision?8192:4096,r.technical?8192:4096,Math.ceil((bytes+1600)/2)+reserve+(r.vision?4096:0));
 const base=measured?.model===model?measured.context:(r.hardware?.context||4096);
 const context=contexts.find(n=>n>=Math.max(minimum,base))||32768;
 return {model,context};
}
