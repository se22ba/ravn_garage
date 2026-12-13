use crate::{projects::{self,ProjectLock},validation};
use serde::Serialize;
use serde_json::Value;
use std::{collections::{BTreeMap,BTreeSet},fs};
use tauri::Manager;
#[derive(Serialize,Default)]pub struct Assembly{config:String,parts:Vec<String>,meshes:Vec<String>,assets:Vec<String>,warnings:Vec<String>}
fn scope(path:&str)->String{let mut it=path.split('/');match(it.next(),it.next()){(Some("vehicles"),Some(v))=>format!("vehicles/{v}/"),_=>String::new()}}
fn select_meshes(config:&Value,defs:&BTreeMap<String,Vec<Value>>,out:&mut Assembly){
 let mut selected=BTreeSet::new();if let Some(main)=config.get("mainPartName").and_then(Value::as_str){if !main.is_empty(){selected.insert(main.to_owned());}}
 if let Some(parts)=config.get("parts").and_then(Value::as_object){for v in parts.values().filter_map(Value::as_str){if !v.is_empty(){selected.insert(v.to_owned());}}}
 if selected.is_empty(){out.warnings.push("Configuración sin partes explícitas; no se asumieron variantes.".into());}
 // Resolve declared slot defaults conservatively. Explicit empty slots remain disabled.
 let explicit=config.get("parts").and_then(Value::as_object);let mut visited=BTreeSet::new();let mut queue:Vec<String>=selected.iter().cloned().collect();while let Some(part)=queue.pop(){if !visited.insert(part.clone()){continue}if visited.len()>4096{out.warnings.push("Límite de dependencias alcanzado".into());break}if let Some(bodies)=defs.get(&part).filter(|b|b.len()==1){if let Some(rows)=bodies[0].get("slots").and_then(Value::as_array){if let Some(header)=rows.first().and_then(Value::as_array){let slot=header.iter().position(|v|v.as_str()==Some("type"));let default=header.iter().position(|v|v.as_str()==Some("default"));if let (Some(slot),Some(default))=(slot,default){for row in rows.iter().skip(1).filter_map(Value::as_array){let Some(key)=row.get(slot).and_then(Value::as_str)else{continue};let choice=match explicit.and_then(|p|p.get(key)){Some(v)=>v.as_str(),None=>row.get(default).and_then(Value::as_str)};if let Some(child)=choice.filter(|s|!s.is_empty()&&!s.starts_with('out.parts.push(part.clone());match defs.get(&part){Some(bodies) if bodies.len()==1=>{
 for section in ["flexbodies","props"]{if let Some(rows)=bodies[0].get(section).and_then(Value::as_array){let col=rows.first().and_then(Value::as_array).and_then(|r|r.iter().position(|v|v.as_str()==Some("mesh")));if let Some(col)=col{for row in rows.iter().skip(1).filter_map(Value::as_array){if let Some(mesh)=row.get(col).and_then(Value::as_str){if !mesh.is_empty()&&!mesh.starts_with('$'){meshes.insert(mesh.to_owned());}}}}}}
 },Some(_)=>out.warnings.push(format!("Parte ambigua: {part}")),None=>out.warnings.push(format!("Parte no disponible localmente: {part}"))}}
 out.meshes=meshes.into_iter().collect();
}
#[tauri::command]pub async fn assembly_plan(app:tauri::AppHandle,name:String,config:String)->Result<Assembly,String>{
 tauri::async_runtime::spawn_blocking(move||{
 let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let root=projects::project(&name)?;
 if !config.to_ascii_lowercase().ends_with(".pc"){return Err("Seleccioná una configuración PC".into())}let prefix=scope(&config);if prefix.is_empty(){return Err("La configuración debe estar dentro de vehicles/<vehículo>/".into())}
 let p=projects::resolve(&root,&config)?;if !projects::plain(&p)?.is_file()||projects::plain(&p)?.len()>2*1024*1024{return Err("Configuración inválida".into())}
 let v:Value=serde_json::from_str(&fs::read_to_string(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let mut out=Assembly{config:config.clone(),..Assembly::default()};let mut entries=vec![];projects::walk(&root,&root,&mut entries,0)?;entries.sort_by(|a,b|a.path.cmp(&b.path));let mut defs=BTreeMap::<String,Vec<Value>>::new();let mut budget=64*1024*1024u64;
 for e in entries.into_iter().filter(|e|e.path.starts_with(&prefix)||e.path.starts_with("vehicles/common/")){
 if e.path.to_ascii_lowercase().ends_with(".dae"){if e.bytes<=crate::media::MAX_DAE&&out.assets.len()<64{out.assets.push(e.path)}else{out.warnings.push(format!("DAE omitido por límite: {}",e.path));}continue}
 if !e.path.to_ascii_lowercase().ends_with(".jbeam"){continue}
 if e.bytes>2*1024*1024||e.bytes>budget{out.warnings.push(format!("JBeam omitido: {}",e.path));continue}budget-=e.bytes;
 match fs::read_to_string(projects::resolve(&root,&e.path)?).map_err(|e|e.to_string()).and_then(|s|validation::parse_jbeam(&s)){Ok(Value::Object(o))=>for (k,v) in o{defs.entry(k).or_default().push(v)},Ok(_)=>{},Err(err)=>out.warnings.push(format!("{}: {err}",e.path))}
 }
 select_meshes(&v,&defs,&mut out);if out.meshes.len()>4096{return Err("Demasiadas referencias de mallas".into())}Ok(out)
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{use super::*;use serde_json::json;#[test]fn selected_only(){let mut defs=BTreeMap::new();defs.insert("a".into(),vec![json!({"flexbodies":[["mesh","[group]:","nonFlexMaterials"],["body",["x"]],{"x":1}],"props":[["func","mesh"],["steering","wheel"]]})]);defs.insert("b".into(),vec![json!({"flexbodies":[["mesh"],["other"]]})]);let mut out=Assembly::default();select_meshes(&json!({"mainPartName":"a","parts":{"engine":"","missing":"c"}}),&defs,&mut out);assert_eq!(out.meshes,vec!["body","wheel"]);assert_eq!(out.warnings.len(),1);}}
)){if selected.len()<4096&&selected.insert(child.to_owned()){queue.push(child.to_owned());}}}}}}}}
 let mut meshes=BTreeSet::new();for part in selected{out.parts.push(part.clone());match defs.get(&part){Some(bodies) if bodies.len()==1=>{
 for section in ["flexbodies","props"]{if let Some(rows)=bodies[0].get(section).and_then(Value::as_array){let col=rows.first().and_then(Value::as_array).and_then(|r|r.iter().position(|v|v.as_str()==Some("mesh")));if let Some(col)=col{for row in rows.iter().skip(1).filter_map(Value::as_array){if let Some(mesh)=row.get(col).and_then(Value::as_str){if !mesh.is_empty()&&!mesh.starts_with('$'){meshes.insert(mesh.to_owned());}}}}}}
 },Some(_)=>out.warnings.push(format!("Parte ambigua: {part}")),None=>out.warnings.push(format!("Parte no disponible localmente: {part}"))}}
 out.meshes=meshes.into_iter().collect();
}
#[tauri::command]pub async fn assembly_plan(app:tauri::AppHandle,name:String,config:String)->Result<Assembly,String>{
 tauri::async_runtime::spawn_blocking(move||{
 let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let root=projects::project(&name)?;
 if !config.to_ascii_lowercase().ends_with(".pc"){return Err("Seleccioná una configuración PC".into())}let prefix=scope(&config);if prefix.is_empty(){return Err("La configuración debe estar dentro de vehicles/<vehículo>/".into())}
 let p=projects::resolve(&root,&config)?;if !projects::plain(&p)?.is_file()||projects::plain(&p)?.len()>2*1024*1024{return Err("Configuración inválida".into())}
 let v:Value=serde_json::from_str(&fs::read_to_string(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let mut out=Assembly{config:config.clone(),..Assembly::default()};let mut entries=vec![];projects::walk(&root,&root,&mut entries,0)?;entries.sort_by(|a,b|a.path.cmp(&b.path));let mut defs=BTreeMap::<String,Vec<Value>>::new();let mut budget=64*1024*1024u64;
 for e in entries.into_iter().filter(|e|e.path.starts_with(&prefix)||e.path.starts_with("vehicles/common/")){
 if e.path.to_ascii_lowercase().ends_with(".dae"){if e.bytes<=crate::media::MAX_DAE&&out.assets.len()<64{out.assets.push(e.path)}else{out.warnings.push(format!("DAE omitido por límite: {}",e.path));}continue}
 if !e.path.to_ascii_lowercase().ends_with(".jbeam"){continue}
 if e.bytes>2*1024*1024||e.bytes>budget{out.warnings.push(format!("JBeam omitido: {}",e.path));continue}budget-=e.bytes;
 match fs::read_to_string(projects::resolve(&root,&e.path)?).map_err(|e|e.to_string()).and_then(|s|validation::parse_jbeam(&s)){Ok(Value::Object(o))=>for (k,v) in o{defs.entry(k).or_default().push(v)},Ok(_)=>{},Err(err)=>out.warnings.push(format!("{}: {err}",e.path))}
 }
 select_meshes(&v,&defs,&mut out);if out.meshes.len()>4096{return Err("Demasiadas referencias de mallas".into())}Ok(out)
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{use super::*;use serde_json::json;#[test]fn selected_only(){let mut defs=BTreeMap::new();defs.insert("a".into(),vec![json!({"flexbodies":[["mesh","[group]:","nonFlexMaterials"],["body",["x"]],{"x":1}],"props":[["func","mesh"],["steering","wheel"]]})]);defs.insert("b".into(),vec![json!({"flexbodies":[["mesh"],["other"]]})]);let mut out=Assembly::default();select_meshes(&json!({"mainPartName":"a","parts":{"engine":"","missing":"c"}}),&defs,&mut out);assert_eq!(out.meshes,vec!["body","wheel"]);assert_eq!(out.warnings.len(),1);}}

#[cfg(test)]mod slot_tests{use super::*;use serde_json::json;#[test]fn defaults_and_explicit_empty(){let mut defs=BTreeMap::new();defs.insert("root".into(),vec![json!({"slots":[["type","default","description"],["engine","stock","Engine"],["extra","optional","Extra"]]})]);defs.insert("stock".into(),vec![json!({"flexbodies":[["mesh"],["engine_mesh"]],"slots":[["type","default"],["cycle","root"]]})]);defs.insert("optional".into(),vec![json!({"flexbodies":[["mesh"],["extra_mesh"]]})]);let mut out=Assembly::default();select_meshes(&json!({"mainPartName":"root","parts":{"extra":""}}),&defs,&mut out);assert_eq!(out.meshes,vec!["engine_mesh"]);assert_eq!(out.parts,vec!["root","stock"]);}}
