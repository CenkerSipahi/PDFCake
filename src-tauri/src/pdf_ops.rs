use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
use lopdf::encryption::{EncryptionState, EncryptionVersion, Permissions};
use lopdf::{dictionary, Dictionary, Document, Object, ObjectId, Stream};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;
use tauri_plugin_fs::FsExt;

const INHERITABLE_PAGE_KEYS: &[&[u8]] = &[b"MediaBox", b"CropBox", b"Resources", b"Rotate"];
const APP_DISPLAY_VERSION: &str = env!("CARGO_PKG_VERSION");
static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTransform {
    pub source_page: u32,
    pub rotation: i32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PdfOpResult {
    pub output_path: String,
    pub page_count: u32,
    pub bytes_written: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PdfMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub page_count: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompressResult {
    pub original_bytes: u64,
    pub compressed_bytes: u64,
    pub saved_percent: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OcrResult {
    pub text: String,
    pub engine: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub release_notes: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
}

fn has_pdf_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false)
}

fn output_parent(path: &Path) -> &Path {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

fn validate_no_parent_dir(path: &Path, label: &str) -> Result<(), String> {
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(format!("{label} must not contain parent directory traversal ('..')"));
    }
    Ok(())
}

fn strip_surrounding_quotes(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        return trimmed[1..trimmed.len() - 1].trim();
    }
    trimmed
}

fn percent_decode_utf8(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Normalizes an external file path passed by OS "Open With", CLI args, or `single_instance`.
/// Handles surrounding quotes, `file://` URIs with percent-encoded UTF-8 characters,
/// relative paths (resolved against `cwd`), rejects `..` traversal, and requires `.pdf`.
pub(crate) fn normalize_external_pdf_path(raw: &str, cwd: Option<&str>) -> Option<PathBuf> {
    let unquoted = strip_surrounding_quotes(raw);
    if unquoted.is_empty() {
        return None;
    }

    let cleaned = if unquoted
        .as_bytes()
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case(b"file://"))
    {
        let rest = &unquoted[7..];
        let rest = if rest
            .as_bytes()
            .get(..9)
            .is_some_and(|p| p.eq_ignore_ascii_case(b"localhost"))
            && matches!(rest.as_bytes().get(9), None | Some(b'/'))
        {
            &rest[9..]
        } else {
            rest
        };
        let decoded = percent_decode_utf8(rest);
        // On Windows URIs look like `/C:/Users/...` -> strip leading `/` before drive letter
        #[cfg(windows)]
        let decoded = {
            let b = decoded.as_bytes();
            if b.len() >= 3 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' {
                decoded[1..].to_string()
            } else {
                decoded
            }
        };
        decoded
    } else {
        unquoted.to_string()
    };

    let mut path = PathBuf::from(&cleaned);
    if !path.is_absolute() {
        if let Some(base) = cwd {
            let base_trimmed = strip_surrounding_quotes(base);
            if !base_trimmed.is_empty() {
                path = PathBuf::from(base_trimmed).join(path);
            }
        }
    }

    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return None;
    }
    if !has_pdf_extension(&path) {
        return None;
    }
    Some(path)
}

fn validate_input_path(raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty() {
        return Err("Input path must not be empty".to_string());
    }
    let path = normalize_external_pdf_path(raw, None).ok_or_else(|| {
        let candidate = PathBuf::from(strip_surrounding_quotes(raw));
        if candidate.components().any(|c| matches!(c, Component::ParentDir)) {
            "Input path must not contain parent directory traversal ('..')".to_string()
        } else {
            format!("Input path must have a .pdf extension: {raw}")
        }
    })?;
    #[cfg(unix)]
    {
        let meta = fs::symlink_metadata(&path)
            .map_err(|_| format!("Input file does not exist: {raw}"))?;
        if meta.file_type().is_symlink() {
            return Err(format!("Input path must not be a symbolic link: {raw}"));
        }
        if !meta.is_file() {
            return Err(format!("Input path is not a regular file: {raw}"));
        }
    }
    #[cfg(not(unix))]
    {
        // Reject real Windows symlinks while still allowing OneDrive Files On-Demand
        // cloud placeholders (which report is_symlink() == false and resolve via metadata()).
        if let Ok(sm) = fs::symlink_metadata(&path) {
            if sm.file_type().is_symlink() {
                return Err(format!("Input path must not be a symbolic link: {raw}"));
            }
        }
        let meta = fs::metadata(&path)
            .map_err(|_| format!("Input file does not exist: {raw}"))?;
        if !meta.is_file() {
            return Err(format!("Input path is not a regular file: {raw}"));
        }
    }
    Ok(path)
}

fn validate_output_path(raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty() {
        return Err("Output path must not be empty".to_string());
    }
    let path = PathBuf::from(raw);
    validate_no_parent_dir(&path, "Output path")?;
    if path.file_name().is_none() {
        return Err(format!("Output path must specify a file name: {raw}"));
    }
    if !has_pdf_extension(&path) {
        return Err(format!("Output path must have a .pdf extension: {raw}"));
    }
    let parent = output_parent(&path);
    if !parent.is_dir() {
        return Err(format!(
            "Output parent directory does not exist: '{}'",
            parent.display()
        ));
    }
    match fs::symlink_metadata(&path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(format!("Output path must not be a symbolic link: {raw}"));
            }
            if !meta.is_file() {
                return Err(format!("Output path is not a regular file: {raw}"));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(format!("Failed to inspect output path '{raw}': {e}"));
        }
    }
    Ok(path)
}

fn ensure_scope_allowed(app: &AppHandle, path: &Path, label: &str) -> Result<(), String> {
    if !app.fs_scope().is_allowed(path) {
        return Err(format!(
            "{label} is outside the allowed filesystem scope: '{}'",
            path.display()
        ));
    }
    Ok(())
}

fn load_pdf(path: &Path) -> Result<Document, String> {
    let doc = Document::load(path)
        .map_err(|e| format!("Failed to load PDF '{}': {e}", path.display()))?;
    if !matches!(doc.trailer.get(b"Encrypt"), Ok(Object::Null) | Err(_)) {
        return Err(format!("Encrypted PDFs are not supported: '{}'", path.display()));
    }
    Ok(doc)
}

fn create_unique_temp_file(parent: &Path, file_name: &str) -> Result<(PathBuf, File), String> {
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    for _ in 0..32 {
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{file_name}.pdfcake.{pid}.{nanos}.{seq}.tmp"));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => return Ok((candidate, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "Failed to create temporary file '{}': {e}",
                    candidate.display()
                ));
            }
        }
    }

    Err("Failed to allocate a unique temporary PDF file after 32 attempts".to_string())
}

