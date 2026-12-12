use crate::projects::{self,ProjectLock};
use serde::Serialize;
use std::fs;
#[derive(Debug,PartialEq)]enum Tok{Open(char),Close(char),Colon,Comma,Str,Atom}
fn lex(s:&str)->Result<Vec<Tok>,String>{
 let b=s.as_bytes();let mut i=0;let mut out=Vec::new();
 while i<b.len(){match b[i]{
 c if c.is_ascii_whitespace()=>i+=1,
 b'/' if b.get(i+1)==Some(&b'/')=>{i+=2;while i<b.len()&&b[i]!=b'\n'{i+=1}},
 b'/' if b.get(i+1)==Some(&b'*')=>{i+=2;while i+1<b.len()&& &b[i..i+2]!=b"*/"{i+=1}if i+1>=b.len(){return Err("Comentario sin cerrar".into())}i+=2},
 b'"'=>{let start=i;i+=1;let mut closed=false;while i<b.len(){if b[i]==b'\\'{i+=2;continue}if b[i]==b'"'{i+=1;closed=true;break}i+=1}if !closed{return Err("Texto sin cerrar".into())}serde_json::from_str::<String>(&s[start..i]).map_err(|e|e.to_string())?;out.push(Tok::Str)},
 b'{'|b'['=>{out.push(Tok::Open(b[i] as char));i+=1},
 b'}'|b']'=>{out.push(Tok::Close(b[i] as char));i+=1},
 b':'=>{out.push(Tok::Colon);i+=1},b','=>{out.push(Tok::Comma);i+=1},
 _=>{let start=i;while i<b.len()&&!b[i].is_ascii_whitespace()&&!b"{}[],:/\"".contains(&b[i]){i+=1}if i==start{return Err(format!("Carácter no admitido en byte {i}"))}let atom=&s[start..i];let v=serde_json::from_str::<serde_json::Value>(atom).map_err(|_|format!("Valor no reconocido: {}",atom.chars().take(40).collect::<String>()))?;if !v.is_number()&&!v.is_boolean()&&!v.is_null(){return Err("Valor inválido".into())}out.push(Tok::Atom)}
 }}Ok(out)}
fn value(t:&[Tok],i:&mut usize,depth:u32)->Result<(),String>{
 if depth>96{return Err("Anidamiento excesivo".into())}
 match t.get(*i){
 Some(Tok::Str|Tok::Atom)=>{*i+=1;Ok(())},
 Some(Tok::Open(kind))=>{let obj=*kind=='{';let end=if obj{'}'}else{']'};*i+=1;loop{
 if t.get(*i)==Some(&Tok::Close(end)){*i+=1;return Ok(())}
 if obj{if t.get(*i)!=Some(&Tok::Str){return Err(format!("Se esperaba nombre de propiedad (token {})",*i))}*i+=1;if t.get(*i)!=Some(&Tok::Colon){return Err("Falta ':'".into())}*i+=1}
 value(t,i,depth+1)?;if t.get(*i)==Some(&Tok::Comma){*i+=1;}
 }},
 _=>Err(format!("Valor o cierre incorrecto (token {})",*i))
 }}
