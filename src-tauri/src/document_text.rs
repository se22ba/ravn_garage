use std::io::{Cursor,Read};
const MAX_TEXT:usize=24000;
pub(crate) const MAX_FILE:u64=8*1024*1024;
fn append(out:&mut String,s:&str)->Result<(),String>{if out.len().saturating_add(s.len())>MAX_TEXT{return Err("Texto extraído supera 24 KB. Exportá un rango de páginas o dividí el documento; no se adjuntó texto parcial.".into())}out.push_str(s);Ok(())}
pub(crate) fn extract(ext:&str,bytes:&[u8])->Result<String,String>{
 if bytes.len() as u64>MAX_FILE{return Err("Documento superior a 8 MiB".into())}
 match ext{"pdf"=>pdf(bytes),"docx"=>docx(bytes),_=>Err("Documento no compatible".into())}
}
fn pdf(bytes:&[u8])->Result<String,String>{
 if !bytes.starts_with(b"%PDF-"){return Err("Cabecera PDF inválida".into())}
 let doc=lopdf::Document::load_mem(bytes).map_err(|e|format!("No se pudo leer PDF: {e}"))?;
 if doc.is_encrypted()||doc.was_encrypted(){return Err("PDF cifrado no compatible".into())}
 let pages=doc.get_pages();if pages.is_empty()||pages.len()>30{return Err("PDF sin páginas o superior a 30 páginas; dividilo antes de adjuntar".into())}
 let mut out=String::new();let mut found=false;
 append(&mut out,&format!("Extracción de capa textual PDF, {} páginas. No incluye imágenes ni garantiza orden visual.\n",pages.len()))?;
 for n in pages.keys(){let text=doc.extract_text_with_limit(&[*n],2*1024*1024).map_err(|e|format!("Página {n}: extracción fallida: {e}"))?;
 append(&mut out,&format!("\n[Página {n}]\n"))?;
 if text.trim().is_empty(){append(&mut out,"[Sin texto extraíble; no se realizó OCR]\n")?}else{found=true;append(&mut out,&text)?;}
 }
 if !found{return Err("PDF sin capa de texto extraíble. OCR pendiente.".into())}Ok(out)
}
fn docx(bytes:&[u8])->Result<String,String>{
 let mut z=zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e|format!("DOCX inválido: {e}"))?;
 if z.len()>2000{return Err("DOCX con demasiadas entradas".into())}
 let mut count=0;for i in 0..z.len(){let e=z.by_index(i).map_err(|e|e.to_string())?;if e.name()=="word/document.xml"{count+=1}}
 if count!=1{return Err("DOCX sin cuerpo principal único".into())}
 let mut e=z.by_name("word/document.xml").map_err(|e|e.to_string())?;
 if e.size()>2*1024*1024{return Err("XML principal superior a 2 MiB".into())}
 let mut xml=String::new();(&mut e).take(2*1024*1024+1).read_to_string(&mut xml).map_err(|e|e.to_string())?;
 if xml.len()>2*1024*1024||xml.contains("<!DOCTYPE")||xml.contains("<!ENTITY"){return Err("XML no permitido".into())}
 let options=roxmltree::ParsingOptions{allow_dtd:false,nodes_limit:100000,..Default::default()};
 let doc=roxmltree::Document::parse_with_options(&xml,options).map_err(|e|e.to_string())?;
 let ns="http://schemas.openxmlformats.org/wordprocessingml/2006/main";
 let mut out=String::from("Extracción del cuerpo principal DOCX. No incluye encabezados, notas, imágenes ni objetos incrustados; sin paginación fiable.\n");
 let mut found=false;
 for p in doc.descendants().filter(|n|n.has_tag_name((ns,"p"))){
 let mut line=String::new();
 for t in p.descendants().filter(|n|n.has_tag_name((ns,"t"))){if let Some(s)=t.text(){append(&mut line,s)?;}}
 if !line.trim().is_empty(){found=true;append(&mut out,&line)?;append(&mut out,"\n")?}
 }
 if !found{return Err("DOCX sin texto en cuerpo principal".into())}Ok(out)
}
#[cfg(test)]mod tests{use super::*;use std::io::Write;
fn sample(xml:&str)->Vec<u8>{let mut w=zip::ZipWriter::new(Cursor::new(Vec::new()));w.start_file("word/document.xml",zip::write::SimpleFileOptions::default()).unwrap();w.write_all(xml.as_bytes()).unwrap();w.finish().unwrap().into_inner()}
#[test]fn extracts_docx(){let b=sample(r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Hola &amp; mundo</w:t></w:r></w:p></w:body></w:document>"#);assert!(extract("docx",&b).unwrap().contains("Hola & mundo"));}
#[test]fn rejects_invalid_and_large(){assert!(extract("pdf",b"bad").is_err());assert!(extract("docx",&sample("<!DOCTYPE x><x/>")).is_err());assert!(append(&mut String::new(),&"x".repeat(24001)).is_err());}}