fn save_atomically(doc: &mut Document, output_path: &Path) -> Result<u64, String> {
    let parent = output_parent(output_path);
    let file_name = output_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("Invalid output file name: '{}'", output_path.display()))?;
    let (tmp_path, mut file) = create_unique_temp_file(parent, file_name)?;

    let write_result = (|| -> Result<(), String> {
        doc.save_to(&mut file)
            .map_err(|e| format!("Failed to serialize PDF: {e}"))?;
        file.flush()
            .map_err(|e| format!("Failed to flush temporary PDF file: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("Failed to sync temporary PDF file: {e}"))?;
        Ok(())
    })();
    drop(file);

    if let Err(err) = write_result {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    if let Err(e) = fs::rename(&tmp_path, output_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to move output PDF to '{}': {e}", output_path.display()));
    }

    fs::metadata(output_path)
        .map(|meta| meta.len())
        .map_err(|e| format!("Failed to stat output PDF '{}': {e}", output_path.display()))
}

fn resolve_object<'a>(doc: &'a Document, obj: &'a Object) -> Option<&'a Object> {
    let mut current = obj;
    for _ in 0..8 {
        match current {
            Object::Reference(id) => current = doc.get_object(*id).ok()?,
            other => return Some(other),
        }
    }
    None
}

fn collect_inherited_attrs(doc: &Document, page_id: ObjectId) -> BTreeMap<Vec<u8>, Object> {
    let mut inherited = BTreeMap::new();
    let mut visited = BTreeSet::new();
    let mut current = Some(page_id);

    while let Some(id) = current {
        if !visited.insert(id) {
            break;
        }
        let Ok(dict) = doc.get_dictionary(id) else {
            break;
        };
        for key in INHERITABLE_PAGE_KEYS {
            if !inherited.contains_key(*key) {
                if let Ok(value) = dict.get(*key) {
                    inherited.insert((*key).to_vec(), value.clone());
                }
            }
        }
        current = match dict.get(b"Parent") {
            Ok(Object::Reference(parent_id)) => Some(*parent_id),
            _ => None,
        };
    }

    inherited
}

fn apply_inherited_attrs(dict: &mut Dictionary, inherited: &BTreeMap<Vec<u8>, Object>) {
    for (key, value) in inherited {
        if dict.get(key).is_err() {
            dict.set(key.clone(), value.clone());
        }
    }
}

fn resolve_rotation(doc: &Document, dict: &Dictionary) -> i64 {
    match dict.get(b"Rotate") {
        Ok(obj) => match resolve_object(doc, obj) {
            Some(Object::Integer(v)) => *v,
            Some(Object::Real(v)) => *v as i64,
            _ => 0,
        },
        Err(_) => 0,
    }
}

fn decode_pdf_string(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_owned(),
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    }
}

fn extract_info_string(doc: &Document, info: &Dictionary, key: &[u8]) -> Option<String> {
    let raw = info.get(key).ok()?;
    let resolved = resolve_object(doc, raw)?;
    match resolved {
        Object::String(bytes, _) => {
            let text = decode_pdf_string(bytes);
            if text.is_empty() {
                None
            } else {
                Some(text)
            }
        }
        _ => None,
    }
}

fn build_document_from_page_plan(
    src_doc: Document,
    page_plan: &[PageTransform],
) -> Result<Document, String> {
    if page_plan.is_empty() {
        return Err("Page plan must contain at least one page".to_string());
    }

    let page_map = src_doc.get_pages();
    if page_map.is_empty() {
        return Err("Source PDF contains no pages".to_string());
    }

    let mut prepared: Vec<(ObjectId, Dictionary)> = Vec::with_capacity(page_plan.len());
    for item in page_plan {
        if item.rotation % 90 != 0 {
            return Err(format!(
                "Rotation must be a multiple of 90 degrees, got {}",
                item.rotation
            ));
        }
        let src_page_id = *page_map.get(&item.source_page).ok_or_else(|| {
            format!(
                "Page {} is out of range (document has {} pages)",
                item.source_page,
                page_map.len()
            )
        })?;
        let mut page_dict = src_doc
            .get_dictionary(src_page_id)
            .map_err(|e| format!("Failed to read page {}: {e}", item.source_page))?
            .clone();
        let inherited = collect_inherited_attrs(&src_doc, src_page_id);
        apply_inherited_attrs(&mut page_dict, &inherited);
        if item.rotation != 0 {
            let existing = resolve_rotation(&src_doc, &page_dict);
            let new_rotation = (existing + i64::from(item.rotation)).rem_euclid(360);
            if new_rotation == 0 {
                page_dict.remove(b"Rotate");
            } else {
                page_dict.set("Rotate", Object::Integer(new_rotation));
            }
        }
        prepared.push((src_page_id, page_dict));
    }

    let mut out = Document::with_version("1.5");
    out.max_id = src_doc.max_id;
    out.objects = src_doc.objects;

    let pages_id = out.new_object_id();
    let mut seen = BTreeSet::new();
    let mut new_page_ids = Vec::with_capacity(prepared.len());

    for (src_page_id, mut page_dict) in prepared {
        page_dict.set("Parent", Object::Reference(pages_id));
        let target_id = if seen.insert(src_page_id) {
            src_page_id
        } else {
            out.new_object_id()
        };
        out.objects.insert(target_id, Object::Dictionary(page_dict));
        new_page_ids.push(target_id);
    }

    let page_count =
        u32::try_from(new_page_ids.len()).map_err(|_| "Too many pages in output PDF".to_string())?;
    let kids = new_page_ids.into_iter().map(Object::Reference).collect();
    out.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => Object::Name(b"Pages".to_vec()),
            "Kids" => Object::Array(kids),
            "Count" => Object::Integer(i64::from(page_count)),
        }),
    );

    let catalog_id = out.add_object(dictionary! {
        "Type" => Object::Name(b"Catalog".to_vec()),
        "Pages" => Object::Reference(pages_id),
    });
    out.trailer.set("Root", Object::Reference(catalog_id));

    out.prune_objects();
    out.renumber_objects();
    out.compress();

    Ok(out)
}

fn merge_pdfs_core(
    validated_inputs: &[PathBuf],
    out_path: &Path,
    output_path: String,
) -> Result<PdfOpResult, String> {
    if validated_inputs.is_empty() {
        return Err("At least one input PDF is required".to_string());
    }

    let mut merged = Document::with_version("1.5");
    let mut next_id: u32 = 1;
    let mut all_page_ids: Vec<ObjectId> = Vec::new();

    for path in validated_inputs {
        let mut doc = load_pdf(path)?;
        if doc.get_pages().is_empty() {
            return Err(format!("Input PDF contains no pages: '{}'", path.display()));
        }

        doc.renumber_objects_with(next_id);
        next_id = next_id
            .max(doc.max_id)
            .checked_add(1)
            .ok_or_else(|| "PDF object ID space exhausted".to_string())?;

        let pages = doc.get_pages();
        let inherited_per_page: Vec<(ObjectId, BTreeMap<Vec<u8>, Object>)> = pages
            .into_values()
            .map(|page_id| (page_id, collect_inherited_attrs(&doc, page_id)))
            .collect();

        for (page_id, inherited) in inherited_per_page {
            if let Ok(Object::Dictionary(page_dict)) = doc.get_object_mut(page_id) {
                apply_inherited_attrs(page_dict, &inherited);
            }
            all_page_ids.push(page_id);
        }

        merged.objects.extend(doc.objects);
    }

    let page_count =
        u32::try_from(all_page_ids.len()).map_err(|_| "Too many pages in merged PDF".to_string())?;
    merged.max_id = next_id.saturating_sub(1);
    let pages_id = merged.new_object_id();

    for &page_id in &all_page_ids {
        if let Ok(Object::Dictionary(page_dict)) = merged.get_object_mut(page_id) {
            page_dict.set("Parent", Object::Reference(pages_id));
        }
    }

    let kids = all_page_ids.into_iter().map(Object::Reference).collect();
    merged.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => Object::Name(b"Pages".to_vec()),
            "Kids" => Object::Array(kids),
            "Count" => Object::Integer(i64::from(page_count)),
        }),
    );

    let catalog_id = merged.add_object(dictionary! {
        "Type" => Object::Name(b"Catalog".to_vec()),
        "Pages" => Object::Reference(pages_id),
    });
    merged.trailer.set("Root", Object::Reference(catalog_id));

    merged.prune_objects();
    merged.renumber_objects();
    merged.compress();

    let bytes_written = save_atomically(&mut merged, out_path)?;
    Ok(PdfOpResult {
        output_path,
        page_count,
        bytes_written,
    })
}

fn transform_pages_core(
    in_path: &Path,
    page_plan: &[PageTransform],
    out_path: &Path,
    output_path: String,
) -> Result<PdfOpResult, String> {
    let src_doc = load_pdf(in_path)?;
    let mut out_doc = build_document_from_page_plan(src_doc, page_plan)?;
    let page_count =
        u32::try_from(out_doc.get_pages().len()).map_err(|_| "Too many pages in output PDF".to_string())?;
    let bytes_written = save_atomically(&mut out_doc, out_path)?;

    Ok(PdfOpResult {
        output_path,
        page_count,
        bytes_written,
    })
}

fn split_pdf_core(
    in_path: &Path,
    pages: Vec<u32>,
    out_path: &Path,
    output_path: String,
) -> Result<PdfOpResult, String> {
    if pages.is_empty() {
        return Err("At least one page number is required".to_string());
    }
    let page_plan: Vec<PageTransform> = pages
        .into_iter()
        .map(|source_page| PageTransform {
            source_page,
            rotation: 0,
        })
        .collect();
    transform_pages_core(in_path, &page_plan, out_path, output_path)
}

fn get_metadata_core(in_path: &Path) -> Result<PdfMetadata, String> {
    let doc = load_pdf(in_path)?;
    let page_count =
        u32::try_from(doc.get_pages().len()).map_err(|_| "Too many pages in PDF".to_string())?;

    let info_dict = match doc.trailer.get(b"Info") {
        Ok(obj) => match resolve_object(&doc, obj) {
            Some(Object::Dictionary(dict)) => Some(dict),
            _ => None,
        },
        Err(_) => None,
    };

    let (title, author, subject, keywords, creator, producer) = match info_dict {
        Some(info) => (
            extract_info_string(&doc, info, b"Title"),
            extract_info_string(&doc, info, b"Author"),
            extract_info_string(&doc, info, b"Subject"),
            extract_info_string(&doc, info, b"Keywords"),
            extract_info_string(&doc, info, b"Creator"),
            extract_info_string(&doc, info, b"Producer"),
        ),
        None => (None, None, None, None, None, None),
    };

    Ok(PdfMetadata {
        title,
        author,
        subject,
        keywords,
        creator,
        producer,
        page_count,
    })
}

