use serde::{Serialize,Deserialize};
use serde_json::Value;
use std::{io::Read,time::Duration};
#[derive(Clone,Serialize,Deserialize)]pub struct Source{pub title:String,pub url:String,pub extract:String}
fn endpoint(lang:&str)->Result<&'static str,String>{match lang{"es"=>Ok("https://es.wikipedia.org/w/api.php"),"en"=>Ok("https://en.wikipedia.org/w/api.php"),_=>Err("Idioma no compatible".into())}}
fn parse(v:&Value,lang:&str)->Result<Vec<Source>,String>{
 endpoint(lang)?;if v.get("error").is_some(){return Err("Wikipedia devolvió un error".into())}
 let mut out=Vec::new();if let Some(rows)=v["query"]["pages"].as_array(){for p in rows.iter().take(5){
 let Some(id)=p["pageid"].as_u64()else{continue};let title=p["title"].as_str().unwrap_or("").chars().take(180).collect::<String>();let extract=p["extract"].as_str().unwrap_or("").chars().take(900).collect::<String>();
 if id>0&&!title.is_empty()&&!extract.trim().is_empty(){out.push(Source{title,url:format!("https://{lang}.wikipedia.org/?curid={id}"),extract});}
 }}Ok(out)
}
#[tauri::command]pub async fn general_chat_web(query:String,language:String)->Result<Vec<Source>,String>{
 let query=query.trim().to_owned();if query.is_empty()||query.len()>300||query.chars().any(char::is_control){return Err("Escribí una búsqueda de hasta 300 bytes".into())}
 let url=endpoint(&language)?;
 tauri::async_runtime::spawn_blocking(move||{
 crate::game::ensure_ai_allowed()?;
 let client=reqwest::blocking::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(15)).user_agent("RAVN-GARAGE/0.1 (https://github.com/se22ba/ravn_garage)").build().map_err(|e|e.to_string())?;
 let res=client.get(url).query(&[("action","query"),("generator","search"),("gsrsearch",query.as_str()),("gsrlimit","5"),("gsrnamespace","0"),("prop","extracts"),("exintro","1"),("explaintext","1"),("exchars","900"),("exlimit","5"),("format","json"),("formatversion","2"),("maxlag","5")]).send().map_err(|e|e.to_string())?;
 if !res.status().is_success(){return Err(format!("Wikipedia respondió HTTP {}",res.status()))}
 let mut bytes=Vec::new();res.take(256*1024+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 if bytes.len()>256*1024{return Err("Respuesta web demasiado grande".into())}
 let v:Value=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;parse(&v,&language)
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod tests{use super::*;use serde_json::json;#[test]fn fixed_endpoint_and_sources(){assert!(endpoint("https://localhost").is_err());let rows=parse(&json!({"query":{"pages":[{"pageid":12,"title":"Test","extract":"Text","fullurl":"http://localhost"}]}}),"es").unwrap();assert_eq!(rows[0].url,"https://es.wikipedia.org/?curid=12");assert!(parse(&json!({"error":{}}),"es").is_err());}}

fn search_endpoint(port:u16)->Result<String,String>{if port<1024{return Err("Puerto SearXNG inválido (1024–65535)".into())}Ok(format!("http://127.0.0.1:{port}/search"))}
fn parse_general(v:&Value)->Result<Vec<Source>,String>{
 let rows=v["results"].as_array().ok_or("Respuesta SearXNG inválida; habilitá JSON en settings.yml")?;
 let mut out=Vec::new();let mut seen=std::collections::HashSet::new();
 for p in rows.iter().take(40){
 let Some(raw)=p["url"].as_str()else{continue};if raw.len()>1800{continue}
 let Ok(url)=reqwest::Url::parse(raw)else{continue};
 if !matches!(url.scheme(),"https"|"http")||url.host_str().is_none()||!url.username().is_empty()||url.password().is_some(){continue}
 let title=p["title"].as_str().unwrap_or("").chars().take(180).collect::<String>();let extract=p["content"].as_str().unwrap_or("").chars().take(900).collect::<String>();
 if title.trim().is_empty()||extract.trim().is_empty()||!seen.insert(url.to_string()){continue}
 out.push(Source{title,url:url.to_string(),extract});if out.len()==5{break}
 }Ok(out)
}
#[tauri::command]pub async fn general_chat_search(query:String,language:String,port:u16)->Result<Vec<Source>,String>{
 let query=query.trim().to_owned();if query.is_empty()||query.len()>300||query.chars().any(char::is_control){return Err("Escribí una búsqueda de hasta 300 bytes".into())}
 let lang=match language.as_str(){"es"=>"es","en"=>"en",_=>return Err("Idioma inválido".into())};let url=search_endpoint(port)?;
 tauri::async_runtime::spawn_blocking(move||{
 crate::game::ensure_ai_allowed()?;
 let client=reqwest::blocking::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(20)).build().map_err(|e|e.to_string())?;
 let res=client.get(url).query(&[("q",query.as_str()),("format","json"),("categories","general"),("language",lang),("safesearch","2")]).send().map_err(|_|"SearXNG local no responde. Verificá el servicio y el puerto; no se intentó otro proveedor.")?;
 if !res.status().is_success(){return Err(format!("SearXNG HTTP {}. Verificá que JSON esté habilitado.",res.status()))}
 let mut bytes=Vec::new();res.take(512*1024+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 if bytes.len()>512*1024{return Err("Respuesta de búsqueda demasiado grande".into())}
 let v:Value=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;parse_general(&v)
 }).await.map_err(|e|e.to_string())?
}
#[cfg(test)]mod general_tests{use super::*;use serde_json::json;#[test]fn restrict_endpoint_and_result_urls(){assert_eq!(search_endpoint(8080).unwrap(),"http://127.0.0.1:8080/search");assert!(search_endpoint(80).is_err());let v=json!({"results":[{"url":"javascript:alert(1)","title":"bad","content":"bad"},{"url":"https://user:pass@example.org","title":"bad","content":"bad"},{"url":"https://example.org/a","title":"OK","content":"excerpt"},{"url":"https://example.org/a","title":"duplicate","content":"excerpt"}]});let rows=parse_general(&v).unwrap();assert_eq!(rows.len(),1);assert_eq!(rows[0].title,"OK");assert!(parse_general(&json!({})).is_err());}}
