use std::{io,process::{Child,Command,ExitStatus}};
#[cfg(windows)]mod win{
 use std::{ffi::c_void,io,os::windows::io::AsRawHandle,process::Child};
 type Handle=*mut c_void;
 #[repr(C)]struct Basic{per_process:i64,per_job:i64,flags:u32,min_ws:usize,max_ws:usize,active:u32,affinity:usize,priority:u32,scheduling:u32}
 #[repr(C)]struct IoCounters{read_op:u64,write_op:u64,other_op:u64,read_bytes:u64,write_bytes:u64,other_bytes:u64}
 #[repr(C)]struct Extended{basic:Basic,io:IoCounters,process_memory:usize,job_memory:usize,peak_process:usize,peak_job:usize}
 #[link(name="kernel32")]extern "system"{fn CreateJobObjectW(attributes:*mut c_void,name:*const u16)->Handle;fn SetInformationJobObject(job:Handle,class:i32,info:*const c_void,len:u32)->i32;fn AssignProcessToJobObject(job:Handle,process:Handle)->i32;fn CloseHandle(handle:Handle)->i32;}
 pub struct Job(Handle);
 // Job handle is owned exclusively and Win32 handles can move across threads.
 unsafe impl Send for Job{}
 impl Job{pub fn attach(child:&Child)->io::Result<Self>{unsafe{let h=CreateJobObjectW(std::ptr::null_mut(),std::ptr::null());if h.is_null(){return Err(io::Error::last_os_error())}let job=Self(h);let mut info:Extended=std::mem::zeroed();info.basic.flags=0x2000;if SetInformationJobObject(h,9,&info as *const _ as *const c_void,std::mem::size_of::<Extended>() as u32)==0{return Err(io::Error::last_os_error())}if AssignProcessToJobObject(h,child.as_raw_handle() as Handle)==0{return Err(io::Error::last_os_error())}Ok(job)}}}
 impl Drop for Job{fn drop(&mut self){unsafe{CloseHandle(self.0);}}}
}
pub struct OwnedChild{child:Child,#[cfg(windows)]_job:win::Job}
impl OwnedChild{
 pub fn spawn(cmd:&mut Command)->io::Result<Self>{let mut child=cmd.spawn()?;#[cfg(windows)]let job=match win::Job::attach(&child){Ok(j)=>j,Err(e)=>{let _=child.kill();let _=child.wait();return Err(e)}};Ok(Self{child,#[cfg(windows)]_job:job})}
 pub fn try_wait(&mut self)->io::Result<Option<ExitStatus>>{self.child.try_wait()}
 pub fn kill(&mut self)->io::Result<()>{self.child.kill()}
 pub fn wait(&mut self)->io::Result<ExitStatus>{self.child.wait()}
}

#[cfg(all(test,windows))]mod tests{use super::*;#[test]fn owned_child_stops(){let mut cmd=Command::new("cmd.exe");cmd.args(["/d","/c","ping -n 30 127.0.0.1 > nul"]);let mut child=OwnedChild::spawn(&mut cmd).unwrap();assert!(child.try_wait().unwrap().is_none());child.kill().unwrap();child.wait().unwrap();assert!(child.try_wait().unwrap().is_some());}}