fn strip_metadata_from_doc(doc: &mut Document) {
    let page_ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
    doc.trailer.remove(b"Info");

    if let Ok(Object::Reference(catalog_id)) = doc.trailer.get(b"Root") {
        let catalog_id = *catalog_id;
        if let Ok(Object::Dictionary(catalog)) = doc.get_object_mut(catalog_id) {
            catalog.remove(b"Metadata");
        }
    }

    for page_id in page_ids {
        if let Ok(Object::Dictionary(page_dict)) = doc.get_object_mut(page_id) {
            page_dict.remove(b"Metadata");
        }
    }
}

fn strip_metadata_core(
    in_path: &Path,
    out_path: &Path,
    output_path: String,
) -> Result<PdfOpResult, String> {
    let mut doc = load_pdf(in_path)?;
    strip_metadata_from_doc(&mut doc);

    doc.prune_objects();
    doc.renumber_objects();
    doc.compress();

    let page_count =
        u32::try_from(doc.get_pages().len()).map_err(|_| "Too many pages in output PDF".to_string())?;
    let bytes_written = save_atomically(&mut doc, out_path)?;

    Ok(PdfOpResult {
        output_path,
        page_count,
        bytes_written,
    })
}

fn compress_pdf_core(
    in_path: &Path,
    out_path: &Path,
    profile: &str,
) -> Result<CompressResult, String> {
    let normalized = profile.trim().to_ascii_lowercase();
    if !matches!(normalized.as_str(), "web" | "balanced" | "print") {
        return Err(format!("Unsupported compression profile: '{profile}'"));
    }

    let original_bytes = fs::metadata(in_path)
        .map(|m| m.len())
        .map_err(|e| format!("Failed to stat input PDF '{}': {e}", in_path.display()))?;

    let mut doc = load_pdf(in_path)?;
    if normalized == "web" {
        strip_metadata_from_doc(&mut doc);
    }

    doc.prune_objects();
    doc.delete_zero_length_streams();
    doc.renumber_objects();
    doc.compress();

    let compressed_bytes = save_atomically(&mut doc, out_path)?;
    let saved_percent = if original_bytes > 0 && compressed_bytes < original_bytes {
        (((original_bytes - compressed_bytes) as f64 / original_bytes as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    Ok(CompressResult {
        original_bytes,
        compressed_bytes,
        saved_percent,
    })
}

fn encrypt_pdf_core(
    in_path: &Path,
    out_path: &Path,
    user_password: &str,
    owner_password: &str,
) -> Result<(), String> {
    if user_password.trim().is_empty() {
        return Err("User password must not be empty".to_string());
    }
    let effective_owner = if owner_password.trim().is_empty() {
        user_password
    } else {
        owner_password
    };

    let mut doc = load_pdf(in_path)?;
    if doc.version.as_str() < "1.7" {
        doc.version = "1.7".to_string();
    }

    let mut key = [0u8; 32];
    getrandom::fill(&mut key).map_err(|e| format!("Failed to generate encryption key: {e}"))?;

    if doc.trailer.get(b"ID").is_err() {
        let mut id_bytes = [0u8; 16];
        getrandom::fill(&mut id_bytes)
            .map_err(|e| format!("Failed to generate PDF document ID: {e}"))?;
        let id_obj = Object::String(id_bytes.to_vec(), lopdf::StringFormat::Hexadecimal);
        doc.trailer
            .set(b"ID", Object::Array(vec![id_obj.clone(), id_obj]));
    }

    let mut crypt_filters: BTreeMap<Vec<u8>, Arc<dyn CryptFilter>> = BTreeMap::new();
    crypt_filters.insert(b"StdCF".to_vec(), Arc::new(Aes256CryptFilter));

    let state = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters,
        file_encryption_key: &key,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: effective_owner,
        user_password,
        permissions: Permissions::default(),
    })
    .map_err(|e| format!("Failed to initialize AES-256 encryption state: {e}"))?;

    doc.encrypt(&state)
        .map_err(|e| format!("Failed to encrypt PDF: {e}"))?;

    let _ = save_atomically(&mut doc, out_path)?;
    Ok(())
}

fn decrypt_pdf_core(in_path: &Path, out_path: &Path, password: &str) -> Result<(), String> {
    let probe = Document::load(in_path)
        .map_err(|e| format!("Failed to load PDF '{}': {e}", in_path.display()))?;

    if !probe.is_encrypted() {
        return Err("PDF is not encrypted".to_string());
    }

    let mut doc = Document::load_with_password(in_path, password).map_err(|e| {
        let msg = e.to_string();
        let lower = msg.to_ascii_lowercase();
        if lower.contains("password") || lower.contains("invalidpassword") || lower.contains("incorrect") {
            "Incorrect password".to_string()
        } else {
            format!("Failed to decrypt PDF: {msg}")
        }
    })?;

    if doc.is_encrypted() {
        doc.decrypt(password).map_err(|e| {
            let msg = e.to_string();
            if msg.to_ascii_lowercase().contains("password") {
                "Incorrect password".to_string()
            } else {
                format!("Failed to decrypt PDF: {msg}")
            }
        })?;
    }

    doc.renumber_objects();
    let _ = save_atomically(&mut doc, out_path)?;
    Ok(())
}

#[tauri::command]
pub fn merge_pdfs(
    app: AppHandle,
    input_paths: Vec<String>,
    output_path: String,
) -> Result<PdfOpResult, String> {
    if input_paths.is_empty() {
        return Err("At least one input PDF is required".to_string());
    }
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;

    let mut validated_inputs = Vec::with_capacity(input_paths.len());
    for raw in &input_paths {
        let path = validate_input_path(raw)?;
        ensure_scope_allowed(&app, &path, "Input path")?;
        validated_inputs.push(path);
    }

    merge_pdfs_core(&validated_inputs, &out_path, output_path)
}

#[tauri::command]
pub fn split_pdf(
    app: AppHandle,
    input_path: String,
    pages: Vec<u32>,
    output_path: String,
) -> Result<PdfOpResult, String> {
    let in_path = validate_input_path(&input_path)?;
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;

    split_pdf_core(&in_path, pages, &out_path, output_path)
}

#[tauri::command]
pub fn transform_pages(
    app: AppHandle,
    input_path: String,
    page_plan: Vec<PageTransform>,
    output_path: String,
) -> Result<PdfOpResult, String> {
    let in_path = validate_input_path(&input_path)?;
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;

    transform_pages_core(&in_path, &page_plan, &out_path, output_path)
}

#[tauri::command]
pub fn get_metadata(app: AppHandle, input_path: String) -> Result<PdfMetadata, String> {
    let in_path = validate_input_path(&input_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;

    get_metadata_core(&in_path)
}

#[tauri::command]
pub fn strip_metadata(
    app: AppHandle,
    input_path: String,
    output_path: String,
) -> Result<PdfOpResult, String> {
    let in_path = validate_input_path(&input_path)?;
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;

    strip_metadata_core(&in_path, &out_path, output_path)
}

#[tauri::command]
pub fn compress_pdf(
    app: AppHandle,
    input_path: String,
    output_path: String,
    profile: String,
) -> Result<CompressResult, String> {
    let in_path = validate_input_path(&input_path)?;
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;

    compress_pdf_core(&in_path, &out_path, &profile)
}

#[tauri::command]
pub fn encrypt_pdf(
    app: AppHandle,
    input_path: String,
    output_path: String,
    user_password: String,
    owner_password: String,
) -> Result<(), String> {
    let in_path = validate_input_path(&input_path)?;
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;

    encrypt_pdf_core(&in_path, &out_path, &user_password, &owner_password)
}

#[tauri::command]
pub fn decrypt_pdf(
    app: AppHandle,
    input_path: String,
    output_path: String,
    password: String,
) -> Result<(), String> {
    let in_path = validate_input_path(&input_path)?;
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;

    decrypt_pdf_core(&in_path, &out_path, &password)
}

#[tauri::command]
pub fn run_ocr_local(png_bytes: Vec<u8>, lang: String) -> Result<OcrResult, String> {
    let safe_lang = match lang.trim() {
        "eng" => "eng",
        "tur" => "tur",
        "tur+eng" | "eng+tur" => "tur+eng",
        _ => return Err(format!("Unsupported OCR language: '{lang}'")),
    };
    if png_bytes.is_empty() {
        return Err("OCR image input is empty".to_string());
    }

    let tmp_dir = std::env::temp_dir();
    let (tmp_path, mut tmp_file) = create_unique_temp_file(&tmp_dir, "pdfcake_ocr.png")?;
    if let Err(e) = tmp_file.write_all(&png_bytes).and_then(|_| tmp_file.flush()) {
        drop(tmp_file);
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to write temporary OCR image: {e}"));
    }
    drop(tmp_file);

    let output = Command::new("tesseract")
        .arg(&tmp_path)
        .arg("stdout")
        .arg("-l")
        .arg(safe_lang)
        .arg("--oem")
        .arg("1")
        .arg("--psm")
        .arg("3")
        .output();

    let _ = fs::remove_file(&tmp_path);

    match output {
        Ok(out) if out.status.success() => Ok(OcrResult {
            text: String::from_utf8_lossy(&out.stdout).trim().to_string(),
            engine: "tesseract-cli".to_string(),
        }),
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr);
            Err(format!("Tesseract OCR failed: {}", stderr.trim()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err("TESSERACT_NOT_FOUND".to_string()),
        Err(e) => Err(format!("Failed to run tesseract: {e}")),
    }
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64, u64)> {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    let core = cleaned.split('-').next()?.split('+').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let build = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch, build))
}

fn is_newer_semver(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateInfo, String> {
    let current = APP_DISPLAY_VERSION.to_string();
    let fallback_url = "https://github.com/CenkerSipahi/PDFCake/releases".to_string();

    let client = reqwest::Client::builder()
        .user_agent(format!("PDFCake/{current}"))
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {e}"))?;

    let resp = client
        .get("https://api.github.com/repos/CenkerSipahi/PDFCake/releases/latest")
        .send()
        .await;

    let Ok(response) = resp else {
        return Ok(UpdateInfo {
            current_version: current.clone(),
            latest_version: current,
            has_update: false,
            release_url: fallback_url,
            release_notes: "Could not reach GitHub Releases (offline or rate-limited).".to_string(),
            download_url: None,
            asset_name: None,
        });
    };

    if !response.status().is_success() {
        return Ok(UpdateInfo {
            current_version: current.clone(),
            latest_version: current,
            has_update: false,
            release_url: fallback_url,
            release_notes: format!("GitHub Releases returned HTTP {}.", response.status().as_u16()),
            download_url: None,
            asset_name: None,
        });
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Invalid GitHub release JSON: {e}"))?;
    let tag = body
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or(&current)
        .to_string();
    let html_url = body
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(&fallback_url)
        .to_string();
    let notes = body
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .chars()
        .take(2000)
        .collect::<String>();

    let (download_url, asset_name) = pick_release_asset(&body);

    let has_update = is_newer_semver(&current, &tag);
    Ok(UpdateInfo {
        current_version: current,
        latest_version: tag.trim_start_matches(['v', 'V']).to_string(),
        has_update,
        release_url: html_url,
        release_notes: notes,
        download_url,
        asset_name,
    })
}

fn pick_release_asset(body: &serde_json::Value) -> (Option<String>, Option<String>) {
    let Some(assets) = body.get("assets").and_then(|v| v.as_array()) else {
        return (None, None);
    };

    #[cfg(target_os = "windows")]
    let priorities = ["-setup.exe", ".msi", ".exe"];
    #[cfg(target_os = "macos")]
    let priorities = [".dmg"];
    #[cfg(target_os = "linux")]
    let priorities = [".AppImage", ".deb", ".rpm"];

    for suffix in priorities {
        let suffix_lower = suffix.to_ascii_lowercase();
        for asset in assets {
            let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let url = asset.get("browser_download_url").and_then(|v| v.as_str()).unwrap_or("");
            if !name.is_empty()
                && url.starts_with("https://github.com/CenkerSipahi/PDFCake/releases/download/")
                && name.to_ascii_lowercase().ends_with(&suffix_lower)
            {
                return (Some(url.to_string()), Some(name.to_string()));
            }
        }
    }
    (None, None)
}

#[tauri::command]
pub async fn download_and_install_update(
    app: tauri::AppHandle,
    url: String,
    filename: String,
) -> Result<String, String> {
    if !url.starts_with("https://github.com/CenkerSipahi/PDFCake/releases/download/") {
        return Err("Refused untrusted update download URL.".to_string());
    }
    let safe_name = Path::new(&filename)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid update installer filename.".to_string())?
        .to_string();
    let lower = safe_name.to_ascii_lowercase();
    let allowed = lower.ends_with(".exe")
        || lower.ends_with(".msi")
        || lower.ends_with(".dmg")
        || lower.ends_with(".appimage")
        || lower.ends_with(".deb");
    if !allowed {
        return Err("Unsupported installer file extension.".to_string());
    }

    let client = reqwest::Client::builder()
        .user_agent(format!("PDFCake/{}", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Download returned HTTP {}.", resp.status().as_u16()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed reading installer bytes: {e}"))?;

    let dir = std::env::temp_dir().join("PDFCake-Updates");
    fs::create_dir_all(&dir).map_err(|e| format!("Temp dir error: {e}"))?;
    let dest = dir.join(&safe_name);
    fs::write(&dest, &bytes).map_err(|e| format!("Write installer error: {e}"))?;

    #[cfg(target_os = "windows")]
    {
        if lower.ends_with(".msi") {
            Command::new("msiexec").arg("/i").arg(&dest).spawn()
                .map_err(|e| format!("Failed to launch MSI installer: {e}"))?;
        } else {
            Command::new(&dest).spawn()
                .map_err(|e| format!("Failed to launch installer: {e}"))?;
        }
        let dest_str = dest.display().to_string();
        app.exit(0);
        return Ok(dest_str);
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(&dest).spawn()
            .map_err(|e| format!("Failed to open DMG: {e}"))?;
        let _ = app;
        return Ok(dest.display().to_string());
    }

    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(&dest).spawn();
        let _ = app;
        return Ok(dest.display().to_string());
    }
}

#[tauri::command]
pub fn get_startup_files() -> Vec<String> {
    let cwd = std::env::current_dir()
        .ok()
        .map(|p| p.to_string_lossy().into_owned());
    let cwd_opt = cwd.as_deref();
    std::env::args()
        .skip(1)
        .filter_map(|arg| normalize_external_pdf_path(&arg, cwd_opt))
        .filter(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Safely reads any user-selected/recent/external .pdf file from disk as binary IPC,
/// bypassing tauri_plugin_fs dialog-only scope while validating extension and rejecting traversal.
#[tauri::command]
pub fn read_pdf_file(app: AppHandle, path: String) -> Result<tauri::ipc::Response, String> {
    let valid = validate_input_path(&path)?;
    let _ = app.fs_scope().allow_file(&valid);
    let bytes =
        fs::read(&valid).map_err(|e| format!("Failed to read PDF file '{}': {e}", valid.display()))?;
    Ok(tauri::ipc::Response::new(bytes))
}

fn parse_lang_code(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "tr" | "tr-tr" | "turkish" => Some("tr".to_string()),
        "en" | "en-us" | "en-gb" | "english" => Some("en".to_string()),
        _ => None,
    }
}

fn app_config_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("com.cenkersipahi.pdfcake"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(|p| PathBuf::from(p).join("Library/Application Support/com.cenkersipahi.pdfcake"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
            .map(|p| p.join("com.cenkersipahi.pdfcake"))
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageDiffResult {
    pub page: u32,
    pub lines: Vec<DiffLine>,
    pub additions: u32,
    pub deletions: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnboardingState {
    pub walkthrough_version: u32,
    pub palette_onboarded: bool,
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err("Only https:// URLs are allowed.".to_string());
    }
    if trimmed.chars().any(|c| {
        c.is_control()
            || c.is_whitespace()
            || matches!(c, '"' | '\'' | '&' | '|' | ';' | '<' | '>' | '^' | '`')
    }) {
        return Err("URL contains invalid characters.".to_string());
    }

    #[cfg(windows)]
    let status = Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", trimmed])
        .spawn();
    #[cfg(target_os = "macos")]
    let status = Command::new("open").arg(trimmed).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let status = Command::new("xdg-open").arg(trimmed).spawn();

    status
        .map(|_| ())
        .map_err(|e| format!("Failed to open external URL: {e}"))
}

#[tauri::command]
pub fn get_onboarding_state() -> OnboardingState {
    let Some(dir) = app_config_dir() else {
        return OnboardingState::default();
    };
    let Ok(raw) = fs::read_to_string(dir.join("onboarding-state.json")) else {
        return OnboardingState::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

#[tauri::command]
pub fn save_onboarding_state(state: OnboardingState) -> Result<(), String> {
    let dir = app_config_dir().ok_or_else(|| "Unable to resolve app config directory".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config directory: {e}"))?;
    let json = serde_json::to_string_pretty(&state)
        .map_err(|e| format!("Failed to serialize onboarding state: {e}"))?;
    fs::write(dir.join("onboarding-state.json"), json)
        .map_err(|e| format!("Failed to write onboarding state: {e}"))
}

#[tauri::command]
pub fn get_initial_language() -> Option<String> {
    let dir = app_config_dir()?;
    let content = fs::read_to_string(dir.join("install-lang.txt")).ok()?;
    parse_lang_code(&content)
}

fn validate_pack_lang(lang: &str) -> Result<String, String> {
    match lang.trim().to_ascii_lowercase().as_str() {
        "en" => Ok("en".to_string()),
        "tr" => Ok("tr".to_string()),
        other => Err(format!("Unsupported language pack code: '{other}'")),
    }
}

fn locales_dir() -> Option<PathBuf> {
    Some(app_config_dir()?.join("locales"))
}

fn validate_language_pack_json(raw: &str) -> Result<String, String> {
    let parsed: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("Invalid locale JSON: {e}"))?;
    let obj = parsed
        .as_object()
        .ok_or_else(|| "Locale JSON must be a flat object".to_string())?;
    if obj.is_empty() {
        return Err("Locale JSON is empty".to_string());
    }
    for (k, v) in obj {
        if k.trim().is_empty() || !v.is_string() {
            return Err(format!("Invalid locale entry for key '{k}'"));
        }
    }
    serde_json::to_string(obj).map_err(|e| format!("Failed to serialize locale JSON: {e}"))
}

#[tauri::command]
pub fn list_installed_languages() -> Vec<String> {
    let mut langs = BTreeSet::new();
    if let Some(initial) = get_initial_language() {
        langs.insert(initial);
    }
    if let Some(dir) = locales_dir() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        if let Some(code) = parse_lang_code(stem) {
                            langs.insert(code);
                        }
                    }
                }
            }
        }
    }
    langs.into_iter().collect()
}

#[tauri::command]
pub fn load_installed_language_pack(lang: String) -> Result<String, String> {
    let code = validate_pack_lang(&lang)?;
    let dir = locales_dir().ok_or_else(|| "Could not resolve app config directory".to_string())?;
    let file_path = dir.join(format!("{code}.json"));
    let raw = fs::read_to_string(&file_path)
        .map_err(|e| format!("Language pack '{code}' is not installed locally: {e}"))?;
    validate_language_pack_json(&raw)
}

#[tauri::command]
pub async fn download_language_pack(lang: String) -> Result<String, String> {
    let code = validate_pack_lang(&lang)?;
    let url = format!(
        "https://raw.githubusercontent.com/CenkerSipahi/PDFCake/main/locales/{code}.json"
    );
    let client = reqwest::Client::builder()
        .user_agent(format!("PDFCake/{}", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to reach GitHub ({url}): {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "GitHub returned HTTP {} for language pack '{code}'",
            resp.status().as_u16()
        ));
    }
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read language pack body: {e}"))?;
    let clean = validate_language_pack_json(&body)?;

    let dir = locales_dir().ok_or_else(|| "Could not resolve app config directory".to_string())?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create locales directory: {e}"))?;
    let target = dir.join(format!("{code}.json"));
    fs::write(&target, clean.as_bytes())
        .map_err(|e| format!("Failed to write language pack '{code}': {e}"))?;

    Ok(clean)
}

fn to_pdf_ascii(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            'ç' => out.push('c'),
            'Ç' => out.push('C'),
            'ğ' => out.push('g'),
            'Ğ' => out.push('G'),
            'ı' => out.push('i'),
            'İ' => out.push('I'),
            'ö' => out.push('o'),
            'Ö' => out.push('O'),
            'ş' => out.push('s'),
            'Ş' => out.push('S'),
            'ü' => out.push('u'),
            'Ü' => out.push('U'),
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            ' ' | '\t' => out.push(' '),
            _ => out.push('?'),
        }
    }
    out
}

fn obj_to_f64(obj: &Object) -> Option<f64> {
    match obj {
        Object::Integer(i) => Some(*i as f64),
        Object::Real(f) => Some(*f as f64),
        _ => None,
    }
}

fn page_mediabox_size(doc: &Document, page_id: ObjectId) -> (f64, f64) {
    let mut curr = Some(page_id);
    while let Some(id) = curr {
        if let Ok(dict) = doc.get_dictionary(id) {
            if let Ok(Object::Array(arr)) = dict.get(b"MediaBox") {
                if arr.len() == 4 {
                    if let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
                        obj_to_f64(&arr[0]),
                        obj_to_f64(&arr[1]),
                        obj_to_f64(&arr[2]),
                        obj_to_f64(&arr[3]),
                    ) {
                        let w = (x1 - x0).abs();
                        let h = (y1 - y0).abs();
                        if w > 1.0 && h > 1.0 {
                            return (w, h);
                        }
                    }
                }
            }
            curr = dict.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
        } else {
            break;
        }
    }
    (595.0, 842.0)
}

