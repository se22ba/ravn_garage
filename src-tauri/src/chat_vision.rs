use base64::{Engine as _,engine::general_purpose::STANDARD};
use serde::{Serialize,Deserialize};
use std::io::{Cursor,Read};
use crate::projects;
const MAX_INPUT:u64=8*1024*1024;
const MAX_ENCODED:usize=900000;
#[derive(Clone,Serialize,Deserialize)]pub struct Picture{pub name:String,pub jpeg:String,pub width:u32,pub height:u32}
pub(crate) fn validate(p:&Picture)->Result<(),String>{
 if p.name.len()>255||p.name.contains('/')||projects::safe_relative(&p.name).is_err()||p.jpeg.len()>MAX_ENCODED||p.width==0||p.height==0||p.width>1280||p.height>1280{return Err("Imagen inválida".into())}
 let bytes=STANDARD.decode(&p.jpeg).map_err(|_|"Imagen base64 inválida")?;
 if !bytes.starts_with(&[0xff,0xd8,0xff]){return Err("Imagen JPEG inválida".into())}
 let reader=image::ImageReader::with_format(Cursor::new(bytes),image::ImageFormat::Jpeg);
 let (w,h)=reader.into_dimensions().map_err(|e|e.to_string())?;
 if (w,h)!=(p.width,p.height){return Err("Dimensiones inconsistentes".into())}Ok(())
}
pub(crate) fn prepare(name:String,bytes:&[u8])->Result<Picture,String>{
 if bytes.len() as u64>MAX_INPUT{return Err("Imagen superior a 8 MiB".into())}
 let format=image::guess_format(bytes).map_err(|e|e.to_string())?;
 if !matches!(format,image::ImageFormat::Png|image::ImageFormat::Jpeg|image::ImageFormat::WebP|image::ImageFormat::Dds){return Err("Formato no compatible".into())}
 let dims=image::ImageReader::with_format(Cursor::new(bytes),format).into_dimensions().map_err(|e|e.to_string())?;
 if dims.0==0||dims.1==0||dims.0>8192||dims.1>8192||u64::from(dims.0)*u64::from(dims.1)>20_000_000{return Err("Imagen superior al límite de dimensiones".into())}
 let mut reader=image::ImageReader::with_format(Cursor::new(bytes),format);
 let mut limits=image::Limits::default();limits.max_image_width=Some(8192);limits.max_image_height=Some(8192);limits.max_alloc=Some(128*1024*1024);reader.limits(limits);
 let decoded=reader.decode().map_err(|e|e.to_string())?;
 let rgb=if dims.0>1280||dims.1>1280{decoded.resize(1280,1280,image::imageops::FilterType::Triangle).to_rgb8()}else{decoded.to_rgb8()};
 let (width,height)=rgb.dimensions();let mut jpeg=Vec::new();
 image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg,82).encode_image(&rgb).map_err(|e|e.to_string())?;
 let p=Picture{name,jpeg:STANDARD.encode(jpeg),width,height};validate(&p)?;Ok(p)
}
#[tauri::command]pub async fn general_chat_picture()->Result<Option<Picture>,String>{
 #[cfg(windows)]{tauri::async_runtime::spawn_blocking(||{
 let Some(p)=rfd::FileDialog::new().set_title("Seleccionar imagen para RAVN CHAT").add_filter("Imagen",&["png","jpg","jpeg","webp","dds"]).pick_file()else{return Ok(None)};
 let name=p.file_name().and_then(|s|s.to_str()).ok_or("Nombre inválido")?.to_owned();
 let m=projects::plain(&p)?;if !m.is_file()||m.len()>MAX_INPUT{return Err("Imagen inválida o superior a 8 MiB".into())}
 let mut bytes=Vec::new();std::fs::File::open(p).map_err(|e|e.to_string())?.take(MAX_INPUT+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 prepare(name,&bytes).map(Some)
 }).await.map_err(|e|e.to_string())?}
 #[cfg(not(windows))]{Err("Selector disponible en Windows".into())}
}
#[cfg(test)]mod tests{use super::*;#[test]fn normalizes_image(){let im=image::RgbImage::from_pixel(32,24,image::Rgb([1,2,3]));let mut buf=Cursor::new(Vec::new());image::DynamicImage::ImageRgb8(im).write_to(&mut buf,image::ImageFormat::Png).unwrap();let p=prepare("test.png".into(),buf.get_ref()).unwrap();assert_eq!((p.width,p.height),(32,24));assert!(validate(&p).is_ok());assert!(prepare("bad.png".into(),b"bad").is_err());}}

#[cfg(test)]mod resize_regression{use super::*;#[test]fn large_image_downscales_preserving_aspect(){let im=image::RgbImage::from_pixel(1600,800,image::Rgb([40,50,60]));let mut buf=Cursor::new(Vec::new());image::DynamicImage::ImageRgb8(im).write_to(&mut buf,image::ImageFormat::Png).unwrap();let p=prepare("large.png".into(),buf.get_ref()).unwrap();assert_eq!((p.width,p.height),(1280,640));assert!(validate(&p).is_ok());}}
