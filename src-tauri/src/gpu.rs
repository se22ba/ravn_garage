use serde::Serialize;
#[derive(Clone,Serialize,Debug)]pub struct Adapter{pub name:String,pub vendor:String,pub vram_mib:Option<u64>,pub source:String}
fn vendor(id:u32)->&'static str{match id{0x1002|0x1022=>"AMD",0x10de=>"NVIDIA",0x8086=>"Intel",_=>"Otro"}}
#[cfg(windows)]pub fn adapters()->Vec<Adapter>{
 use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1,IDXGIFactory1,DXGI_ADAPTER_FLAG_SOFTWARE};
 let mut out=Vec::new();unsafe{let Ok(factory)=CreateDXGIFactory1::<IDXGIFactory1>() else{return out};for i in 0..64{let Ok(adapter)=factory.EnumAdapters1(i)else{break};let Ok(desc)=adapter.GetDesc1()else{continue};if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32!=0{continue}let end=desc.Description.iter().position(|x|*x==0).unwrap_or(desc.Description.len());let name=String::from_utf16_lossy(&desc.Description[..end]);if name.trim().is_empty(){continue}let bytes=desc.DedicatedVideoMemory as u64;out.push(Adapter{name,vendor:vendor(desc.VendorId).into(),vram_mib:if bytes==0{None}else{Some(bytes/1048576)},source:"DXGI".into()});}}
 out
}
#[cfg(not(windows))]pub fn adapters()->Vec<Adapter>{vec![]}
pub fn best(a:&[Adapter])->Option<&Adapter>{a.iter().max_by_key(|x|x.vram_mib.unwrap_or(0))}
pub fn profile(vram:Option<u64>)->(&'static str,u32){match vram{Some(m) if m>=11000=>("qwen3.5:9b",8192),Some(m) if m>=7000=>("qwen3.5:4b",4096),_=>("qwen3.5:4b",2048)}}
#[cfg(test)]mod tests{use super::*;#[test]fn amd_capacity(){let a=vec![Adapter{name:"Intel integrated".into(),vendor:vendor(0x8086).into(),vram_mib:Some(128),source:"test".into()},Adapter{name:"AMD test".into(),vendor:vendor(0x1002).into(),vram_mib:Some(16384),source:"test".into()}];let g=best(&a).unwrap();assert_eq!(g.vendor,"AMD");assert_eq!(profile(g.vram_mib),("qwen3.5:9b",8192));assert_eq!(vendor(0x10de),"NVIDIA");}}