fn append_page_content_stream(doc: &mut Document, page_id: ObjectId, ops_bytes: Vec<u8>) -> Result<(), String> {
    let new_stream_id = doc.add_object(Stream::new(dictionary! {}, ops_bytes));
    let existing = doc
        .get_dictionary(page_id)
        .map_err(|e| format!("Page dict missing: {e}"))?
        .get(b"Contents")
        .ok()
        .cloned();

    let next_contents = match existing {
        None => Object::Reference(new_stream_id),
        Some(Object::Reference(r)) => match doc.get_object(r) {
            Ok(Object::Array(arr)) => {
                let mut next = arr.clone();
                next.push(Object::Reference(new_stream_id));
                Object::Array(next)
            }
            _ => Object::Array(vec![Object::Reference(r), Object::Reference(new_stream_id)]),
        },
        Some(Object::Array(mut arr)) => {
            arr.push(Object::Reference(new_stream_id));
            Object::Array(arr)
        }
        Some(_) => Object::Reference(new_stream_id),
    };

    let dict = doc
        .get_dictionary_mut(page_id)
        .map_err(|e| format!("Page dict not mutable: {e}"))?;
    dict.set("Contents", next_contents);
    Ok(())
}

fn ensure_page_font_and_gs(
    doc: &mut Document,
    page_id: ObjectId,
    font_key: &str,
    base_font: &str,
    gs_entry: Option<(&str, f64)>,
) -> Result<(), String> {
    let font_id = doc.add_object(dictionary! {
        "Type" => Object::Name(b"Font".to_vec()),
        "Subtype" => Object::Name(b"Type1".to_vec()),
        "BaseFont" => Object::Name(base_font.as_bytes().to_vec()),
    });
    let gs_id = gs_entry.map(|(_, op)| {
        let clamped = op.clamp(0.05, 1.0);
        doc.add_object(dictionary! {
            "Type" => Object::Name(b"ExtGState".to_vec()),
            "ca" => Object::Real(clamped as f32),
            "CA" => Object::Real(clamped as f32),
        })
    });

    let res_obj = doc
        .get_dictionary(page_id)
        .ok()
        .and_then(|d| d.get(b"Resources").ok().cloned());

    let res_id = match res_obj {
        Some(Object::Reference(r)) => r,
        Some(Object::Dictionary(d)) => {
            let id = doc.add_object(Object::Dictionary(d));
            if let Ok(pd) = doc.get_dictionary_mut(page_id) {
                pd.set("Resources", Object::Reference(id));
            }
            id
        }
        _ => {
            let id = doc.add_object(Object::Dictionary(Dictionary::new()));
            if let Ok(pd) = doc.get_dictionary_mut(page_id) {
                pd.set("Resources", Object::Reference(id));
            }
            id
        }
    };

    let mut font_dict = doc
        .get_dictionary(res_id)
        .ok()
        .and_then(|d| d.get(b"Font").ok().cloned())
        .and_then(|o| match o {
            Object::Dictionary(d) => Some(d),
            Object::Reference(r) => doc.get_dictionary(r).ok().cloned(),
            _ => None,
        })
        .unwrap_or_default();
    font_dict.set(font_key, Object::Reference(font_id));

    let mut gs_dict_opt = None;
    if let (Some((gs_key, _)), Some(gid)) = (gs_entry, gs_id) {
        let mut gsd = doc
            .get_dictionary(res_id)
            .ok()
            .and_then(|d| d.get(b"ExtGState").ok().cloned())
            .and_then(|o| match o {
                Object::Dictionary(d) => Some(d),
                Object::Reference(r) => doc.get_dictionary(r).ok().cloned(),
                _ => None,
            })
            .unwrap_or_default();
        gsd.set(gs_key, Object::Reference(gid));
        gs_dict_opt = Some(gsd);
    }

    let res_mut = doc
        .get_dictionary_mut(res_id)
        .map_err(|e| format!("Resources dict not mutable: {e}"))?;
    res_mut.set("Font", Object::Dictionary(font_dict));
    if let Some(gsd) = gs_dict_opt {
        res_mut.set("ExtGState", Object::Dictionary(gsd));
    }
    Ok(())
}

