use crate::projects::{self,ProjectLock};
use serde::Serialize;
use serde_json::Value;
use std::{fs,path::PathBuf,io::{Read,Write}};
use tauri::Manager;
const MAX:u64=16*1024*1024;
#[derive(Serialize)]pub struct Material{path:String,name:String,map_to:Option<String>,definition:Value}
#[derive(Serialize)]pub struct Inventory{textures:Vec<String>,materials:Vec<Material>,warnings:Vec<String>}
fn image_ext(p:&str)->Option<&'static str>{match p.rsplit('.').next()?.to_ascii_lowercase().as_str(){"png"=>Some("png"),"jpg"|"jpeg"=>Some("jpeg"),"webp"=>Some("webp"),_=>None}}
fn check_image(b:&[u8],ext:&str)->Result<(),String>{let ok=match ext{"png"=>b.starts_with(b"\x89PNG\r\n\x1a\n"),"jpeg"=>b.starts_with(&[0xff,0xd8,0xff]),"webp"=>b.starts_with(b"RIFF")&&b.get(8..12)==Some(b"WEBP"),_=>false};if !ok{return Err("La cabecera no coincide con la extensión".into())}Ok(())}
#[tauri::command]pub async fn livery_inventory(app:tauri::AppHandle,name:String)->Result<Inventory,String>{tauri::async_runtime::spawn_blocking(move||{
 let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let root=projects::project(&name)?;let mut entries=vec![];projects::walk(&root,&root,&mut entries,0)?;let mut out=Inventory{textures:vec![],materials:vec![],warnings:vec![]};let mut budget=8*1024*1024u64;
 for e in entries{let lower=e.path.to_ascii_lowercase();if image_ext(&lower).is_some()||lower.ends_with(".dds"){out.textures.push(e.path.clone())}if !lower.ends_with("materials.json"){if lower.ends_with("materials.cs"){out.warnings.push(format!("{}: formato legado no interpretado",e.path))}continue}if e.bytes>1024*1024||e.bytes>budget{out.warnings.push(format!("{}: límite de lectura",e.path));continue}budget-=e.bytes;
 let v=match fs::read_to_string(projects::resolve(&root,&e.path)?).map_err(|e|e.to_string()).and_then(|s|serde_json::from_str::<Value>(&s).map_err(|e|e.to_string())){Ok(v)=>v,Err(err)=>{out.warnings.push(format!("{}: {err}",e.path));continue}};
 if let Some(obj)=v.as_object(){for(k,d)in obj{if d.is_object()&&out.materials.len()<2000{out.materials.push(Material{path:e.path.clone(),name:k.clone(),map_to:d.get("mapTo").and_then(Value::as_str).map(str::to_owned),definition:d.clone()})}}}}
 if out.materials.len()>=2000{out.warnings.push("Inventario limitado a 2000 materiales".into())}Ok(out)
 }).await.map_err(|e|e.to_string())?}
#[tauri::command]pub async fn livery_replace(app:tauri::AppHandle,name:String,destination:String,path:String,source:String)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{
 let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let root=projects::project(&name)?;let base=projects::base()?;let dest=base.join(projects::id(&destination)?);if dest.exists(){return Err("Elegí un proyecto de destino nuevo".into())}
 let ext=image_ext(&path).ok_or("Solo reemplazo PNG, JPEG o WebP")?;let old=projects::resolve(&root,&path)?;if !projects::plain(&old)?.is_file(){return Err("Textura original inválida".into())}
 let input=PathBuf::from(source);if !input.is_absolute()||image_ext(&input.to_string_lossy())!=Some(ext){return Err("Usá una ruta absoluta y el mismo formato de textura".into())}
 let m=projects::plain(&input)?;if !m.is_file()||m.len()>MAX{return Err("Textura inválida o superior a 16 MiB".into())}let mut bytes=Vec::new();fs::File::open(&input).map_err(|e|e.to_string())?.take(MAX+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;if bytes.len() as u64>MAX{return Err("Textura demasiado grande".into())}check_image(&bytes,ext)?;
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();let checkpoint=crate::versions::checkpoint(&name,"Antes de cambio de textura")?;let stage=base.join(format!(".livery-{stamp}"));
 let result=(||{let mut budget=2*1024*1024*1024;projects::copy_tree(&root,&stage,&mut budget,0)?;let p=projects::resolve(&stage,&path)?;let old_size=projects::plain(&p)?.len();if bytes.len() as u64>budget+old_size{return Err("La variante supera 2 GiB".into())}let mut f=fs::OpenOptions::new().write(true).truncate(true).open(&p).map_err(|e|e.to_string())?;f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;drop(f);fs::rename(&stage,&dest).map_err(|e|e.to_string())?;Ok::<(),String>(())})();if result.is_err(){let _=fs::remove_dir_all(&stage);}result?;
 let note=match crate::conversation::applied(&destination,&name,&checkpoint,&[path]){Ok(())=>String::new(),Err(e)=>format!(" No se heredó todo el historial: {e}")};Ok(format!("Variante {destination} creada. Original intacto. Snapshot {checkpoint}.{note}"))
 }).await.map_err(|e|e.to_string())?}
#[cfg(test)]mod tests{use super::*;#[test]fn format_guard(){assert_eq!(image_ext("a.JPG"),Some("jpeg"));assert!(image_ext("a.svg").is_none());assert!(check_image(b"not png","png").is_err());assert!(check_image(b"\x89PNG\r\n\x1a\n","png").is_ok());}}
