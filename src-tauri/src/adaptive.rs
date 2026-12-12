use crate::{ai,runtime::{self,Runtime},projects};
use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use std::{fs,path::PathBuf,io::Write,process::Command,time::Instant,sync::{Arc,atomic::{AtomicBool,Ordering}},thread};
use tauri::Manager;
#[derive(Clone,Serialize,Deserialize)]pub struct Candidate{model:String,context:u32}
#[derive(Clone,Serialize,Deserialize)]pub struct CaseResult{name:String,pass:bool,seconds:f64,tokens_per_second:Option<f64>,error:Option<String>,#[serde(default)] expected:Option<Value>,#[serde(default)] answer:Option<String>,#[serde(default)] done_reason:Option<String>,#[serde(default)] thinking_chars:Option<usize>,#[serde(default)] load_seconds:Option<f64>}
#[derive(Clone,Serialize,Deserialize)]pub struct ResultRow{candidate:Candidate,cases:Vec<CaseResult>,passes:usize,mean_tps:Option<f64>,total_seconds:f64,gpu_before_mib:Option<u64>,gpu_peak_sampled_mib:Option<u64>,ram_before_mib:Option<u64>,ram_peak_sampled_mib:Option<u64>,#[serde(default)] model_bytes:Option<u64>,#[serde(default)] model_vram_bytes:Option<u64>}
#[derive(Clone,Serialize,Deserialize)]pub struct Report{rows:Vec<ResultRow>,fast:Option<Candidate>,balanced:Option<Candidate>,engineering:Option<Candidate>,#[serde(default)] cancelled:bool,#[serde(default)] version:u32}
fn output(cmd:&str,args:&[&str])->Option<String>{let mut c=Command::new(cmd);c.args(args);#[cfg(windows)]{use std::os::windows::process::CommandExt;c.creation_flags(0x08000000);}let o=c.output().ok()?;if !o.status.success(){return None}Some(String::from_utf8_lossy(&o.stdout).trim().to_owned())}
fn gpu()->Option<u64>{if let Some(s)=output("powershell.exe",&["-NoProfile","-NonInteractive","-Command","$ErrorActionPreference='Stop'; $x=@(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory); if($x.Count -gt 0){$v=($x | Measure-Object -Property DedicatedUsage -Sum).Sum; if($null -ne $v){[uint64][math]::Floor($v/1MB)}}"]){if let Ok(n)=s.parse::<u64>(){return Some(n)}}let s=output("nvidia-smi",&["--query-gpu=memory.used","--format=csv,noheader,nounits"])?;let v=s.lines().map(|l|l.trim().parse::<u64>()).collect::<Result<Vec<_>,_>>().ok()?;if v.is_empty(){None}else{v.into_iter().try_fold(0u64,|a,b|a.checked_add(b))}}
fn ram()->Option<u64>{output("powershell.exe",&["-NoProfile","-NonInteractive","-Command","$o=Get-CimInstance Win32_OperatingSystem; [math]::Round(($o.TotalVisibleMemorySize-$o.FreePhysicalMemory)/1024)"])?.parse().ok()}
fn max_opt(a:Option<u64>,b:Option<u64>)->Option<u64>{match(a,b){(Some(a),Some(b))=>Some(a.max(b)),(a,b)=>a.or(b)}}
fn cases(context:u32)->Vec<(&'static str,String,Value)>{
 let filler="Dato irrelevante: el color de la carrocería es gris. ".repeat(((context as usize).saturating_sub(1200)/32).min(500));
 vec![
 ("json","Respond only JSON: vehicle=garage_test, gears=6.".into(),json!({"vehicle":"garage_test","gears":6})),
 ("constraints","Return JSON keys engine_changed (boolean), target (string). User says preserve engine, adjust only suspension. engine_changed must reflect permitted engine edit; target is suspension.".into(),json!({"engine_changed":false,"target":"suspension"})),
 ("arithmetic","Return JSON with numeric torque_nm. Torque is 200 Nm; increase it by 10 percent. No other keys required.".into(),json!({"torque_nm":220})),
 ("retention",format!("Remember code RAVN-731. {filler} Return JSON with key code and the original code."),json!({"code":"RAVN-731"}))]
}
fn matches(actual:&Value,expected:&Value)->bool{expected.as_object().is_some_and(|o|o.iter().all(|(k,v)|actual.get(k).is_some_and(|a|if v.is_number(){a.as_f64().zip(v.as_f64()).is_some_and(|(a,b)|(a-b).abs()<0.00001)}else{a==v})))}
fn rank(rows:&[ResultRow],mode:&str)->Option<Candidate>{let mut good:Vec<_>=rows.iter().filter(|r|r.passes==4&&r.cases.len()==4&&r.mean_tps.is_some()).collect();good.sort_by(|a,b|{let speed=||b.mean_tps.unwrap().total_cmp(&a.mean_tps.unwrap());match mode{"engineering"=>b.candidate.context.cmp(&a.candidate.context).then_with(speed),"balanced"=>{let score=|r:&ResultRow|r.mean_tps.unwrap()*(1.+(r.candidate.context as f64/4096.).ln().max(0.)*0.25);score(b).total_cmp(&score(a))},_=>speed()}});good.first().map(|r|r.candidate.clone())}
fn dir()->Result<PathBuf,String>{let p=runtime::root()?.join("adaptive-bench");fs::create_dir_all(&p).map_err(|e|e.to_string())?;if !projects::plain(&p)?.is_dir(){return Err("Directorio inválido".into())}Ok(p)}
fn save(report:&Report)->Result<String,String>{let p=dir()?;let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();let stage=p.join(format!(".pending-{id}"));let dest=p.join(format!("{id}.json"));let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&stage).map_err(|e|e.to_string())?;let bytes=serde_json::to_vec_pretty(report).map_err(|e|e.to_string())?;f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;drop(f);fs::rename(stage,&dest).map_err(|e|e.to_string())?;Ok(dest.to_string_lossy().into_owned())}

