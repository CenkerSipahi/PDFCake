mod pdf_ops;

use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            // Focus existing window and forward all valid .pdf arguments as a Vec<String>
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
            let cwd_opt = if cwd.trim().is_empty() {
                None
            } else {
                Some(cwd.as_str())
            };
            let pdf_paths: Vec<String> = args
                .iter()
                .skip(1)
                .filter_map(|arg| pdf_ops::normalize_external_pdf_path(arg, cwd_opt))
                .filter(|p| p.is_file())
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            if !pdf_paths.is_empty() {
                let _ = app.emit("open-external-pdf", pdf_paths);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            pdf_ops::merge_pdfs,
            pdf_ops::split_pdf,
            pdf_ops::transform_pages,
            pdf_ops::get_metadata,
            pdf_ops::strip_metadata,
            pdf_ops::compress_pdf,
            pdf_ops::encrypt_pdf,
            pdf_ops::decrypt_pdf,
            pdf_ops::run_ocr_local,
            pdf_ops::check_for_updates,
            pdf_ops::download_and_install_update,
            pdf_ops::get_startup_files,
            pdf_ops::read_pdf_file,
            pdf_ops::get_initial_language,
            pdf_ops::open_external_url,
            pdf_ops::get_onboarding_state,
            pdf_ops::save_onboarding_state,
            pdf_ops::list_installed_languages,
            pdf_ops::load_installed_language_pack,
            pdf_ops::download_language_pack,
            pdf_ops::add_watermark_pdf,
            pdf_ops::add_header_footer_pdf,
            pdf_ops::extract_pdf_text_rust,
            pdf_ops::compare_pdfs_rust,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PDFCake");
}