fn add_watermark_pdf_core(
    in_path: &Path,
    out_path: &Path,
    text: &str,
    opacity: f64,
    angle_deg: f64,
    font_size: f64,
    page_indices: Option<&[u32]>,
) -> Result<u32, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("Watermark text must not be empty".to_string());
    }
    let mut doc = load_pdf(in_path)?;
    let pages = doc.get_pages();
    let total = pages.len() as u32;
    let safe_text = to_pdf_ascii(trimmed);
    let rad = angle_deg.to_radians();
    let cos = rad.cos();
    let sin = rad.sin();
    let fs = font_size.clamp(10.0, 140.0);
    let filter: Option<BTreeSet<u32>> =
        page_indices.filter(|s| !s.is_empty()).map(|s| s.iter().copied().collect());

    for (page_num, page_id) in pages {
        if let Some(ref set) = filter {
            if !set.contains(&page_num) {
                continue;
            }
        }
        let (w, h) = page_mediabox_size(&doc, page_id);
        ensure_page_font_and_gs(
            &mut doc,
            page_id,
            "PDFCakeWmF",
            "Helvetica-Bold",
            Some(("PDFCakeWmGS", opacity)),
        )?;
        let approx_text_w = safe_text.len() as f64 * fs * 0.52;
        let cx = w / 2.0 - (approx_text_w * 0.5 * cos);
        let cy = h / 2.0 - (approx_text_w * 0.5 * sin);
        let ops = format!(
            "q\n/PDFCakeWmGS gs\n0.85 0.36 0.22 rg\nBT\n/PDFCakeWmF {fs:.1} Tf\n{cos:.4} {sin:.4} {nsin:.4} {cos:.4} {cx:.1} {cy:.1} Tm\n({safe_text}) Tj\nET\nQ\n",
            nsin = -sin
        );
        append_page_content_stream(&mut doc, page_id, ops.into_bytes())?;
    }
    let _ = save_atomically(&mut doc, out_path)?;
    Ok(total)
}

