use std::path::PathBuf;
#[tauri::command]pub async fn browse_path(kind:String,current:String)->Result<Option<String>,String>{
 if !matches!(kind.as_str(),"folder"|"zip"|"exe"|"image"|"csv"){return Err("Tipo de selector inválido".into())}
 #[cfg(windows)]{tauri::async_runtime::spawn_blocking(move||{let mut d=rfd::FileDialog::new().set_title(match kind.as_str(){"folder"=>"Seleccionar carpeta","zip"=>"Seleccionar ZIP","exe"=>"Seleccionar ejecutable","image"=>"Seleccionar imagen",_=>"Seleccionar CSV"});let p=PathBuf::from(current);if p.is_absolute(){let dir=if p.is_dir(){Some(p.as_path())}else{p.parent().filter(|x|x.is_dir())};if let Some(dir)=dir{d=d.set_directory(dir);}}let chosen=match kind.as_str(){"folder"=>d.pick_folder(),"zip"=>d.add_filter("Archivos ZIP",&["zip"]).pick_file(),"exe"=>d.add_filter("Ejecutables",&["exe"]).pick_file(),"image"=>d.add_filter("Imágenes",&["png","jpg","jpeg","webp"]).pick_file(),_=>d.add_filter("CSV",&["csv"]).pick_file()};Ok(chosen.map(|p|p.to_string_lossy().into_owned()))}).await.map_err(|e|e.to_string())?}
 #[cfg(not(windows))]{let _=current;Err("Selector disponible en Windows".into())}
}
