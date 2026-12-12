use crate::{projects,runtime::{self,Runtime},blender::BlenderLock};
use std::{fs,path::{Path,PathBuf},io::{Read,Write},collections::HashSet};
use serde::Serialize;
use tauri::Manager;
#[derive(Serialize)]pub struct Status{workspace:String,ollama:bool,blender:bool}
fn ready(root:&Path,kind:&str)->bool{let p=root.join("runtime").join(kind).join(format!("{kind}.exe"));projects::plain(&p).is_ok_and(|m|m.is_file())}
#[tauri::command]pub fn setup_status()->Result<Status,String>{let root=runtime::root()?;fs::create_dir_all(&root).map_err(|e|e.to_string())?;if !projects::plain(&root)?.is_dir(){return Err("Espacio inválido".into())}Ok(Status{workspace:root.to_string_lossy().into_owned(),ollama:ready(&root,"ollama"),blender:ready(&root,"blender")})}
fn unpack(file:fs::File,dest:&Path,kind:&str)->Result<(),String>{unpack_package(file,dest,kind,false)}
fn unpack_package(file:fs::File,dest:&Path,kind:&str,overlay:bool)->Result<(),String>{
 let mut z=zip::ZipArchive::new(file).map_err(|e|e.to_string())?;if z.len()>50000{return Err("Demasiados archivos".into())}
 // Allow one common wrapper directory, or archive root.
 let exe=format!("{kind}.exe");let mut prefix:Option<String>=None;for i in 0..z.len(){let e=z.by_index(i).map_err(|e|e.to_string())?;let n=e.name();if !e.is_dir()&&(n==exe||n.split('/').count()==2&&n.ends_with(&format!("/{exe}"))){if prefix.is_some(){return Err("Ejecutable ambiguo".into())}prefix=Some(n.strip_suffix(&exe).unwrap().to_owned());}}
 let prefix=if overlay{String::new()}else{prefix.ok_or("No se encontró el ejecutable esperado")?};let mut budget=16*1024*1024*1024u64;let mut seen=HashSet::new();
 for i in 0..z.len(){let mut e=z.by_index(i).map_err(|e|e.to_string())?;let raw=e.name().to_owned();let name=raw.trim_end_matches('/');if !prefix.is_empty()&&raw==prefix{continue}let relative=raw.strip_prefix(&prefix).ok_or("Contenido fuera de la carpeta de distribución")?.trim_end_matches('/');if relative.is_empty(){continue}projects::safe_relative(name)?;let rel=projects::safe_relative(relative)?;if rel.components().count()>32||!seen.insert(relative.to_ascii_lowercase()){return Err("Ruta duplicada o demasiado profunda".into())}if let Some(m)=e.unix_mode(){let t=m&0o170000;if !matches!(t,0|0o100000|0o040000){return Err("Archivo especial no admitido".into())}}let p=dest.join(rel);if e.is_dir(){fs::create_dir_all(&p).map_err(|e|e.to_string())?;continue}let size=e.size();if size>budget{return Err("Distribución supera 16 GiB".into())}fs::create_dir_all(p.parent().ok_or("Ruta inválida")?).map_err(|e|e.to_string())?;let mut f=fs::OpenOptions::new().write(true).create_new(true).open(p).map_err(|e|e.to_string())?;let n=std::io::copy(&mut (&mut e).take(budget+1),&mut f).map_err(|e|e.to_string())?;if n!=size||n>budget{return Err("Tamaño de archivo inválido".into())}budget-=n;f.flush().map_err(|e|e.to_string())?;}
 if !overlay&&!projects::plain(&dest.join(exe))?.is_file(){return Err("Ejecutable ausente".into())}Ok(())
}
#[tauri::command]pub async fn setup_install(app:tauri::AppHandle,kind:String,source:String,sha256:String)->Result<String,String>{
 if !matches!(kind.as_str(),"ollama"|"blender")||sha256.len()!=64||!sha256.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Tipo o SHA-256 inválido".into())}
 tauri::async_runtime::spawn_blocking(move||{
 let install=app.state::<InstallState>();let _install=install.gate.try_lock().map_err(|_|"Hay otra instalación activa")?;let runtime=app.state::<Runtime>();let mut g=runtime.0.try_lock().map_err(|_|"Motor ocupado; detenelo antes de instalar")?;if let Some(c)=g.as_mut(){if c.try_wait().map_err(|e|e.to_string())?.is_none(){return Err("Detené el motor antes de instalar".into())}}
 let blender=app.state::<BlenderLock>();let _b=blender.0.try_lock().map_err(|_|"Blender ocupado")?;
 let source=PathBuf::from(source);if !source.is_absolute()||!source.extension().is_some_and(|e|e.eq_ignore_ascii_case("zip")){return Err("Elegí un ZIP por ruta absoluta".into())}let m=projects::plain(&source)?;if !m.is_file()||m.len()>8*1024*1024*1024{return Err("ZIP inválido".into())}
 let root=runtime::root()?;let base=root.join("runtime");fs::create_dir_all(&base).map_err(|e|e.to_string())?;if !projects::plain(&root)?.is_dir()||!projects::plain(&base)?.is_dir(){return Err("Directorio inválido".into())}let dest=base.join(&kind);if dest.exists(){return Err("Ya existe una distribución; no se sobrescribe".into())}
 let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();let stage=base.join(format!(".install-{id}"));fs::create_dir(&stage).map_err(|e|e.to_string())?;
 let result=(||{use sha2::{Sha256,Digest};let mut input=fs::File::open(source).map_err(|e|e.to_string())?;let archive=stage.join("archive.zip");let mut copy=fs::OpenOptions::new().create_new(true).write(true).open(&archive).map_err(|e|e.to_string())?;let mut hash=Sha256::new();let mut buf=[0u8;65536];let mut total=0u64;loop{let n=input.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}total+=n as u64;if total>8*1024*1024*1024{return Err("ZIP demasiado grande".into())}hash.update(&buf[..n]);copy.write_all(&buf[..n]).map_err(|e|e.to_string())?}drop(copy);if format!("{:x}",hash.finalize())!=sha256.to_ascii_lowercase(){return Err("SHA-256 no coincide; no se instaló".into())}let payload=stage.join("payload");fs::create_dir(&payload).map_err(|e|e.to_string())?;unpack(fs::File::open(archive).map_err(|e|e.to_string())?,&payload,&kind)?;fs::rename(payload,&dest).map_err(|e|e.to_string())?;Ok::<(),String>(())})();let _=fs::remove_dir_all(&stage);result?;Ok(format!("{kind} instalado desde ZIP verificado"))
 }).await.map_err(|e|e.to_string())?}

