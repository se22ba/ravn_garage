import React,{useState} from 'react';import {createRoot} from 'react-dom/client';import {invoke} from '@tauri-apps/api/core';import logo from '../assets/branding/logo.png';import './style.css';
import {VersionsPanel} from './VersionsPanel';
import {DiagnosticsPanel} from './DiagnosticsPanel';
import {TelemetryPanel} from './TelemetryPanel';
import {LiveryPanel} from './LiveryPanel';
import {StudioPanel} from './StudioPanel';
import {FormulaPanel} from './FormulaPanel';
import {VehiclePanel} from './VehiclePanel';
import {EnginePanel} from './EnginePanel';
import {AudioPanel} from './AudioPanel';
import {ConversationPanel} from './ConversationPanel';
import {PlannerPanel} from './PlannerPanel';
import {AgentPanel} from './AgentPanel';
import {ProjectsPanel} from './ProjectsPanel';
import {AiPanel} from './AiPanel';
import {RuntimePanel} from './RuntimePanel';
import {sections} from './sections';
function App(){const [active,setActive]=useState(0);const [studioProject,setStudioProject]=useState('');const [brief,setBrief]=useState<{name:string;brief:string}>();const [status,setStatus]=useState('Sin comprobar');const [busy,setBusy]=useState(false);async function check(){setBusy(true);try{setStatus(await invoke<string>('workspace_status'));}catch(e){setStatus('No disponible: '+String(e));}finally{setBusy(false);}}return <div className="shell"><aside><img src={logo} alt="RAVN GARAGE"/><nav>{sections.map((s,i)=><button key={s.name} aria-current={active===i?'page':undefined} onClick={()=>setActive(i)}>{s.name}</button>)}</nav><small>LOCAL · 0.1 DEV</small></aside><main><header><span>RAVN / GARAGE</span><span>Motor local</span></header><h1>{sections[active].name}</h1><p>{sections[active].description}</p>{[0,5,7].includes(active)&&<section><h2>{active===0?'Tu taller':'En desarrollo'}</h2>{active===0||active===5?<><p>Comprobación del espacio local. No es un benchmark de IA.</p><button disabled={busy} onClick={check}>{busy?'Comprobando…':'Comprobar entorno'}</button><pre role="status">{status}</pre></>:<p>Este módulo todavía no está implementado.</p>}</section>}{active===0&&<ProjectsPanel/>}{active===2&&<StudioPanel initialProject={studioProject}/>}{active===3&&<><EnginePanel/><AudioPanel/></>}{active===4&&<DiagnosticsPanel/>}{[1,5,7].includes(active)&&<RuntimePanel/>}{[1,5].includes(active)&&<AiPanel bench={active===5}/>}{active===1&&<><ConversationPanel initial={brief}/><details><summary>Herramientas avanzadas de edición</summary><PlannerPanel/><AgentPanel/></details></>}{active===11&&<TelemetryPanel onEngineer={(name,brief)=>{setBrief({name,brief});setActive(1)}}/>}{active===10&&<LiveryPanel onStudio={name=>{setStudioProject(name);setActive(2)}}/>}{active===9&&<FormulaPanel onEngineer={(name,brief)=>{setBrief({name,brief});setActive(1)}}/>}{active===8&&<VehiclePanel/>}{active===6&&<><VersionsPanel/><AgentPanel history/></>}</main></div>}
createRoot(document.getElementById('root')!).render(<App/>);