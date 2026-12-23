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
        ])
        .run(tauri::generate_context!())
        .expect("error while running PDFCake");
}
