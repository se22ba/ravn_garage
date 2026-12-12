use crate::{projects::{self,ProjectLock},validation};
use serde::Serialize;
use serde_json::Value;
use std::{fs,collections::BTreeMap};
use tauri::Manager;
#[derive(Serialize)]pub struct Parameter{path:String,part:String,location:String,category:String,value:Value}
#[derive(Serialize)]pub struct PartMass{path:String,part:String,nodes:usize,known_nodes:usize,known_mass_kg:f64}
#[derive(Serialize)]pub struct Inventory{parameters:Vec<Parameter>,mass:Vec<PartMass>,warnings:Vec<String>}
fn category(k:&str)->Option<&'static str>{match k{
"beamSpring"|"beamDamp"|"beamDeform"|"beamStrength"|"beamPrecompression"|"springRate"|"dampingRate"=>Some("Suspensión / estructura"),
"dragCoef"|"liftCoef"|"stallAngle"|"skinDragCoef"=>Some("Aerodinámica"),
"brakeTorque"|"parkingTorque"|"brakeSpring"|"brakeDamp"=>Some("Frenos"),
"radius"|"tireWidth"|"pressurePSI"|"frictionCoef"|"slidingFrictionCoef"|"wheelTreadBeamSpring"|"wheelTreadBeamDamp"=>Some("Neumáticos / ruedas"),
"nodeWeight"|"nodeMaterial"|"nodeFrictionCoef"=>Some("Chasis / nodos"),
"gearRatios"|"gearRatio"|"maxRPM"|"idleRPM"|"torque"|"friction"|"dynamicFriction"=>Some("Motorización / transmisión"),_=>None}}
fn collect(v:&Value,path:&str,part:&str,loc:&str,out:&mut Vec<Parameter>){
 if out.len()>=12000{return}
 match v{Value::Object(o)=>{for(k,val)in o{let next=format!("{loc}/{}",k.replace('~',"~0").replace('/',"~1"));if let Some(c)=category(k){if !val.is_object()&&serde_json::to_string(val).is_ok_and(|s|s.len()<=4096){out.push(Parameter{path:path.into(),part:part.into(),location:next.clone(),category:c.into(),value:val.clone()});}}collect(val,path,part,&next,out);}},Value::Array(a)=>for(i,item)in a.iter().enumerate(){collect(item,path,part,&format!("{loc}/{i}"),out)},_=>{}}
}
// Only explicit numeric nodeWeight on a node row or sequential node-table modifier.
// No global defaults, no slot merging, no assumed mass for unresolved nodes.
fn node_mass(v:&Value,path:&str,part:&str)->Option<PartMass>{
 let rows=v.as_array()?;let header=rows.first()?.as_array()?;let id=header.iter().position(|x|x.as_str()==Some("id"))?;let wi=header.iter().position(|x|x.as_str()==Some("nodeWeight"));let mut default:Option<f64>=None;let mut known=0;let mut count=0;let mut mass=0.;
 let weight=|v:&Value|v.as_f64().filter(|x|x.is_finite()&&*x>=0.0&&*x<=1e7);
 for row in rows.iter().skip(1){if let Some(o)=row.as_object(){if let Some(w)=o.get("nodeWeight"){default=weight(w)}continue}let Some(a)=row.as_array()else{continue};if a.get(id).and_then(Value::as_str).is_none(){continue}count+=1;let mut w=default;if let Some(i)=wi{if let Some(v)=a.get(i){w=weight(v)}}for item in a.iter().filter_map(Value::as_object){if let Some(v)=item.get("nodeWeight"){w=weight(v)}}if let Some(w)=w{known+=1;mass+=w}}
 Some(PartMass{path:path.into(),part:part.into(),nodes:count,known_nodes:known,known_mass_kg:mass})
}
#[tauri::command]pub async fn vehicle_inventory(app:tauri::AppHandle,name:String)->Result<Inventory,String>{tauri::async_runtime::spawn_blocking(move||{
 let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let root=projects::project(&name)?;let mut entries=vec![];projects::walk(&root,&root,&mut entries,0)?;let mut out=Inventory{parameters:vec![],mass:vec![],warnings:vec![]};let mut budget=64*1024*1024u64;
 for e in entries.into_iter().filter(|e|e.path.to_ascii_lowercase().ends_with(".jbeam")){if e.bytes>2*1024*1024||e.bytes>budget{out.warnings.push(format!("{}: omitido por límite",e.path));continue}budget-=e.bytes;let v=match fs::read_to_string(projects::resolve(&root,&e.path)?).map_err(|e|e.to_string()).and_then(|s|validation::parse_jbeam(&s)){Ok(v)=>v,Err(err)=>{out.warnings.push(format!("{}: {err}",e.path));continue}};
 if let Some(parts)=v.as_object(){for(part,body)in parts{collect(body,&e.path,part,"",&mut out.parameters);if let Some(m)=body.get("nodes").and_then(|v|node_mass(v,&e.path,part)){out.mass.push(m)}}}}
 if out.parameters.len()>=12000{out.warnings.push("Inventario truncado a 12000 parámetros".into())}let mut counts=BTreeMap::new();for p in &out.parameters{*counts.entry((&p.path,&p.part,&p.location)).or_insert(0usize)+=1;}Ok(out)
 }).await.map_err(|e|e.to_string())?}
#[cfg(test)]mod tests{use super::*;use serde_json::json;#[test]fn explicit_mass(){let m=node_mass(&json!([["id","posX","posY","posZ"],{"nodeWeight":2},["a",0,0,0],["b",0,1,0,{"nodeWeight":3}],{"nodeWeight":"$unknown"},["c",0,2,0]]),"a","p").unwrap();assert_eq!(m.nodes,3);assert_eq!(m.known_nodes,2);assert_eq!(m.known_mass_kg,5.0);}#[test]fn categories(){assert_eq!(category("brakeTorque"),Some("Frenos"));assert_eq!(category("unknown"),None);}}
