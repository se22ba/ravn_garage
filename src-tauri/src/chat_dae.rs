use std::{io::Read,fs};
pub const MAX:u64=80*1024*1024;
pub fn summarize(bytes:&[u8])->Result<String,String>{
 if bytes.len() as u64>MAX{return Err("DAE supera 80 MiB".into())}
 let text=std::str::from_utf8(bytes).map_err(|_|"DAE no UTF-8")?;
 let doc=roxmltree::Document::parse_with_options(text,roxmltree::ParsingOptions{allow_dtd:false,nodes_limit:1_000_000,..Default::default()}).map_err(|e|format!("COLLADA inválido o demasiado complejo: {e}"))?;
 if doc.root_element().tag_name().name()!="COLLADA"{return Err("No es COLLADA".into())}
 let mut counts=std::collections::BTreeMap::new();let mut names=Vec::new();let mut references=Vec::new();
 for n in doc.descendants().filter(|n|n.is_element()){
 let tag=n.tag_name().name();
 if matches!(tag,"geometry"|"mesh"|"node"|"material"|"effect"|"image"|"controller"|"triangles"|"polylist"|"instance_geometry"){*counts.entry(tag).or_insert(0usize)+=1;}
 if matches!(tag,"geometry"|"node"|"material")&&names.len()<160{if let Some(s)=n.attribute("name").or_else(||n.attribute("id")){names.push(format!("{tag}: {}",clip(s,160)))}}
 if references.len()<60{if tag=="instance_geometry"{if let Some(s)=n.attribute("url"){references.push(format!("instance_geometry: {}",clip(s,160)))}}else if tag=="init_from"{if let Some(s)=n.text(){references.push(format!("init_from: {}",clip(s,160)))}}}
 }
 let mut out=format!("COLLADA: inventario estructural, no render ni simulación. Elementos XML: {:?}.\n",counts);
 for s in names.into_iter().chain(references){if out.len()+s.len()+1>18000{break}out.push_str(&s);out.push('\n');}
 out.push_str("Nombres y referencias limitados; referencias externas no abiertas. No implica geometría activa ni material aplicado.\n");Ok(out)
}
fn clip(s:&str,max:usize)->&str{let mut n=s.len().min(max);while !s.is_char_boundary(n){n-=1}&s[..n]}
#[tauri::command]pub async fn chat_dae_pick()->Result<Option<crate::general_chat::Attachment>,String>{
 #[cfg(windows)]{tauri::async_runtime::spawn_blocking(||{
 let Some(p)=rfd::FileDialog::new().set_title("Adjuntar geometría COLLADA").add_filter("COLLADA",&["dae"]).pick_file()else{return Ok(None)};
 let name=p.file_name().and_then(|n|n.to_str()).ok_or("Nombre inválido")?.to_owned();let m=crate::projects::plain(&p)?;if !m.is_file()||m.len()>MAX{return Err("DAE inválido o superior a 80 MiB".into())}
 let mut bytes=vec![];fs::File::open(p).map_err(|e|e.to_string())?.take(MAX+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 let a=crate::general_chat::Attachment{name,content:summarize(&bytes)?};crate::general_chat::validate_attachments(std::slice::from_ref(&a))?;Ok(Some(a))
 }).await.map_err(|e|e.to_string())?}
 #[cfg(not(windows))]{Err("Selector disponible en Windows".into())}
}
#[cfg(test)]mod tests{use super::*;#[test]fn geometry_summary(){let x=br##"<COLLADA><library_geometries><geometry id="body"><mesh/></geometry></library_geometries><node name="door"><instance_geometry url="#body"/></node></COLLADA>"##;let s=summarize(x).unwrap();assert!(s.contains("geometry: body"));assert!(s.contains("instance_geometry: #body"));assert!(summarize(b"<!DOCTYPE COLLADA [<!ENTITY a 'x'>]><COLLADA>&a;</COLLADA>").is_err());}}