#[derive(Clone,Default,Serialize)]pub struct Progress{active:bool,completed:usize,total:usize,model:String,context:u32,case_name:String,phase:String,seconds:f64,cancel_requested:bool}
#[derive(Default)]pub struct BenchState{progress:std::sync::Mutex<Progress>,gate:std::sync::Mutex<()>,cancel:AtomicBool}
fn update(s:&BenchState,f:impl FnOnce(&mut Progress)){if let Ok(mut p)=s.progress.lock(){f(&mut p)}}
struct Finish<'a>(&'a BenchState);impl Drop for Finish<'_>{fn drop(&mut self){update(self.0,|p|p.active=false);}}
#[tauri::command]pub fn adaptive_progress(s:tauri::State<'_,BenchState>)->Result<Progress,String>{Ok(s.progress.lock().map_err(|_|"Progreso bloqueado")?.clone())}
#[tauri::command]pub fn adaptive_cancel(s:tauri::State<'_,BenchState>)->Result<(),String>{let mut p=s.progress.lock().map_err(|_|"Progreso bloqueado")?;if p.active{s.cancel.store(true,Ordering::SeqCst);p.cancel_requested=true;}Ok(())}
fn evaluate(name:&str,expected:Value,response:Result<Value,String>,seconds:f64)->CaseResult{
 let mut r=CaseResult{name:name.into(),pass:false,seconds,tokens_per_second:None,error:None,expected:Some(expected.clone()),answer:None,done_reason:None,thinking_chars:None,load_seconds:None};
 match response{Err(e)=>r.error=Some(e),Ok(v)=>{let answer=v["message"]["content"].as_str().unwrap_or("");let parsed=serde_json::from_str::<Value>(answer);let ns=v["eval_duration"].as_u64().unwrap_or(0);let n=v["eval_count"].as_u64().unwrap_or(0);r.tokens_per_second=if ns>0&&n>0{Some(n as f64*1e9/ns as f64)}else{None};r.answer=Some(answer.chars().take(4096).collect());r.done_reason=v["done_reason"].as_str().map(str::to_owned);r.thinking_chars=v["message"]["thinking"].as_str().map(|s|s.chars().count());r.load_seconds=v["load_duration"].as_u64().map(|n|n as f64/1e9);
 r.pass=v["done"]==true&&v["done_reason"]!="length"&&parsed.as_ref().is_ok_and(|p|matches(p,&expected));
 if !r.pass{r.error=Some(if v["done_reason"]=="length"{"Límite de generación alcanzado"}else if v["done"]!=true{"Respuesta no finalizada"}else if parsed.is_err(){"Respuesta vacía o JSON inválido"}else{"JSON válido, valores incorrectos"}.into());}}}r
}
#[tauri::command]pub async fn adaptive_bench(app:tauri::AppHandle,candidates:Vec<Candidate>)->Result<Value,String>{if candidates.is_empty()||candidates.len()>6{return Err("Elegí entre 1 y 6 combinaciones".into())}for c in &candidates{ai::profile(&c.model,c.context)?}
 tauri::async_runtime::spawn_blocking(move||{
 let state=app.state::<BenchState>();let _gate=state.gate.try_lock().map_err(|_|"Benchmark ya activo")?;let runtime=app.state::<Runtime>();let _g=ai::owned(&runtime)?;ai::require_models(&candidates.iter().map(|c|c.model.as_str()).collect::<Vec<_>>())?;
 let overall=Instant::now();state.cancel.store(false,Ordering::SeqCst);update(&state,|p|*p=Progress{active:true,total:candidates.len()*4,phase:"Preparando".into(),..Progress::default()});let _finish=Finish(&state);let mut rows=vec![];let mut completed=0;
 for candidate in candidates{if state.cancel.load(Ordering::SeqCst){break}
 update(&state,|p|{p.model=candidate.model.clone();p.context=candidate.context;p.phase="Midiendo recursos iniciales".into();p.case_name.clear();p.seconds=overall.elapsed().as_secs_f64()});
 let gpu_before_mib=gpu();let ram_before_mib=ram();let stop=Arc::new(AtomicBool::new(false));let flag=stop.clone();let sampler=thread::spawn(move||{let mut g=None;let mut r=None;while !flag.load(Ordering::Relaxed){g=max_opt(g,gpu());r=max_opt(r,ram());for _ in 0..10{if flag.load(Ordering::Relaxed){break}thread::sleep(std::time::Duration::from_millis(100));}}(g,r)});
 let start=Instant::now();let mut results=vec![];let mut model_bytes=None;let mut model_vram_bytes=None;
 for (name,prompt,expected) in cases(candidate.context){if state.cancel.load(Ordering::SeqCst){break}
 update(&state,|p|{p.case_name=name.into();p.phase="Inferencia: esperando respuesta del motor".into();p.seconds=overall.elapsed().as_secs_f64()});
 let t=Instant::now();let mut body=json!({"model":candidate.model,"stream":false,"keep_alive":"2m","format":"json","options":{"num_ctx":candidate.context,"num_predict":512,"temperature":0},"messages":[{"role":"user","content":prompt}]});
 if candidate.model.starts_with("qwen3.5:"){body["think"]=json!(false);}
 let response=ai::post("/api/chat",body);let failed=response.is_err();let seconds=t.elapsed().as_secs_f64();results.push(evaluate(name,expected,response,seconds));completed+=1;
 if let Ok((size,vram))=ai::resident_size(&candidate.model){model_bytes=Some(size);model_vram_bytes=Some(vram);}
 update(&state,|p|{p.completed=completed;p.seconds=overall.elapsed().as_secs_f64();p.phase="Prueba terminada".into()});if failed{break}
 }
 update(&state,|p|p.phase="Liberando modelo y consolidando resultados".into());
 let unload=ai::post("/api/generate",json!({"model":candidate.model,"keep_alive":0,"stream":false}));
 let total_seconds=start.elapsed().as_secs_f64();stop.store(true,Ordering::Relaxed);let(g,r)=sampler.join().unwrap_or((None,None));
 let passes=results.iter().filter(|c|c.pass).count();let speeds:Vec<_>=results.iter().filter_map(|c|c.tokens_per_second).collect();let mean_tps=if speeds.is_empty(){None}else{Some(speeds.iter().sum::<f64>()/speeds.len() as f64)};
 rows.push(ResultRow{candidate,cases:results,passes,mean_tps,total_seconds,gpu_before_mib,gpu_peak_sampled_mib:max_opt(gpu_before_mib,g),ram_before_mib,ram_peak_sampled_mib:max_opt(ram_before_mib,r),model_bytes,model_vram_bytes});
 if let Err(e)=unload{update(&state,|p|p.phase=format!("No se confirmó la descarga de memoria: {e}"));break}
 }
 let cancelled=state.cancel.load(Ordering::SeqCst);let complete=!cancelled&&completed==state.progress.lock().map_err(|_|"Progreso bloqueado")?.total;
 let report=Report{fast:if complete{rank(&rows,"fast")}else{None},balanced:if complete{rank(&rows,"balanced")}else{None},engineering:if complete{rank(&rows,"engineering")}else{None},rows,cancelled,version:2};let path=save(&report)?;update(&state,|p|{p.phase=if cancelled{"Cancelado entre pruebas".into()}else if complete{"Finalizado".into()}else{"Informe parcial".into()};p.seconds=overall.elapsed().as_secs_f64()});Ok(json!({"report":report,"saved_to":path}))
 }).await.map_err(|e|e.to_string())?}
