#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod runtime;
mod ai;
mod projects;
mod agent;
mod patch;
mod media;
mod validation;
mod versions;
mod archive;
mod planner;
mod batch;
mod conversation;
mod general_chat;
mod chat_web;
mod chat_vision;
mod chat_zip;
mod chat_dae;
mod beam_log;
mod document_text;
mod evidence;
mod memory;
mod blender;
mod engineering;
mod semantic;
mod powertrain;
mod vehicle_lab;
mod formula;
mod livery;
mod telemetry;
mod adaptive;
mod assembly;
mod setup;
mod job;
mod game;
mod storage;
mod instance;
mod picker;
mod gpu;
mod status;
use std::path::{Path,PathBuf};
use tauri::Manager;
fn workspace(base:&Path)->PathBuf {base.join("ravn-garage-data")}
#[tauri::command]
fn workspace_status()->Result<String,String>{
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;
 let root=workspace(exe.parent().ok_or("No se encontró la carpeta del ejecutable")?);
 std::fs::create_dir_all(&root).map_err(|e|format!("Carpeta no escribible: {e}"))?;
 let info=std::fs::metadata(&root).map_err(|e|e.to_string())?;
 if !info.is_dir(){return Err("Ruta inválida".into());}
 Ok(format!("Espacio local disponible: {}",root.display()))
}
fn main(){let root=match runtime::root(){Ok(p)=>p,Err(e)=>{eprintln!("{e}");return}};let _instance=match instance::InstanceGuard::acquire(&root){Ok(g)=>g,Err(e)=>{show_start_error(&e);return}};tauri::Builder::default().manage(runtime::Runtime::default()).manage(game::Bridge::default()).manage(storage::StorageLock::default()).manage(setup::InstallState::default()).manage(ai::PullState::default()).manage(adaptive::BenchState::default()).setup(|app|{game::monitor(app.handle().clone());Ok(())}).manage(projects::ProjectLock::default()).manage(agent::Pending::default()).manage(batch::BatchPending::default()).manage(conversation::ConversationLock::default()).manage(general_chat::ChatLock::default()).manage(general_chat::Generation::default()).manage(chat_zip::ZipSessions::default()).manage(blender::BlenderLock::default()).invoke_handler(tauri::generate_handler![workspace_status,runtime::hardware,runtime::runtime_start,runtime::runtime_stop,runtime::runtime_status,runtime::runtime_status_ui,ai::model_pull,ai::ai_chat,ai::ai_bench,projects::project_list,projects::project_import,projects::project_files,projects::project_read,agent::propose_edit,agent::apply_edit,agent::history_list,agent::restore_edit,media::preview_asset,validation::validate_project,versions::version_create,versions::version_list,versions::version_restore,archive::project_import_zip,archive::project_create,archive::project_duplicate,planner::plan_project,batch::batch_prepare,batch::batch_apply,general_chat::general_chat_list,general_chat::general_chat_new,general_chat::general_chat_get,general_chat::general_chat_send,general_chat::general_chat_cancel,general_chat::general_chat_attach,chat_zip::chat_zip_pick,chat_zip::chat_zip_evidence,chat_zip::chat_zip_assets,chat_zip::chat_zip_asset,chat_dae::chat_dae_pick,chat_web::general_chat_web,chat_web::general_chat_search,chat_vision::general_chat_picture,beam_log::beam_log_attach,conversation::conversation_history,conversation::conversation_send,conversation::conversation_plan,memory::memory_list,memory::memory_add,blender::blender_status,blender::blender_convert,engineering::engineering_report,engineering::export_vehicle,powertrain::powertrain_inventory,vehicle_lab::vehicle_inventory,formula::formula_save,formula::formula_list,formula::formula_to_memory,livery::livery_inventory,livery::livery_replace,telemetry::telemetry_import,telemetry::telemetry_list,telemetry::telemetry_view,telemetry::telemetry_to_memory,assembly::assembly_plan,adaptive::adaptive_bench,adaptive::adaptive_latest,adaptive::adaptive_progress,adaptive::adaptive_cancel,setup::setup_status,setup::setup_install,game::game_config_get,game::game_config_save,game::game_status,game::game_mode,game::game_workshop,game::game_publish,game::game_launch,game::game_stop,storage::work_save,storage::work_load,storage::storage_usage,storage::storage_recovery,storage::storage_cache,batch::batch_recover,batch::batch_discard,picker::browse_path,setup::setup_packages,setup::setup_progress,setup::setup_download_ollama,setup::setup_download_blender,setup::setup_official_page,ai::model_inventory,ai::model_progress,status::app_status,storage::workshop_save,storage::workshop_load]).build(tauri::generate_context!()).expect("RAVN GARAGE failed").run(|app,event|{if matches!(event,tauri::RunEvent::Exit){game::stop_monitor();if let Err(e)=runtime::stop(&app.state::<runtime::Runtime>()){eprintln!("{e}");}}});}
#[cfg(test)]mod tests{use super::*;#[test]fn workspace_stays_under_base(){assert_eq!(workspace(Path::new("portable")),Path::new("portable").join("ravn-garage-data"));}}

fn show_start_error(message:&str){
 #[cfg(windows)]{#[link(name="user32")]extern "system"{fn MessageBoxW(hwnd:*mut std::ffi::c_void,text:*const u16,title:*const u16,kind:u32)->i32;}let msg:Vec<u16>=message.encode_utf16().chain(Some(0)).collect();let title:Vec<u16>="RAVN GARAGE".encode_utf16().chain(Some(0)).collect();unsafe{MessageBoxW(std::ptr::null_mut(),msg.as_ptr(),title.as_ptr(),0x10);}}
 #[cfg(not(windows))]eprintln!("{message}");
}
