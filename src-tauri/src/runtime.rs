use serde::Serialize;
use std::{path::{Path,PathBuf},process::{Command,Stdio},sync::Mutex};
#[derive(Default)] pub struct Runtime(pub Mutex<Option<crate::job::OwnedChild>>);
#[derive(Serialize)] pub struct Hardware { pub cpu:String,pub ram_bytes:Option<u64>,pub gpu:String,pub vram_mib:Option<u64>,pub recommended_model:String,pub context:u32 }
fn output(cmd:&str,args:&[&str])->Option<String>{let mut c=Command::new(cmd);c.args(args);#[cfg(windows)]{use std::os::windows::process::CommandExt;c.creation_flags(0x08000000);}let o=c.output().ok()?;if !o.status.success(){return None}Some(String::from_utf8_lossy(&o.stdout).trim().to_string())}
#[tauri::command] pub async fn hardware()->Hardware{tauri::async_runtime::spawn_blocking(||{
 let cpu=std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_|std::env::consts::ARCH.into());
 let ram=output("powershell.exe",&["-NoProfile","-NonInteractive","-Command","(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory"]).and_then(|s|s.parse().ok());
 let gpu=output("nvidia-smi",&["--query-gpu=name,memory.total","--format=csv,noheader,nounits"]).unwrap_or_default();
 let best=gpu.lines().filter_map(|l|{let (n,m)=l.rsplit_once(',')?;Some((n.trim().to_string(),m.trim().parse::<u64>().ok()?))}).max_by_key(|x|x.1);
 let (name,vram)=best.map(|(n,m)|(n,Some(m))).unwrap_or(("GPU NVIDIA no detectada".into(),None));
 let (model,context)=match vram{Some(m) if m>=11000=>("qwen3.5:9b",8192),Some(m) if m>=7000=>("qwen3.5:4b",4096),_=>("qwen3.5:4b",2048)};
 Hardware{cpu,ram_bytes:ram,gpu:name,vram_mib:vram,recommended_model:model.into(),context}
 }).await.expect("hardware worker")}
pub(crate) fn root()->Result<PathBuf,String>{let exe=std::env::current_exe().map_err(|e|e.to_string())?;Ok(super::workspace(exe.parent().ok_or("Sin carpeta")?))}
fn binary(root:&Path)->PathBuf{root.join("runtime").join("ollama").join("ollama.exe")}
const HOST:&str="127.0.0.1:11439";
#[tauri::command] pub fn runtime_start(state:tauri::State<'_,Runtime>)->Result<String,String>{
 let mut guard=state.0.try_lock().map_err(|_|"Motor ocupado")?;
 crate::game::ensure_ai_allowed()?;
 if let Some(c)=guard.as_mut(){if c.try_wait().map_err(|e|e.to_string())?.is_none(){return Ok("Proceso propio activo".into())}}
 let root=root()?;let exe=binary(&root);if !exe.is_file(){return Err(format!("Falta Ollama portable en {}",exe.display()))}
 if std::net::TcpStream::connect(HOST).is_ok(){return Err("Puerto local ocupado; no se utilizará un proceso ajeno".into())}
 std::fs::create_dir_all(root.join("models")).map_err(|e|e.to_string())?;
 let mut cmd=Command::new(exe);cmd.arg("serve").env("OLLAMA_HOST",HOST).env("OLLAMA_MODELS",root.join("models")).env("OLLAMA_NO_CLOUD","1").env("OLLAMA_NUM_PARALLEL","1").env("OLLAMA_MAX_LOADED_MODELS","1").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
 #[cfg(windows)]{use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
 *guard=Some(crate::job::OwnedChild::spawn(&mut cmd).map_err(|e|e.to_string())?);Ok("Proceso iniciado; comprobar disponibilidad".into())
}
pub(crate) fn stop_locked(g:&mut Option<crate::job::OwnedChild>)->Result<String,String>{if let Some(c)=g.as_mut(){if c.try_wait().map_err(|e|e.to_string())?.is_none(){c.kill().map_err(|e|e.to_string())?;}c.wait().map_err(|e|e.to_string())?;}*g=None;Ok("Proceso propio detenido; cierre de job solicitado. VRAM aún no verificada".into())}
pub fn stop(state:&Runtime)->Result<String,String>{let mut g=state.0.lock().map_err(|_|"Runtime bloqueado")?;stop_locked(&mut g)}
#[tauri::command] pub fn runtime_stop(state:tauri::State<'_,Runtime>)->Result<String,String>{stop(&state)}
#[tauri::command] pub fn runtime_status(state:tauri::State<'_,Runtime>)->Result<String,String>{let mut g=state.0.lock().map_err(|_|"Runtime bloqueado")?;if let Some(c)=g.as_mut(){if c.try_wait().map_err(|e|e.to_string())?.is_none(){return Ok("Proceso propio activo".into())}}Ok("Detenido".into())}

#[tauri::command]pub fn runtime_status_ui(state:tauri::State<'_,Runtime>)->Result<String,String>{let mut g=match state.0.try_lock(){Ok(g)=>g,Err(std::sync::TryLockError::WouldBlock)=>return Ok("Motor ocupado".into()),Err(_)=>return Err("Runtime bloqueado".into())};if let Some(c)=g.as_mut(){if c.try_wait().map_err(|e|e.to_string())?.is_none(){return Ok("Proceso propio activo".into())}}Ok("Detenido".into())}