#[allow(clippy::too_many_arguments)]
fn add_header_footer_pdf_core(
    in_path: &Path,
    out_path: &Path,
    header_left: &str,
    header_center: &str,
    header_right: &str,
    footer_left: &str,
    footer_center: &str,
    footer_right: &str,
    font_size: f64,
) -> Result<u32, String> {
    let mut doc = load_pdf(in_path)?;
    let pages = doc.get_pages();
    let total = pages.len() as u32;
    let fs = font_size.clamp(6.0, 24.0);
    let margin_x = 36.0;
    let margin_y = 24.0;

    let expand = |tpl: &str, p: u32| -> String {
        to_pdf_ascii(
            &tpl.replace("{page}", &p.to_string())
                .replace("{total}", &total.to_string()),
        )
    };

    for (page_num, page_id) in pages {
        let (w, h) = page_mediabox_size(&doc, page_id);
        ensure_page_font_and_gs(&mut doc, page_id, "PDFCakeHfF", "Helvetica", None)?;
        let mut ops = String::from("q\n0.37 0.39 0.44 rg\nBT\n");
        let items = [
            (expand(header_left, page_num), margin_x, h - margin_y, 0.0),
            (expand(header_center, page_num), w / 2.0, h - margin_y, 0.5),
            (expand(header_right, page_num), w - margin_x, h - margin_y, 1.0),
            (expand(footer_left, page_num), margin_x, margin_y, 0.0),
            (expand(footer_center, page_num), w / 2.0, margin_y, 0.5),
            (expand(footer_right, page_num), w - margin_x, margin_y, 1.0),
        ];
        for (txt, anchor_x, y, align) in items {
            if txt.trim().is_empty() {
                continue;
            }
            let est_w = txt.len() as f64 * fs * 0.5;
            let x = (anchor_x - est_w * align).max(12.0);
            ops.push_str(&format!(
                "/PDFCakeHfF {fs:.1} Tf\n1 0 0 1 {x:.1} {y:.1} Tm\n({txt}) Tj\n"
            ));
        }
        ops.push_str("ET\nQ\n");
        append_page_content_stream(&mut doc, page_id, ops.into_bytes())?;
    }
    let _ = save_atomically(&mut doc, out_path)?;
    Ok(total)
}

fn extract_pdf_text_core(in_path: &Path) -> Result<Vec<String>, String> {
    let doc = load_pdf(in_path)?;
    let pages = doc.get_pages();
    let mut out = Vec::with_capacity(pages.len());
    for page_num in pages.keys() {
        let text = doc.extract_text(&[*page_num]).unwrap_or_default();
        out.push(text.trim().to_string());
    }
    Ok(out)
}

