use crate::{projects,general_chat::Attachment};
use std::{fs,path::Path,io::{Read,Seek,SeekFrom}};
const MAX_SCAN:u64=256*1024;
const MAX_TEXT:usize=12000;
fn excerpt(bytes:&[u8],partial:bool)->String{
 let text=String::from_utf8_lossy(bytes);
 let text=if partial{text.split_once('\n').map(|(_,rest)|rest).unwrap_or("")}else{&text};
 let lines:Vec<&str>=text.lines().collect();
 let mut chosen=std::collections::BTreeSet::new();
 for (i,line) in lines.iter().enumerate().rev(){
 let lower=line.to_ascii_lowercase();
 if lower.contains("|e|")||lower.contains("|w|")||lower.contains("error")||lower.contains("exception")||lower.contains("failed")||lower.contains("warning"){
 for j in i.saturating_sub(1)..=(i+1).min(lines.len()-1){chosen.insert(j);}
 if chosen.len()>=60{break}
 }
 }
 for i in lines.len().saturating_sub(15)..lines.len(){chosen.insert(i);}
 let mut rows=Vec::new();let mut used=0;
 for i in chosen.into_iter().rev(){
 let line: String=lines[i].chars().filter(|c|!c.is_control()||*c=='\t').take(1000).collect();
 let row=format!("{}: {}",i+1,line);
 if used+row.len()+1>MAX_TEXT-600{break}
 used+=row.len()+1;rows.push(row);
 }
 rows.reverse();
 format!("Extracto del final de beamng.log; líneas relativas al segmento leído, no al archivo completo. Se priorizan avisos, errores y las últimas líneas; pueden faltar eventos y contexto. No confirma que el error pertenezca al vehículo activo.\n{}\n{}",if partial{"Lectura parcial: últimos 256 KiB como máximo."}else{"Archivo leído dentro del límite; extracto filtrado."},rows.join("\n"))
}
fn read_log(path:&Path)->Result<Attachment,String>{
 if !path.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.eq_ignore_ascii_case("beamng.log")){return Err("Elegí el archivo beamng.log".into())}
 let m=projects::plain(path)?;if !m.is_file(){return Err("Log inválido".into())}
 let mut f=fs::File::open(path).map_err(|e|e.to_string())?;
 let len=f.metadata().map_err(|e|e.to_string())?.len();
 let start=len.saturating_sub(MAX_SCAN);
 f.seek(SeekFrom::Start(start)).map_err(|e|e.to_string())?;
 let mut bytes=Vec::new();f.take(MAX_SCAN).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 let a=Attachment{name:"beamng.log".into(),content:excerpt(&bytes,start>0)};
 crate::general_chat::validate_attachments(std::slice::from_ref(&a))?;Ok(a)
}
#[tauri::command]pub async fn beam_log_attach()->Result<Option<Attachment>,String>{
 #[cfg(windows)]{tauri::async_runtime::spawn_blocking(||{
 let mut dialog=rfd::FileDialog::new().set_title("Seleccionar beamng.log").add_filter("BeamNG log",&["log"]);
 if let Ok(config)=crate::game::game_config_get(){let value=serde_json::to_value(config).map_err(|e|e.to_string())?;if let Some(mods)=value["mods"].as_str(){let p=Path::new(mods);if p.is_absolute()&&p.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.eq_ignore_ascii_case("mods")){if let Some(parent)=p.parent(){if projects::plain(parent).is_ok_and(|m|m.is_dir()){dialog=dialog.set_directory(parent);if projects::plain(&parent.join("beamng.log")).is_ok_and(|m|m.is_file()){dialog=dialog.set_file_name("beamng.log");}}}}}}
 let Some(path)=dialog.pick_file()else{return Ok(None)};read_log(&path).map(Some)
 }).await.map_err(|e|e.to_string())?}
 #[cfg(not(windows))]{Err("Selector disponible en Windows".into())}
}
#[cfg(test)]mod tests{use super::*;#[test]fn bounded_excerpt(){let s=excerpt(b"partial\nold\n|E| broken jbeam\nnext\n",true);assert!(s.contains("broken jbeam"));assert!(!s.contains("partial\n"));assert!(s.contains("Lectura parcial"));let long="error ".repeat(1000);let rows=vec![long;100].join("\n");assert!(excerpt(rows.as_bytes(),false).len()<=MAX_TEXT);assert!(!excerpt(b"bad\0log",false).contains('\0'));}#[test]fn wrong_filename(){assert!(read_log(Path::new("secret.log")).is_err());}}