#[tauri::command]pub fn adaptive_latest()->Result<Option<Report>,String>{let mut paths=vec![];for e in fs::read_dir(dir()?).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;if let Some(n)=e.file_name().to_str().and_then(|s|s.strip_suffix(".json")).and_then(|s|s.parse::<u128>().ok()){paths.push((n,e.path()))}}let Some((_,p))=paths.into_iter().max_by_key(|x|x.0)else{return Ok(None)};let m=projects::plain(&p)?;if !m.is_file()||m.len()>1024*1024{return Err("Informe inválido".into())}let report=serde_json::from_slice(&fs::read(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;Ok(Some(report))}
#[cfg(test)]mod tests{use super::*;#[test]fn checks(){assert!(matches(&json!({"torque_nm":220.0}),&json!({"torque_nm":220})));assert!(!matches(&json!({"engine_changed":true}),&json!({"engine_changed":false})));assert_eq!(cases(8192).len(),4);assert!(rank(&[],"fast").is_none());}}

#[cfg(test)]mod evaluation_tests{use super::*;#[test]fn explains_truncated_answer(){let r=evaluate("json",json!({"x":1}),Ok(json!({"done":true,"done_reason":"length","message":{"content":"","thinking":"test"}})),1.);assert!(!r.pass);assert_eq!(r.thinking_chars,Some(4));assert_eq!(r.error.as_deref(),Some("Límite de generación alcanzado"));}#[test]fn correct_answer(){assert!(evaluate("json",json!({"x":1}),Ok(json!({"done":true,"done_reason":"stop","message":{"content":"{\"x\":1}"}})),1.).pass);}}
