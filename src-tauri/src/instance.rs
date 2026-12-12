use std::{fs::{self,File,OpenOptions},path::Path};
pub struct InstanceGuard{_file:File}
impl InstanceGuard{
 pub fn acquire(root:&Path)->Result<Self,String>{
  fs::create_dir_all(root).map_err(|e|e.to_string())?;
  if !crate::projects::plain(root)?.is_dir(){return Err("Workspace inválido".into())}
  let p=root.join(".instance.lock");
  match fs::symlink_metadata(&p){Ok(_)=>{if !crate::projects::plain(&p)?.is_file(){return Err("Lock inválido".into())}},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Err(e)=>return Err(e.to_string())}
  let mut opts=OpenOptions::new();opts.read(true).write(true).create(true).truncate(false);
  #[cfg(windows)]{use std::os::windows::fs::OpenOptionsExt;opts.share_mode(0);}
  let file=opts.open(&p).map_err(|e|format!("No se pudo abrir el taller en modo exclusivo. Cerrá otra instancia si está activa: {e}"))?;
  Ok(Self{_file:file})
 }
}
#[cfg(all(test,windows))]mod tests{use super::*;#[test]fn exclusive_and_recoverable(){let p=std::env::temp_dir().join(format!("ravn-instance-{}",crate::storage::stamp().unwrap()));let one=InstanceGuard::acquire(&p).unwrap();assert!(InstanceGuard::acquire(&p).is_err());drop(one);let two=InstanceGuard::acquire(&p).unwrap();drop(two);fs::remove_dir_all(p).unwrap();}}
