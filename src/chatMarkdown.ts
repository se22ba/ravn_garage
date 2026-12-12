// Deliberately limited Markdown dialect. No HTML, URL rendering, images or execution.
export type Block=
 |{kind:'paragraph'|'quote';text:string}
 |{kind:'heading';level:number;text:string}
 |{kind:'code';language:string;text:string;closed:boolean}
 |{kind:'list';ordered:boolean;items:string[]}
 |{kind:'table';header:string[];rows:string[][]}
 |{kind:'rule'};
export type Inline={kind:'text'|'bold'|'italic'|'code';text:string};
const fence=/^\s{0,3}(\x60{3,}|~{3,})\s*([a-zA-Z0-9_+.#-]{0,32})\s*$/;
const heading=/^ {0,3}(#{1,6})\s+(.+)$/;
const list=/^\s{0,3}([-+*]|\d{1,9}[.)])\s+(.+)$/;
const rule=/^ {0,3}(?:-{3,}|\*{3,}|_{3,})\s*$/;
function cells(line:string){return line.trim().replace(/^\|/,'').replace(/\|$/,'').split('|').map(s=>s.trim())}
function tableAt(lines:string[],i:number){if(!lines[i]?.includes('|')||!lines[i+1]?.includes('|'))return false;const h=cells(lines[i]),d=cells(lines[i+1]);return h.length>=2&&h.length<=20&&h.length===d.length&&d.every(s=>/^:?-{3,}:?$/.test(s))}
export function parseMarkdown(source:string):Block[]{
 const lines=source.replace(/\r\n?/g,'\n').split('\n');const out:Block[]=[];let i=0;
 while(i<lines.length){
 const line=lines[i];if(!line.trim()){i++;continue}
 const f=line.match(fence);if(f){i++;const body:string[]=[];let closed=false;while(i<lines.length){const end=lines[i].trim();if(end.length>=f[1].length&&[...end].every(c=>c===f[1][0])){closed=true;i++;break}body.push(lines[i++])}out.push({kind:'code',language:f[2],text:body.join('\n'),closed});continue}
 const h=line.match(heading);if(h){out.push({kind:'heading',level:h[1].length,text:h[2]});i++;continue}
 if(rule.test(line)){out.push({kind:'rule'});i++;continue}
 if(tableAt(lines,i)){const header=cells(line);i+=2;const rows:string[][]=[];while(i<lines.length&&lines[i].includes('|')&&cells(lines[i]).length===header.length&&!lines[i].match(fence)){rows.push(cells(lines[i++]));}out.push({kind:'table',header,rows});continue}
 const l=line.match(list);if(l){const ordered=/^\d/.test(l[1]);const items:string[]=[];while(i<lines.length){const m=lines[i].match(list);if(!m||/^\d/.test(m[1])!==ordered||rule.test(lines[i]))break;items.push(m[2]);i++}out.push({kind:'list',ordered,items});continue}
 if(/^ {0,3}>/.test(line)){const body:string[]=[];while(i<lines.length&&/^ {0,3}>/.test(lines[i]))body.push(lines[i++].replace(/^ {0,3}> ?/,''));out.push({kind:'quote',text:body.join('\n')});continue}
 const body=[line];i++;while(i<lines.length&&lines[i].trim()&&!fence.test(lines[i])&&!heading.test(lines[i])&&!list.test(lines[i])&&!rule.test(lines[i])&&!/^ {0,3}>/.test(lines[i])&&!tableAt(lines,i))body.push(lines[i++]);out.push({kind:'paragraph',text:body.join('\n')});
 }return out
}
export function parseInline(text:string):Inline[]{
 const out:Inline[]=[];const pattern=/\x60([^\x60\n]+)\x60|\*\*([^*\n]+)\*\*|\*([^*\n]+)\*/g;let cursor=0;
 for(const match of text.matchAll(pattern)){const i=match.index??0;if(i>cursor)out.push({kind:'text',text:text.slice(cursor,i)});out.push({kind:match[1]!==undefined?'code':match[2]!==undefined?'bold':'italic',text:match[1]??match[2]??match[3]});cursor=i+match[0].length}
 if(cursor<text.length)out.push({kind:'text',text:text.slice(cursor)});return out
}
