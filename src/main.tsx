import React,{useEffect,useState,useRef} from 'react';import {createRoot} from 'react-dom/client';import {invoke} from '@tauri-apps/api/core';import logo from '../assets/branding/logo.png';import './style.css';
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
import {SetupPanel} from './SetupPanel';
import {StoragePanel} from './StoragePanel';
import {GameConfig} from './GamePanel';
import {GeneralChatPanel} from './GeneralChatPanel';
import {sections} from './sections';
import {WorkshopContext,type Profile} from './WorkshopContext';
import {primaryRoutes,advancedRoutes,routeLabels,symbols} from './navigation';
function App(){const [active,setActive]=useState(0);const [advanced,setAdvanced]=useState(false);const [profile,setProfile]=useState<Profile>();const [project,setProject]=useState('');const [projects,setProjects]=useState<string[]>([]);const [initialized,setInitialized]=useState(false);const [screenKey,setScreenKey]=useState(0);const [prefError,setPrefError]=useState('');const [studioProject,setStudioProject]=useState('');const [brief,setBrief]=useState<{name:string;brief:string}>();const dirty=useRef(false);const [navNotice,setNavNotice]=useState('');const [runtime,setRuntime]=useState({state:'checking',label:'Comprobando IA…',detail:''});
useEffect(()=>{let alive=true;let timer:ReturnType<typeof setTimeout>;async function poll(){try{const next=await invoke<{state:string;label:string;detail:string}>('app_status');if(alive)setRuntime(next)}catch(e){if(alive)setRuntime({state:'error',label:'Estado no disponible',detail:String(e)})}if(alive)timer=setTimeout(poll,1500)}void poll();return()=>{alive=false;clearTimeout(timer)}},[]);
async function refreshProjects(){const list=await invoke<string[]>('project_list');setProjects(list);return list}
useEffect(()=>{let live=true;void (async()=>{try{const list=await refreshProjects();const prefs=await invoke<{project:string;profile:Profile|null}|null>('workshop_load');const work=await invoke<{name:string;model:string;context:number}|null>('work_load');if(!live)return;const name=prefs?.project||work?.name||'';setProject(list.includes(name)?name:list[0]||'');setProfile(prefs?.profile||undefined)}catch(e){if(live)setPrefError(String(e))}finally{if(live)setInitialized(true)}})();return()=>{live=false}},[]);
useEffect(()=>{if(!initialized)return;void invoke('workshop_save',{prefs:{project,profile:profile||null}}).catch(e=>setPrefError(String(e)))},[initialized,project,profile]);
function selectProject(p:string){setProject(p);void refreshProjects().catch(e=>setPrefError(String(e)))}
function mayLeave(){if(runtime.state==='busy'||runtime.state==='download'){setNavNotice('Hay una operación en curso. Terminá la operación antes de cambiar de pantalla o vehículo.');return false}if(dirty.current&&!window.confirm('Hay cambios de formulario que podrían no estar guardados. ¿Salir de esta pantalla?'))return false;dirty.current=false;setNavNotice('');return true}
function selectFromHeader(p:string){if(p===project||!mayLeave())return;setProject(p);setBrief(undefined);setStudioProject('');setScreenKey(k=>k+1)}
function navigate(id:number){if(id===active||!mayLeave())return;setBrief(undefined);if(id!==2)setStudioProject('');if((advancedRoutes as readonly number[]).includes(id))setAdvanced(true);setActive(id)}
function engineer(name:string,brief:string){dirty.current=false;selectProject(name);setBrief(brief?{name,brief}:undefined);setActive(1)}
return <WorkshopContext.Provider value={{project,select:selectProject,profile,chooseProfile:setProfile,projects,refresh:async()=>{await refreshProjects()}}}><div className="shell"><aside><button className="brand" onClick={()=>navigate(0)} aria-label="Inicio RAVN GARAGE"><img src={logo} alt="RAVN GARAGE"/></button><nav aria-label="Módulos"><div className="nav-group primary-nav">{primaryRoutes.map(i=><button key={i} aria-current={active===i?'page':undefined} onClick={()=>navigate(i)}><span className="nav-symbol" aria-hidden="true">{symbols[i]}</span>{routeLabels[i]||sections[i].name}</button>)}</div><details className="advanced-nav" open={advanced} onToggle={e=>setAdvanced(e.currentTarget.open)}><summary>Herramientas avanzadas</summary><div className="nav-group">{advancedRoutes.map(i=><button key={i} aria-current={active===i?'page':undefined} onClick={()=>navigate(i)}><span className="nav-symbol" aria-hidden="true">{symbols[i]}</span>{routeLabels[i]||sections[i].name}</button>)}</div></details></nav><div className="sidebar-foot"><span className="local-dot"/> LOCAL WORKSPACE <small>0.1 · DEVELOPMENT</small></div></aside><main><header><span>RAVN / GARAGE <span className="muted"> / {routeLabels[active]||sections[active].name}</span></span><div className="header-context">{active!==12&&active!==0&&<label>Vehículo activo <select aria-label="Vehículo activo" disabled={!initialized||runtime.state==='busy'||runtime.state==='download'} value={project} onChange={e=>selectFromHeader(e.target.value)}><option value="">Sin vehículo</option>{projects.map(p=><option key={p}>{p}</option>)}</select></label>}<button className={"runtime-chip state-"+runtime.state} onClick={()=>navigate(7)} title={runtime.detail} aria-label={runtime.label+". "+runtime.detail}><span className="local-dot"/>{runtime.label}</button></div></header>{navNotice&&<p role="status">{navNotice}</p>}{prefError&&<p role="alert">Preferencias del taller: {prefError}</p>}<div className="page-title compact-title"><h1>{routeLabels[active]||sections[active].name}</h1></div>
{initialized&&<div key={screenKey} className="workshop-screen" onChangeCapture={e=>{const el=e.target;if(el instanceof HTMLTextAreaElement||el instanceof HTMLInputElement&&!['button','checkbox','radio','range'].includes(el.type))dirty.current=true}}>{active===0&&<><ProjectsPanel onEngineer={name=>engineer(name,'')} onView={name=>{if(!mayLeave())return;selectProject(name);setStudioProject(name);setAdvanced(true);setActive(2)}} onDiagnostics={name=>{if(!mayLeave())return;selectProject(name);navigate(4)}}/></>}
{active===1&&<><ConversationPanel initial={brief} profile={profile} onSetup={()=>navigate(7)} aiState={runtime.state}/><details><summary>Herramientas de edición avanzadas</summary><PlannerPanel/><AgentPanel/></details></>}
{active===2&&<StudioPanel initialProject={studioProject||project}/>}
{active===3&&<><EnginePanel/><AudioPanel/></>}
{active===4&&<DiagnosticsPanel/>}
{active===5&&<><AdaptivePanel onSetup={()=>navigate(7)} onProfile={p=>{setProfile(p);setBrief(undefined);setNavNotice('Perfil recomendado guardado. Disponible en el asistente IA.')}}/></>}
{active===6&&<><VersionsPanel/><AgentPanel history/></>}
{active===7&&<><SetupPanel/><GameConfig/><StoragePanel/></>}
{active===8&&<VehiclePanel/>}
{active===9&&<FormulaPanel onEngineer={engineer}/>}
{active===10&&<LiveryPanel onStudio={name=>{if(!mayLeave())return;selectProject(name);setStudioProject(name);setAdvanced(true);setActive(2)}}/>}
{active===11&&<TelemetryPanel onEngineer={engineer}/>}
{active===12&&<GeneralChatPanel profile={profile} aiState={runtime.state} onSetup={()=>navigate(7)}/>}
</div>}{!initialized&&<p>Recuperando tu taller…</p>}</main></div></WorkshopContext.Provider>}
createRoot(document.getElementById('root')!).render(<App/>);
