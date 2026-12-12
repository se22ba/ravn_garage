use crate::{projects,runtime,blender::BlenderLock};
use serde::{Serialize,Deserialize};
use std::{fs,path::{Path,PathBuf},io::Write,sync::Mutex};
use tauri::Manager;
#[derive(Default)]pub struct StorageLock(Mutex<()>);
#[derive(Clone,Default,Serialize,Deserialize)]pub struct Work{pub name:String,pub model:String,pub context:u32,pub draft:String}
pub(crate) fn folder(name:&str)->Result<PathBuf,String>{let root=runtime::root()?;fs::create_dir_all(&root).map_err(|e|e.to_string())?;if !projects::plain(&root)?.is_dir(){return Err("Workspace inválido".into())}let p=root.join(name);fs::create_dir_all(&p).map_err(|e|e.to_string())?;if !projects::plain(&p)?.is_dir(){return Err("Carpeta inválida".into())}Ok(p)}
pub(crate) fn stamp()->Result<String,String>{Ok(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos().to_string())}
pub(crate) fn record<T:Serialize>(dir:&Path,value:&T)->Result<PathBuf,String>{let id=stamp()?;let stage=dir.join(format!(".pending-{id}"));let dest=dir.join(format!("{id}.json"));let data=serde_json::to_vec(value).map_err(|e|e.to_string())?;let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&stage).map_err(|e|e.to_string())?;let result=f.write_all(&data).and_then(|_|f.sync_all());drop(f);if let Err(e)=result{let _=fs::remove_file(&stage);return Err(e.to_string())}if let Err(e)=fs::rename(&stage,&dest){let _=fs::remove_file(&stage);return Err(e.to_string())}Ok(dest)}
pub(crate) fn records(dir:&Path)->Result<Vec<PathBuf>,String>{let mut rows=vec![];for e in fs::read_dir(dir).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;let n=e.file_name().to_string_lossy().into_owned();if let Some(id)=n.strip_suffix(".json").and_then(|s|s.parse::<u128>().ok()){rows.push((id,e.path()))}}rows.sort_by_key(|x|std::cmp::Reverse(x.0));Ok(rows.into_iter().map(|(_,p)|p).collect())}
pub(crate) fn read<T:serde::de::DeserializeOwned>(p:&Path,max:u64)->Result<T,String>{let m=projects::plain(p)?;if !m.is_file()||m.len()>max{return Err("Registro inválido".into())}serde_json::from_slice(&fs::read(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())}
#[tauri::command]pub fn work_save(lock:tauri::State<'_,StorageLock>,work:Work)->Result<(),String>{let _g=lock.0.lock().map_err(|_|"Almacenamiento bloqueado")?;if !work.name.is_empty(){projects::id(&work.name)?;}crate::ai::profile(&work.model,work.context)?;if work.draft.len()>24000{return Err("Borrador demasiado largo".into())}record(&folder("workspace-state")?,&work)?;Ok(())}
#[tauri::command]pub fn work_load(lock:tauri::State<'_,StorageLock>)->Result<Option<Work>,String>{let _g=lock.0.lock().map_err(|_|"Almacenamiento bloqueado")?;let paths=records(&folder("workspace-state")?)?;recover_preferences(&paths,256000,|w:&Work|{(w.name.is_empty()||projects::id(&w.name).is_ok())&&crate::ai::profile(&w.model,w.context).is_ok()&&w.draft.len()<=24000})}
#[derive(Serialize)]pub struct Usage{category:String,bytes:u64}
fn size(p:&Path,depth:u32)->Result<u64,String>{if depth>64{return Err("Demasiados niveles".into())}let m=projects::plain(p)?;if m.is_file(){return Ok(m.len())}if !m.is_dir(){return Err("Archivo especial".into())}let mut n=0u64;for e in fs::read_dir(p).map_err(|e|e.to_string())?{n=n.checked_add(size(&e.map_err(|e|e.to_string())?.path(),depth+1)?).ok_or("Tamaño inválido")?}Ok(n)}
#[tauri::command]pub async fn storage_usage()->Result<Vec<Usage>,String>{tauri::async_runtime::spawn_blocking(||{let root=runtime::root()?;let mut out=vec![];for category in ["projects","models","runtime","versions","snapshots","memory","conversations","general-chat","workspace-state","workshop-prefs","pending-batches","formula","telemetry","exports","benchmarks","adaptive-bench","game-config","publications","conversion"]{let p=root.join(category);let bytes=if p.exists(){size(&p,0)?}else{0};out.push(Usage{category:category.into(),bytes})}Ok(out)}).await.map_err(|e|e.to_string())?}
fn cache_name(n:&str)->bool{n.strip_prefix("job-").is_some_and(|s|!s.is_empty()&&s.len()<40&&s.bytes().all(|b|b.is_ascii_digit()))}
#[tauri::command]pub async fn storage_cache(app:tauri::AppHandle,clean:bool)->Result<u64,String>{tauri::async_runtime::spawn_blocking(move||{let b=app.state::<BlenderLock>();let _g=b.0.try_lock().map_err(|_|"Hay una conversión activa")?;let p=folder("conversion")?;let mut total=0u64;let mut candidates=vec![];for e in fs::read_dir(p).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;if !cache_name(&e.file_name().to_string_lossy()){continue}let path=e.path();if !projects::plain(&path)?.is_dir(){continue}let n=size(&path,0)?;total=total.checked_add(n).ok_or("Tamaño inválido")?;candidates.push(path)}if clean{for path in candidates{fs::remove_dir_all(path).map_err(|e|e.to_string())?}}Ok(total)}).await.map_err(|e|e.to_string())?}
#[cfg(test)]mod tests{use super::*;#[test]fn cache_allowlist(){assert!(cache_name("job-123"));assert!(!cache_name("projects"));assert!(!cache_name("job-../123"));assert!(!cache_name(".pending-1"));}}

#[cfg(test)]mod persistence_tests{use super::*;#[test]fn committed_records_ignore_partial_files(){let p=std::env::temp_dir().join(format!("ravn-record-{}",stamp().unwrap()));fs::create_dir(&p).unwrap();let w=Work{name:"f1".into(),model:"qwen3.5:4b".into(),context:8192,draft:"Conservar el motor".into()};let f=record(&p,&w).unwrap();fs::write(p.join(".pending-999999999999999999999999999999"),"incomplete").unwrap();let paths=records(&p).unwrap();assert_eq!(paths,vec![f]);let recovered:Work=read(&paths[0],256000).unwrap();assert_eq!(recovered.draft,w.draft);assert_eq!(recovered.name,w.name);fs::remove_dir_all(p).unwrap();}}

#[derive(Clone,Serialize,Deserialize)]pub struct Profile{model:String,context:u32}
#[derive(Clone,Serialize,Deserialize)]pub struct WorkshopPrefs{project:String,profile:Option<Profile>}
#[tauri::command]pub fn workshop_save(lock:tauri::State<'_,StorageLock>,prefs:WorkshopPrefs)->Result<(),String>{
 let _g=lock.0.lock().map_err(|_|"Almacenamiento bloqueado")?;if !prefs.project.is_empty(){projects::id(&prefs.project)?;}if let Some(p)=&prefs.profile{crate::ai::profile(&p.model,p.context)?;}record(&folder("workshop-prefs")?,&prefs)?;Ok(())
}
#[tauri::command]pub fn workshop_load(lock:tauri::State<'_,StorageLock>)->Result<Option<WorkshopPrefs>,String>{
 let _g=lock.0.lock().map_err(|_|"Almacenamiento bloqueado")?;let paths=records(&folder("workshop-prefs")?)?;recover_preferences(&paths,16384,|w:&WorkshopPrefs|{(w.project.is_empty()||projects::id(&w.project).is_ok())&&w.profile.as_ref().is_none_or(|p|crate::ai::profile(&p.model,p.context).is_ok())})
}

