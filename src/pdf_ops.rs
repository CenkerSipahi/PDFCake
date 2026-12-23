use crate::state::{Annotation, AnnotationKind, InteractiveWatermark};
use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
use lopdf::encryption::{EncryptionState, EncryptionVersion, Permissions};
use lopdf::{dictionary, Dictionary, Document, Object, ObjectId, Stream};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const INHERITABLE_PAGE_KEYS: &[&[u8]] = &[b"MediaBox", b"CropBox", b"Resources", b"Rotate"];
static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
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
pub struct CompressResult {
    pub original_bytes: u64,
    pub compressed_bytes: u64,
    pub saved_percent: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PageDiffResult {
    pub page: u32,
    pub lines: Vec<DiffLine>,
    pub additions: u32,
    pub deletions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub release_notes: String,
}

pub fn has_pdf_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false)
}

pub fn validate_input_path(raw: &Path) -> Result<PathBuf, String> {
    if raw.as_os_str().is_empty() {
        return Err("Path is empty".to_string());
    }
    if !has_pdf_extension(raw) {
        return Err("Only .pdf files are allowed".to_string());
    }
    if !raw.is_file() {
        return Err(format!("File not found: {}", raw.display()));
    }
    Ok(raw.to_path_buf())
}

pub fn validate_output_path(raw: &Path) -> Result<PathBuf, String> {
    if raw.as_os_str().is_empty() {
        return Err("Output path is empty".to_string());
    }
    if raw.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("Parent traversal is not permitted".to_string());
    }
    if !has_pdf_extension(raw) {
        return Err("Output must end with .pdf".to_string());
    }
    Ok(raw.to_path_buf())
}

pub fn read_pdf_file(path: &Path) -> Result<Vec<u8>, String> {
    let valid = validate_input_path(path)?;
    fs::read(&valid).map_err(|e| format!("Failed to read PDF: {e}"))
}

fn load_pdf(path: &Path) -> Result<Document, String> {
    Document::load(path).map_err(|e| format!("Failed to load PDF '{}': {e}", path.display()))
}

fn save_atomically(doc: &mut Document, out_path: &Path) -> Result<u64, String> {
    let parent = out_path.parent().unwrap_or_else(|| Path::new("."));
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = parent.join(format!(".pdfcake_{}_{}_{}.tmp", std::process::id(), ts, seq));
    let mut f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)
        .map_err(|e| format!("Failed to create temp file: {e}"))?;
    if let Err(e) = doc.save_to(&mut f).and_then(|_| f.flush()) {
        drop(f);
        let _ = fs::remove_file(&tmp);
        return Err(format!("Failed to write PDF: {e}"));
    }
    drop(f);
    let size = fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if out_path.exists() {
        let _ = fs::remove_file(out_path);
    }
    fs::rename(&tmp, out_path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Failed to finalize PDF: {e}")
    })?;
    Ok(size)
}

fn decode_pdf_text(obj: &Object) -> Option<String> {
    match obj {
        Object::String(bytes, _) => {
            if bytes.starts_with(&[0xFE, 0xFF]) {
                let u16s: Vec<u16> = bytes[2..]
                    .chunks_exact(2)
                    .map(|c| u16::from_be_bytes([c[0], c[1]]))
                    .collect();
                Some(String::from_utf16_lossy(&u16s))
            } else {
                Some(String::from_utf8_lossy(bytes).into_owned())
            }
        }
        _ => None,
    }
}

pub fn get_metadata(path: &Path) -> Result<PdfMetadata, String> {
    let doc = load_pdf(path)?;
    let page_count = doc.get_pages().len() as u32;
    let info_dict = doc
        .trailer
        .get(b"Info")
        .ok()
        .and_then(|o| match o {
            Object::Reference(r) => doc.get_dictionary(*r).ok(),
            Object::Dictionary(d) => Some(d),
            _ => None,
        });
    let field = |k: &[u8]| info_dict.and_then(|d| d.get(k).ok()).and_then(decode_pdf_text);
    Ok(PdfMetadata {
        title: field(b"Title"),
        author: field(b"Author"),
        subject: field(b"Subject"),
        keywords: field(b"Keywords"),
        creator: field(b"Creator"),
        producer: field(b"Producer"),
        page_count,
    })
}

