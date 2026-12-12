import React,{useEffect,useState} from 'react';import {createRoot} from 'react-dom/client';import {invoke} from '@tauri-apps/api/core';import logo from '../assets/branding/logo.png';import './style.css';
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
import {AdaptivePanel} from './AdaptivePanel';
import {AiPanel} from './AiPanel';
import {SetupPanel} from './SetupPanel';
import {RuntimePanel} from './RuntimePanel';
import {StoragePanel} from './StoragePanel';
import {GameConfig} from './GamePanel';
import {Dashboard} from './Dashboard';
import {sections} from './sections';
import {groups,symbols} from './navigation';
function App(){const [active,setActive]=useState(0);const [profile,setProfile]=useState<{model:string;context:number}>();const [studioProject,setStudioProject]=useState('');const [brief,setBrief]=useState<{name:string;brief:string}>();const [runtime,setRuntime]=useState('Sin comprobar');const [statusBusy,setStatusBusy]=useState(false);
async function refreshRuntime(){setStatusBusy(true);try{setRuntime(await invoke<string>('runtime_status_ui'))}catch(e){setRuntime('No disponible: '+String(e))}finally{setStatusBusy(false)}}
useEffect(()=>{void refreshRuntime()},[active]);
function navigate(id:number){setBrief(undefined);if(id!==2)setStudioProject('');setActive(id)}
function engineer(name:string,brief:string){setBrief({name,brief});setActive(1)}
return <div className="shell"><aside><button className="brand" onClick={()=>navigate(0)} aria-label="Inicio RAVN GARAGE"><img src={logo} alt="RAVN GARAGE"/></button><nav aria-label="Módulos">{groups.map(g=><div className="nav-group" key={g.label}><h2>{g.label}</h2>{g.routes.map(i=><button key={i} aria-current={active===i?'page':undefined} onClick={()=>navigate(i)}><span className="nav-symbol" aria-hidden="true">{symbols[i]}</span>{sections[i].name}</button>)}</div>)}</nav><div className="sidebar-foot"><span className="local-dot"/> LOCAL WORKSPACE <small>0.1 · DEVELOPMENT</small></div></aside><main><header><span>RAVN / GARAGE <span className="muted"> / {sections[active].name}</span></span><button className="runtime-chip" disabled={statusBusy} onClick={refreshRuntime} title="Actualizar estado del proceso propio"><span className={'local-dot '+(runtime==='Proceso propio activo'?'is-active':'')}/>{statusBusy?'Comprobando…':runtime}</button></header><div className="page-title"><span className="eyebrow">GARAGE / {String(active+1).padStart(2,'0')}</span><h1>{sections[active].name}</h1><p>{sections[active].description}</p></div>
{active===0&&<><Dashboard navigate={navigate}/><ProjectsPanel/></>}
{active===1&&<><ConversationPanel initial={brief} profile={profile}/><details><summary>Motor local y herramientas avanzadas</summary><RuntimePanel/><AiPanel bench={false}/><PlannerPanel/><AgentPanel/></details></>}
{active===2&&<StudioPanel initialProject={studioProject}/>}
{active===3&&<><EnginePanel/><AudioPanel/></>}
{active===4&&<DiagnosticsPanel/>}
{active===5&&<><AdaptivePanel onProfile={p=>{setProfile(p);setBrief(undefined);setActive(1)}}/><details><summary>Motor local y benchmark básico</summary><RuntimePanel/><AiPanel bench/></details></>}
{active===6&&<><VersionsPanel/><AgentPanel history/></>}
{active===7&&<><GameConfig/><SetupPanel/><RuntimePanel/><StoragePanel/></>}
{active===8&&<VehiclePanel/>}
{active===9&&<FormulaPanel onEngineer={engineer}/>}
{active===10&&<LiveryPanel onStudio={name=>{setStudioProject(name);setActive(2)}}/>}
{active===11&&<TelemetryPanel onEngineer={engineer}/>}
</main></div>}
createRoot(document.getElementById('root')!).render(<App/>);
