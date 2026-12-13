export type ProposalTask={path:string;instruction:string};
export type Requirement={description:string;files:string[]};
export function groupTasks(requirements:Requirement[]):ProposalTask[]{const grouped=new Map<string,string[]>();for(const r of requirements)for(const path of r.files){const key=path;grouped.set(key,[...(grouped.get(key)||[]),r.description])}return Array.from(grouped,([path,parts])=>({path,instruction:parts.join('\n')}))}
export function canPrepare(tasks:ProposalTask[],questions:number,unresolved:number,reviewed=false):boolean{return tasks.length>0&&tasks.length<=8&&tasks.every(t=>t.path.trim()&&t.instruction.trim())&&new Set(tasks.map(t=>t.path.toLowerCase())).size===tasks.length&&((questions===0&&unresolved===0)||reviewed)}