// Only for preferences and drafts. Never use for transaction records or
// proposal tombstones, since falling back could resurrect an applied change.
fn recover_preferences<T:serde::de::DeserializeOwned>(paths:&[PathBuf],max:u64,valid:impl Fn(&T)->bool)->Result<Option<T>,String>{
 if paths.is_empty(){return Ok(None)}
 for p in paths.iter().take(100){if let Ok(value)=read::<T>(p,max){if valid(&value){return Ok(Some(value))}}}
 Err("No se encontró un registro válido entre los últimos 100. Se conservaron los archivos para revisión.".into())
}
#[derive(Serialize)]pub struct RecoveryFinding{path:String,detail:String}
fn numeric_suffix(s:&str,prefix:&str)->bool{s.strip_prefix(prefix).is_some_and(|n|!n.is_empty()&&n.len()<40&&n.bytes().all(|b|b.is_ascii_digit()))}
fn staged_name(category:&str,n:&str)->bool{match category{
 "projects"=>[".batch-",".restore-",".staging-"].iter().any(|p|numeric_suffix(n,p))||n.strip_prefix(".import-").is_some_and(|x|projects::id(x).is_ok()),
 "exports"|"workspace-state"|"workshop-prefs"|"versions"|"pending-batches"=>numeric_suffix(n,".pending-"),
 "runtime"=>[".install-",".download-",".download-blender-"].iter().any(|p|numeric_suffix(n,p)),
 _=>false}}
