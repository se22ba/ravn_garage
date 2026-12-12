use serde::Serialize;
use tauri::Manager;
#[derive(Serialize)]pub struct Status{pub state:String,pub label:String,pub detail:String}
fn state(s:&str,l:&str,d:impl Into<String>)->Status{Status{state:s.into(),label:l.into(),detail:d.into()}}
#[tauri::command]pub async fn app_status(app:tauri::AppHandle)->Status{
 tauri::async_runtime::spawn_blocking(move||{
 let install=app.state::<crate::setup::InstallState>();if crate::setup::installing(&install){return state("download","Instalando componente","Descarga, verificación o extracción del paquete oficial en curso.")}
 let rt=app.state::<crate::runtime::Runtime>();let guard=rt.0.try_lock();
 match crate::game::game_status(){Ok(s) if s.contains("bloqueada")=>return state("game","Modo juego",s),Err(e)=>return state("error","No se pudo comprobar el juego",e),_=>{}}
 let mut g=match guard{Ok(g)=>g,Err(std::sync::TryLockError::WouldBlock)=>{let pull=app.state::<crate::ai::PullState>();return if crate::ai::pulling(&pull){state("download","Descargando modelo","La descarga todavía está en curso.")}else{state("busy","IA ocupada","Hay una operación local en curso.")}},Err(_)=>return state("error","Error de IA","Estado del motor bloqueado")};
 let blender=app.state::<crate::blender::BlenderLock>();if blender.0.try_lock().is_err(){return state("busy","Conversión 3D en curso","Blender está procesando un modelo.")}
 let Some(c)=g.as_mut()else{return state("off","IA detenida","Iniciá la IA desde Configuración.")};
 match c.try_wait(){Ok(Some(_))=>state("error","IA detenida inesperadamente","Volvé a iniciar el motor en Configuración."),Err(e)=>state("error","Error de IA",e.to_string()),Ok(None)=>match crate::ai::inventory(){Ok(rows) if rows.iter().any(|m|crate::ai::profile(&m.name,2048).is_ok())=>state("ready","IA lista","Motor local disponible y modelo compatible descargado. No implica validación de GPU."),Ok(_)=>state("needs-model","Falta descargar un modelo","Entrá en Configuración → Modelos IA."),Err(e)=>state("starting","Motor sin respuesta",e)}}
 }).await.unwrap_or_else(|e|state("error","Error de estado",e.to_string()))
}
