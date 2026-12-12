use crate::projects::{self,ProjectLock};
use std::{fs,io::{self,Read,Write,Seek},path::{Path,PathBuf},collections::HashSet};
use tauri::Manager;
const LIMIT:u64=2*1024*1024*1024;
fn extract<R:Read+Seek>(input:R,stage:&Path)->Result<(),String>{
 let mut zip=zip::ZipArchive::new(input).map_err(|e|e.to_string())?;
 if zip.len()>10000{return Err("Demasiados archivos en ZIP".into())}
 let mut budget=LIMIT;let mut seen=HashSet::new();
 for i in 0..zip.len(){let mut entry=zip.by_index(i).map_err(|e|e.to_string())?;
 let raw=entry.name().to_string();let clean=raw.strip_suffix('/').unwrap_or(&raw);let path=projects::safe_relative(clean)?;
 if path.components().count()>32||!seen.insert(clean.to_lowercase()){return Err("Ruta duplicada o demasiado profunda".into())}
 if let Some(mode)=entry.unix_mode(){let kind=mode&0o170000;if kind!=0&&kind!=0o100000&&kind!=0o040000{return Err("ZIP contiene enlaces o archivos especiales".into())}}
 let dest=stage.join(path);
 if entry.is_dir(){fs::create_dir_all(&dest).map_err(|e|e.to_string())?;continue}
 if entry.size()>budget{return Err("ZIP supera 2 GiB descomprimido".into())}
 fs::create_dir_all(dest.parent().ok_or("Ruta inválida")?).map_err(|e|e.to_string())?;
 let mut file=fs::OpenOptions::new().create_new(true).write(true).open(&dest).map_err(|e|e.to_string())?;
 let expected=entry.size();let count=io::copy(&mut (&mut entry).take(budget+1),&mut file).map_err(|e|e.to_string())?;
 if count>budget||count!=expected{return Err("Tamaño descomprimido inválido".into())}budget-=count;
 file.flush().map_err(|e|e.to_string())?;
 }
 Ok(())
}
fn publish(base:&Path,name:&str,op:impl FnOnce(&Path)->Result<(),String>)->Result<String,String>{
 let dest=base.join(projects::id(name)?);if dest.exists(){return Err("Ya existe un proyecto con ese nombre".into())}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let stage=base.join(format!(".staging-{stamp}"));fs::create_dir(&stage).map_err(|e|e.to_string())?;
 let result=op(&stage).and_then(|_|fs::rename(&stage,&dest).map_err(|e|e.to_string()));
 if result.is_err(){let _=fs::remove_dir_all(&stage);}result?;Ok(format!("Proyecto creado: {name}"))
}
#[tauri::command]pub async fn project_import_zip(app:tauri::AppHandle,name:String,source:String)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let p=PathBuf::from(source);if !p.is_absolute()||!p.extension().is_some_and(|s|s.eq_ignore_ascii_case("zip")){return Err("Seleccioná un archivo ZIP".into())}let m=projects::plain(&p)?;if !m.is_file()||m.len()>LIMIT{return Err("ZIP inválido o superior a 2 GiB".into())}let file=fs::File::open(p).map_err(|e|e.to_string())?;publish(&projects::base()?,&name,|stage|extract(file,stage))}).await.map_err(|e|e.to_string())?}
#[tauri::command]pub async fn project_create(app:tauri::AppHandle,name:String)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;publish(&projects::base()?,&name,|stage|{fs::create_dir_all(stage.join("vehicles").join(&name)).map_err(|e|e.to_string())?;Ok(())})}).await.map_err(|e|e.to_string())?}
#[tauri::command]pub async fn project_duplicate(app:tauri::AppHandle,name:String,destination:String)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let source=projects::project(&name)?;let base=projects::base()?;publish(&base,&destination,|stage|{let mut budget=LIMIT;for entry in fs::read_dir(&source).map_err(|e|e.to_string())?{let entry=entry.map_err(|e|e.to_string())?;let p=entry.path();let m=projects::plain(&p)?;let dst=stage.join(entry.file_name());if m.is_dir(){projects::copy_tree(&p,&dst,&mut budget,0)?}else if m.is_file(){budget=budget.checked_sub(m.len()).ok_or("Proyecto supera 2 GiB")?;fs::copy(p,dst).map_err(|e|e.to_string())?;}else{return Err("Archivo especial".into())}}Ok(())})}).await.map_err(|e|e.to_string())?}
#[cfg(test)]mod tests{use super::*;use std::io::Cursor;fn sample(name:&str)->Cursor<Vec<u8>>{let mut w=zip::ZipWriter::new(Cursor::new(Vec::new()));w.start_file(name,zip::write::SimpleFileOptions::default()).unwrap();w.write_all(b"{}").unwrap();w.finish().unwrap()}#[test]fn zip_paths(){let root=std::env::temp_dir().join(format!("garage-zip-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&root).unwrap();assert!(extract(sample("../escape.json"),&root).is_err());assert!(extract(sample("vehicles/car/info.json"),&root).is_ok());assert_eq!(fs::read(root.join("vehicles/car/info.json")).unwrap(),b"{}");fs::remove_dir_all(root).unwrap();}}
