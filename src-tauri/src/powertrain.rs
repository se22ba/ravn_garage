use crate::{projects::{self,ProjectLock},validation};
use serde::Serialize;
use serde_json::Value;
use std::{fs,path::Path};
use tauri::Manager;
#[derive(Serialize)]pub struct Point{rpm:f64,torque_nm:f64,power_kw:f64}
#[derive(Serialize)]pub struct Engine{path:String,part:String,max_rpm:Option<f64>,curve:Vec<Point>}
#[derive(Serialize)]pub struct Gearbox{path:String,part:String,ratios:Vec<f64>}
#[derive(Serialize)]pub struct Inventory{engines:Vec<Engine>,gearboxes:Vec<Gearbox>,warnings:Vec<String>}
fn positive(v:&Value)->Option<f64>{v.as_f64().filter(|x|x.is_finite()&&*x>0.0)}
fn curve(v:&Value)->Result<Vec<Point>,String>{
 let rows=v.as_array().ok_or("Tabla de torque no admitida")?;
 if rows.len()>10000{return Err("Tabla demasiado grande".into())}
 let header=rows.first().and_then(Value::as_array).ok_or("Falta encabezado torque")?;
 let ri=header.iter().position(|x|x.as_str()==Some("rpm")).ok_or("Falta columna rpm")?;
 let ti=header.iter().position(|x|x.as_str()==Some("torque")).ok_or("Falta columna torque")?;
 let mut points=Vec::new();
 for row in rows.iter().skip(1){let r=row.as_array().ok_or("Fila torque no admitida")?;let rpm=r.get(ri).and_then(Value::as_f64).filter(|x|x.is_finite()&&*x>=0.0).ok_or("RPM no numérica")?;let torque_nm=r.get(ti).and_then(Value::as_f64).filter(|x|x.is_finite()).ok_or("Torque no numérico")?;let power_kw=torque_nm*rpm*std::f64::consts::TAU/60000.0;if !power_kw.is_finite(){return Err("Potencia fuera de rango".into())}points.push(Point{rpm,torque_nm,power_kw});}
 if points.len()<2||points.windows(2).any(|p|p[0].rpm>=p[1].rpm){return Err("La curva requiere al menos dos RPM crecientes".into())}Ok(points)
}
fn ratios(v:&Value)->Result<Vec<f64>,String>{let a=v.as_array().ok_or("Relaciones no admitidas")?;if a.len()>32{return Err("Demasiadas relaciones".into())}let r=a.iter().map(|x|x.as_f64().filter(|n|n.is_finite()).ok_or("Relación no numérica".to_string())).collect::<Result<Vec<_>,_>>()?;let forward:Vec<f64>=r.into_iter().filter(|n|*n>0.0).collect();if forward.is_empty(){return Err("Sin marchas hacia adelante".into())}Ok(forward)}
fn inspect(root:&Path)->Result<Inventory,String>{
 let mut entries=vec![];projects::walk(root,root,&mut entries,0)?;let mut out=Inventory{engines:vec![],gearboxes:vec![],warnings:vec![]};let mut budget=64*1024*1024u64;
 for e in entries.into_iter().filter(|e|e.path.to_ascii_lowercase().ends_with(".jbeam")){
 if e.bytes>2*1024*1024||e.bytes>budget{out.warnings.push(format!("{}: omitido por límite de análisis",e.path));continue}budget-=e.bytes;
 let v=match fs::read_to_string(projects::resolve(root,&e.path)?).map_err(|e|e.to_string()).and_then(|s|validation::parse_jbeam(&s)){Ok(v)=>v,Err(err)=>{out.warnings.push(format!("{}: {err}",e.path));continue}};
 if let Some(parts)=v.as_object(){for (part,body) in parts{if let Some(sections)=body.as_object(){for (section,data) in sections{let label=format!("{part} / {section}");if let Some(table)=data.get("torque"){match curve(table){Ok(curve)=>out.engines.push(Engine{path:e.path.clone(),part:label.clone(),max_rpm:positive(&data["maxRPM"]),curve}),Err(err)=>out.warnings.push(format!("{} / {label}: {err}",e.path))}}if let Some(table)=data.get("gearRatios"){match ratios(table){Ok(ratios)=>out.gearboxes.push(Gearbox{path:e.path.clone(),part:label,ratios}),Err(err)=>out.warnings.push(format!("{} / {label}: {err}",e.path))}}}}}}
 }Ok(out)
}
#[tauri::command]pub async fn powertrain_inventory(app:tauri::AppHandle,name:String)->Result<Inventory,String>{tauri::async_runtime::spawn_blocking(move||{let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;inspect(&projects::project(&name)?)}).await.map_err(|e|e.to_string())?}
#[cfg(test)]mod tests{use super::*;use serde_json::json;#[test]fn power(){let c=curve(&json!([["rpm","torque"],[1000,100],[6000,200]])).unwrap();assert!((c[1].power_kw-125.663706).abs()<0.001);assert!(curve(&json!([["rpm","torque"],[1000,100],[1000,200]])).is_err());}#[test]fn forward(){assert_eq!(ratios(&json!([-3,0,3.2,2.1])).unwrap(),vec![3.2,2.1]);}}