fn scan_staged(root:&Path,dir:&Path,category:&str,out:&mut Vec<RecoveryFinding>,nested:bool)->Result<(),String>{
 if !dir.exists(){return Ok(())}if !projects::plain(dir)?.is_dir(){return Err("Carpeta de recuperación inválida".into())}
 for item in fs::read_dir(dir).map_err(|e|e.to_string())?{let e=item.map_err(|e|e.to_string())?;let n=e.file_name().to_string_lossy().into_owned();let p=e.path();
 if staged_name(category,&n){let rel=p.strip_prefix(root).map_err(|e|e.to_string())?.to_string_lossy().into_owned();let detail=if projects::plain(&p).is_ok(){"Área temporal detectada. No se restauró ni eliminó; puede corresponder a una operación interrumpida o activa."}else{"Ruta temporal no admitida; no se siguió ningún enlace."};out.push(RecoveryFinding{path:rel,detail:detail.into()});}
 else if nested&&projects::id(&n).is_ok()&&projects::plain(&p).is_ok_and(|m|m.is_dir()){scan_staged(root,&p,category,out,false)?}
 if out.len()>=200{return Ok(())}
 }Ok(())
}
#[tauri::command]pub async fn storage_recovery(app:tauri::AppHandle)->Result<Vec<RecoveryFinding>,String>{tauri::async_runtime::spawn_blocking(move||{
 let lock=app.state::<StorageLock>();let _s=lock.0.try_lock().map_err(|_|"Almacenamiento ocupado")?;
 let project=app.state::<projects::ProjectLock>();let _p=project.0.try_lock().map_err(|_|"Proyecto ocupado; terminá la operación antes de revisar")?;
 let root=runtime::root()?;let mut out=vec![];
 for category in ["projects","exports","runtime","workspace-state","workshop-prefs","versions","pending-batches"]{scan_staged(&root,&root.join(category),category,&mut out,matches!(category,"versions"|"pending-batches"))?;if out.len()>=200{break}}
 for (category,max) in [("workspace-state",256000),("workshop-prefs",16384)]{
 let dir=root.join(category);if !dir.exists(){continue}let paths=records(&dir)?;if let Some(p)=paths.first(){
 let valid=if category=="workspace-state"{read::<Work>(p,max).is_ok_and(|w|(w.name.is_empty()||projects::id(&w.name).is_ok())&&crate::ai::profile(&w.model,w.context).is_ok()&&w.draft.len()<=24000)}else{read::<WorkshopPrefs>(p,max).is_ok_and(|w|(w.project.is_empty()||projects::id(&w.project).is_ok())&&w.profile.as_ref().is_none_or(|p|crate::ai::profile(&p.model,p.context).is_ok()))};
 if !valid{out.push(RecoveryFinding{path:p.strip_prefix(&root).map_err(|e|e.to_string())?.to_string_lossy().into_owned(),detail:"Último registro inválido. La carga intenta recuperar una versión anterior válida; no se sobrescribió el registro.".into()})}
 }}
 out.sort_by(|a,b|a.path.cmp(&b.path));Ok(out)
 }).await.map_err(|e|e.to_string())?}
#[cfg(test)]mod recovery_tests{use super::*;#[test]fn older_preference_recovered(){let p=std::env::temp_dir().join(format!("ravn-recover-{}",stamp().unwrap()));fs::create_dir(&p).unwrap();fs::write(p.join("1.json"),r#"{"name":"car","model":"qwen3.5:4b","context":4096,"draft":"safe"}"#).unwrap();fs::write(p.join("2.json"),"{").unwrap();let rows=records(&p).unwrap();let w:Work=recover_preferences(&rows,256000,|_:&Work|true).unwrap().unwrap();assert_eq!(w.draft,"safe");assert!(p.join("2.json").exists());fs::remove_dir_all(p).unwrap();}#[test]fn temporary_names(){assert!(staged_name("projects",".import-car"));assert!(staged_name("runtime",".download-blender-123"));assert!(!staged_name("projects","car"));assert!(!staged_name("exports",".pending-x"));}}
