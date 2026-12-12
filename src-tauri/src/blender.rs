use crate::projects::{self,ProjectLock};
use std::{fs,path::{Path,PathBuf},process::{Command,Stdio},time::{Duration,Instant},sync::Mutex};
use tauri::Manager;
#[derive(Default)]pub struct BlenderLock(pub(crate) Mutex<()>);
const SCRIPT:&str=include_str!("convert_asset.py");
fn binary()->Result<PathBuf,String>{let root=crate::runtime::root()?;let p=root.join("runtime/blender/blender.exe");if !projects::plain(&p)?.is_file(){return Err("Falta Blender portable".into())}Ok(p)}
fn process(exe:&Path,args:&[&std::ffi::OsStr],cwd:&Path,limit:Duration)->Result<(),String>{
 let mut c=Command::new(exe);c.args(args).current_dir(cwd).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).env_remove("PYTHONPATH").env_remove("PYTHONHOME");
 #[cfg(windows)]{use std::os::windows::process::CommandExt;c.creation_flags(0x08000000);}
 let mut child=crate::job::OwnedChild::spawn(&mut c).map_err(|e|e.to_string())?;let start=Instant::now();loop{match child.try_wait(){Ok(Some(s))=>return if s.success(){Ok(())}else{Err(format!("Blender terminó con {s}"))},Ok(None)=>{},Err(e)=>{let _=child.kill();let _=child.wait();return Err(e.to_string())}}if start.elapsed()>limit{let _=child.kill();let _=child.wait();return Err("Blender excedió el tiempo máximo".into())}std::thread::sleep(Duration::from_millis(100));}
}
#[tauri::command]pub fn blender_status()->String{match binary(){Ok(p)=>format!("Blender portable encontrado: {}",p.display()),Err(_)=>"Blender no instalado. Ubicá la distribución portable en ravn-garage-data/runtime/blender.".into()}}
fn supported(path:&str)->bool{matches!(path.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(),"dae"|"obj"|"glb"|"fbx")}
#[tauri::command]pub async fn blender_convert(app:tauri::AppHandle,name:String,path:String)->Result<Vec<u8>,String>{
 if !supported(&path){return Err("Formato de conversión no admitido".into())}
 tauri::async_runtime::spawn_blocking(move||{
 let serial=app.state::<BlenderLock>();let _s=serial.0.lock().map_err(|_|"Blender bloqueado")?;crate::game::ensure_ai_allowed()?;
 let exe=binary()?;let root=crate::runtime::root()?;let base=root.join("conversion");fs::create_dir_all(&base).map_err(|e|e.to_string())?;if !projects::plain(&base)?.is_dir(){return Err("Carpeta inválida".into())}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();let stage=base.join(format!("job-{stamp}"));fs::create_dir(&stage).map_err(|e|e.to_string())?;
 let result=(||{let source={let lock=app.state::<ProjectLock>();let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let project=projects::project(&name)?;let input=projects::resolve(&project,&path)?;let m=projects::plain(&input)?;if !m.is_file()||m.len()>128*1024*1024{return Err("Modelo inválido o superior a 128 MiB".into())}let copy=stage.join("assets");let mut budget=2*1024*1024*1024;projects::copy_tree(&project,&copy,&mut budget,0)?;projects::resolve(&copy,&path)?};
 let script=stage.join("convert.py");fs::write(&script,SCRIPT).map_err(|e|e.to_string())?;let output=stage.join("preview.glb");
 let args:Vec<&std::ffi::OsStr>=vec!["--background".as_ref(),"--factory-startup".as_ref(),"--disable-autoexec".as_ref(),"--python-exit-code".as_ref(),"1".as_ref(),"--python".as_ref(),script.as_os_str(),"--".as_ref(),source.as_os_str(),output.as_os_str()];
 process(&exe,&args,&stage,Duration::from_secs(120))?;let m=projects::plain(&output)?;if !m.is_file()||m.len()>64*1024*1024{return Err("GLB de salida inválido o superior a 64 MiB".into())}fs::read(output).map_err(|e|e.to_string())
 })();let _=fs::remove_dir_all(&stage);result
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{use super::*;#[test]fn formats(){assert!(supported("a.FBX"));assert!(!supported("a.blend"));assert!(!supported("a.py"));}}