fn strip_metadata_from_doc(doc: &mut Document) {
    doc.trailer.remove(b"Info");
    if let Ok(root_id) = doc.trailer.get(b"Root").and_then(Object::as_reference) {
        if let Ok(cat) = doc.get_dictionary_mut(root_id) {
            cat.remove(b"Metadata");
        }
    }
}

pub fn strip_metadata(in_path: &Path, out_path: &Path) -> Result<u64, String> {
    let mut doc = load_pdf(in_path)?;
    strip_metadata_from_doc(&mut doc);
    save_atomically(&mut doc, out_path)
}

pub fn compress_pdf(in_path: &Path, out_path: &Path, profile: &str) -> Result<CompressResult, String> {
    let original_bytes = fs::metadata(in_path).map(|m| m.len()).unwrap_or(0);
    let mut doc = load_pdf(in_path)?;
    if profile.eq_ignore_ascii_case("web") {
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

pub fn encrypt_pdf(in_path: &Path, out_path: &Path, user_pw: &str, owner_pw: &str) -> Result<(), String> {
    if user_pw.trim().is_empty() {
        return Err("User password must not be empty".to_string());
    }
    let effective_owner = if owner_pw.trim().is_empty() { user_pw } else { owner_pw };
    let mut doc = load_pdf(in_path)?;
    if doc.version.as_str() < "1.7" {
        doc.version = "1.7".to_string();
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).map_err(|e| format!("Key generation failed: {e}"))?;
    if doc.trailer.get(b"ID").is_err() {
        let mut id = [0u8; 16];
        getrandom::fill(&mut id).map_err(|e| format!("ID generation failed: {e}"))?;
        let obj = Object::String(id.to_vec(), lopdf::StringFormat::Hexadecimal);
        doc.trailer.set(b"ID", Object::Array(vec![obj.clone(), obj]));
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
        user_password: user_pw,
        permissions: Permissions::default(),
    })
    .map_err(|e| format!("AES-256 init error: {e}"))?;
    doc.encrypt(&state).map_err(|e| format!("Encrypt error: {e}"))?;
    let _ = save_atomically(&mut doc, out_path)?;
    Ok(())
}

pub fn decrypt_pdf(in_path: &Path, out_path: &Path, password: &str) -> Result<(), String> {
    let probe = load_pdf(in_path)?;
    if !probe.is_encrypted() {
        return Err("PDF is not encrypted".to_string());
    }
    let mut doc = Document::load_with_password(in_path, password)
        .map_err(|e| format!("Incorrect password or decrypt error: {e}"))?;
    if doc.is_encrypted() {
        doc.decrypt(password).map_err(|e| format!("Decrypt failed: {e}"))?;
    }
    doc.renumber_objects();
    let _ = save_atomically(&mut doc, out_path)?;
    Ok(())
}

pub fn merge_pdfs(inputs: &[PathBuf], out_path: &Path) -> Result<u32, String> {
    if inputs.is_empty() {
        return Err("No input PDFs".to_string());
    }
    let mut base = Document::with_version("1.7");
    let mut pages_list = Vec::new();
    let mut max_id = 1u32;

    for path in inputs {
        let mut doc = load_pdf(path)?;
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        let pages = doc.get_pages();
        for (_pnum, pid) in pages {
            // Ensure inherited page attributes exist locally
            let mut inherited = Vec::new();
            for key in INHERITABLE_PAGE_KEYS {
                if let Ok(val) = find_inheritable(&doc, pid, key) {
                    inherited.push((*key, val));
                }
            }
            if let Ok(pd) = doc.get_dictionary_mut(pid) {
                for (k, v) in inherited {
                    if pd.get(k).is_err() {
                        pd.set(k.to_vec(), v);
                    }
                }
            }
            pages_list.push(pid);
        }
        base.objects.extend(doc.objects);
    }

    let pages_id = base.new_object_id();
    let kids: Vec<Object> = pages_list.iter().map(|id| Object::Reference(*id)).collect();
    for pid in &pages_list {
        if let Ok(pd) = base.get_dictionary_mut(*pid) {
            pd.set("Parent", Object::Reference(pages_id));
        }
    }
    let count = kids.len() as u32;
    base.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => Object::Name(b"Pages".to_vec()),
            "Kids" => Object::Array(kids),
            "Count" => Object::Integer(i64::from(count)),
        }),
    );
    let catalog_id = base.add_object(dictionary! {
        "Type" => Object::Name(b"Catalog".to_vec()),
        "Pages" => Object::Reference(pages_id),
    });
    base.trailer.set("Root", Object::Reference(catalog_id));
    base.max_id = max_id.max(base.objects.keys().map(|k| k.0).max().unwrap_or(1) + 1);
    let _ = save_atomically(&mut base, out_path)?;
    Ok(count)
}

