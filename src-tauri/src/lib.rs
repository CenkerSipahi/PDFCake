mod pdf_ops;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
            pdf_ops::get_startup_files,
            pdf_ops::get_initial_language,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PDFCake");
}