pub fn jbeam(s:&str)->Result<(),String>{let t=lex(s)?;if t.first()!=Some(&Tok::Open('{')){return Err("Se esperaba un objeto JBeam".into())}let mut i=0;value(&t,&mut i,0)?;if i!=t.len(){return Err("Contenido después del objeto principal".into())}Ok(())}
#[derive(Serialize)]pub struct Finding{path:String,status:String,detail:String}
#[tauri::command]pub fn validate_project(lock:tauri::State<'_,ProjectLock>,name:String)->Result<Vec<Finding>,String>{let _g=lock.0.lock().map_err(|_|"Proyecto bloqueado")?;let root=projects::project(&name)?;let mut entries=vec![];projects::walk(&root,&root,&mut entries,0)?;let mut out=vec![];for f in entries{let ext=f.path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();if !matches!(ext.as_str(),"jbeam"|"json"|"pc"|"lua"){continue}let (status,detail)=if ext=="lua"{("SKIP","Lua aún no validado; no se ejecutó código".into())}else if f.bytes>2*1024*1024{("SKIP","Archivo superior a 2 MiB".into())}else{let p=projects::resolve(&root,&f.path)?;match fs::read_to_string(p){Ok(s)=>{let r=if ext=="jbeam"{jbeam(&s)}else{serde_json::from_str::<serde_json::Value>(&s).map(|_|()).map_err(|e|e.to_string())};match r{Ok(())=>("PASS","Estructura admitida; falta validación física en BeamNG".into()),Err(e)=>("REVIEW",e)}},Err(e)=>("REVIEW",e.to_string())}};out.push(Finding{path:f.path,status:status.into(),detail});}Ok(out)}
#[cfg(test)]mod tests{use super::*;#[test]fn valid(){for s in [r#"{"part":{"nodes":[["id","x"],["a",1],]}}"#,r#"{"a":1 // comment
"b": [1 2 3]}"#,r#"{"x":"// not a comment","y":/* ok */true}"#]{assert!(jbeam(s).is_ok(),"{s}")}}#[test]fn invalid(){for s in [r#"{"a":[1}"#,r#"{"a":}"#,r#"{"a" 1}"#,r#"{"a":1} []"#,r#"{"a":/*"#,r#"{"a":"bad"#]{assert!(jbeam(s).is_err(),"{s}")}}}

// Normalize the validated JBeam dialect to structured values without executing code.
pub(crate) fn parse_jbeam(s:&str)->Result<serde_json::Value,String>{
 jbeam(s)?;
 use serde_json::{Value,Map};
 let b=s.as_bytes();let mut i=0;
 fn ws(b:&[u8],i:&mut usize){loop{while *i<b.len()&&b[*i].is_ascii_whitespace(){*i+=1}if b.get(*i..*i+2)==Some(b"//"){while *i<b.len()&&b[*i]!=b'\n'{*i+=1}}else if b.get(*i..*i+2)==Some(b"/*"){*i+=2;while b.get(*i..*i+2)!=Some(b"*/"){*i+=1}*i+=2}else{break}}}
 fn string(s:&str,i:&mut usize)->Result<String,String>{let b=s.as_bytes();let start=*i;*i+=1;while *i<b.len(){match b[*i]{b'\\'=>*i+=2,b'"'=>{*i+=1;return serde_json::from_str(&s[start..*i]).map_err(|e|e.to_string())},_=>*i+=1}}Err("Texto inválido".into())}
 fn parse(s:&str,i:&mut usize)->Result<Value,String>{let b=s.as_bytes();ws(b,i);match b.get(*i).copied(){Some(b'{')=>{*i+=1;let mut o=Map::new();loop{ws(b,i);if b.get(*i)==Some(&b'}'){*i+=1;return Ok(Value::Object(o))}let k=string(s,i)?;ws(b,i);*i+=1;let v=parse(s,i)?;if o.insert(k.clone(),v).is_some(){return Err(format!("Propiedad duplicada: {k}"))}ws(b,i);if b.get(*i)==Some(&b','){*i+=1}}},Some(b'[')=>{*i+=1;let mut a=vec![];loop{ws(b,i);if b.get(*i)==Some(&b']'){*i+=1;return Ok(Value::Array(a))}a.push(parse(s,i)?);ws(b,i);if b.get(*i)==Some(&b','){*i+=1}}},Some(b'"')=>Ok(Value::String(string(s,i)?)),_=>{let start=*i;while *i<b.len()&&!b[*i].is_ascii_whitespace()&&!b"{}[],:/\"".contains(&b[*i]){*i+=1}serde_json::from_str(&s[start..*i]).map_err(|e|e.to_string())}}}
 parse(s,&mut i)
}
#[cfg(test)]mod structured_tests{use super::*;#[test]fn relaxed_values(){let v=parse_jbeam("{\"a\": [1 2, // comment\n 3,]}").unwrap();assert_eq!(v["a"][1],2);assert!(parse_jbeam("{\"a\":1,\"a\":2}").is_err());}}