fn find_inheritable(doc: &Document, page_id: ObjectId, key: &[u8]) -> Result<Object, ()> {
    let mut curr = Some(page_id);
    while let Some(id) = curr {
        let dict = doc.get_dictionary(id).map_err(|_| ())?;
        if let Ok(obj) = dict.get(key) {
            return Ok(obj.clone());
        }
        curr = dict.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
    }
    Err(())
}

pub fn parse_page_range(raw: &str, max_page: usize) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for part in raw.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((a, b)) = trimmed.split_once('-') {
            let start: u32 = a.trim().parse().map_err(|_| format!("Invalid page '{a}'"))?;
            let end: u32 = b.trim().parse().map_err(|_| format!("Invalid page '{b}'"))?;
            if start == 0 || end < start || end as usize > max_page {
                return Err(format!("Range out of bounds (1..={max_page})"));
            }
            for p in start..=end {
                if seen.insert(p) {
                    out.push(p);
                }
            }
        } else {
            let p: u32 = trimmed.parse().map_err(|_| format!("Invalid page '{trimmed}'"))?;
            if p == 0 || p as usize > max_page {
                return Err(format!("Page {p} out of bounds (1..={max_page})"));
            }
            if seen.insert(p) {
                out.push(p);
            }
        }
    }
    if out.is_empty() {
        return Err("Empty page range".to_string());
    }
    Ok(out)
}

pub fn split_pdf(in_path: &Path, pages: &[u32], out_path: &Path) -> Result<u32, String> {
    let mut doc = load_pdf(in_path)?;
    let all_pages = doc.get_pages();
    let keep: BTreeSet<u32> = pages.iter().copied().collect();
    let to_delete: Vec<u32> = all_pages
        .keys()
        .copied()
        .filter(|p| !keep.contains(p))
        .collect();
    doc.delete_pages(&to_delete);
    doc.prune_objects();
    let remaining = doc.get_pages().len() as u32;
    let _ = save_atomically(&mut doc, out_path)?;
    Ok(remaining)
}

pub fn extract_pdf_text(path: &Path) -> Result<Vec<String>, String> {
    let doc = load_pdf(path)?;
    let pages = doc.get_pages();
    let mut out = Vec::with_capacity(pages.len());
    for p in pages.keys() {
        out.push(doc.extract_text(&[*p]).unwrap_or_default().trim().to_string());
    }
    Ok(out)
}

pub fn compare_pdfs(path_a: &Path, path_b: &Path) -> Result<Vec<PageDiffResult>, String> {
    let pa = extract_pdf_text(path_a)?;
    let pb = extract_pdf_text(path_b)?;
    let max_len = pa.len().max(pb.len());
    let mut results = Vec::with_capacity(max_len);
    for i in 0..max_len {
        let a = pa.get(i).map(String::as_str).unwrap_or("");
        let b = pb.get(i).map(String::as_str).unwrap_or("");
        let (lines, additions, deletions) = compute_lcs_diff(a, b);
        results.push(PageDiffResult {
            page: (i + 1) as u32,
            lines,
            additions,
            deletions,
        });
    }
    Ok(results)
}

