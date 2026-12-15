use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use consttl_audio::AudioDeviceInfo;
use consttl_core::{
    CoreEvent, HistorySearchHit, HistorySessionDetail, HistorySessionSummary, SubtitleFormat,
    SubtitleTrackMode,
};
use consttl_ffi::{
    AppRuntime, ExportResult, SaveProviderConfigInput, StartLiveSessionInput, WorkspaceBootstrap,
};
use consttl_models::HardwareProfile;
use consttl_providers::ProviderDescriptor;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::mpsc;

const EVENT_CHANNEL: &str = "consttl://event";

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
async fn start_live_session(
    app: AppHandle,
    runtime: State<'_, AppRuntime>,
    input: StartLiveSessionInput,
) -> Result<String, String> {
    let (tx, mut rx) = mpsc::channel::<CoreEvent>(256);
    let session_id = runtime
        .start_live_session(input, tx)
        .await
        .map_err(|e| e.to_string())?;

    tauri::async_runtime::spawn(async move {
        while let Some(ev) = rx.recv().await {
            let _ = app.emit(EVENT_CHANNEL, &ev);
        }
    });

    Ok(session_id)
}

#[tauri::command]
async fn push_live_audio_chunk(
    runtime: State<'_, AppRuntime>,
    pcm_base64: String,
) -> Result<(), String> {
    runtime
        .push_live_audio_base64(&pcm_base64)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn stream_live_wav(
    runtime: State<'_, AppRuntime>,
    wav_base64: String,
    realtime_pace: Option<bool>,
) -> Result<(), String> {
    let bytes = BASE64
        .decode(wav_base64.trim())
        .map_err(|_| "invalid base64 WAV payload".to_string())?;
    runtime
        .stream_live_wav(&bytes, realtime_pace.unwrap_or(true))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn stop_live_session(runtime: State<'_, AppRuntime>) -> Result<(), String> {
    runtime.stop_live_session().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn cancel_live_session(runtime: State<'_, AppRuntime>) -> Result<(), String> {
    runtime
        .cancel_live_session()
        .await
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
fn list_audio_devices(runtime: State<'_, AppRuntime>) -> Result<Vec<AudioDeviceInfo>, String> {
    runtime.list_audio_devices().map_err(|e| e.to_string())
}

#[tauri::command]
fn read_session_audio_base64(
    runtime: State<'_, AppRuntime>,
    session_id: String,
    kind: String,
) -> Result<Option<String>, String> {
    runtime
        .read_session_audio_base64(&session_id, &kind)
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
            start_live_session,
            push_live_audio_chunk,
            stream_live_wav,
            stop_live_session,
            cancel_live_session,
            list_history,
            search_history,
            get_history_detail,
            rename_history,
            delete_history,
            list_audio_devices,
            read_session_audio_base64,
            export_history_subtitles,
        ])
        .run(tauri::generate_context!())
        .expect("error while running constTL desktop application");
}
