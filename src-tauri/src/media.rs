use crate::projects::{self,ProjectLock};
use std::fs;
#[tauri::command]
pub fn preview_asset(lock:tauri::State<'_,ProjectLock>,name:String,path:String)->Result<Vec<u8>,String>{
 let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;
 let ext=path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
 let max=match ext.as_str(){"dae"|"glb"|"obj"=>24*1024*1024,"png"|"jpg"|"jpeg"|"webp"=>16*1024*1024,"wav"|"ogg"|"mp3"=>16*1024*1024,_=>return Err("Formato de vista previa no admitido".into())};
 let p=projects::resolve(&projects::project(&name)?,&path)?;
 let m=projects::plain(&p)?;
 if !m.is_file()||m.len()>max{return Err("Archivo demasiado grande o inválido".into())}
 fs::read(p).map_err(|e|e.to_string())
}
