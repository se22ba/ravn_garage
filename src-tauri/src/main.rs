#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::path::{Path,PathBuf};
fn workspace(base:&Path)->PathBuf {base.join("ravn-garage-data")}
#[tauri::command]
fn workspace_status()->Result<String,String>{
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;
 let root=workspace(exe.parent().ok_or("No se encontró la carpeta del ejecutable")?);
 std::fs::create_dir_all(&root).map_err(|e|format!("Carpeta no escribible: {e}"))?;
 let info=std::fs::metadata(&root).map_err(|e|e.to_string())?;
 if !info.is_dir(){return Err("Ruta inválida".into());}
 Ok(format!("Espacio local disponible: {}",root.display()))
}
fn main(){tauri::Builder::default().invoke_handler(tauri::generate_handler![workspace_status]).run(tauri::generate_context!()).expect("RAVN GARAGE failed");}
#[cfg(test)]mod tests{use super::*;#[test]fn workspace_stays_under_base(){assert_eq!(workspace(Path::new("portable")),Path::new("portable").join("ravn-garage-data"));}}