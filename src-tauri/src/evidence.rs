use crate::{projects,validation};
use serde::Serialize;
use serde_json::Value;
use std::{path::Path,io::Read,collections::BTreeSet};
#[derive(Serialize)]pub(crate) struct Evidence{path:String,part:String,section:String,value:Value}
#[derive(Serialize)]pub(crate) struct Context{pub files_total:usize,pub files_scanned:usize,pub evidence:Vec<Evidence>,pub omitted:usize}
fn terms(request:&str)->BTreeSet<String>{
 let lower=request.to_lowercase();let mut t:BTreeSet<String>=lower.split(|c:char|!c.is_alphanumeric()).filter(|s|s.len()>=4).map(str::to_owned).collect();
 for (es,en) in [("motor","engine torque rpm"),("potencia","torque engine"),("transmis","gear ratios transmission drivetrain"),("suspensi","suspension spring damp"),("fren","brake"),("neum","tire wheel pressure"),("aerodin","aero drag lift"),("aler","wing aero"),("diferencial","diff differential"),("sonido","sound"),("peso","nodeweight mass")]{if lower.contains(es){t.extend(en.split_whitespace().map(str::to_owned));}}t
}
fn relevant_key(k:&str)->bool{matches!(k,"torque"|"maxRPM"|"idleRPM"|"gearRatios"|"gearRatio"|"finalDrive"|"beamSpring"|"beamDamp"|"beamStrength"|"brakeTorque"|"parkingTorque"|"dragCoef"|"liftCoef"|"pressurePSI"|"radius"|"tireWidth"|"frictionCoef"|"nodeWeight"|"soundConfig"|"soundConfigExhaust"|"sampleName"|"slotType"|"slots"|"parts"|"mainPartName")}
fn collect(v:&Value,path:&str,part:&str,loc:&str,depth:usize,out:&mut Vec<Evidence>){
 if depth>12||out.len()>=512{return}
 if let Some(obj)=v.as_object(){for(k,val)in obj{let next=format!("{loc}/{}",k.replace('~',"~0").replace('/',"~1"));if relevant_key(k)&&serde_json::to_string(val).is_ok_and(|s|s.len()<=1800){out.push(Evidence{path:path.into(),part:part.into(),section:next.clone(),value:val.clone()});}
 if val.is_object(){collect(val,path,part,&next,depth+1,out)}if out.len()>=512{break}}}
}
pub(crate) fn gather(root:&Path,request:&str,budget:usize)->Result<Context,String>{
 let mut entries=vec![];projects::walk(root,root,&mut entries,0)?;entries.retain(|e|{let p=e.path.to_ascii_lowercase();p.ends_with(".jbeam")||p.ends_with(".pc")});let total=entries.len();let terms=terms(request);
 entries.sort_by_key(|e|{let p=e.path.to_lowercase();(std::cmp::Reverse(terms.iter().filter(|t|p.contains(t.as_str())).count()),e.path.clone())});
 let mut scanned=0;let mut all=vec![];let mut remaining=24*1024*1024u64;
 for e in entries.into_iter().take(240){if e.bytes>2*1024*1024||e.bytes>remaining{continue}remaining-=e.bytes;let p=projects::resolve(root,&e.path)?;let mut text=String::new();if std::fs::File::open(p).and_then(|f|f.take(e.bytes+1).read_to_string(&mut text)).is_err(){continue}
 let v=if e.path.to_ascii_lowercase().ends_with(".pc"){serde_json::from_str::<Value>(&text).map_err(|e|e.to_string())}else{validation::parse_jbeam(&text)};let Ok(v)=v else{continue};scanned+=1;
 let mut local=vec![];if e.path.to_ascii_lowercase().ends_with(".pc"){collect(&v,&e.path,"configuration","",0,&mut local)}else if let Some(o)=v.as_object(){for(part,body)in o{collect(body,&e.path,part,"",0,&mut local)}}
 for item in local{let hay=format!("{} {} {}",item.path,item.part,item.section).to_lowercase();let score=terms.iter().filter(|t|hay.contains(t.as_str())).count();all.push((score,item));}
 if all.len()>8192{break}
 }
 all.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1.path.cmp(&b.1.path)).then_with(||a.1.section.cmp(&b.1.section)));let count=all.len();let mut used=2;let mut evidence=vec![];
 for (_,item) in all{let cost=serde_json::to_string(&item).map_err(|e|e.to_string())?.len()+1;if used+cost>budget{continue}used+=cost;evidence.push(item);if evidence.len()>=32{break}}
 Ok(Context{files_total:total,files_scanned:scanned,omitted:count-evidence.len(),evidence})
}
#[cfg(test)]mod tests{use super::*;use serde_json::json;#[test]fn extract_existing_parameters(){let mut rows=vec![];collect(&json!({"mainEngine":{"maxRPM":7000,"idleRPM":850,"unknown":"ignore"}}),"vehicles/car/engine.jbeam","engine","",0,&mut rows);assert_eq!(rows.len(),2);assert!(rows.iter().any(|r|r.section=="/mainEngine/maxRPM"&&r.value==7000));assert!(terms("motor y suspensión").contains("engine"));}}
