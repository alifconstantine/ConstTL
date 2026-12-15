use consttl_core::{
    HistorySearchHit, HistorySessionDetail, HistorySessionSummary, SubtitleFormat,
    SubtitleTrackMode,
};
use consttl_ffi::{AppRuntime, ExportResult, SaveProviderConfigInput, WorkspaceBootstrap};
use consttl_models::HardwareProfile;
use consttl_providers::ProviderDescriptor;
use tauri::{Manager, State};

#[tauri::command]
fn get_workspace_bootstrap(runtime: State<'_, AppRuntime>) -> Result<WorkspaceBootstrap, String> {
    runtime
        .bootstrap(HardwareProfile {
            total_ram_gb: 16,
            has_discrete_gpu: false,
            is_mobile: false,
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_provider_config(
    runtime: State<'_, AppRuntime>,
    input: SaveProviderConfigInput,
) -> Result<ProviderDescriptor, String> {
    runtime.save_provider_config(input).map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_provider_key(
    runtime: State<'_, AppRuntime>,
    provider_id: String,
) -> Result<ProviderDescriptor, String> {
    runtime
        .clear_provider_key(&provider_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_history(
    runtime: State<'_, AppRuntime>,
    limit: Option<usize>,
) -> Result<Vec<HistorySessionSummary>, String> {
    runtime
        .list_history(limit.unwrap_or(50))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn search_history(
    runtime: State<'_, AppRuntime>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<HistorySearchHit>, String> {
    runtime
        .search_history(&query, limit.unwrap_or(50))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_history_detail(
    runtime: State<'_, AppRuntime>,
    session_id: String,
) -> Result<HistorySessionDetail, String> {
    runtime
        .get_history_detail(&session_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn rename_history(
    runtime: State<'_, AppRuntime>,
    session_id: String,
    title: String,
) -> Result<(), String> {
    runtime
        .rename_history(&session_id, &title)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_history(runtime: State<'_, AppRuntime>, session_id: String) -> Result<(), String> {
    runtime
        .delete_history(&session_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn export_history_subtitles(
    runtime: State<'_, AppRuntime>,
    session_id: String,
    format: SubtitleFormat,
    track: SubtitleTrackMode,
) -> Result<ExportResult, String> {
    runtime
        .export_history_subtitles(&session_id, format, track)
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("consttl"));
            let runtime = AppRuntime::open(data_dir)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            app.manage(runtime);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_workspace_bootstrap,
            save_provider_config,
            clear_provider_key,
            list_history,
            search_history,
            get_history_detail,
            rename_history,
            delete_history,
            export_history_subtitles,
        ])
        .run(tauri::generate_context!())
        .expect("error while running constTL desktop application");
}