#[derive(Clone,Serialize)]pub struct Package{label:&'static str,url:&'static str,sha256:&'static str,bytes:u64}
const BASE_PACKAGE:Package=Package{label:"Ollama 0.40.21 Windows x64",url:"https://github.com/ollama/ollama/releases/download/v0.40.21/ollama-windows-amd64.zip",sha256:"fa72024c5efea1161a595d09838e045f2a100feb8ab0c01f4d5b3c9d92c64130",bytes:1742541101};
const AMD_PACKAGE:Package=Package{label:"Ollama 0.40.21 AMD ROCm",url:"https://github.com/ollama/ollama/releases/download/v0.40.21/ollama-windows-amd64-rocm.zip",sha256:"566287d0ea32176ce698e41c793bc9438d929a1cba0b5ae6692751add98a4063",bytes:281913360};
fn packages(amd:bool)->Vec<Package>{let mut p=vec![BASE_PACKAGE];if amd{p.push(AMD_PACKAGE)}p}
#[tauri::command]pub fn setup_packages(amd:bool)->Vec<Package>{packages(amd)}
#[derive(Clone,Serialize,Default)]pub struct Progress{phase:String,downloaded:u64,total:u64}
#[derive(Default)]pub struct InstallState{pub progress:std::sync::Mutex<Progress>,gate:std::sync::Mutex<()>}
pub(crate) fn installing(state:&InstallState)->bool{state.gate.try_lock().is_err()}
fn report(app:&tauri::AppHandle,phase:&str,downloaded:u64,total:u64){if let Ok(mut p)=app.state::<InstallState>().progress.lock(){*p=Progress{phase:phase.into(),downloaded,total}}}
#[tauri::command]pub fn setup_progress(state:tauri::State<'_,InstallState>)->Result<Progress,String>{Ok(state.progress.lock().map_err(|_|"Progreso bloqueado")?.clone())}
fn official_host(u:&reqwest::Url)->bool{u.scheme()=="https"&&u.username().is_empty()&&u.password().is_none()&&u.port_or_known_default()==Some(443)&&matches!(u.host_str(),Some("github.com"|"release-assets.githubusercontent.com"|"objects.githubusercontent.com"|"download.blender.org"))}
fn fetch_package(app:&tauri::AppHandle,p:&Package,path:&Path,offset:u64,total:u64)->Result<(),String>{fetch_verified(app,p.label,p.url,p.sha256,p.bytes,path,offset,total)}
fn fetch_verified(app:&tauri::AppHandle,label:&str,url:&str,sha256:&str,bytes:u64,path:&Path,offset:u64,total:u64)->Result<(),String>{
 use sha2::{Digest,Sha256};
 let client=reqwest::blocking::Client::builder().no_proxy().connect_timeout(std::time::Duration::from_secs(20)).timeout(std::time::Duration::from_secs(3600)).redirect(reqwest::redirect::Policy::custom(|a|{if a.previous().len()>=5||!official_host(a.url()){a.error("Redirección no permitida")}else{a.follow()}})).build().map_err(|e|e.to_string())?;
 let url=reqwest::Url::parse(url).map_err(|e|e.to_string())?;if !official_host(&url){return Err("Origen inválido".into())}
 let mut response=client.get(url).send().map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?;
 if response.content_length().is_some_and(|n|n!=bytes){return Err("Tamaño publicado no coincide".into())}
 let mut f=fs::OpenOptions::new().create_new(true).write(true).open(path).map_err(|e|e.to_string())?;let mut sha=Sha256::new();let mut count=0u64;let mut buf=[0u8;65536];let mut last=std::time::Instant::now();
 loop{let n=response.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}count+=n as u64;if count>bytes{return Err("Descarga supera tamaño esperado".into())}sha.update(&buf[..n]);f.write_all(&buf[..n]).map_err(|e|e.to_string())?;if last.elapsed().as_millis()>=250{report(app,label,offset+count,total);last=std::time::Instant::now();}}
 if count!=bytes||format!("{:x}",sha.finalize())!=sha256{return Err("Integridad SHA-256 o tamaño incorrectos; instalación cancelada".into())}f.sync_all().map_err(|e|e.to_string())?;report(app,label,offset+count,total);Ok(())
}
#[tauri::command]pub async fn setup_download_ollama(app:tauri::AppHandle,amd:bool)->Result<String,String>{
 tauri::async_runtime::spawn_blocking(move||{
 let state=app.state::<InstallState>();let _install=state.gate.try_lock().map_err(|_|"Ya hay una descarga activa")?;
 let rt=app.state::<Runtime>();let mut g=rt.0.try_lock().map_err(|_|"Motor ocupado")?;if let Some(c)=g.as_mut(){if c.try_wait().map_err(|e|e.to_string())?.is_none(){return Err("Detené la IA antes de instalar".into())}}
 let root=runtime::root()?;let base=crate::storage::folder("runtime")?;let dest=base.join("ollama");if dest.exists(){return Err("Ollama ya existe. No se reemplaza automáticamente.".into())}if !projects::plain(&root)?.is_dir(){return Err("Workspace inválido".into())}
 let id=crate::storage::stamp()?;let stage=base.join(format!(".download-{id}"));fs::create_dir(&stage).map_err(|e|e.to_string())?;
 let list=packages(amd);let total=list.iter().map(|p|p.bytes).sum();report(&app,"Preparando descarga",0,total);
 let result=(||{let payload=stage.join("payload");fs::create_dir(&payload).map_err(|e|e.to_string())?;let mut offset=0;for (i,p) in list.iter().enumerate(){let archive=stage.join(format!("package-{i}.zip"));fetch_package(&app,p,&archive,offset,total)?;offset+=p.bytes;report(&app,"Extrayendo paquete verificado",offset,total);
 // ROCm is a vendor overlay, extracted into the same staging tree. create_new rejects collisions instead of silently replacing a base file.
 unpack_package(fs::File::open(&archive).map_err(|e|e.to_string())?,&payload,"ollama",i>0)?;fs::remove_file(&archive).map_err(|e|e.to_string())?;}
 if !projects::plain(&payload.join("ollama.exe"))?.is_file(){return Err("Ejecutable ausente".into())}if dest.exists(){return Err("Destino ocupado".into())}fs::rename(&payload,&dest).map_err(|e|e.to_string())?;Ok::<(),String>(())})();
 let _=fs::remove_dir_all(&stage);match result{Ok(())=>{report(&app,"Instalación completada",total,total);Ok("Ollama portable instalado y verificado. Iniciá el motor para comprobar su funcionamiento.".into())},Err(e)=>{report(&app,"Instalación interrumpida",0,total);Err(e)}}
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]pub fn setup_official_page(kind:String)->Result<(),String>{let url=match kind.as_str(){"ollama"=>"https://github.com/ollama/ollama/releases/tag/v0.40.21","blender"=>"https://download.blender.org/release/Blender4.5/","amd"=>"https://github.com/ollama/ollama/blob/v0.40.21/docs/windows.mdx",_=>return Err("Fuente desconocida".into())};
 #[cfg(windows)]{use std::os::windows::process::CommandExt;std::process::Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler",url]).creation_flags(0x08000000).spawn().map_err(|e|e.to_string())?;Ok(())}
 #[cfg(not(windows))]{let _=url;Err("Solo Windows".into())}
}
#[cfg(test)]mod download_tests{use super::*;#[test]fn pinned_packages(){assert_eq!(packages(false).len(),1);assert_eq!(packages(true).len(),2);for p in packages(true){assert_eq!(p.sha256.len(),64);assert!(p.sha256.bytes().all(|x|x.is_ascii_hexdigit()));assert!(official_host(&reqwest::Url::parse(p.url).unwrap()));}assert!(!official_host(&reqwest::Url::parse("https://github.com.evil.test/a").unwrap()));assert!(!official_host(&reqwest::Url::parse("http://github.com/a").unwrap()));}}

const BLENDER_FILE:&str="blender-4.5.16-windows-x64.zip";
const BLENDER_ZIP:&str="https://download.blender.org/release/Blender4.5/blender-4.5.16-windows-x64.zip";
const BLENDER_SHA:&str="https://download.blender.org/release/Blender4.5/blender-4.5.16.sha256";
const BLENDER_BYTES:u64=398426797;
fn checksum_line(manifest:&str,filename:&str)->Result<String,String>{
 let mut hashes=manifest.lines().filter_map(|line|{let mut parts=line.split_whitespace();let hash=parts.next()?;let name=parts.next()?.trim_start_matches('*');if parts.next().is_none()&&name==filename{Some(hash)}else{None}});
 let h=hashes.next().ok_or("El manifiesto oficial no contiene el ZIP esperado")?;
 if hashes.next().is_some()||h.len()!=64||!h.bytes().all(|b|b.is_ascii_hexdigit()){return Err("SHA-256 oficial inválido o ambiguo".into())}Ok(h.to_ascii_lowercase())
}
fn blender_checksum()->Result<String,String>{
 // Fixed official HTTPS source, no redirects or arbitrary user-provided URL.
 // This checks integrity against a publisher manifest retrieved at install time;
 // it is not a separately pinned digest or a signature.
 let c=reqwest::blocking::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).connect_timeout(std::time::Duration::from_secs(15)).timeout(std::time::Duration::from_secs(30)).build().map_err(|e|e.to_string())?;
 let r=c.get(BLENDER_SHA).send().map_err(|e|format!("No se pudo consultar el checksum oficial de Blender: {e}"))?;
 if !r.status().is_success(){return Err(format!("Checksum oficial no disponible: HTTP {}",r.status()))}
 let mut text=String::new();r.take(16385).read_to_string(&mut text).map_err(|e|e.to_string())?;
 if text.len()>16384{return Err("Manifiesto demasiado grande".into())}checksum_line(&text,BLENDER_FILE)
}
#[tauri::command]pub async fn setup_download_blender(app:tauri::AppHandle)->Result<String,String>{
 tauri::async_runtime::spawn_blocking(move||{
 let state=app.state::<InstallState>();let _install=state.gate.try_lock().map_err(|_|"Hay otra instalación activa")?;
 crate::game::ensure_ai_allowed()?;
 let rt=app.state::<Runtime>();let _rt=rt.0.try_lock().map_err(|_|"La IA está ocupada. Terminá la operación antes de instalar Blender.")?;
 let blender=app.state::<BlenderLock>();let _b=blender.0.try_lock().map_err(|_|"Hay una conversión 3D activa")?;
 let base=crate::storage::folder("runtime")?;let dest=base.join("blender");if dest.exists(){return Err("Blender ya existe; no se sobrescribe.".into())}
 report(&app,"Consultando SHA-256 oficial de Blender",0,BLENDER_BYTES);
 let hash=match blender_checksum(){Ok(h)=>h,Err(e)=>{report(&app,"No se obtuvo el checksum oficial",0,BLENDER_BYTES);return Err(e)}};
 let stage=base.join(format!(".download-blender-{}",crate::storage::stamp()?));fs::create_dir(&stage).map_err(|e|e.to_string())?;
 let result=(||{let archive=stage.join("archive.zip");fetch_verified(&app,"Descargando Blender 4.5.16 LTS",BLENDER_ZIP,&hash,BLENDER_BYTES,&archive,0,BLENDER_BYTES)?;report(&app,"Extrayendo Blender verificado",BLENDER_BYTES,BLENDER_BYTES);let payload=stage.join("payload");fs::create_dir(&payload).map_err(|e|e.to_string())?;unpack(fs::File::open(&archive).map_err(|e|e.to_string())?,&payload,"blender")?;if dest.exists(){return Err("Destino ocupado".into())}fs::rename(&payload,&dest).map_err(|e|e.to_string())?;Ok::<(),String>(())})();
 let _=fs::remove_dir_all(&stage);match result{Ok(())=>{report(&app,"Blender instalado",BLENDER_BYTES,BLENDER_BYTES);Ok("Blender 4.5.16 LTS portable instalado con SHA-256 verificado contra el manifiesto oficial.".into())},Err(e)=>{report(&app,"Instalación de Blender interrumpida",0,BLENDER_BYTES);Err(e)}}
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod blender_manifest_tests{use super::*;#[test]fn exact_manifest_entry(){let h="a".repeat(64);let line=format!("{h}  {BLENDER_FILE}");assert_eq!(checksum_line(&line,BLENDER_FILE).unwrap(),h);assert!(checksum_line(&format!("{line}\n{line}"),BLENDER_FILE).is_err());assert!(checksum_line("bad  blender-4.5.16-windows-x64.zip",BLENDER_FILE).is_err());assert!(checksum_line(&line,"other.zip").is_err());}}
