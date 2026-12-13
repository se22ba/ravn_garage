use crate::{projects,general_chat::Attachment};
use serde::Serialize;
use std::{collections::{BTreeMap,BTreeSet},fs,io::{Read,Seek},path::{Path,PathBuf},sync::Mutex};
const LIMIT:u64=2*1024*1024*1024;
const MAX_ENTRIES:usize=10000;
#[derive(Default)]pub struct ZipSessions(Mutex<BTreeMap<String,PathBuf>>);
#[derive(Serialize)]pub struct ZipPreview{token:String,name:String,content:String}
#[derive(Clone)]struct Entry{index:usize,name:String,size:u64,ext:String}
fn catalog<R:Read+Seek>(z:&mut zip::ZipArchive<R>)->Result<Vec<Entry>,String>{
 if z.len()>MAX_ENTRIES{return Err("ZIP supera 10000 entradas".into())}
 let mut total=0u64;let mut seen=BTreeSet::new();let mut rows=vec![];
 for i in 0..z.len(){
 let e=z.by_index(i).map_err(|e|e.to_string())?;
 let raw=e.name().to_owned();let name=raw.strip_suffix('/').unwrap_or(&raw);
 let path=projects::safe_relative(name)?;
 if path.components().count()>32||!seen.insert(name.to_lowercase()){return Err("Ruta ZIP duplicada o demasiado profunda".into())}
 if let Some(mode)=e.unix_mode(){if !matches!(mode&0o170000,0|0o100000|0o040000){return Err("ZIP contiene enlaces o archivos especiales".into())}}
 total=total.checked_add(e.size()).ok_or("Tamaño inválido")?;if total>LIMIT{return Err("ZIP supera 2 GiB descomprimido".into())}
 if !e.is_dir(){rows.push(Entry{index:i,name:name.into(),size:e.size(),ext:path.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase()});}
 }Ok(rows)
}
fn open(path:&Path)->Result<zip::ZipArchive<fs::File>,String>{
 let m=projects::plain(path)?;if !m.is_file()||m.len()>LIMIT||!path.extension().is_some_and(|e|e.eq_ignore_ascii_case("zip")){return Err("ZIP inválido o superior a 2 GiB".into())}
 zip::ZipArchive::new(fs::File::open(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())
}
fn clip(s:&str,max:usize)->&str{let mut n=s.len().min(max);while !s.is_char_boundary(n){n-=1} &s[..n]}
fn manifest(rows:&[Entry])->String{
 let mut counts=BTreeMap::<&str,usize>::new();for e in rows{*counts.entry(&e.ext).or_default()+=1}
 let mut out=format!("Inventario ZIP: {} archivos; {} bytes declarados. Tipos: {:?}. No se ejecutan scripts ni se interpretan recursos binarios.\n",rows.len(),rows.iter().map(|e|e.size).sum::<u64>(),counts);
 for e in rows.iter().take(100){let line=format!("{} ({} bytes)\n",e.name,e.size);if out.len()+line.len()>4500{break}out.push_str(&line)}
 out.push_str("Listado parcial; búsqueda considera todo el inventario.\n");out
}
fn terms(query:&str)->Vec<String>{
 let mut terms=query.to_lowercase().split(|c:char|!c.is_alphanumeric()&&c!='_'&&c!='.').filter(|s|s.len()>=3&&!matches!(*s,"que"|"los"|"las"|"del"|"con"|"para"|"este"|"esta"|"como"|"mod"|"una"|"por")).take(24).map(str::to_owned).collect::<Vec<_>>();
 for (es,en) in [("motor","engine"),("suspensi","suspension"),("freno","brake"),("caja","transmission"),("rueda","wheel"),("carrocer","body"),("potencia","torque"),("error","error"),("textura","material")]{if query.to_lowercase().contains(es){terms.push(en.into())}}
 terms.sort();terms.dedup();terms
}
fn retrieve<R:Read+Seek>(z:&mut zip::ZipArchive<R>,rows:&[Entry],query:&str)->Result<String,String>{
 let words=terms(query);let mut candidates=rows.iter().filter(|e|matches!(e.ext.as_str(),"lua"|"html"|"json"|"jbeam"|"pc"|"txt"|"md"|"xml"|"cfg"|"ini")&&e.size<=512*1024).collect::<Vec<_>>();
 candidates.sort_by_key(|e|{let n=e.name.to_lowercase();(std::cmp::Reverse(words.iter().filter(|w|n.contains(w.as_str())).count()),std::cmp::Reverse(matches!(e.ext.as_str(),"jbeam"|"pc"|"lua")),e.name.clone())});
 let mut snippets=vec![];let mut scanned=0;let mut budget=8*1024*1024u64;
 for e in candidates.into_iter().take(80){
 if e.size>budget{continue}budget-=e.size;scanned+=1;
 let mut data=vec![];let mut entry=z.by_index(e.index).map_err(|e|e.to_string())?;(&mut entry).take(e.size+1).read_to_end(&mut data).map_err(|e|e.to_string())?;
 if data.len() as u64!=e.size{continue}let Ok(text)=String::from_utf8(data)else{continue};if text.contains('\0'){continue}
 let lower=text.to_lowercase();let path=e.name.to_lowercase();let score=words.iter().filter(|w|lower.contains(w.as_str())).count()+3*words.iter().filter(|w|path.contains(w.as_str())).count();
 let lines=text.lines().collect::<Vec<_>>();let mut picked=BTreeSet::new();
 for (i,line) in lines.iter().enumerate(){if words.iter().any(|w|line.to_lowercase().contains(w.as_str())){for j in i.saturating_sub(2)..=(i+2).min(lines.len()-1){picked.insert(j);}if picked.len()>=35{break}}}
 if picked.is_empty(){picked.extend(0..lines.len().min(15));}
 let mut snippet=String::new();for i in picked{let line=format!("{}: {}\n",i+1,clip(lines[i],1000));if snippet.len()+line.len()>2600{break}snippet.push_str(&line)}
 snippets.push((score,e.name.clone(),snippet));
 }
 snippets.sort_by_key(|(score,name,_)|(std::cmp::Reverse(*score),name.clone()));
 let mut out=manifest(rows);out.push_str(&format!("Se revisaron {} candidatos de texto (máx. 80, 8 MiB acumulados). Fragmentos relevantes, no lectura integral; citar rutas y líneas.\n",scanned));
 for (_,name,snippet) in snippets.into_iter().take(8){let section=format!("\n--- {} ---\n{}",name,snippet);if out.len()+section.len()>18000{break}out.push_str(&section)}
 Ok(out)
}
#[tauri::command]pub async fn chat_zip_pick(app:tauri::AppHandle)->Result<Option<ZipPreview>,String>{
 #[cfg(windows)]{use tauri::Manager;tauri::async_runtime::spawn_blocking(move||{
 let Some(path)=rfd::FileDialog::new().set_title("Adjuntar mod ZIP").add_filter("Mod ZIP",&["zip"]).pick_file()else{return Ok(None)};
 let name=path.file_name().and_then(|s|s.to_str()).ok_or("Nombre inválido")?.to_owned();projects::safe_relative(&name)?;if name.len()>255{return Err("Nombre demasiado largo".into())}
 let mut z=open(&path)?;let rows=catalog(&mut z)?;let content=manifest(&rows);
 let token=crate::storage::stamp()?;let state=app.state::<ZipSessions>();let mut sessions=state.0.lock().map_err(|_|"Sesiones ZIP bloqueadas")?;
 if sessions.len()>=32{return Err("Límite de 32 ZIP por sesión; reiniciá RAVN".into())}sessions.insert(token.clone(),path);
 Ok(Some(ZipPreview{token,name,content}))
 }).await.map_err(|e|e.to_string())?}
 #[cfg(not(windows))]{let _=app;Err("Selector disponible en Windows".into())}
}
#[tauri::command]pub async fn chat_zip_evidence(app:tauri::AppHandle,token:String,query:String)->Result<Attachment,String>{
 use tauri::Manager;if query.len()>24000{return Err("Consulta demasiado extensa".into())}
 tauri::async_runtime::spawn_blocking(move||{let state=app.state::<ZipSessions>();let path=state.0.lock().map_err(|_|"Sesiones ZIP bloqueadas")?.get(&token).cloned().ok_or("Volvé a adjuntar el ZIP")?;
 let name=path.file_name().and_then(|s|s.to_str()).ok_or("Nombre inválido")?.to_owned();let mut z=open(&path)?;let rows=catalog(&mut z)?;let content=retrieve(&mut z,&rows,&query)?;let a=Attachment{name,content};crate::general_chat::validate_attachments(std::slice::from_ref(&a))?;Ok(a)
 }).await.map_err(|e|e.to_string())?
}
#[derive(Serialize)]pub struct AssetList{paths:Vec<String>,omitted:usize}
#[tauri::command]pub async fn chat_zip_assets(app:tauri::AppHandle,token:String)->Result<AssetList,String>{
 use tauri::Manager;tauri::async_runtime::spawn_blocking(move||{let state=app.state::<ZipSessions>();let path=state.0.lock().map_err(|_|"Sesiones ZIP bloqueadas")?.get(&token).cloned().ok_or("Volvé a adjuntar el ZIP")?;
 let mut z=open(&path)?;let rows=catalog(&mut z)?;let mut paths=rows.into_iter().filter(|e|matches!(e.ext.as_str(),"dae"|"dds"|"png"|"jpg"|"jpeg"|"webp")).map(|e|e.name).collect::<Vec<_>>();paths.sort();let omitted=paths.len().saturating_sub(2000);paths.truncate(2000);Ok(AssetList{paths,omitted})
 }).await.map_err(|e|e.to_string())?
}
#[derive(Serialize)]pub struct AssetEvidence{attachment:Option<Attachment>,picture:Option<crate::chat_vision::Picture>}
#[tauri::command]pub async fn chat_zip_asset(app:tauri::AppHandle,token:String,entry:String)->Result<AssetEvidence,String>{
 use tauri::Manager;tauri::async_runtime::spawn_blocking(move||{let state=app.state::<ZipSessions>();let path=state.0.lock().map_err(|_|"Sesiones ZIP bloqueadas")?.get(&token).cloned().ok_or("Volvé a adjuntar el ZIP")?;
 let mut z=open(&path)?;let rows=catalog(&mut z)?;let e=rows.iter().find(|e|e.name==entry).ok_or("Recurso no encontrado")?;
 let max=match e.ext.as_str(){"dae"=>crate::chat_dae::MAX,"dds"|"png"|"jpg"|"jpeg"|"webp"=>8*1024*1024,_=>return Err("Recurso no compatible".into())};
 if e.size>max{return Err("Recurso supera límite de tamaño".into())}
 let mut data=vec![];let mut raw=z.by_index(e.index).map_err(|e|e.to_string())?;(&mut raw).take(max+1).read_to_end(&mut data).map_err(|e|e.to_string())?;if data.len() as u64!=e.size{return Err("Tamaño inconsistente".into())}
 let name=std::path::Path::new(&e.name).file_name().and_then(|s|s.to_str()).ok_or("Nombre inválido")?.to_owned();
 if e.ext=="dae"{let a=Attachment{name,content:format!("Ruta interna ZIP: {}\n{}",e.name,crate::chat_dae::summarize(&data)?)};crate::general_chat::validate_attachments(std::slice::from_ref(&a))?;Ok(AssetEvidence{attachment:Some(a),picture:None})}else{Ok(AssetEvidence{attachment:None,picture:Some(crate::chat_vision::prepare(name,&data)?)})}
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{use super::*;use std::io::{Cursor,Write};fn fixture(path:&str)->zip::ZipArchive<Cursor<Vec<u8>>>{let mut w=zip::ZipWriter::new(Cursor::new(vec![]));w.start_file(path,zip::write::SimpleFileOptions::default()).unwrap();w.write_all(b"{\n engine torque 350\n}").unwrap();zip::ZipArchive::new(w.finish().unwrap()).unwrap()}#[test]fn zip_evidence(){let mut z=fixture("vehicles/car/engine.jbeam");let rows=catalog(&mut z).unwrap();let s=retrieve(&mut z,&rows,"motor torque").unwrap();assert!(s.contains("engine torque 350"));assert!(s.contains("vehicles/car/engine.jbeam"));assert!(catalog(&mut fixture("../escape.json")).is_err());}}
