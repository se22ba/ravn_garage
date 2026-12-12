use serde_json::Value;
// Conservative checks of explicit literals only. Unresolved cross-part references,
// expressions and valid mod-specific conventions must not be treated as fatal.
pub(crate) fn inspect_part(body:&Value)->Vec<(&'static str,String)>{
 let mut out=vec![];
 if let Some(o)=body.as_object(){for(section,v)in o{
 if let Some(engine)=v.as_object(){
 let idle=engine.get("idleRPM").and_then(Value::as_f64);let max=engine.get("maxRPM").and_then(Value::as_f64);
 if let (Some(i),Some(m))=(idle,max){if i>=m{out.push(("WARNING",format!("{section}: idleRPM >= maxRPM ({i} / {m})")))}}
 if let Some(m)=max{if m<=0.0{out.push(("WARNING",format!("{section}: maxRPM no positivo")))}}
 if let Some(rows)=engine.get("torque").and_then(Value::as_array){
 if let Some(header)=rows.first().and_then(Value::as_array){
 let rpm=header.iter().position(|x|x.as_str()==Some("rpm"));let torque=header.iter().position(|x|x.as_str()==Some("torque"));
 if let (Some(ri),Some(ti))=(rpm,torque){let mut previous=None;for(row_idx,row)in rows.iter().enumerate().skip(1){if let Some(a)=row.as_array(){if let Some(r)=a.get(ri).and_then(Value::as_f64){if r<0.0||previous.is_some_and(|p|r<=p){out.push(("WARNING",format!("{section}/torque: RPM negativa, duplicada o no creciente en fila {row_idx}")));}previous=Some(r);}if a.get(ti).is_none(){out.push(("WARNING",format!("{section}/torque: falta columna torque en fila {row_idx}")));}}}}
 }}
 if let Some(ratios)=engine.get("gearRatios").and_then(Value::as_array){if ratios.iter().all(Value::is_number)&&!ratios.iter().any(|x|x.as_f64().is_some_and(|n|n>0.0)){out.push(("WARNING",format!("{section}: no se detectaron marchas hacia adelante")));}}
 }
 if out.len()>=100{out.truncate(100);break}
 }}
 out
}
#[cfg(test)]mod tests{use super::*;use serde_json::json;#[test]fn flags_explicit_inconsistencies(){let v=json!({"mainEngine":{"idleRPM":8000,"maxRPM":7000,"torque":[["rpm","torque"],[2000,100],[1000,200]]},"gearbox":{"gearRatios":[-3,0]}});assert_eq!(inspect_part(&v).len(),3);}#[test]fn ignores_expressions(){assert!(inspect_part(&json!({"mainEngine":{"idleRPM":"$idle","maxRPM":7000}})).is_empty());}}