fn compute_lcs_diff(text_a: &str, text_b: &str) -> (Vec<DiffLine>, u32, u32) {
    let a: Vec<&str> = if text_a.is_empty() { vec![] } else { text_a.lines().collect() };
    let b: Vec<&str> = if text_b.is_empty() { vec![] } else { text_b.lines().collect() };
    let (m, n) = (a.len(), b.len());
    if m * n > 200_000 {
        let mut lines = Vec::with_capacity(m + n);
        for l in &a { lines.push(DiffLine { kind: "del".into(), text: (*l).into() }); }
        for l in &b { lines.push(DiffLine { kind: "add".into(), text: (*l).into() }); }
        return (lines, n as u32, m as u32);
    }
    let mut dp = vec![vec![0u32; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i][j] = if a[i] == b[j] { dp[i + 1][j + 1] + 1 } else { dp[i + 1][j].max(dp[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut add, mut del) = (0, 0, 0u32, 0u32);
    let mut lines = Vec::new();
    while i < m && j < n {
        if a[i] == b[j] {
            lines.push(DiffLine { kind: "same".into(), text: a[i].into() });
            i += 1; j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            lines.push(DiffLine { kind: "del".into(), text: a[i].into() });
            del += 1; i += 1;
        } else {
            lines.push(DiffLine { kind: "add".into(), text: b[j].into() });
            add += 1; j += 1;
        }
    }
    while i < m { lines.push(DiffLine { kind: "del".into(), text: a[i].into() }); del += 1; i += 1; }
    while j < n { lines.push(DiffLine { kind: "add".into(), text: b[j].into() }); add += 1; j += 1; }
    (lines, add, del)
}

fn to_pdf_ascii(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            'ç' => out.push('c'), 'Ç' => out.push('C'),
            'ğ' => out.push('g'), 'Ğ' => out.push('G'),
            'ı' => out.push('i'), 'İ' => out.push('I'),
            'ö' => out.push('o'), 'Ö' => out.push('O'),
            'ş' => out.push('s'), 'Ş' => out.push('S'),
            'ü' => out.push('u'), 'Ü' => out.push('U'),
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

fn page_mediabox(doc: &Document, page_id: ObjectId) -> (f64, f64) {
    let obj_f = |o: &Object| match o {
        Object::Integer(i) => Some(*i as f64),
        Object::Real(f) => Some(*f as f64),
        _ => None,
    };
    let mut curr = Some(page_id);
    while let Some(id) = curr {
        if let Ok(d) = doc.get_dictionary(id) {
            if let Ok(Object::Array(arr)) = d.get(b"MediaBox") {
                if arr.len() == 4 {
                    if let (Some(x0), Some(y0), Some(x1), Some(y1)) = (obj_f(&arr[0]), obj_f(&arr[1]), obj_f(&arr[2]), obj_f(&arr[3])) {
                        return ((x1 - x0).abs().max(1.0), (y1 - y0).abs().max(1.0));
                    }
                }
            }
            curr = d.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
        } else {
            break;
        }
    }
    (595.0, 842.0)
}

fn ensure_resources(doc: &mut Document, page_id: ObjectId, font_key: &str, base_font: &str, gs_opacity: Option<(&str, f32)>) -> Result<(), String> {
    let font_id = doc.add_object(dictionary! {
        "Type" => Object::Name(b"Font".to_vec()),
        "Subtype" => Object::Name(b"Type1".to_vec()),
        "BaseFont" => Object::Name(base_font.as_bytes().to_vec()),
    });
    let gs_id = gs_opacity.map(|(_, op)| {
        let clamped = op.clamp(0.05, 1.0);
        doc.add_object(dictionary! {
            "Type" => Object::Name(b"ExtGState".to_vec()),
            "ca" => Object::Real(clamped),
            "CA" => Object::Real(clamped),
        })
    });
    let res_obj = doc.get_dictionary(page_id).ok().and_then(|d| d.get(b"Resources").ok().cloned());
    let res_id = match res_obj {
        Some(Object::Reference(r)) => r,
        Some(Object::Dictionary(d)) => {
            let id = doc.add_object(Object::Dictionary(d));
            if let Ok(pd) = doc.get_dictionary_mut(page_id) { pd.set("Resources", Object::Reference(id)); }
            id
        }
        _ => {
            let id = doc.add_object(Object::Dictionary(Dictionary::new()));
            if let Ok(pd) = doc.get_dictionary_mut(page_id) { pd.set("Resources", Object::Reference(id)); }
            id
        }
    };
    let mut fonts = doc.get_dictionary(res_id).ok()
        .and_then(|d| d.get(b"Font").ok().cloned())
        .and_then(|o| match o {
            Object::Dictionary(d) => Some(d),
            Object::Reference(r) => doc.get_dictionary(r).ok().cloned(),
            _ => None,
        }).unwrap_or_default();
    fonts.set(font_key, Object::Reference(font_id));

    let gs_opt = if let (Some((k, _)), Some(gid)) = (gs_opacity, gs_id) {
        let mut gsd = doc.get_dictionary(res_id).ok()
            .and_then(|d| d.get(b"ExtGState").ok().cloned())
            .and_then(|o| match o {
                Object::Dictionary(d) => Some(d),
                Object::Reference(r) => doc.get_dictionary(r).ok().cloned(),
                _ => None,
            }).unwrap_or_default();
        gsd.set(k, Object::Reference(gid));
        Some(gsd)
    } else { None };

    let res = doc.get_dictionary_mut(res_id).map_err(|e| e.to_string())?;
    res.set("Font", Object::Dictionary(fonts));
    if let Some(gsd) = gs_opt { res.set("ExtGState", Object::Dictionary(gsd)); }
    Ok(())
}

fn append_stream(doc: &mut Document, page_id: ObjectId, ops: String) -> Result<(), String> {
    let sid = doc.add_object(Stream::new(dictionary! {}, ops.into_bytes()));
    let existing = doc.get_dictionary(page_id).map_err(|e| e.to_string())?.get(b"Contents").ok().cloned();
    let next = match existing {
        None => Object::Reference(sid),
        Some(Object::Reference(r)) => match doc.get_object(r) {
            Ok(Object::Array(arr)) => {
                let mut cloned = arr.clone();
                cloned.push(Object::Reference(sid));
                Object::Array(cloned)
            }
            _ => Object::Array(vec![Object::Reference(r), Object::Reference(sid)]),
        },
        Some(Object::Array(mut arr)) => { arr.push(Object::Reference(sid)); Object::Array(arr) }
        _ => Object::Reference(sid),
    };
    doc.get_dictionary_mut(page_id).map_err(|e| e.to_string())?.set("Contents", next);
    Ok(())
}

/// Applies placed annotations + optional interactive watermark and saves cleanly to `out_path`.
pub fn save_with_annotations(
    in_path: &Path,
    out_path: &Path,
    annotations: &[Annotation],
    watermark: Option<&InteractiveWatermark>,
    rotations: &[i32],
) -> Result<(), String> {
    let mut doc = load_pdf(in_path)?;
    let pages = doc.get_pages();

    for (page_num, page_id) in pages {
        let p_idx = (page_num - 1) as usize;
        if let Some(&extra_rot) = rotations.get(p_idx) {
            if extra_rot % 360 != 0 {
                let base_rot = find_inheritable(&doc, page_id, b"Rotate")
                    .ok()
                    .and_then(|o| o.as_i64().ok())
                    .unwrap_or(0);
                let final_rot = (base_rot + i64::from(extra_rot)).rem_euclid(360);
                if let Ok(pd) = doc.get_dictionary_mut(page_id) {
                    pd.set("Rotate", Object::Integer(final_rot));
                }
            }
        }

        let (w, h) = page_mediabox(&doc, page_id);
        let page_anns: Vec<&Annotation> = annotations.iter().filter(|a| a.page == p_idx).collect();

        if !page_anns.is_empty() {
            ensure_resources(&mut doc, page_id, "PDFCakeF", "Helvetica-Bold", Some(("PDFCakeGS", 0.35)))?;
            let mut ops = String::new();
            for ann in page_anns {
                let r = ann.color[0] as f32 / 255.0;
                let g = ann.color[1] as f32 / 255.0;
                let b = ann.color[2] as f32 / 255.0;
                let px = ann.x as f64 * w;
                let py = (1.0 - ann.y as f64) * h;
                match &ann.kind {
                    AnnotationKind::HighlightRect { w: nw, h: nh } => {
                        let rw = *nw as f64 * w;
                        let rh = *nh as f64 * h;
                        ops.push_str(&format!(
                            "q\n/PDFCakeGS gs\n{r:.3} {g:.3} {b:.3} rg\n{px:.1} {:.1} {rw:.1} {rh:.1} re f\nQ\n",
                            py - rh
                        ));
                    }
                    AnnotationKind::RedactRect { w: nw, h: nh } => {
                        let rw = *nw as f64 * w;
                        let rh = *nh as f64 * h;
                        ops.push_str(&format!(
                            "q\n0 0 0 rg\n{px:.1} {:.1} {rw:.1} {rh:.1} re f\nQ\n",
                            py - rh
                        ));
                    }
                    AnnotationKind::Freehand { points } => {
                        if points.len() >= 2 {
                            ops.push_str(&format!(
                                "q\n{:.2} w\n1 J 1 j\n{r:.3} {g:.3} {b:.3} RG\n{:.1} {:.1} m\n",
                                ann.thickness.max(1.0),
                                points[0][0] as f64 * w,
                                (1.0 - points[0][1] as f64) * h
                            ));
                            for pt in &points[1..] {
                                ops.push_str(&format!("{:.1} {:.1} l\n", pt[0] as f64 * w, (1.0 - pt[1] as f64) * h));
                            }
                            ops.push_str("S\nQ\n");
                        }
                    }
                    AnnotationKind::Note { text } | AnnotationKind::TextBox { text, .. } => {
                        let fs = match &ann.kind {
                            AnnotationKind::TextBox { font_size, .. } => *font_size as f64,
                            _ => 11.0,
                        };
                        let safe = to_pdf_ascii(text);
                        ops.push_str(&format!(
                            "q\n{r:.3} {g:.3} {b:.3} rg\nBT\n/PDFCakeF {fs:.1} Tf\n1 0 0 1 {px:.1} {py:.1} Tm\n({safe}) Tj\nET\nQ\n"
                        ));
                    }
                }
            }
            if !ops.is_empty() {
                append_stream(&mut doc, page_id, ops)?;
            }
        }

        if let Some(wm) = watermark {
            if wm.active && !wm.is_image && !wm.text.trim().is_empty() {
                ensure_resources(&mut doc, page_id, "PDFCakeWmF", "Helvetica-Bold", Some(("PDFCakeWmGS", wm.opacity)))?;
                let fs = (44.0 * wm.scale).clamp(12.0, 140.0) as f64;
                let safe = to_pdf_ascii(wm.text.trim());
                let rad = (wm.angle as f64).to_radians();
                let (cos, sin) = (rad.cos(), rad.sin());
                let cx = wm.x as f64 * w;
                let cy = (1.0 - wm.y as f64) * h;
                let (r, g, b) = (wm.color[0] as f32 / 255.0, wm.color[1] as f32 / 255.0, wm.color[2] as f32 / 255.0);
                let ops = format!(
                    "q\n/PDFCakeWmGS gs\n{r:.3} {g:.3} {b:.3} rg\nBT\n/PDFCakeWmF {fs:.1} Tf\n{cos:.4} {sin:.4} {nsin:.4} {cos:.4} {cx:.1} {cy:.1} Tm\n({safe}) Tj\nET\nQ\n",
                    nsin = -sin
                );
                append_stream(&mut doc, page_id, ops)?;
            }
        }
    }

    let _ = save_atomically(&mut doc, out_path)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn add_header_footer(
    in_path: &Path,
    out_path: &Path,
    hl: &str, hc: &str, hr: &str,
    fl: &str, fc: &str, fr: &str,
) -> Result<(), String> {
    let mut doc = load_pdf(in_path)?;
    let pages = doc.get_pages();
    let total = pages.len() as u32;
    let expand = |tpl: &str, p: u32| to_pdf_ascii(&tpl.replace("{page}", &p.to_string()).replace("{total}", &total.to_string()));
    for (pnum, pid) in pages {
        let (w, h) = page_mediabox(&doc, pid);
        ensure_resources(&mut doc, pid, "PDFCakeHfF", "Helvetica", None)?;
        let mut ops = String::from("q\n0.35 0.37 0.42 rg\nBT\n");
        for (txt, ax, y, align) in [
            (expand(hl, pnum), 36.0, h - 24.0, 0.0),
            (expand(hc, pnum), w / 2.0, h - 24.0, 0.5),
            (expand(hr, pnum), w - 36.0, h - 24.0, 1.0),
            (expand(fl, pnum), 36.0, 22.0, 0.0),
            (expand(fc, pnum), w / 2.0, 22.0, 0.5),
            (expand(fr, pnum), w - 36.0, 22.0, 1.0),
        ] {
            if txt.trim().is_empty() { continue; }
            let x = (ax - txt.len() as f64 * 4.5 * align).max(12.0);
            ops.push_str(&format!("/PDFCakeHfF 9.0 Tf\n1 0 0 1 {x:.1} {y:.1} Tm\n({txt}) Tj\n"));
        }
        ops.push_str("ET\nQ\n");
        append_stream(&mut doc, pid, ops)?;
    }
    let _ = save_atomically(&mut doc, out_path)?;
    Ok(())
}

pub fn run_ocr_local(png_bytes: &[u8], lang: &str) -> Result<String, String> {
    let safe_lang = match lang.trim() {
        "eng" => "eng",
        "tur" => "tur",
        "tur+eng" | "eng+tur" => "tur+eng",
        _ => return Err("Unsupported OCR language".into()),
    };
    let tmp = std::env::temp_dir().join(format!("pdfcake_ocr_{}.png", std::process::id()));
    let mut f = File::create(&tmp).map_err(|e| e.to_string())?;
    f.write_all(png_bytes).map_err(|e| e.to_string())?;
    drop(f);
    let out = Command::new("tesseract")
        .arg(&tmp)
        .arg("stdout")
        .arg("-l")
        .arg(safe_lang)
        .output();
    let _ = fs::remove_file(&tmp);
    match out {
        Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).trim().to_string()),
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
        Err(_) => Err("Tesseract CLI is not installed on this system. Install Tesseract OCR to use offline OCR.".into()),
    }
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let core = raw.trim().trim_start_matches(['v', 'V']).split('-').next()?;
    let mut parts = core.split('.');
    Some((
        parts.next()?.parse().ok()?,
        parts.next().unwrap_or("0").parse().ok()?,
        parts.next().unwrap_or("0").parse().ok()?,
    ))
}

pub fn check_for_updates() -> UpdateInfo {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let fallback_url = "https://github.com/CenkerSipahi/PDFCake/releases".to_string();
    let client = match reqwest::blocking::Client::builder()
        .user_agent(format!("PDFCake/{current}"))
        .timeout(std::time::Duration::from_secs(8))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return UpdateInfo {
                current_version: current.clone(),
                latest_version: current,
                has_update: false,
                release_url: fallback_url,
                release_notes: format!("HTTP init failed: {e}"),
            };
        }
    };
    let Ok(resp) = client
        .get("https://api.github.com/repos/CenkerSipahi/PDFCake/releases/latest")
        .send()
    else {
        return UpdateInfo {
            current_version: current.clone(),
            latest_version: current,
            has_update: false,
            release_url: fallback_url,
            release_notes: "Could not reach GitHub Releases (offline or private repo).".into(),
        };
    };
    if !resp.status().is_success() {
        return UpdateInfo {
            current_version: current.clone(),
            latest_version: current,
            has_update: false,
            release_url: fallback_url,
            release_notes: format!("GitHub returned HTTP {}.", resp.status().as_u16()),
        };
    }
    let Ok(body) = resp.json::<serde_json::Value>() else {
        return UpdateInfo {
            current_version: current.clone(),
            latest_version: current,
            has_update: false,
            release_url: fallback_url,
            release_notes: "Invalid GitHub JSON response.".into(),
        };
    };
    let tag = body.get("tag_name").and_then(|v| v.as_str()).unwrap_or(&current).to_string();
    let url = body.get("html_url").and_then(|v| v.as_str()).unwrap_or(&fallback_url).to_string();
    let notes = body.get("body").and_then(|v| v.as_str()).unwrap_or("").chars().take(1500).collect();
    let has_update = matches!((parse_semver(&current), parse_semver(&tag)), (Some(c), Some(l)) if l > c);
    UpdateInfo {
        current_version: current,
        latest_version: tag.trim_start_matches(['v', 'V']).to_string(),
        has_update,
        release_url: url,
        release_notes: notes,
    }
}

pub fn download_language_pack(code: &str) -> Result<std::collections::HashMap<String, String>, String> {
    let lang = crate::i18n::parse_lang_code(code).ok_or_else(|| "Unsupported language code".to_string())?;
    let url = format!("https://raw.githubusercontent.com/CenkerSipahi/PDFCake/main/locales/{lang}.json");
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("PDFCake/{}", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client.get(&url).send().map_err(|e| format!("Network error: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub returned HTTP {}", resp.status().as_u16()));
    }
    let body = resp.text().map_err(|e| e.to_string())?;
    let map: std::collections::HashMap<String, String> =
        serde_json::from_str(&body).map_err(|e| format!("Invalid JSON pack: {e}"))?;
    if map.is_empty() {
        return Err("Language pack is empty".into());
    }
    if let Some(dir) = crate::i18n::locales_dir() {
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join(format!("{lang}.json")), body.as_bytes());
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_test_pdf(path: &Path, pages: u32) {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => Object::Name(b"Font".to_vec()),
            "Subtype" => Object::Name(b"Type1".to_vec()),
            "BaseFont" => Object::Name(b"Helvetica".to_vec()),
        });
        let res_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => Object::Reference(font_id) },
        });
        let mut kids = Vec::new();
        for i in 1..=pages {
            let content = format!("BT /F1 12 Tf 72 720 Td (Page {i} PDFCake) Tj ET");
            let cid = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
            let pid = doc.add_object(dictionary! {
                "Type" => Object::Name(b"Page".to_vec()),
                "Parent" => Object::Reference(pages_id),
                "MediaBox" => Object::Array(vec![0.into(), 0.into(), 595.into(), 842.into()]),
                "Resources" => Object::Reference(res_id),
                "Contents" => Object::Reference(cid),
            });
            kids.push(Object::Reference(pid));
        }
        doc.objects.insert(pages_id, Object::Dictionary(dictionary! {
            "Type" => Object::Name(b"Pages".to_vec()),
            "Kids" => Object::Array(kids),
            "Count" => Object::Integer(i64::from(pages)),
        }));
        let cat = doc.add_object(dictionary! {
            "Type" => Object::Name(b"Catalog".to_vec()),
            "Pages" => Object::Reference(pages_id),
        });
        doc.trailer.set("Root", Object::Reference(cat));
        doc.save(path).expect("save synthetic PDF");
    }

    #[test]
    fn test_merge_split_compress_encrypt_diff_watermark() {
        let dir = std::env::temp_dir().join(format!("pdfcake_native_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.pdf");
        let b = dir.join("b.pdf");
        let m = dir.join("m.pdf");
        let s = dir.join("s.pdf");
        let c = dir.join("c.pdf");
        let enc = dir.join("enc.pdf");
        let dec = dir.join("dec.pdf");
        let ann = dir.join("ann.pdf");
        let hf = dir.join("hf.pdf");
        write_test_pdf(&a, 2);
        write_test_pdf(&b, 3);

        assert_eq!(merge_pdfs(&[a.clone(), b.clone()], &m).unwrap(), 5);
        assert_eq!(split_pdf(&m, &[1, 4], &s).unwrap(), 2);
        let comp = compress_pdf(&s, &c, "web").unwrap();
        assert!(comp.compressed_bytes > 0);
        encrypt_pdf(&a, &enc, "pass123", "owner123").unwrap();
        assert!(decrypt_pdf(&enc, &dec, "wrong").is_err());
        decrypt_pdf(&enc, &dec, "pass123").unwrap();
        assert_eq!(get_metadata(&dec).unwrap().page_count, 2);

        let diffs = compare_pdfs(&a, &b).unwrap();
        assert_eq!(diffs.len(), 3);
        assert!(diffs[2].additions >= 1);

        let wm = InteractiveWatermark { active: true, ..Default::default() };
        save_with_annotations(&a, &ann, &[], Some(&wm), &[90, 0]).unwrap();
        add_header_footer(&ann, &hf, "PDFCake", "", "", "", "", "{page}/{total}").unwrap();
        assert_eq!(get_metadata(&hf).unwrap().page_count, 2);

        assert_eq!(parse_page_range("1-2, 4", 5).unwrap(), vec![1, 2, 4]);
        assert!(parse_page_range("6", 5).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_semver_compare() {
        assert!(parse_semver("v0.6.0") > parse_semver("0.5.0"));
        assert!(parse_semver("invalid").is_none());
    }
}
