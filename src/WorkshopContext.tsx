import {createContext,useContext,useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
export type Profile={model:string;context:number};
type Workshop={project:string;select:(p:string)=>void;profile:Profile|undefined;chooseProfile:(p:Profile)=>void;projects:string[];refresh:()=>Promise<void>};
export const WorkshopContext=createContext<Workshop>({project:'',select:()=>{},profile:undefined,chooseProfile:()=>{},projects:[],refresh:async()=>{}});
export function useWorkshop(){return useContext(WorkshopContext)}
// Initialize a screen from the active vehicle, but preserve that screen's own state as the user works.
export function useVehicleSelection(initial=''):[string,(n:string)=>void]{const w=useWorkshop();const [name,setName]=useState(initial||w.project);return [name,n=>{setName(n);if(n)w.select(n)}]}
export function useWorkshopProjects(){const [projects,setProjects]=useState<string[]>([]);const [error,setError]=useState('');async function refresh(){try{setProjects(await invoke<string[]>('project_list'));setError('')}catch(e){setError(String(e))}}useEffect(()=>{void refresh()},[]);return {projects,refresh,error}}
