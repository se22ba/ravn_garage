use crate::{ai,storage,projects,runtime::Runtime};
use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use std::{fs,path::PathBuf,sync::Mutex};
use tauri::{Manager,Emitter};
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Default)]pub struct Generation{active:Mutex<Option<(String,std::sync::Arc<AtomicBool>)>>}
struct Active<'a>{state:&'a Generation}
impl Drop for Active<'_>{fn drop(&mut self){if let Ok(mut a)=self.state.active.lock(){*a=None}}}
#[tauri::command]pub fn general_chat_cancel(state:tauri::State<'_,Generation>,request_id:String)->Result<bool,String>{let a=state.active.lock().map_err(|_|"Generación bloqueada")?;if let Some((id,flag))=a.as_ref(){if id==&request_id{flag.store(true,Ordering::SeqCst);return Ok(true)}}Ok(false)}
#[derive(Default)]pub struct ChatLock(Mutex<()>);
#[derive(Clone,Serialize,Deserialize)]pub struct Message{role:String,content:String}
#[derive(Clone,Serialize,Deserialize)]pub struct Chat{id:String,title:String,messages:Vec<Message>}
#[derive(Serialize)]pub struct Summary{id:String,title:String,turns:usize}
#[derive(Serialize)]pub struct Answer{chat:Chat,tokens_per_second:Option<f64>,output_limited:bool,history_omitted:usize}
fn valid_id(id:&str)->bool{!id.is_empty()&&id.len()<40&&id.bytes().all(|b|b.is_ascii_digit())}
fn dir(id:&str)->Result<PathBuf,String>{if !valid_id(id){return Err("Conversación inválida".into())}let p=storage::folder("general-chat")?.join(id);if !projects::plain(&p)?.is_dir(){return Err("Conversación inválida".into())}Ok(p)}
fn load(id:&str)->Result<Chat,String>{let p=dir(id)?;let rows=storage::records(&p)?;let newest=rows.first().ok_or("Conversación sin registro")?;let c:Chat=storage::read(newest,4*1024*1024)?;if c.id!=id||c.title.len()>512||c.messages.len()>200||c.messages.iter().enumerate().any(|(i,m)|m.role!=if i%2==0{"user"}else{"assistant"}||m.content.len()>32000)||c.messages.len()%2!=0{return Err("Registro de conversación inválido".into())}Ok(c)}
fn instruction(mode:&str)->Result<&'static str,String>{match mode{"general"=>Ok("Sos RAVN CHAT, un asistente general local. Respondé en el idioma del usuario, con claridad. Reconocé incertidumbre. No tenés acceso a Internet, archivos ni herramientas externas. No inventes haber ejecutado acciones."),"study"=>Ok("Sos RAVN CHAT, tutor de estudio local. Explicá conceptos y pasos, ayudá al estudiante a razonar, adaptá el nivel. No inventes fuentes ni resultados. No tenés Internet ni herramientas."),"code"=>Ok("Sos RAVN CHAT, asistente de programación local. Explicá código, supuestos y pruebas; no afirmes haber ejecutado código ni leído archivos. No tenés Internet ni herramientas."),_=>Err("Modo inválido".into())}}
fn context_messages(history:&[Message],prompt:&str,system:&str,context:u32)->Result<(Vec<Message>,usize),String>{
 // Approximate serialized byte budget, deliberately reserves output and system space.
 let budget=(context as usize).saturating_sub(1500)*2;let current=Message{role:"user".into(),content:prompt.into()};let sys=Message{role:"system".into(),content:system.into()};
 let cost=|m:&Message|serde_json::to_string(m).map(|s|s.len()+8).unwrap_or(usize::MAX);
 let mut used=cost(&current).saturating_add(cost(&sys));if used>budget{return Err("Mensaje demasiado largo para este contexto; aumentalo o dividí la consulta".into())}
 let mut chosen=vec![];for pair in history.rchunks_exact(2){let n=cost(&pair[0]).saturating_add(cost(&pair[1]));if used.saturating_add(n)>budget{break}used+=n;chosen.push(pair)}
 let omitted=history.len()-chosen.len()*2;let mut out=vec![sys];for pair in chosen.into_iter().rev(){out.extend_from_slice(pair)}out.push(current);Ok((out,omitted))
}
#[tauri::command]pub fn general_chat_list(lock:tauri::State<'_,ChatLock>)->Result<Vec<Summary>,String>{let _g=lock.0.try_lock().map_err(|_|"Chat ocupado")?;let root=storage::folder("general-chat")?;let mut out=vec![];for e in fs::read_dir(root).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;let id=e.file_name().to_string_lossy().into_owned();if valid_id(&id)&&projects::plain(&e.path()).is_ok_and(|m|m.is_dir()){match load(&id){Ok(c)=>out.push(Summary{id,title:c.title,turns:c.messages.len()/2}),Err(_)=>out.push(Summary{id,title:"Conversación no recuperable; conservar archivos".into(),turns:0})}}}out.sort_by(|a,b|b.id.len().cmp(&a.id.len()).then_with(||b.id.cmp(&a.id)));Ok(out)}
#[tauri::command]pub fn general_chat_new(lock:tauri::State<'_,ChatLock>)->Result<Chat,String>{let _g=lock.0.try_lock().map_err(|_|"Chat ocupado")?;let id=storage::stamp()?;let p=storage::folder("general-chat")?.join(&id);fs::create_dir(&p).map_err(|e|e.to_string())?;let chat=Chat{id,title:"Nueva conversación".into(),messages:vec![]};storage::record(&p,&chat)?;Ok(chat)}
#[tauri::command]pub fn general_chat_get(lock:tauri::State<'_,ChatLock>,id:String)->Result<Chat,String>{let _g=lock.0.try_lock().map_err(|_|"Chat ocupado")?;load(&id)}
#[tauri::command]pub async fn general_chat_send(app:tauri::AppHandle,id:String,model:String,context:u32,mode:String,prompt:String,request_id:String)->Result<Answer,String>{
 if request_id.is_empty()||request_id.len()>64||!request_id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'){return Err("Solicitud inválida".into())}ai::profile(&model,context)?;let system=instruction(&mode)?;if prompt.trim().is_empty()||prompt.len()>12000{return Err("Consulta vacía o superior a 12 KB".into())}
 tauri::async_runtime::spawn_blocking(move||{let lock=app.state::<ChatLock>();let _g=lock.0.try_lock().map_err(|_|"Chat ocupado")?;let generation=app.state::<Generation>();let cancel=std::sync::Arc::new(AtomicBool::new(false));{let mut a=generation.active.lock().map_err(|_|"Generación bloqueada")?;if a.is_some(){return Err("Otra generación activa".into())}*a=Some((request_id.clone(),cancel.clone()));}let _active=Active{state:&generation};let mut chat=load(&id)?;if chat.messages.len()>=200{return Err("Conversación llegó al límite de 100 intercambios; creá otra".into())}
 let (messages,omitted)=context_messages(&chat.messages,&prompt,system,context)?;
 let (content,result)={let rt=app.state::<Runtime>();let _rt=ai::owned(&rt)?;ai::stream_chat(&model,json!({"model":model,"stream":true,"keep_alive":"2m","options":{"num_ctx":context,"num_predict":1024,"temperature":0.4},"messages":messages}),&cancel,|text|app.emit("ravn-chat-delta",json!({"request_id":request_id,"text":text})).map_err(|e|e.to_string()))?};
 let content=content.as_str();if content.trim().is_empty()||content.len()>32000{return Err("Respuesta vacía o demasiado extensa".into())}
 let count=result["eval_count"].as_u64().unwrap_or(0);let ns=result["eval_duration"].as_u64().unwrap_or(0);let speed=if count>0&&ns>0{Some(count as f64*1e9/ns as f64)}else{None};
 if chat.messages.is_empty(){chat.title=prompt.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(64).collect();}
 chat.messages.push(Message{role:"user".into(),content:prompt});chat.messages.push(Message{role:"assistant".into(),content:content.into()});let data=serde_json::to_vec(&chat).map_err(|e|e.to_string())?;if data.len()>4*1024*1024{return Err("Historial demasiado grande; creá otra conversación".into())}{let mut a=generation.active.lock().map_err(|_|"Generación bloqueada")?;if cancel.load(Ordering::SeqCst){return Err("Generación cancelada; mensaje no guardado".into())}storage::record(&dir(&id)?,&chat)?;*a=None;}
 Ok(Answer{chat,tokens_per_second:speed,output_limited:result["done_reason"]==Value::String("length".into()),history_omitted:omitted})
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{use super::*;#[test]fn isolated_context(){let h=vec![Message{role:"user".into(),content:"old".repeat(3000)},Message{role:"assistant".into(),content:"old answer".into()},Message{role:"user".into(),content:"recent".into()},Message{role:"assistant".into(),content:"reply".into()}];let(m,n)=context_messages(&h,"hello",instruction("general").unwrap(),4096).unwrap();assert_eq!(n,2);assert_eq!(m.len(),4);assert_eq!(m[3].content,"hello");assert!(!valid_id("../car"));assert!(instruction("vehicle").is_err());}}
