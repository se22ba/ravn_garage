use crate::{runtime::{self,Runtime},projects::{self,ProjectLock},blender::BlenderLock};
use serde::{Serialize,Deserialize};
use std::{fs,path::{Path,PathBuf},process::{Child,Command,Stdio},sync::{Mutex,atomic::{AtomicBool,Ordering}},io::Write,time::{Duration,Instant}};
use tauri::Manager;
#[derive(Clone,Default,Serialize,Deserialize)]pub struct Config{executable:String,mods:String}
#[derive(Default)]pub struct Bridge{gate:Mutex<()>,child:Mutex<Option<Child>>}
static GAME_MODE:AtomicBool=AtomicBool::new(false);
static MONITOR_STOP:AtomicBool=AtomicBool::new(false);
fn stamp()->Result<String,String>{Ok(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos().to_string())}
fn config_dir()->Result<PathBuf,String>{let root=runtime::root()?;fs::create_dir_all(&root).map_err(|e|e.to_string())?;if !projects::plain(&root)?.is_dir(){return Err("Workspace inválido".into())}let p=root.join("game-config");fs::create_dir_all(&p).map_err(|e|e.to_string())?;if !projects::plain(&p)?.is_dir(){return Err("Configuración inválida".into())}Ok(p)}
fn read_config()->Result<Config,String>{let mut best=None;for e in fs::read_dir(config_dir()?).map_err(|e|e.to_string())?{let e=e.map_err(|e|e.to_string())?;let n=e.file_name().to_string_lossy().into_owned();if let Some(id)=n.strip_suffix(".json").and_then(|s|s.parse::<u128>().ok()){if best.as_ref().is_none_or(|(b,_)|id>*b){best=Some((id,e.path()))}}}let Some((_,p))=best else{return Ok(Config::default())};let m=projects::plain(&p)?;if !m.is_file()||m.len()>16384{return Err("Configuración inválida".into())}serde_json::from_slice(&fs::read(p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())}
fn game_name(s:&str)->bool{matches!(s.to_ascii_lowercase().as_str(),"beamng.drive.exe"|"beamng.drive.x64.exe"|"beamng.drive.x86.exe"|"beamng.drive.x64.vulkan.exe"|"beamng.drive.x64.shipping.exe"|"beamnglauncher.exe")}
fn validate_exe(s:&str)->Result<PathBuf,String>{if s.trim().is_empty(){return Err("Configurá el ejecutable de BeamNG en Configuración → Integración con BeamNG.".into())}let p=PathBuf::from(s);if !p.is_absolute()||!p.file_name().and_then(|n|n.to_str()).is_some_and(game_name){return Err("Seleccioná un ejecutable de BeamNG (.exe), no una carpeta.".into())}if !projects::plain(&p).map_err(|e|format!("No se puede acceder al ejecutable: {e}"))?.is_file(){return Err("El ejecutable no es un archivo".into())}p.canonicalize().map_err(|e|e.to_string())}
fn validate_mods(s:&str,exe:Option<&Path>)->Result<PathBuf,String>{if s.trim().is_empty(){return Err("Configurá la carpeta de publicación en Configuración → Integración con BeamNG.".into())}let p=PathBuf::from(s);if !p.is_absolute(){return Err("Elegí una carpeta de destino absoluta".into())}if !projects::plain(&p).map_err(|e|format!("No se puede acceder a la carpeta de publicación: {e}"))?.is_dir(){return Err("El destino debe ser una carpeta".into())}let p=p.canonicalize().map_err(|e|e.to_string())?;let root=runtime::root()?.canonicalize().map_err(|e|e.to_string())?;if p.parent().is_none()||p.starts_with(&root)||root.starts_with(&p){return Err("Elegí una carpeta específica fuera del workspace de RAVN y de la raíz del disco.".into())}if let Some(e)=exe{let parent=e.parent().ok_or("Ejecutable inválido")?;let install=if parent.file_name().and_then(|n|n.to_str()).is_some_and(|n|n.eq_ignore_ascii_case("bin64")||n.eq_ignore_ascii_case("bin32")){parent.parent().unwrap_or(parent)}else{parent};if p.starts_with(install)||install.starts_with(&p){return Err("No publiques dentro de la instalación de BeamNG ni sus carpetas superiores.".into())}}
 // Reject system/install locations and known BeamNG installation roots even when executable is not configured.
 for a in p.ancestors(){if a.join("BeamNG.drive.exe").is_file()||a.join("Bin64").join("BeamNG.drive.x64.exe").is_file(){return Err("La carpeta pertenece a una instalación de BeamNG, no al directorio de usuario.".into())}}
 for key in ["SystemRoot","ProgramFiles","ProgramFiles(x86)"]{if let Some(v)=std::env::var_os(key){if let Ok(system)=PathBuf::from(v).canonicalize(){if p.starts_with(&system)||system.starts_with(&p){return Err("No se permite publicar en directorios del sistema.".into())}}}}
 Ok(p)}
fn configured_mods(c:&Config)->Result<PathBuf,String>{let exe=if c.executable.is_empty(){None}else{Some(validate_exe(&c.executable)?)};validate_mods(&c.mods,exe.as_deref())}
#[tauri::command]pub fn game_config_get()->Result<Config,String>{read_config()}
#[tauri::command]pub fn game_config_save(bridge:tauri::State<'_,Bridge>,config:Config)->Result<(),String>{let _g=bridge.gate.try_lock().map_err(|_|"Game Bridge ocupado")?;let exe=if config.executable.trim().is_empty(){None}else{Some(validate_exe(&config.executable)?)};if !config.mods.trim().is_empty(){validate_mods(&config.mods,exe.as_deref())?;}let dir=config_dir()?;crate::storage::record(&dir,&config)?;Ok(())}
#[cfg(windows)]fn running()->Result<bool,String>{// Native process snapshot; no shell and no localized tasklist parsing.
 use std::ffi::c_void;
 #[repr(C)]struct Entry{size:u32,usage:u32,pid:u32,heap:usize,module:u32,threads:u32,parent:u32,priority:i32,flags:u32,exe:[u16;260]}
 type Handle=*mut c_void;
 #[link(name="kernel32")]extern "system"{fn CreateToolhelp32Snapshot(flags:u32,pid:u32)->Handle;fn Process32FirstW(h:Handle,e:*mut Entry)->i32;fn Process32NextW(h:Handle,e:*mut Entry)->i32;fn CloseHandle(h:Handle)->i32;fn GetLastError()->u32;}
 struct Snapshot(Handle);impl Drop for Snapshot{fn drop(&mut self){unsafe{CloseHandle(self.0);}}}
 unsafe{let h=CreateToolhelp32Snapshot(2,0);if h as isize== -1{return Err(std::io::Error::last_os_error().to_string())}let _s=Snapshot(h);let mut e:Entry=std::mem::zeroed();e.size=std::mem::size_of::<Entry>() as u32;if Process32FirstW(h,&mut e)==0{return Err(std::io::Error::last_os_error().to_string())}loop{let n=e.exe.iter().position(|x|*x==0).unwrap_or(e.exe.len());if game_name(&String::from_utf16_lossy(&e.exe[..n])){return Ok(true)}if Process32NextW(h,&mut e)==0{if GetLastError()==18{return Ok(false)}return Err(std::io::Error::last_os_error().to_string())}}}
}
#[cfg(not(windows))]fn running()->Result<bool,String>{Err("Game Bridge requiere Windows".into())}
pub fn ensure_ai_allowed()->Result<(),String>{if GAME_MODE.load(Ordering::SeqCst){return Err("Modo juego activo; volvé al taller primero".into())}if running()?{return Err("BeamNG está abierto. Cerralo antes de iniciar o utilizar IA".into())}Ok(())}
#[tauri::command]pub fn game_status()->Result<String,String>{if running()?{Ok("BeamNG ejecutándose · IA bloqueada".into())}else if GAME_MODE.load(Ordering::SeqCst){Ok("Modo juego · IA bloqueada".into())}else{Ok("Taller · BeamNG cerrado".into())}}
fn idle_stop(rt:&Runtime)->Result<(),String>{let mut g=rt.0.try_lock().map_err(|_|"La IA está trabajando. Esperá a que termine; no se iniciará el juego".to_string())?;runtime::stop_locked(&mut g)?;Ok(())}
fn enter(app:&tauri::AppHandle)->Result<(),String>{let rt=app.state::<Runtime>();let blender=app.state::<BlenderLock>();let _b=blender.0.try_lock().map_err(|_|"Esperá a que termine la conversión 3D")?;GAME_MODE.store(true,Ordering::SeqCst);if let Err(e)=idle_stop(&rt){GAME_MODE.store(false,Ordering::SeqCst);return Err(e)}Ok(())}
#[tauri::command]pub async fn game_mode(app:tauri::AppHandle)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{let bridge=app.state::<Bridge>();let _g=bridge.gate.try_lock().map_err(|_|"Game Bridge ocupado")?;enter(&app)?;Ok("Modo juego activado. IA detenida; progreso conservado. VRAM pendiente de medición.".into())}).await.map_err(|e|e.to_string())?}
#[tauri::command]pub async fn game_stop(app:tauri::AppHandle)->Result<String,String>{
 tauri::async_runtime::spawn_blocking(move||{
 let bridge=app.state::<Bridge>();let _g=bridge.gate.try_lock().map_err(|_|"Game Bridge ocupado")?;
 let mut child=bridge.child.lock().map_err(|_|"Lanzamiento bloqueado")?;
 if let Some(c)=child.as_mut(){
 if c.try_wait().map_err(|e|e.to_string())?.is_none(){
 #[cfg(windows)]{
 let system=std::env::var_os("SystemRoot").ok_or("SystemRoot no disponible")?;
 let exe=PathBuf::from(system).join("System32").join("taskkill.exe");
 let pid=c.id().to_string();
 let mut cmd=Command::new(exe);cmd.args(["/PID",&pid,"/T"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
 {use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
 let status=cmd.status().map_err(|e|e.to_string())?;
 if !status.success(){return Err("Windows no pudo solicitar el cierre. Cerrá el juego o launcher manualmente; no se forzó su terminación.".into())}
 }
 #[cfg(not(windows))]{return Err("Cierre disponible en Windows".into())}
 }
 }
 if child.as_mut().is_some_and(|c|c.try_wait().is_ok_and(|s|s.is_some())){*child=None;}
 if running()?{return Ok("Cierre solicitado si había un proceso propio activo. BeamNG sigue detectado; cerralo manualmente si permanece abierto. IA bloqueada.".into())}
 Ok("BeamNG no detectado. Pulsá Volver al taller para habilitar IA.".into())
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]pub fn game_workshop(bridge:tauri::State<'_,Bridge>)->Result<String,String>{let _g=bridge.gate.try_lock().map_err(|_|"Game Bridge ocupado")?;if running()?{return Err("Cerrá BeamNG antes de volver al taller".into())}let mut child=bridge.child.lock().map_err(|_|"Lanzamiento bloqueado")?;if let Some(c)=child.as_mut(){if c.try_wait().map_err(|e|e.to_string())?.is_none(){return Err("El ejecutable lanzado todavía está activo".into())}}*child=None;GAME_MODE.store(false,Ordering::SeqCst);Ok("Taller habilitado. La IA no se inició automáticamente.".into())}
fn publish(app:&tauri::AppHandle,name:&str,accept_warnings:bool,mods:&Path)->Result<PathBuf,String>{
 if running()?{return Err("Cerrá BeamNG antes de publicar".into())}let lock=app.state::<ProjectLock>();let _p=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let root=projects::project(name)?;projects::id(name)?;let id=stamp()?;let dest=mods.join(format!("ravn-{name}-{id}.zip"));let stage=mods.join(format!(".ravn-{id}.pending"));let file=fs::OpenOptions::new().create_new(true).read(true).write(true).open(&stage).map_err(|e|e.to_string())?;
 let result=crate::engineering::validated_zip(&root,file,accept_warnings).and_then(|_|{if running()?{return Err("BeamNG se abrió durante la exportación".into())}if dest.exists(){return Err("Destino existente".into())}fs::rename(&stage,&dest).map_err(|e|e.to_string())});if result.is_err(){let _=fs::remove_file(&stage);}result?;
 // Local publication receipt, never modify existing game files.
 let dir=runtime::root()?.join("publications");let receipt=(||{fs::create_dir_all(&dir).map_err(|e|e.to_string())?;if !projects::plain(&dir)?.is_dir(){return Err("Registro inválido".into())}let mut f=fs::OpenOptions::new().create_new(true).write(true).open(dir.join(format!("{id}.json"))).map_err(|e|e.to_string())?;f.write_all(serde_json::to_string_pretty(&serde_json::json!({"project":name,"destination":dest.to_string_lossy(),"unix_ns":id})).map_err(|e|e.to_string())?.as_bytes()).map_err(|e|e.to_string())?;Ok::<(),String>(())})();if let Err(e)=receipt{return Err(format!("ZIP publicado en {}, pero falló el registro: {e}. No reintentes sin revisar el destino.",dest.display()))}Ok(dest)
}
#[tauri::command]pub async fn game_publish(app:tauri::AppHandle,name:String,accept_warnings:bool)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{let bridge=app.state::<Bridge>();let _g=bridge.gate.try_lock().map_err(|_|"Game Bridge ocupado")?;let mods=configured_mods(&read_config()?)?;let p=publish(&app,&name,accept_warnings,&mods)?;Ok(format!("Publicado: {}. No se reemplazó ningún mod existente.",p.display()))}).await.map_err(|e|e.to_string())?}
#[tauri::command]pub async fn game_launch(app:tauri::AppHandle,name:Option<String>,accept_warnings:bool)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{
 let bridge=app.state::<Bridge>();let _g=bridge.gate.try_lock().map_err(|_|"Game Bridge ocupado")?;let c=read_config()?;let exe=validate_exe(&c.executable)?;let mods=if name.is_some(){Some(validate_mods(&c.mods,Some(&exe))?)}else{None};if running()?{return Err("BeamNG ya está abierto".into())}enter(&app)?;
 let published=match name{Some(n)=>Some(publish(&app,&n,accept_warnings,mods.as_deref().ok_or("Falta carpeta de publicación")?)?),None=>None};if running()?{return Err("BeamNG ya está abierto; no se lanzó otro proceso".into())}let mut cmd=Command::new(&exe);cmd.current_dir(exe.parent().ok_or("Ruta inválida")?).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
 // The game is deliberately NOT assigned to Garage's kill-on-close job.
 let child=cmd.spawn().map_err(|e|format!("No se pudo lanzar BeamNG: {e}. IA permanece detenida.{}",published.as_ref().map(|p|format!(" El ZIP ya fue publicado en {}.",p.display())).unwrap_or_default()))?;*bridge.child.lock().map_err(|_|"Lanzamiento bloqueado")?=Some(child);
 let start=Instant::now();while start.elapsed()<Duration::from_secs(10){if running()?{return Ok(match published{Some(p)=>format!("Publicado: {}. BeamNG detectado; IA detenida.",p.display()),None=>"BeamNG detectado; IA detenida.".into()})}std::thread::sleep(Duration::from_millis(250))}Ok(format!("Lanzamiento solicitado; BeamNG todavía no detectado. IA permanece bloqueada hasta volver al taller.{}",published.as_ref().map(|p|format!(" ZIP publicado en {}.",p.display())).unwrap_or_default()))
 }).await.map_err(|e|e.to_string())?}
pub fn monitor(app:tauri::AppHandle){std::thread::spawn(move||{while !MONITOR_STOP.load(Ordering::Relaxed){if !matches!(running(),Ok(false)){GAME_MODE.store(true,Ordering::SeqCst);let rt=app.state::<Runtime>();let _=idle_stop(&rt);}std::thread::sleep(Duration::from_secs(2));}});}
pub fn stop_monitor(){MONITOR_STOP.store(true,Ordering::Relaxed)}
#[cfg(test)]mod tests{use super::*;#[test]fn executable_names(){assert!(game_name("BeamNG.drive.x64.exe"));assert!(game_name("BEAMNG.DRIVE.EXE"));assert!(!game_name("explorer.exe"));}}