fn compute_lcs_diff(text_a: &str, text_b: &str) -> (Vec<DiffLine>, u32, u32) {
    let a: Vec<&str> = if text_a.is_empty() {
        vec![]
    } else {
        text_a.lines().collect()
    };
    let b: Vec<&str> = if text_b.is_empty() {
        vec![]
    } else {
        text_b.lines().collect()
    };
    let m = a.len();
    let n = b.len();

    // Guard memory for extremely large text pages
    if m * n > 250_000 {
        let mut lines = Vec::with_capacity(m + n);
        for l in &a {
            lines.push(DiffLine { kind: "del".to_string(), text: (*l).to_string() });
        }
        for l in &b {
            lines.push(DiffLine { kind: "add".to_string(), text: (*l).to_string() });
        }
        return (lines, n as u32, m as u32);
    }

    let mut dp = vec![vec![0u32; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    let mut lines = Vec::new();
    let mut i = 0;
    let mut j = 0;
    let mut additions = 0u32;
    let mut deletions = 0u32;
    while i < m && j < n {
        if a[i] == b[j] {
            lines.push(DiffLine { kind: "same".to_string(), text: a[i].to_string() });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            lines.push(DiffLine { kind: "del".to_string(), text: a[i].to_string() });
            deletions += 1;
            i += 1;
        } else {
            lines.push(DiffLine { kind: "add".to_string(), text: b[j].to_string() });
            additions += 1;
            j += 1;
        }
    }
    while i < m {
        lines.push(DiffLine { kind: "del".to_string(), text: a[i].to_string() });
        deletions += 1;
        i += 1;
    }
    while j < n {
        lines.push(DiffLine { kind: "add".to_string(), text: b[j].to_string() });
        additions += 1;
        j += 1;
    }
    (lines, additions, deletions)
}

fn compare_pdfs_core(path_a: &Path, path_b: &Path) -> Result<Vec<PageDiffResult>, String> {
    let pages_a = extract_pdf_text_core(path_a)?;
    let pages_b = extract_pdf_text_core(path_b)?;
    let max_len = pages_a.len().max(pages_b.len());
    let mut out = Vec::with_capacity(max_len);
    for idx in 0..max_len {
        let ta = pages_a.get(idx).map(String::as_str).unwrap_or("");
        let tb = pages_b.get(idx).map(String::as_str).unwrap_or("");
        let (lines, additions, deletions) = compute_lcs_diff(ta, tb);
        out.push(PageDiffResult {
            page: (idx + 1) as u32,
            lines,
            additions,
            deletions,
        });
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub fn add_watermark_pdf(
    app: AppHandle,
    input_path: String,
    output_path: String,
    text: String,
    opacity: f64,
    angle: f64,
    font_size: f64,
    page_indices: Option<Vec<u32>>,
) -> Result<u32, String> {
    let in_path = validate_input_path(&input_path)?;
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;
    add_watermark_pdf_core(
        &in_path,
        &out_path,
        &text,
        opacity,
        angle,
        font_size,
        page_indices.as_deref(),
    )
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub fn add_header_footer_pdf(
    app: AppHandle,
    input_path: String,
    output_path: String,
    header_left: String,
    header_center: String,
    header_right: String,
    footer_left: String,
    footer_center: String,
    footer_right: String,
    font_size: f64,
) -> Result<u32, String> {
    let in_path = validate_input_path(&input_path)?;
    let out_path = validate_output_path(&output_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    ensure_scope_allowed(&app, &out_path, "Output path")?;
    add_header_footer_pdf_core(
        &in_path,
        &out_path,
        &header_left,
        &header_center,
        &header_right,
        &footer_left,
        &footer_center,
        &footer_right,
        font_size,
    )
}

#[tauri::command]
pub fn extract_pdf_text_rust(app: AppHandle, input_path: String) -> Result<Vec<String>, String> {
    let in_path = validate_input_path(&input_path)?;
    ensure_scope_allowed(&app, &in_path, "Input path")?;
    extract_pdf_text_core(&in_path)
}

#[tauri::command]
pub fn compare_pdfs_rust(
    app: AppHandle,
    path_a: String,
    path_b: String,
) -> Result<Vec<PageDiffResult>, String> {
    let a = validate_input_path(&path_a)?;
    let b = validate_input_path(&path_b)?;
    ensure_scope_allowed(&app, &a, "First PDF path")?;
    ensure_scope_allowed(&app, &b, "Second PDF path")?;
    compare_pdfs_core(&a, &b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Stream, StringFormat};

    struct TestDir(PathBuf);

    impl TestDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("pdfcake_test_{name}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("failed to create temp test dir");
            Self(dir)
        }

        fn path(&self, file_name: &str) -> String {
            self.0.join(file_name).to_string_lossy().into_owned()
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_synthetic_pdf(path: &str, page_count: u32, with_metadata: bool) {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => Object::Name(b"Font".to_vec()),
            "Subtype" => Object::Name(b"Type1".to_vec()),
            "BaseFont" => Object::Name(b"Helvetica".to_vec()),
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! {
                "F1" => Object::Reference(font_id),
            },
        });

        let mut kids = Vec::with_capacity(page_count as usize);
        for index in 1..=page_count {
            let content = format!("BT /F1 12 Tf 72 720 Td (Page {index}) Tj ET");
            let content_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
            let page_id = doc.add_object(dictionary! {
                "Type" => Object::Name(b"Page".to_vec()),
                "Parent" => Object::Reference(pages_id),
                "MediaBox" => Object::Array(vec![
                    Object::Integer(0),
                    Object::Integer(0),
                    Object::Integer(612),
                    Object::Integer(792),
                ]),
                "Resources" => Object::Reference(resources_id),
                "Contents" => Object::Reference(content_id),
            });
            kids.push(Object::Reference(page_id));
        }

        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => Object::Name(b"Pages".to_vec()),
                "Kids" => Object::Array(kids),
                "Count" => Object::Integer(i64::from(page_count)),
            }),
        );

        let mut catalog = dictionary! {
            "Type" => Object::Name(b"Catalog".to_vec()),
            "Pages" => Object::Reference(pages_id),
        };

        if with_metadata {
            let xmp = b"<?xpacket begin=''?><x:xmpmeta></x:xmpmeta><?xpacket end='w'?>".to_vec();
            let xmp_id = doc.add_object(Stream::new(
                dictionary! {
                    "Type" => Object::Name(b"Metadata".to_vec()),
                    "Subtype" => Object::Name(b"XML".to_vec()),
                },
                xmp,
            ));
            catalog.set("Metadata", Object::Reference(xmp_id));

            let info_id = doc.add_object(dictionary! {
                "Title" => Object::String(b"PDFCake Spec".to_vec(), StringFormat::Literal),
                "Author" => Object::String(b"Cenker".to_vec(), StringFormat::Literal),
                "Subject" => Object::String(b"Testing".to_vec(), StringFormat::Literal),
                "Keywords" => Object::String(b"pdf, rust, tauri".to_vec(), StringFormat::Literal),
                "Creator" => Object::String(b"PDFCake Test".to_vec(), StringFormat::Literal),
                "Producer" => Object::String(b"lopdf".to_vec(), StringFormat::Literal),
            });
            doc.trailer.set("Info", Object::Reference(info_id));
        }

        let catalog_id = doc.add_object(catalog);
        doc.trailer.set("Root", Object::Reference(catalog_id));
        doc.save(path).expect("failed to write synthetic PDF");
    }

    fn page_rotation(doc: &Document, page_number: u32) -> i64 {
        let pages = doc.get_pages();
        let page_id = *pages.get(&page_number).expect("page not found");
        let dict = doc.get_dictionary(page_id).expect("page dict missing");
        resolve_rotation(doc, dict)
    }

    fn page_text_marker(doc: &Document, page_number: u32) -> String {
        let pages = doc.get_pages();
        let page_id = *pages.get(&page_number).expect("page not found");
        let content_bytes = doc.get_page_content(page_id).expect("content missing");
        String::from_utf8_lossy(&content_bytes).into_owned()
    }

    #[test]
    fn merges_multiple_pdfs() {
        let dir = TestDir::new("merge");
        let a = dir.path("a.pdf");
        let b = dir.path("b.pdf");
        let out = dir.path("merged.pdf");

        write_synthetic_pdf(&a, 2, false);
        write_synthetic_pdf(&b, 3, false);

        let inputs = vec![
            validate_input_path(&a).expect("valid a"),
            validate_input_path(&b).expect("valid b"),
        ];
        let out_path = validate_output_path(&out).expect("valid out");

        let result = merge_pdfs_core(&inputs, &out_path, out.clone()).expect("merge failed");
        assert_eq!(result.page_count, 5);
        assert!(result.bytes_written > 0);

        let merged = Document::load(&out).expect("failed to reload merged PDF");
        assert_eq!(merged.get_pages().len(), 5);
    }

    #[test]
    fn splits_selected_pages() {
        let dir = TestDir::new("split");
        let src = dir.path("src.pdf");
        let out = dir.path("split.pdf");

        write_synthetic_pdf(&src, 4, false);

        let in_path = validate_input_path(&src).expect("valid src");
        let out_path = validate_output_path(&out).expect("valid out");
        let result = split_pdf_core(&in_path, vec![2, 4], &out_path, out.clone()).expect("split failed");
        assert_eq!(result.page_count, 2);

        let split = Document::load(&out).expect("failed to reload split PDF");
        assert_eq!(split.get_pages().len(), 2);
        assert!(page_text_marker(&split, 1).contains("Page 2"));
        assert!(page_text_marker(&split, 2).contains("Page 4"));
    }

    #[test]
    fn transforms_pages_reorder_rotate_delete() {
        let dir = TestDir::new("transform");
        let src = dir.path("src.pdf");
        let out = dir.path("transformed.pdf");

        write_synthetic_pdf(&src, 3, false);

        let plan = vec![
            PageTransform {
                source_page: 3,
                rotation: 90,
            },
            PageTransform {
                source_page: 1,
                rotation: 0,
            },
        ];

        let in_path = validate_input_path(&src).expect("valid src");
        let out_path = validate_output_path(&out).expect("valid out");
        let result = transform_pages_core(&in_path, &plan, &out_path, out.clone()).expect("transform failed");
        assert_eq!(result.page_count, 2);

        let transformed = Document::load(&out).expect("failed to reload transformed PDF");
        assert_eq!(transformed.get_pages().len(), 2);
        assert!(page_text_marker(&transformed, 1).contains("Page 3"));
        assert_eq!(page_rotation(&transformed, 1), 90);
        assert!(page_text_marker(&transformed, 2).contains("Page 1"));
        assert_eq!(page_rotation(&transformed, 2), 0);
    }

    #[test]
    fn reads_and_strips_metadata() {
        let dir = TestDir::new("metadata");
        let src = dir.path("meta.pdf");
        let out = dir.path("stripped.pdf");

        write_synthetic_pdf(&src, 2, true);

        let in_path = validate_input_path(&src).expect("valid src");
        let out_path = validate_output_path(&out).expect("valid out");

        let meta = get_metadata_core(&in_path).expect("get_metadata failed");
        assert_eq!(meta.title.as_deref(), Some("PDFCake Spec"));
        assert_eq!(meta.author.as_deref(), Some("Cenker"));
        assert_eq!(meta.subject.as_deref(), Some("Testing"));
        assert_eq!(meta.keywords.as_deref(), Some("pdf, rust, tauri"));
        assert_eq!(meta.creator.as_deref(), Some("PDFCake Test"));
        assert_eq!(meta.producer.as_deref(), Some("lopdf"));
        assert_eq!(meta.page_count, 2);

        let strip_result = strip_metadata_core(&in_path, &out_path, out.clone()).expect("strip_metadata failed");
        assert_eq!(strip_result.page_count, 2);

        let stripped_meta = get_metadata_core(&out_path).expect("get_metadata after strip failed");
        assert_eq!(stripped_meta.title, None);
        assert_eq!(stripped_meta.author, None);
        assert_eq!(stripped_meta.subject, None);
        assert_eq!(stripped_meta.keywords, None);
        assert_eq!(stripped_meta.creator, None);
        assert_eq!(stripped_meta.producer, None);
        assert_eq!(stripped_meta.page_count, 2);

        let stripped_doc = Document::load(&out).expect("failed to reload stripped PDF");
        assert!(stripped_doc.trailer.get(b"Info").is_err());
        let catalog_id = stripped_doc
            .trailer
            .get(b"Root")
            .and_then(Object::as_reference)
            .expect("missing catalog");
        let catalog = stripped_doc
            .get_dictionary(catalog_id)
            .expect("missing catalog dict");
        assert!(catalog.get(b"Metadata").is_err());
    }

    #[test]
    fn rejects_invalid_paths_and_rotations() {
        let dir = TestDir::new("validation");
        let src = dir.path("src.pdf");
        let non_pdf = dir.path("notes.txt");
        write_synthetic_pdf(&src, 1, false);
        fs::write(&non_pdf, b"plain text").expect("failed to create non-pdf file");

        assert!(validate_output_path("notes.txt").is_err());
        assert!(validate_output_path("../escape.pdf").is_err());
        assert!(validate_output_path(&dir.path("missing_dir/out.pdf")).is_err());
        assert!(validate_input_path("../escape.pdf").is_err());
        assert!(validate_input_path("").is_err());
        assert!(validate_input_path(&non_pdf).is_err());

        let in_path = validate_input_path(&src).expect("valid src");
        let bad_out = dir.path("bad.pdf");
        let bad_out_path = validate_output_path(&bad_out).expect("valid bad_out");
        let err = transform_pages_core(
            &in_path,
            &[PageTransform {
                source_page: 1,
                rotation: 45,
            }],
            &bad_out_path,
            bad_out,
        );
        assert!(err.is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_paths() {
        let dir = TestDir::new("symlink");
        let real_pdf = dir.path("real.pdf");
        let link_in = dir.path("link_in.pdf");
        let link_out = dir.path("link_out.pdf");

        write_synthetic_pdf(&real_pdf, 1, false);
        std::os::unix::fs::symlink(&real_pdf, &link_in).expect("failed to create input symlink");
        std::os::unix::fs::symlink(&real_pdf, &link_out).expect("failed to create output symlink");

        assert!(validate_input_path(&link_in).is_err());
        assert!(validate_output_path(&link_out).is_err());
    }

    #[test]
    fn compresses_pdf_profiles_and_strips_web_metadata() {
        let dir = TestDir::new("compress");
        let src = dir.path("src.pdf");
        let out_web = dir.path("out_web.pdf");
        let out_bal = dir.path("out_bal.pdf");
        write_synthetic_pdf(&src, 3, true);

        let in_path = validate_input_path(&src).expect("valid src");
        let web_path = validate_output_path(&out_web).expect("valid web out");
        let bal_path = validate_output_path(&out_bal).expect("valid bal out");

        let res_web = compress_pdf_core(&in_path, &web_path, "web").expect("web compress failed");
        assert!(res_web.original_bytes > 0);
        assert!(res_web.compressed_bytes > 0);

        let web_meta = get_metadata_core(&web_path).expect("metadata check failed");
        assert_eq!(web_meta.title, None);
        assert_eq!(web_meta.page_count, 3);

        let res_bal =
            compress_pdf_core(&in_path, &bal_path, "balanced").expect("balanced compress failed");
        assert!(res_bal.compressed_bytes > 0);
        let bal_meta = get_metadata_core(&bal_path).expect("metadata check failed");
        assert_eq!(bal_meta.title.as_deref(), Some("PDFCake Spec"));

        assert!(compress_pdf_core(&in_path, &bal_path, "ultra").is_err());
    }

    #[test]
    fn encrypts_and_decrypts_aes256_round_trip() {
        let dir = TestDir::new("aes256");
        let src = dir.path("plain.pdf");
        let enc = dir.path("encrypted.pdf");
        let dec = dir.path("decrypted.pdf");
        let bad_dec = dir.path("bad_decrypted.pdf");
        write_synthetic_pdf(&src, 2, true);

        let in_path = validate_input_path(&src).expect("valid src");
        let enc_path = validate_output_path(&enc).expect("valid enc");
        let dec_path = validate_output_path(&dec).expect("valid dec");
        let bad_path = validate_output_path(&bad_dec).expect("valid bad_dec");

        encrypt_pdf_core(&in_path, &enc_path, "cake-user-123", "cake-owner-456")
            .expect("encrypt failed");

        let encrypted_doc = Document::load(&enc).expect("failed to load encrypted PDF");
        assert!(encrypted_doc.is_encrypted());

        let wrong_err = decrypt_pdf_core(&enc_path, &bad_path, "wrong-password");
        assert!(wrong_err.is_err());

        decrypt_pdf_core(&enc_path, &dec_path, "cake-user-123").expect("decrypt failed");
        let decrypted_doc = Document::load(&dec).expect("failed to load decrypted PDF");
        assert!(!decrypted_doc.is_encrypted());
        assert_eq!(decrypted_doc.get_pages().len(), 2);
        assert!(page_text_marker(&decrypted_doc, 1).contains("Page 1"));
    }

    #[test]
    fn compares_semver_versions_for_updates() {
        assert!(is_newer_semver("0.2.0", "v0.3.0"));
        assert!(is_newer_semver("0.3.0", "1.0.0"));
        assert!(is_newer_semver("0.3.0", "0.3.1"));
        assert!(is_newer_semver("0.5.8", "v0.5.8.1"));
        assert!(is_newer_semver("0.5.8.1", "v0.5.9"));
        assert!(!is_newer_semver("0.5.8.1", "v0.5.8.1"));
        assert!(!is_newer_semver("0.5.8.1", "v0.5.8"));
        assert!(!is_newer_semver("0.3.0", "v0.3.0"));
        assert!(!is_newer_semver("0.3.0", "v0.2.9"));
        assert!(!is_newer_semver("0.3.0", "invalid"));
    }

    #[test]
    fn normalizes_external_pdf_paths_safely() {
        assert_eq!(
            normalize_external_pdf_path(r#"  "C:\Docs\Rapor.pdf"  "#, None),
            Some(PathBuf::from(r"C:\Docs\Rapor.pdf"))
        );
        assert_eq!(
            normalize_external_pdf_path("file:///C:/Users/Test/a%20b%20%C4%9F.pdf", None),
            Some(PathBuf::from(if cfg!(windows) {
                "C:/Users/Test/a b ğ.pdf"
            } else {
                "/C:/Users/Test/a b ğ.pdf"
            }))
        );
        let rel = normalize_external_pdf_path("docs/file.pdf", Some(r"C:\Work"));
        assert_eq!(rel, Some(PathBuf::from(r"C:\Work").join("docs/file.pdf")));
        // Turkish multi-byte UTF-8 paths must never panic on ASCII prefix slicing
        assert_eq!(
            normalize_external_pdf_path(r"D:\Şişe.pdf", None),
            Some(PathBuf::from(r"D:\Şişe.pdf"))
        );
        assert_eq!(
            normalize_external_pdf_path("çağrı.pdf", None),
            Some(PathBuf::from("çağrı.pdf"))
        );
        assert_eq!(
            normalize_external_pdf_path("file:///Öğütücü.pdf", None),
            Some(PathBuf::from("/Öğütücü.pdf"))
        );
        assert_eq!(normalize_external_pdf_path("../secret.pdf", None), None);
        assert_eq!(normalize_external_pdf_path("file:///C:/a/%2e%2e/b.pdf", None), None);
        assert_eq!(normalize_external_pdf_path(r"C:\Docs\notes.txt", None), None);
        assert_eq!(normalize_external_pdf_path("   ", None), None);
    }

    #[test]
    fn parses_installer_language_codes() {
        assert_eq!(parse_lang_code("tr"), Some("tr".to_string()));
        assert_eq!(parse_lang_code("TR-TR\n"), Some("tr".to_string()));
        assert_eq!(parse_lang_code("Turkish"), Some("tr".to_string()));
        assert_eq!(parse_lang_code("en"), Some("en".to_string()));
        assert_eq!(parse_lang_code("English "), Some("en".to_string()));
        assert_eq!(parse_lang_code("fr"), None);
        assert_eq!(parse_lang_code(""), None);
    }

    #[test]
    fn validates_language_pack_json_payloads() {
        let valid = validate_language_pack_json(r#"{"appName":"PDFCake","close":"Kapat"}"#);
        assert!(valid.is_ok());
        assert!(validate_language_pack_json("{}").is_err());
        assert!(validate_language_pack_json(r#"["a","b"]"#).is_err());
        assert!(validate_language_pack_json(r#"{"a":123}"#).is_err());
        assert!(validate_language_pack_json("not json").is_err());
    }

    #[test]
    fn applies_watermark_header_footer_extracts_text_and_diffs() {
        let dir = TestDir::new("rust_ops_v05");
        let a = dir.path("a.pdf");
        let b = dir.path("b.pdf");
        let wm = dir.path("wm.pdf");
        let hf = dir.path("hf.pdf");

        write_synthetic_pdf(&a, 2, false);
        write_synthetic_pdf(&b, 3, false);

        let ap = validate_input_path(&a).expect("valid a");
        let bp = validate_input_path(&b).expect("valid b");
        let wmp = validate_output_path(&wm).expect("valid wm");
        let hfp = validate_output_path(&hf).expect("valid hf");

        let count_wm = add_watermark_pdf_core(&ap, &wmp, "GIZLI ONAY", 0.22, 45.0, 42.0, Some(&[1]))
            .expect("watermark failed");
        assert_eq!(count_wm, 2);
        let reloaded_wm = Document::load(&wm).expect("reload wm failed");
        assert_eq!(reloaded_wm.get_pages().len(), 2);

        let count_hf = add_header_footer_pdf_core(
            &wmp,
            &hfp,
            "PDFCake",
            "",
            "",
            "",
            "",
            "{page}/{total}",
            9.0,
        )
        .expect("header/footer failed");
        assert_eq!(count_hf, 2);
        let reloaded_hf = Document::load(&hf).expect("reload hf failed");
        assert_eq!(reloaded_hf.get_pages().len(), 2);

        let text_a = extract_pdf_text_core(&ap).expect("extract failed");
        assert_eq!(text_a.len(), 2);
        assert!(text_a[0].contains("Page 1"));

        let diffs = compare_pdfs_core(&ap, &bp).expect("compare failed");
        assert_eq!(diffs.len(), 3);
        assert_eq!(diffs[0].additions, 0);
        assert_eq!(diffs[0].deletions, 0);
        assert!(diffs[2].additions >= 1);
    }
}
