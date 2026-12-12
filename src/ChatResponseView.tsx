import {useState} from 'react';
import {parseInline,parseMarkdown} from './chatMarkdown';
export function CopyText({text,label='Copiar'}:{text:string;label?:string}){
 const [status,setStatus]=useState('');
 async function copy(){try{await navigator.clipboard.writeText(text);setStatus('Copiado')}catch{setStatus('No se pudo copiar; seleccioná el texto manualmente.')}}
 return <span className="chat-copy"><button type="button" onClick={()=>void copy()}>{label}</button>{status&&<small role="status">{status}</small>}</span>
}
function Inline({text}:{text:string}){return <>{parseInline(text).map((p,i)=>p.kind==='code'?<code key={i}>{p.text}</code>:p.kind==='bold'?<b key={i}>{p.text}</b>:p.kind==='italic'?<em key={i}>{p.text}</em>:<span key={i}>{p.text}</span>)}</>}
export function ChatMarkdown({text,streaming=false}:{text:string;streaming?:boolean}){
 // Render text through React children; never inject markup, fetch links or run code.
 return <div className="chat-markdown">{parseMarkdown(text).map((b,i)=>{
 switch(b.kind){
 case 'heading':return <div key={i} role="heading" aria-level={b.level} className={'chat-md-heading level-'+b.level}><Inline text={b.text}/></div>;
 case 'paragraph':return <p key={i}><Inline text={b.text}/></p>;
 case 'quote':return <blockquote key={i}><Inline text={b.text}/></blockquote>;
 case 'rule':return <hr key={i}/>;
 case 'list':{const items=b.items.map((t,j)=><li key={j}><Inline text={t}/></li>);return b.ordered?<ol key={i}>{items}</ol>:<ul key={i}>{items}</ul>}
 case 'table':return <div className="chat-table-wrap" key={i}><table><thead><tr>{b.header.map((t,j)=><th key={j}><Inline text={t}/></th>)}</tr></thead><tbody>{b.rows.map((row,j)=><tr key={j}>{row.map((t,k)=><td key={k}><Inline text={t}/></td>)}</tr>)}</tbody></table></div>;
 case 'code':return <div className="chat-code" key={i}><div className="chat-code-bar"><small>{b.language||'Código'}{!b.closed?' · bloque incompleto':''}</small>{(!streaming||b.closed)&&<CopyText text={b.text} label="Copiar código"/>}</div><pre><code>{b.text}</code></pre></div>;
 }})}</div>
}
