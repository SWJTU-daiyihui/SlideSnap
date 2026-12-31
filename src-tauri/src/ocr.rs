use crate::capture::get_demo_slide_meta;

/// Extracts `(ocr_title, ocr_text)` from a captured slide PNG.
/// - On Windows: uses zero-size built-in `Windows.Media.Ocr` (`OcrEngine` + `InMemoryRandomAccessStream` + `BitmapDecoder`).
/// - On non-Windows: returns rich demo lecture titles/notes when `demo_slide_idx` is active,
///   or empty strings for live captures if no local OCR engine is available.
pub fn extract_slide_text(png_bytes: &[u8], demo_slide_idx: Option<usize>) -> (String, String) {
    if let Some(idx) = demo_slide_idx {
        // In demo mode, still exercise Windows native OCR on Windows if desired, while returning
        // the curated bilingual academic lecture title & key points for the demo handout.
        #[cfg(target_os = "windows")]
        let _ = run_windows_ocr(png_bytes);

        #[cfg(not(target_os = "windows"))]
        let _ = png_bytes;

        let meta = get_demo_slide_meta(idx);
        return (meta.ocr_title.to_string(), meta.ocr_text.to_string());
    }

    #[cfg(target_os = "windows")]
    {
        match run_windows_ocr(png_bytes) {
            Ok(pair) => pair,
            Err(_) => (String::new(), String::new()),
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = png_bytes;
        (String::new(), String::new())
    }
}

#[cfg(target_os = "windows")]
fn run_windows_ocr(png_bytes: &[u8]) -> Result<(String, String), String> {
    use windows::{
        core::HSTRING,
        Globalization::Language,
        Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat},
        Media::Ocr::OcrEngine,
        Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    };

    if png_bytes.is_empty() {
        return Ok((String::new(), String::new()));
    }

    // 1. Write PNG bytes into a WinRT InMemoryRandomAccessStream
    let stream = InMemoryRandomAccessStream::new().map_err(|e| e.to_string())?;
    let writer = DataWriter::CreateDataWriter(&stream).map_err(|e| e.to_string())?;
    writer.WriteBytes(png_bytes).map_err(|e| e.to_string())?;
    writer
        .StoreAsync()
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| e.to_string())?;
    writer
        .FlushAsync()
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| e.to_string())?;
    let _ = writer.DetachStream();
    stream.Seek(0).map_err(|e| e.to_string())?;

    // 2. Decode into Bgra8 SoftwareBitmap supported universally by Windows.Media.Ocr
    let decoder = BitmapDecoder::CreateAsync(&stream)
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| e.to_string())?;
    let bitmap = decoder
        .GetSoftwareBitmapConvertedAsync(
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Premultiplied,
        )
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| e.to_string())?;

    // 3. Create OcrEngine from user profile languages (with zh-Hans-CN and en-US fallbacks)
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .or_else(|_| {
            let lang = Language::CreateLanguage(&HSTRING::from("zh-Hans-CN"))?;
            OcrEngine::TryCreateFromLanguage(&lang)
        })
        .or_else(|_| {
            let lang = Language::CreateLanguage(&HSTRING::from("en-US"))?;
            OcrEngine::TryCreateFromLanguage(&lang)
        })
        .map_err(|e| format!("无法初始化 Windows.Media.Ocr 引擎: {}", e))?;

    // 4. Execute offline WinRT OCR recognition
    let ocr_result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| e.to_string())?
        .get()
        .map_err(|e| e.to_string())?;

    let lines_view = ocr_result.Lines().map_err(|e| e.to_string())?;
    let count = lines_view.Size().map_err(|e| e.to_string())?;

    let mut extracted_lines = Vec::with_capacity(count as usize);
    for idx in 0..count {
        if let Ok(line) = lines_view.GetAt(idx) {
            if let Ok(text_hstr) = line.Text() {
                let cleaned = normalize_cjk_ocr_spacing(&text_hstr.to_string_lossy());
                if !cleaned.is_empty() {
                    extracted_lines.push(cleaned);
                }
            }
        }
    }

    Ok(split_title_and_body(&extracted_lines))
}

/// Windows.Media.Ocr sometimes inserts single spaces between adjacent CJK characters.
/// Collapse spaces strictly between two CJK unified ideographs while preserving English/math spacing.
#[allow(dead_code)]
pub fn normalize_cjk_ocr_spacing(line: &str) -> String {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let mut out = String::with_capacity(trimmed.len());
    let is_cjk = |c: char| -> bool {
        matches!(
            c as u32,
            0x4E00..=0x9FFF
                | 0x3400..=0x4DBF
                | 0x3000..=0x303F
                | 0xFF00..=0xFFEF
        )
    };

    let mut i = 0;
    while i < chars.len() {
        if chars[i] == ' '
            && i > 0
            && i + 1 < chars.len()
            && is_cjk(chars[i - 1])
            && is_cjk(chars[i + 1])
        {
            i += 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[allow(dead_code)]
pub fn split_title_and_body(lines: &[String]) -> (String, String) {
    match lines {
        [] => (String::new(), String::new()),
        [only] => (only.clone(), String::new()),
        [first, rest @ ..] => (first.clone(), rest.join("\n")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_mode_ocr_returns_curated_lecture_title_and_points() {
        let (title, body) = extract_slide_text(&[], Some(0));
        assert!(title.contains("Transformer"));
        assert!(body.contains("Self-Attention"));
    }

    #[test]
    fn cjk_spacing_normalization_preserves_english_and_merges_cjk() {
        let raw = "第 一 章   Transformer 注 意 力 机 制 (Self Attention)";
        let cleaned = normalize_cjk_ocr_spacing(raw);
        assert_eq!(cleaned, "第一章   Transformer 注意力机制 (Self Attention)");
    }
}
