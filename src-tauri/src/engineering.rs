use crate::{projects::{self,ProjectLock},validation};
use serde::Serialize;
use serde_json::Value;
use std::{fs,path::Path,collections::{HashMap,HashSet},io::{Read,Write}};
use tauri::Manager;
#[derive(Serialize)]pub struct Issue{path:String,level:String,detail:String}
#[derive(Serialize)]pub struct Report{files:usize,jbeam_parts:usize,issues:Vec<Issue>}
fn issue(out:&mut Vec<Issue>,path:&str,level:&str,detail:impl Into<String>){out.push(Issue{path:path.into(),level:level.into(),detail:detail.into()})}
fn scope(p:&str)->String{let mut it=p.split('/');match(it.next(),it.next()){(Some("vehicles"),Some(v))=>format!("vehicles/{v}"),_=>String::new()}}
fn key(scope:&str,name:&str)->String{format!("{scope}\0{name}")}
fn inspect(root:&Path)->Result<Report,String>{
 let mut entries=vec![];projects::walk(root,root,&mut entries,0)?;let mut issues=vec![];let mut parts:HashMap<String,String>=HashMap::new();let mut configs=vec![];let mut count=0;let mut budget=64*1024*1024u64;let mut names=HashSet::new();let mut vehicle=false;
 for e in &entries{
 if projects::safe_relative(&e.path).is_err()||!names.insert(e.path.to_lowercase()){issue(&mut issues,&e.path,"ERROR","Ruta inválida o duplicada");continue}
 let ext=e.path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();if e.path.starts_with("vehicles/")&&ext=="jbeam"{vehicle=true}
 if ext=="lua"{issue(&mut issues,&e.path,"WARNING","Lua no validado ni ejecutado");continue}
 if !matches!(ext.as_str(),"jbeam"|"json"|"pc"){continue}
 if e.bytes>2*1024*1024||e.bytes>budget{issue(&mut issues,&e.path,"ERROR","Archivo omitido por límite de análisis; no se puede completar la validación");continue}budget-=e.bytes;
 let text=match fs::read_to_string(projects::resolve(root,&e.path)?){Ok(t)=>t,Err(err)=>{issue(&mut issues,&e.path,"ERROR",err.to_string());continue}};
 let parsed=if ext=="jbeam"{validation::parse_jbeam(&text)}else{serde_json::from_str::<Value>(&text).map_err(|e|e.to_string())};
 let v=match parsed{Ok(v)=>v,Err(err)=>{issue(&mut issues,&e.path,"ERROR",err);continue}};
 if ext=="jbeam"{let Some(obj)=v.as_object()else{continue};for (part,body) in obj{if !body.is_object(){issue(&mut issues,&e.path,"WARNING",format!("Parte {part}: valor no es objeto"));continue}count+=1;let k=key(&scope(&e.path),part);if let Some(previous)=parts.insert(k,e.path.clone()){issue(&mut issues,&e.path,"WARNING",format!("Parte repetida {part}; también definida en {previous}"))}
 if let Some(rows)=body.get("nodes").and_then(Value::as_array){let mut ids=HashSet::new();let header=rows.first().and_then(Value::as_array).and_then(|r|r.first()).and_then(Value::as_str);if header==Some("id"){for row in rows.iter().skip(1).filter_map(Value::as_array){if let Some(id)=row.first().and_then(Value::as_str){if !ids.insert(id){issue(&mut issues,&e.path,"WARNING",format!("{part}: nodo duplicado {id}"))}}}}}
 }}else if ext=="pc"{if let Some(p)=v.get("parts"){if let Some(obj)=p.as_object(){for (slot,val) in obj{if let Some(part)=val.as_str(){if !part.is_empty(){configs.push((e.path.clone(),slot.clone(),part.to_owned()))}}else{issue(&mut issues,&e.path,"WARNING",format!("Slot {slot}: valor no textual"))}}}else{issue(&mut issues,&e.path,"WARNING","El campo parts no es objeto")}}}
 }
 for (path,slot,part) in configs{if !parts.contains_key(&key(&scope(&path),&part)){issue(&mut issues,&path,"WARNING",format!("Slot {slot}: parte {part} no encontrada en este vehículo; puede pertenecer al juego base u otro mod"))}}
 if !vehicle{issue(&mut issues,"vehicles/","ERROR","No se encontró JBeam bajo vehicles/; revisá la raíz del mod")}
 Ok(Report{files:entries.len(),jbeam_parts:count,issues})
}
#[tauri::command]pub async fn engineering_report(app:tauri::AppHandle,name:String)->Result<Report,String>{tauri::async_runtime::spawn_blocking(move||{let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;inspect(&projects::project(&name)?)}).await.map_err(|e|e.to_string())?}
fn write_zip(root:&Path,file:fs::File)->Result<(),String>{let mut entries=vec![];projects::walk(root,root,&mut entries,0)?;if entries.len()>10000{return Err("Demasiados archivos".into())}entries.sort_by(|a,b|a.path.cmp(&b.path));let mut zip=zip::ZipWriter::new(file);let mut budget=2*1024*1024*1024u64;let mut seen=HashSet::new();
 for e in entries{projects::safe_relative(&e.path)?;if !seen.insert(e.path.to_lowercase()){return Err("Ruta duplicada".into())}budget=budget.checked_sub(e.bytes).ok_or("Proyecto supera 2 GiB")?;let p=projects::resolve(root,&e.path)?;let m=projects::plain(&p)?;if !m.is_file()||m.len()!=e.bytes{return Err("Archivo cambió durante exportación".into())}zip.start_file(&e.path,zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)).map_err(|e|e.to_string())?;let n=std::io::copy(&mut fs::File::open(p).map_err(|e|e.to_string())?.take(e.bytes+1),&mut zip).map_err(|e|e.to_string())?;if n!=e.bytes{return Err("Archivo cambió durante exportación".into())}}
 let mut file=zip.finish().map_err(|e|e.to_string())?;file.flush().and_then(|_|file.sync_all()).map_err(|e|e.to_string())
}
#[tauri::command]pub async fn export_vehicle(app:tauri::AppHandle,name:String,accept_warnings:bool)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{
 let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let root=projects::project(&name)?;let r=inspect(&root)?;if r.issues.iter().any(|i|i.level=="ERROR"){return Err("Exportación bloqueada: corregí los errores del diagnóstico".into())}if !accept_warnings&&r.issues.iter().any(|i|i.level=="WARNING"){return Err("Revisá y aceptá las advertencias antes de exportar".into())}
 let base=crate::runtime::root()?.join("exports");fs::create_dir_all(&base).map_err(|e|e.to_string())?;if !projects::plain(&base)?.is_dir(){return Err("Carpeta de exportación inválida".into())}
 let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();let dest=base.join(format!("{name}-{id}.zip"));let stage=base.join(format!(".pending-{id}"));let file=fs::OpenOptions::new().create_new(true).write(true).open(&stage).map_err(|e|e.to_string())?;let result=write_zip(&root,file).and_then(|_|{if dest.exists(){return Err("Destino ocupado".into())}fs::rename(&stage,&dest).map_err(|e|e.to_string())});if result.is_err(){let _=fs::remove_file(&stage);}result?;Ok(dest.to_string_lossy().into_owned())
 }).await.map_err(|e|e.to_string())?}
#[cfg(test)]mod tests{use super::*;#[test]fn scope_test(){assert_eq!(scope("vehicles/f1/setup.pc"),"vehicles/f1");assert_ne!(key("a","engine"),key("b","engine"));}}

pub(crate) fn validated_zip(root:&Path,file:fs::File,accept_warnings:bool)->Result<(),String>{let r=inspect(root)?;if r.issues.iter().any(|i|i.level=="ERROR"){return Err("Publicación bloqueada: corregí errores en Diagnóstico".into())}if !accept_warnings&&r.issues.iter().any(|i|i.level=="WARNING"){return Err("Revisá y aceptá las advertencias en Diagnóstico".into())}write_zip(root,file)}
