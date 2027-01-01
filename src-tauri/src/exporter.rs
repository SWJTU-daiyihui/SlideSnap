use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use chrono::Local;
use image::{Rgba, RgbaImage};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::capture::{encode_png_bytes, png_bytes_to_data_url};
use crate::models::{ExportResult, SlideItem};

/// Exports a captured lecture session into `"docx"`, `"html"`, or `"markdown"` format.
pub fn export_session_handout(
    course_title: &str,
    slides: &[SlideItem],
    format: &str,
    output_dir: Option<&str>,
) -> Result<ExportResult, String> {
    export_session_handout_scoped(course_title, slides, format, output_dir, false)
}

/// Exports either the full lecture session (`starred_only = false`) or a condensed
/// exam-cram handout containing only starred slides (`starred_only = true`).
pub fn export_session_handout_scoped(
    course_title: &str,
    slides: &[SlideItem],
    format: &str,
    output_dir: Option<&str>,
    starred_only: bool,
) -> Result<ExportResult, String> {
    let norm_fmt = match format.trim().to_ascii_lowercase().as_str() {
        "docx" | "word" => "docx",
        "html" | "htm" => "html",
        "markdown" | "md" => "markdown",
        other => {
            return Err(format!(
                "不支持的导出格式 `{}`（仅支持 docx / html / markdown）",
                other
            ))
        }
    };

    let total_session_slides = slides.len();
    let target_slides: Vec<SlideItem> = if starred_only {
        slides.iter().filter(|s| s.starred).cloned().collect()
    } else {
        slides.to_vec()
    };

    if starred_only && target_slides.is_empty() {
        return Err(
            "当前尚未标记任何「⭐ 重点考点」幻灯片，请先点击星标（或按 S 键）标记重点页后再导出考前冲刺讲义"
                .to_string(),
        );
    }

    let target_dir = resolve_export_dir(output_dir)?;
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("无法创建导出目录 `{}`: {}", target_dir.display(), e))?;

    let title = if course_title.trim().is_empty() {
        "SlideSnap 课堂讲义"
    } else {
        course_title.trim()
    };
    let safe_slug = sanitize_filename(title);
    let scope_suffix = if starred_only {
        "_考前重点冲刺"
    } else {
        ""
    };
    let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let stem = format!("{}{}_{}", safe_slug, scope_suffix, stamp);

    let out_path = match norm_fmt {
        "docx" => {
            let p = target_dir.join(format!("{}.docx", stem));
            write_docx_handout(&p, title, &target_slides, starred_only, total_session_slides)?;
            p
        }
        "html" => {
            let p = target_dir.join(format!("{}.html", stem));
            write_html_handout(&p, title, &target_slides, starred_only, total_session_slides)?;
            p
        }
        "markdown" => {
            let p = target_dir.join(format!("{}.md", stem));
            write_markdown_handout(
                &target_dir,
                &p,
                &stem,
                title,
                &target_slides,
                starred_only,
                total_session_slides,
            )?;
            p
        }
        _ => unreachable!(),
    };

    Ok(ExportResult {
        format: norm_fmt.to_string(),
        file_path: out_path.to_string_lossy().to_string(),
        slide_count: target_slides.len(),
    })
}

pub fn resolve_export_dir(output_dir: Option<&str>) -> Result<PathBuf, String> {
    if let Some(custom) = output_dir {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }

    let user_home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from);

    if let Some(home) = user_home {
        let docs = home.join("Documents").join("SlideSnap");
        if fs::create_dir_all(&docs).is_ok() {
            return Ok(docs);
        }
    }

    let fallback = std::env::temp_dir().join("SlideSnap");
    fs::create_dir_all(&fallback)
        .map_err(|e| format!("无法初始化默认导出目录: {}", e))?;
    Ok(fallback)
}

fn sanitize_filename(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    let trimmed = out.trim().trim_matches('.').trim();
    if trimmed.is_empty() {
        "SlideSnap_讲义".to_string()
    } else {
        trimmed.chars().take(60).collect()
    }
}

fn format_mm_ss(total_sec: u64) -> String {
    let mins = total_sec / 60;
    let secs = total_sec % 60;
    if mins >= 60 {
        format!("{:02}:{:02}:{:02}", mins / 60, mins % 60, secs)
    } else {
        format!("{:02}:{:02}", mins, secs)
    }
}

fn load_slide_png_and_dims(slide: &SlideItem) -> (Vec<u8>, u32, u32) {
    // 1. Try reading from disk path
    if !slide.image_path.trim().is_empty() {
        if let Ok(bytes) = fs::read(&slide.image_path) {
            if let Ok(img) = image::load_from_memory(&bytes) {
                return (bytes, img.width().max(1), img.height().max(1));
            }
        }
    }

    // 2. Try decoding base64 data URL
    if let Some(idx) = slide.image_data_url.find("base64,") {
        let b64 = &slide.image_data_url[idx + 7..];
        if let Ok(bytes) = BASE64_STANDARD.decode(b64.trim()) {
            if let Ok(img) = image::load_from_memory(&bytes) {
                return (bytes, img.width().max(1), img.height().max(1));
            }
        }
    }

    // 3. Fallback crisp 320x180 placeholder PNG so exports never fail even on synthetic metadata
    let placeholder = RgbaImage::from_pixel(320, 180, Rgba([238, 242, 250, 255]));
    let bytes = encode_png_bytes(&placeholder).unwrap_or_default();
    (bytes, 320, 180)
}

/// Escapes text strictly for XML 1.0 content & attributes, stripping illegal XML control chars.
pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(ch),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

pub fn html_escape(input: &str) -> String {
    xml_escape(input)
}

fn write_docx_handout(
    path: &Path,
    course_title: &str,
    slides: &[SlideItem],
    starred_only: bool,
    total_session_slides: usize,
) -> Result<(), String> {
    let file = File::create(path)
        .map_err(|e| format!("无法创建 Word 文件 `{}`: {}", path.display(), e))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644);

    // 1. [Content_Types].xml
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="png" ContentType="image/png"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;
    zip.start_file("[Content_Types].xml", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(content_types.as_bytes())
        .map_err(|e| e.to_string())?;

    // 2. _rels/.rels
    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;
    zip.start_file("_rels/.rels", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(root_rels.as_bytes())
        .map_err(|e| e.to_string())?;

    // 3. word/styles.xml
    let styles_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults>
    <w:rPrDefault>
      <w:rPr>
        <w:rFonts w:ascii="Segoe UI" w:hAnsi="Segoe UI" w:eastAsia="Microsoft YaHei" w:cs="Segoe UI"/>
        <w:sz w:val="21"/>
        <w:szCs w:val="21"/>
        <w:color w:val="1E293B"/>
      </w:rPr>
    </w:rPrDefault>
  </w:docDefaults>
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal">
    <w:name w:val="Normal"/>
    <w:qFormat/>
  </w:style>
</w:styles>"#;
    zip.start_file("word/styles.xml", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(styles_xml.as_bytes())
        .map_err(|e| e.to_string())?;

    // 4. Write slide PNGs into word/media/slide_N.png & build relationships + table rows
    let mut doc_rels = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rIdStyles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
"#,
    );

    let mut rows_xml = String::with_capacity(slides.len() * 2048);
    // Target width in left column (~8.4 cm = 3,024,000 EMUs)
    let target_cx_emu: u64 = 3_024_000;

    for (idx, slide) in slides.iter().enumerate() {
        let num = idx + 1;
        let rel_id = format!("rIdImg{}", num);
        let media_name = format!("slide_{}.png", num);
        let (png_bytes, img_w, img_h) = load_slide_png_and_dims(slide);

        zip.start_file(format!("word/media/{}", media_name), opts)
            .map_err(|e| e.to_string())?;
        zip.write_all(&png_bytes).map_err(|e| e.to_string())?;

        doc_rels.push_str(&format!(
            r#"  <Relationship Id="{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/{}"/>"#,
            rel_id, media_name
        ));
        doc_rels.push('\n');

        let cy_emu = ((target_cx_emu * (img_h as u64)) / (img_w as u64)).clamp(900_000, 3_600_000);
        let doc_pr_id = (num + 100) as u32;
        let ts_badge = format!(
            "第 {:02} 页  ·  时间点 {}{}",
            slide.index.max(num),
            format_mm_ss(slide.timestamp_sec),
            if slide.starred { "  ·  ★ 重点必考" } else { "" }
        );

        let slide_heading = if slide.ocr_title.trim().is_empty() {
            format!("幻灯片 #{:02}", slide.index.max(num))
        } else {
            slide.ocr_title.trim().to_string()
        };

        let mut right_cell_paragraphs = String::new();
        // Slide title paragraph
        right_cell_paragraphs.push_str(&format!(
            r#"<w:p>
  <w:pPr><w:spacing w:before="40" w:after="100"/></w:pPr>
  <w:r>
    <w:rPr><w:b/><w:color w:val="{}"/><w:sz w:val="24"/></w:rPr>
    <w:t xml:space="preserve">{}{}</w:t>
  </w:r>
</w:p>"#,
            if slide.starred { "B45309" } else { "1D4ED8" },
            if slide.starred { "★ " } else { "" },
            xml_escape(&slide_heading)
        ));

        // OCR body paragraphs
        if !slide.ocr_text.trim().is_empty() {
            right_cell_paragraphs.push_str(
                r#"<w:p><w:pPr><w:spacing w:before="40" w:after="40"/></w:pPr><w:r><w:rPr><w:b/><w:color w:val="475569"/><w:sz w:val="18"/></w:rPr><w:t>【板书 / OCR 提纲】</w:t></w:r></w:p>"#,
            );
            for line in slide.ocr_text.lines() {
                let clean = line.trim();
                if !clean.is_empty() {
                    right_cell_paragraphs.push_str(&format!(
                        r#"<w:p><w:pPr><w:spacing w:before="20" w:after="40"/></w:pPr><w:r><w:rPr><w:color w:val="334155"/><w:sz w:val="19"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                        xml_escape(clean)
                    ));
                }
            }
        }

        // Student userNote paragraphs
        right_cell_paragraphs.push_str(
            r#"<w:p><w:pPr><w:spacing w:before="100" w:after="40"/></w:pPr><w:r><w:rPr><w:b/><w:color w:val="0F766E"/><w:sz w:val="18"/></w:rPr><w:t>【随堂笔记】</w:t></w:r></w:p>"#,
        );
        if slide.user_note.trim().is_empty() {
            right_cell_paragraphs.push_str(
                r#"<w:p><w:pPr><w:spacing w:before="20" w:after="60"/></w:pPr><w:r><w:rPr><w:color w:val="94A3B8"/><w:sz w:val="18"/></w:rPr><w:t>________________________________________</w:t></w:r></w:p>"#,
            );
        } else {
            for line in slide.user_note.lines() {
                right_cell_paragraphs.push_str(&format!(
                    r#"<w:p><w:pPr><w:spacing w:before="20" w:after="40"/></w:pPr><w:r><w:rPr><w:color w:val="0F172A"/><w:sz w:val="20"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                    xml_escape(line)
                ));
            }
        }

        rows_xml.push_str(&format!(
            r#"<w:tr>
  <w:trPr><w:cantSplit/></w:trPr>
  <w:tc>
    <w:tcPr>
      <w:tcW w:w="5000" w:type="dxa"/>
      <w:shd w:val="clear" w:color="auto" w:fill="F8FAFC"/>
    </w:tcPr>
    <w:p>
      <w:pPr><w:jc w:val="center"/><w:spacing w:before="80" w:after="60"/></w:pPr>
      <w:r>
        <w:drawing>
          <wp:inline distT="0" distB="0" distL="0" distR="0">
            <wp:extent cx="{cx}" cy="{cy}"/>
            <wp:effectExtent l="0" t="0" r="0" b="0"/>
            <wp:docPr id="{doc_id}" name="Slide {num}"/>
            <wp:cNvGraphicFramePr>
              <a:graphicFrameLocks noChangeAspect="1"/>
            </wp:cNvGraphicFramePr>
            <a:graphic>
              <a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture">
                <pic:pic>
                  <pic:nvPicPr>
                    <pic:cNvPr id="{doc_id}" name="{media_name}"/>
                    <pic:cNvPicPr/>
                  </pic:nvPicPr>
                  <pic:blipFill>
                    <a:blip r:embed="{rel_id}"/>
                    <a:stretch><a:fillRect/></a:stretch>
                  </pic:blipFill>
                  <pic:spPr>
                    <a:xfrm>
                      <a:off x="0" y="0"/>
                      <a:ext cx="{cx}" cy="{cy}"/>
                    </a:xfrm>
                    <a:prstGeom prst="rect"><a:avLst/></a:prstGeom>
                  </pic:spPr>
                </pic:pic>
              </a:graphicData>
            </a:graphic>
          </wp:inline>
        </w:drawing>
      </w:r>
    </w:p>
    <w:p>
      <w:pPr><w:jc w:val="center"/><w:spacing w:before="20" w:after="80"/></w:pPr>
      <w:r>
        <w:rPr><w:b/><w:color w:val="475569"/><w:sz w:val="17"/></w:rPr>
        <w:t xml:space="preserve">{ts_badge}</w:t>
      </w:r>
    </w:p>
  </w:tc>
  <w:tc>
    <w:tcPr>
      <w:tcW w:w="4746" w:type="dxa"/>
    </w:tcPr>
    {right_cells}
  </w:tc>
</w:tr>"#,
            cx = target_cx_emu,
            cy = cy_emu,
            doc_id = doc_pr_id,
            num = num,
            media_name = media_name,
            rel_id = rel_id,
            ts_badge = xml_escape(&ts_badge),
            right_cells = right_cell_paragraphs
        ));
    }

    if slides.is_empty() {
        rows_xml.push_str(
            r#"<w:tr><w:tc><w:tcPr><w:tcW w:w="5000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>暂无抓拍幻灯片</w:t></w:r></w:p></w:tc><w:tc><w:tcPr><w:tcW w:w="4746" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>开始抓拍后即可自动生成双栏讲义</w:t></w:r></w:p></w:tc></w:tr>"#,
        );
    }

    doc_rels.push_str("</Relationships>");
    zip.start_file("word/_rels/document.xml.rels", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(doc_rels.as_bytes())
        .map_err(|e| e.to_string())?;

    // 5. word/document.xml
    let generated_at = Local::now().format("%Y-%m-%d %H:%M").to_string();
    let starred_count = slides.iter().filter(|s| s.starred).count();
    let doc_title = if starred_only {
        format!("{} 【考前重点冲刺讲义】", course_title)
    } else {
        course_title.to_string()
    };
    let subtitle_meta = if starred_only {
        format!(
            "SlideSnap（咔嚓讲义 · 考前重点冲刺版）自动排印  ·  精选 {} 页核心考点（原课堂共 {} 页）  ·  生成时间 {}",
            slides.len(),
            total_session_slides.max(slides.len()),
            generated_at
        )
    } else {
        format!(
            "SlideSnap（咔嚓讲义）自动排印  ·  共 {} 页幻灯片（重点 {} 页）  ·  生成时间 {}",
            slides.len(),
            starred_count,
            generated_at
        )
    };

    let document_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document
  xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
  xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"
  xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"
  xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"
  xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture">
  <w:body>
    <w:p>
      <w:pPr><w:spacing w:before="0" w:after="80"/></w:pPr>
      <w:r>
        <w:rPr><w:b/><w:color w:val="0F172A"/><w:sz w:val="36"/></w:rPr>
        <w:t xml:space="preserve">{title}</w:t>
      </w:r>
    </w:p>
    <w:p>
      <w:pPr><w:spacing w:before="0" w:after="240"/></w:pPr>
      <w:r>
        <w:rPr><w:color w:val="64748B"/><w:sz w:val="19"/></w:rPr>
        <w:t xml:space="preserve">{subtitle}</w:t>
      </w:r>
    </w:p>
    <w:tbl>
      <w:tblPr>
        <w:tblW w:w="9746" w:type="dxa"/>
        <w:tblLayout w:type="fixed"/>
        <w:tblBorders>
          <w:top w:val="single" w:sz="6" w:space="0" w:color="CBD5E1"/>
          <w:left w:val="single" w:sz="6" w:space="0" w:color="CBD5E1"/>
          <w:bottom w:val="single" w:sz="6" w:space="0" w:color="CBD5E1"/>
          <w:right w:val="single" w:sz="6" w:space="0" w:color="CBD5E1"/>
          <w:insideH w:val="single" w:sz="6" w:space="0" w:color="CBD5E1"/>
          <w:insideV w:val="single" w:sz="6" w:space="0" w:color="CBD5E1"/>
        </w:tblBorders>
        <w:tblCellMar>
          <w:top w:w="120" w:type="dxa"/>
          <w:left w:w="160" w:type="dxa"/>
          <w:bottom w:w="120" w:type="dxa"/>
          <w:right w:w="160" w:type="dxa"/>
        </w:tblCellMar>
      </w:tblPr>
      <w:tblGrid>
        <w:gridCol w:w="5000"/>
        <w:gridCol w:w="4746"/>
      </w:tblGrid>
      <w:tr>
        <w:trPr><w:tblHeader/></w:trPr>
        <w:tc>
          <w:tcPr>
            <w:tcW w:w="5000" w:type="dxa"/>
            <w:shd w:val="clear" w:color="auto" w:fill="1E293B"/>
          </w:tcPr>
          <w:p>
            <w:pPr><w:jc w:val="center"/></w:pPr>
            <w:r><w:rPr><w:b/><w:color w:val="FFFFFF"/><w:sz w:val="20"/></w:rPr><w:t>网课 PPT 幻灯片画面</w:t></w:r>
          </w:p>
        </w:tc>
        <w:tc>
          <w:tcPr>
            <w:tcW w:w="4746" w:type="dxa"/>
            <w:shd w:val="clear" w:color="auto" w:fill="1E293B"/>
          </w:tcPr>
          <w:p>
            <w:r><w:rPr><w:b/><w:color w:val="FFFFFF"/><w:sz w:val="20"/></w:rPr><w:t>OCR 板书提纲与课堂笔记</w:t></w:r>
          </w:p>
        </w:tc>
      </w:tr>
      {rows}
    </w:tbl>
    <w:sectPr>
      <w:pgSz w:w="11906" w:h="16838"/>
      <w:pgMar w:top="1080" w:right="1080" w:bottom="1080" w:left="1080" w:header="720" w:footer="720" w:gutter="0"/>
    </w:sectPr>
  </w:body>
</w:document>"#,
        title = xml_escape(&doc_title),
        subtitle = xml_escape(&subtitle_meta),
        rows = rows_xml
    );

    zip.start_file("word/document.xml", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(document_xml.as_bytes())
        .map_err(|e| e.to_string())?;

    zip.finish()
        .map_err(|e| format!("完成 DOCX 打包失败: {}", e))?;
    Ok(())
}

fn write_html_handout(
    path: &Path,
    course_title: &str,
    slides: &[SlideItem],
    starred_only: bool,
    total_session_slides: usize,
) -> Result<(), String> {
    let generated_at = Local::now().format("%Y-%m-%d %H:%M").to_string();
    let starred_count = slides.iter().filter(|s| s.starred).count();

    let mut toc_html = String::new();
    let mut cards_html = String::new();

    for (idx, slide) in slides.iter().enumerate() {
        let num = idx + 1;
        let page_no = slide.index.max(num);
        let heading = if slide.ocr_title.trim().is_empty() {
            format!("第 {:02} 页幻灯片", page_no)
        } else {
            slide.ocr_title.trim().to_string()
        };

        let (png_bytes, _, _) = load_slide_png_and_dims(slide);
        let data_url = if slide.image_data_url.starts_with("data:image/") {
            slide.image_data_url.clone()
        } else {
            png_bytes_to_data_url(&png_bytes)
        };

        let star_badge = if slide.starred {
            r#"<span class="star-badge">★ 重点必考</span>"#
        } else {
            ""
        };

        toc_html.push_str(&format!(
            r##"<li><a href="#slide-{num}"><span class="toc-num">#{page_no:02}</span> <span class="toc-time">{ts}</span> <span class="toc-title">{title}</span> {star}</a></li>"##,
            num = num,
            page_no = page_no,
            ts = format_mm_ss(slide.timestamp_sec),
            title = html_escape(&heading),
            star = star_badge
        ));

        let ocr_html = if slide.ocr_text.trim().is_empty() {
            String::new()
        } else {
            let lines: String = slide
                .ocr_text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| format!("<p>{}</p>", html_escape(l.trim())))
                .collect();
            format!(
                r#"<div class="ocr-box"><div class="box-label">板书 / OCR 识别提纲</div>{}</div>"#,
                lines
            )
        };

        let note_html = if slide.user_note.trim().is_empty() {
            r#"<div class="note-box empty-note"><div class="box-label">随堂笔记（手写/打印留白区）</div><div class="ruled-line"></div><div class="ruled-line"></div><div class="ruled-line"></div></div>"#.to_string()
        } else {
            let lines: String = slide
                .user_note
                .lines()
                .map(|l| format!("<p>{}</p>", html_escape(l)))
                .collect();
            format!(
                r#"<div class="note-box"><div class="box-label">我的随堂笔记</div>{}</div>"#,
                lines
            )
        };

        cards_html.push_str(&format!(
            r#"<article class="slide-row {starred_cls}" id="slide-{num}">
  <div class="col-slide">
    <div class="slide-frame">
      <img src="{data_url}" alt="Slide {page_no}" loading="eager" />
    </div>
    <div class="slide-meta">
      <span class="badge-index">P.{page_no:02}</span>
      <span>⏱ {ts}</span>
      <span>抓拍于 {captured_at}</span>
      {star}
    </div>
  </div>
  <div class="col-notes">
    <h3 class="slide-heading">{title}</h3>
    {ocr_html}
    {note_html}
  </div>
</article>"#,
            starred_cls = if slide.starred { "is-starred" } else { "" },
            num = num,
            data_url = data_url,
            page_no = page_no,
            ts = format_mm_ss(slide.timestamp_sec),
            captured_at = html_escape(&slide.captured_at),
            star = star_badge,
            title = html_escape(&heading),
            ocr_html = ocr_html,
            note_html = note_html,
        ));
    }

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title} — SlideSnap 双栏打印讲义</title>
  <style>
    :root {{
      --ink: #0f172a;
      --muted: #475569;
      --line: #cbd5e1;
      --accent: #1d4ed8;
      --amber: #d97706;
      --paper: #ffffff;
      --bg: #f1f5f9;
    }}
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      font-family: "Microsoft YaHei", "PingFang SC", -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      color: var(--ink);
      background: var(--bg);
      line-height: 1.55;
    }}
    .print-toolbar {{
      position: sticky;
      top: 0;
      z-index: 20;
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 12px 28px;
      background: #0f172a;
      color: #f8fafc;
      box-shadow: 0 2px 10px rgba(15, 23, 42, 0.18);
    }}
    .print-btn {{
      background: #2563eb;
      color: #fff;
      border: none;
      border-radius: 8px;
      padding: 9px 18px;
      font-size: 14px;
      font-weight: 600;
      cursor: pointer;
    }}
    .print-btn:hover {{ background: #1d4ed8; }}
    .page-shell {{
      max-width: 1040px;
      margin: 24px auto 48px;
      background: var(--paper);
      padding: 36px 40px;
      border-radius: 12px;
      box-shadow: 0 8px 30px rgba(15, 23, 42, 0.08);
    }}
    .doc-header {{
      border-bottom: 2px solid var(--ink);
      padding-bottom: 16px;
      margin-bottom: 24px;
    }}
    .doc-header h1 {{
      margin: 0 0 8px;
      font-size: 26px;
    }}
    .doc-sub {{
      color: var(--muted);
      font-size: 13px;
    }}
    .toc-panel {{
      background: #f8fafc;
      border: 1px solid var(--line);
      border-radius: 10px;
      padding: 16px 20px;
      margin-bottom: 28px;
    }}
    .toc-panel h2 {{
      margin: 0 0 10px;
      font-size: 15px;
      color: var(--muted);
    }}
    .toc-list {{
      list-style: none;
      padding: 0;
      margin: 0;
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(420px, 1fr));
      gap: 6px 20px;
    }}
    .toc-list a {{
      text-decoration: none;
      color: var(--ink);
      font-size: 13px;
      display: flex;
      align-items: center;
      gap: 8px;
    }}
    .toc-list a:hover {{ color: var(--accent); }}
    .toc-num {{ font-weight: 700; color: var(--accent); }}
    .toc-time {{ color: #64748b; font-family: monospace; }}
    .star-badge {{
      display: inline-block;
      background: #fef3c7;
      color: #b45309;
      border: 1px solid #fcd34d;
      border-radius: 999px;
      padding: 1px 8px;
      font-size: 11px;
      font-weight: 700;
    }}
    .slide-row {{
      display: grid;
      grid-template-columns: 52% 46%;
      gap: 2%;
      border: 1px solid var(--line);
      border-radius: 10px;
      padding: 16px;
      margin-bottom: 18px;
      background: #fff;
      break-inside: avoid;
      page-break-inside: avoid;
    }}
    .slide-row.is-starred {{
      border-color: #f59e0b;
      background: #fffdf7;
    }}
    .slide-frame img {{
      width: 100%;
      height: auto;
      display: block;
      border-radius: 6px;
      border: 1px solid #e2e8f0;
    }}
    .slide-meta {{
      margin-top: 8px;
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 10px;
      font-size: 12px;
      color: var(--muted);
    }}
    .badge-index {{
      background: #1e293b;
      color: #fff;
      padding: 1px 7px;
      border-radius: 4px;
      font-weight: 700;
    }}
    .slide-heading {{
      margin: 0 0 10px;
      font-size: 16px;
      color: #0f172a;
    }}
    .box-label {{
      font-size: 11px;
      font-weight: 700;
      text-transform: uppercase;
      letter-spacing: 0.04em;
      color: #64748b;
      margin-bottom: 4px;
    }}
    .ocr-box {{
      background: #f8fafc;
      border-left: 3px solid #2563eb;
      padding: 8px 12px;
      border-radius: 4px;
      margin-bottom: 10px;
      font-size: 13px;
    }}
    .ocr-box p, .note-box p {{ margin: 3px 0; }}
    .note-box {{
      background: #f0fdf4;
      border-left: 3px solid #0d9488;
      padding: 8px 12px;
      border-radius: 4px;
      font-size: 13.5px;
    }}
    .empty-note {{
      background: transparent;
      border-left-color: #cbd5e1;
    }}
    .ruled-line {{
      border-bottom: 1px dashed #cbd5e1;
      height: 22px;
    }}
    @page {{
      size: A4 portrait;
      margin: 12mm;
    }}
    @media print {{
      body {{ background: #fff; }}
      .no-print {{ display: none !important; }}
      .page-shell {{
        max-width: 100%;
        margin: 0;
        padding: 0;
        box-shadow: none;
        border-radius: 0;
      }}
      .slide-row {{
        grid-template-columns: 52% 46%;
        margin-bottom: 12px;
        padding: 12px;
      }}
    }}
  </style>
</head>
<body>
  <div class="print-toolbar no-print">
    <div><strong>SlideSnap · 咔嚓讲义</strong> — 左图右笔记 A4 双栏排版预览（支持 Ctrl+P 一键另存为 PDF）</div>
    <button class="print-btn" onclick="window.print()">一键浏览器打印 / 另存为 PDF</button>
  </div>
  <main class="page-shell">
    <header class="doc-header">
      <h1>{title}</h1>
      <div class="doc-sub">{doc_sub}</div>
    </header>
    <section class="toc-panel">
      <h2>讲义目录导览（Table of Contents）</h2>
      <ul class="toc-list">{toc}</ul>
    </section>
    <section class="slides-container">
      {cards}
    </section>
  </main>
</body>
</html>"#,
        title = html_escape(&if starred_only {
            format!("{} 【考前重点冲刺讲义】", course_title)
        } else {
            course_title.to_string()
        }),
        doc_sub = html_escape(&if starred_only {
            format!(
                "★ 考前重点冲刺版  ·  精选 {} 页核心考点（原课堂共 {} 页）  ·  导出时间 {}",
                slides.len(),
                total_session_slides.max(slides.len()),
                generated_at
            )
        } else {
            format!(
                "共 {} 页精选幻灯片  ·  重点标记 {} 页  ·  导出时间 {}",
                slides.len(),
                starred_count,
                generated_at
            )
        }),
        toc = toc_html,
        cards = cards_html
    );

    fs::write(path, html.as_bytes())
        .map_err(|e| format!("无法写入 HTML 讲义 `{}`: {}", path.display(), e))
}

fn write_markdown_handout(
    target_dir: &Path,
    md_path: &Path,
    stem: &str,
    course_title: &str,
    slides: &[SlideItem],
    starred_only: bool,
    total_session_slides: usize,
) -> Result<(), String> {
    let images_dir = target_dir.join("images");
    fs::create_dir_all(&images_dir)
        .map_err(|e| format!("无法创建 Markdown 图片目录 `{}`: {}", images_dir.display(), e))?;

    let generated_at = Local::now().format("%Y-%m-%d %H:%M").to_string();
    let starred_count = slides.iter().filter(|s| s.starred).count();

    let mut md = String::with_capacity(slides.len() * 1024 + 512);
    if starred_only {
        md.push_str(&format!("# {} 【考前重点冲刺讲义】\n\n", course_title));
        md.push_str(&format!(
            "> **SlideSnap（咔嚓讲义 · 考前重点冲刺版）** · 精选 **{}** 页核心考点（原课堂共 **{}** 页） · 导出时间：`{}`\n\n",
            slides.len(),
            total_session_slides.max(slides.len()),
            generated_at
        ));
    } else {
        md.push_str(&format!("# {}\n\n", course_title));
        md.push_str(&format!(
            "> **SlideSnap（咔嚓讲义）** · 共 **{}** 页幻灯片（重点 **{}** 页） · 导出时间：`{}`\n\n",
            slides.len(),
            starred_count,
            generated_at
        ));
    }

    if !slides.is_empty() {
        md.push_str("## 目录 (Table of Contents)\n\n");
        for (idx, slide) in slides.iter().enumerate() {
            let num = idx + 1;
            let page_no = slide.index.max(num);
            let heading = if slide.ocr_title.trim().is_empty() {
                format!("第 {:02} 页幻灯片", page_no)
            } else {
                slide.ocr_title.trim().to_string()
            };
            let star = if slide.starred { " ★" } else { "" };
            md.push_str(&format!(
                "- [P.{:02} `{}` {}](#slide-{:02}){}\n",
                page_no,
                format_mm_ss(slide.timestamp_sec),
                heading,
                page_no,
                star
            ));
        }
        md.push_str("\n---\n\n");
    }

    for (idx, slide) in slides.iter().enumerate() {
        let num = idx + 1;
        let page_no = slide.index.max(num);
        let img_filename = format!("{}_slide_{:02}.png", stem, page_no);
        let img_disk_path = images_dir.join(&img_filename);
        let (png_bytes, _, _) = load_slide_png_and_dims(slide);
        fs::write(&img_disk_path, &png_bytes)
            .map_err(|e| format!("无法保存幻灯片图片 `{}`: {}", img_disk_path.display(), e))?;

        let heading = if slide.ocr_title.trim().is_empty() {
            format!("第 {:02} 页幻灯片", page_no)
        } else {
            slide.ocr_title.trim().to_string()
        };
        let star_tag = if slide.starred { " `★ 重点`" } else { "" };

        md.push_str(&format!(
            "<a id=\"slide-{:02}\"></a>\n## P.{:02} · {}{}\n\n",
            page_no, page_no, heading, star_tag
        ));
        md.push_str(&format!(
            "- **时间点**：`{}`（抓拍于 `{}`）\n\n",
            format_mm_ss(slide.timestamp_sec),
            slide.captured_at
        ));
        md.push_str(&format!(
            "![Slide {:02}](./images/{})\n\n",
            page_no, img_filename
        ));

        if !slide.ocr_text.trim().is_empty() {
            md.push_str("### 板书 / OCR 要点\n\n");
            md.push_str(slide.ocr_text.trim());
            md.push_str("\n\n");
        }

        md.push_str("### 随堂笔记\n\n");
        if slide.user_note.trim().is_empty() {
            md.push_str("> _（暂无手记，可在 Notion / Obsidian 中补充）_\n\n");
        } else {
            for line in slide.user_note.lines() {
                md.push_str(&format!("> {}\n", line));
            }
            md.push('\n');
        }
        md.push_str("---\n\n");
    }

    fs::write(md_path, md.as_bytes())
        .map_err(|e| format!("无法写入 Markdown 讲义 `{}`: {}", md_path.display(), e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use uuid::Uuid;
    use zip::ZipArchive;

    use crate::capture::{encode_png_data_url, render_demo_slide};

    fn make_sample_slides(tmp_dir: &Path) -> Vec<SlideItem> {
        let img1 = render_demo_slide(0);
        let img2 = render_demo_slide(1);

        let p1 = tmp_dir.join("s1.png");
        img1.save(&p1).unwrap();
        let d1 = encode_png_data_url(&img1).unwrap();
        let d2 = encode_png_data_url(&img2).unwrap();

        vec![
            SlideItem {
                id: "slide-1".into(),
                index: 1,
                timestamp_sec: 15,
                captured_at: "09:00:15".into(),
                image_path: p1.to_string_lossy().to_string(),
                image_data_url: d1,
                ocr_title: "第1讲 <Transformer> & 自注意力".into(),
                ocr_text: "• 公式 Q*K^T / sqrt(d_k)\n• 复杂度 O(N^2)".into(),
                user_note: "老师强调：期末必考 <Mask> & \"缩放因子\"!".into(),
                starred: true,
                dhash: "0011223344556677".into(),
            },
            SlideItem {
                id: "slide-2".into(),
                index: 2,
                timestamp_sec: 85,
                captured_at: "09:01:25".into(),
                image_path: String::new(), // tests data-URL fallback!
                image_data_url: d2,
                ocr_title: "第2讲 Multi-Head 多头子空间".into(),
                ocr_text: "• Concat(head_1..head_h)W^O".into(),
                user_note: String::new(),
                starred: false,
                dhash: "8899aabbccddeeff".into(),
            },
        ]
    }

    #[test]
    fn exports_valid_ooxml_docx_with_escaped_xml_and_embedded_pngs() {
        let temp_root = std::env::temp_dir().join(format!("slidesnap_test_{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).unwrap();
        let slides = make_sample_slides(&temp_root);

        let res = export_session_handout(
            "深度学习 <CS401> & 讲义",
            &slides,
            "docx",
            Some(temp_root.to_str().unwrap()),
        )
        .expect("DOCX export should succeed");

        assert_eq!(res.format, "docx");
        assert_eq!(res.slide_count, 2);

        let docx_file = File::open(&res.file_path).expect("DOCX file must exist");
        let mut archive = ZipArchive::new(docx_file).expect("DOCX must be a valid ZIP archive");

        for required in [
            "[Content_Types].xml",
            "_rels/.rels",
            "word/styles.xml",
            "word/document.xml",
            "word/_rels/document.xml.rels",
            "word/media/slide_1.png",
            "word/media/slide_2.png",
        ] {
            assert!(
                archive.by_name(required).is_ok(),
                "Missing required OOXML entry: {}",
                required
            );
        }

        let mut doc_xml = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut doc_xml)
            .unwrap();

        assert!(doc_xml.contains("&lt;Transformer&gt; &amp; 自注意力"));
        assert!(doc_xml.contains("&lt;Mask&gt; &amp; &quot;缩放因子&quot;!"));
        assert!(!doc_xml.contains("<Transformer>"));

        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn exports_printable_two_column_html_with_embedded_base64_and_toc() {
        let temp_root = std::env::temp_dir().join(format!("slidesnap_html_{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).unwrap();
        let slides = make_sample_slides(&temp_root);

        let res = export_session_handout(
            "计算机网络精讲",
            &slides,
            "html",
            Some(temp_root.to_str().unwrap()),
        )
        .expect("HTML export should succeed");

        assert_eq!(res.format, "html");
        let content = fs::read_to_string(&res.file_path).unwrap();
        assert!(content.contains("@media print"));
        assert!(content.contains("data:image/png;base64,"));
        assert!(content.contains("一键浏览器打印 / 另存为 PDF"));
        assert!(content.contains("★ 重点必考"));
        assert!(content.contains("&lt;Transformer&gt;"));

        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn exports_markdown_handout_and_images_subfolder() {
        let temp_root = std::env::temp_dir().join(format!("slidesnap_md_{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).unwrap();
        let slides = make_sample_slides(&temp_root);

        let res = export_session_handout(
            "操作系统导论",
            &slides,
            "markdown",
            Some(temp_root.to_str().unwrap()),
        )
        .expect("Markdown export should succeed");

        assert_eq!(res.format, "markdown");
        let md_text = fs::read_to_string(&res.file_path).unwrap();
        assert!(md_text.contains("./images/"));
        assert!(md_text.contains("★ 重点"));
        assert!(temp_root.join("images").is_dir());

        let img_entries: Vec<_> = fs::read_dir(temp_root.join("images"))
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert_eq!(img_entries.len(), 2);

        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn exports_starred_only_exam_cram_handout_across_all_formats() {
        let temp_root = std::env::temp_dir().join(format!("slidesnap_starred_{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).unwrap();
        let mut slides = make_sample_slides(&temp_root);
        // Make slide 2 starred with index 5, and slide 1 unstarred so original numbering P.05 is tested!
        slides[0].starred = false;
        slides[1].starred = true;
        slides[1].index = 5;

        let docx_res = export_session_handout_scoped(
            "高等数学期末串讲",
            &slides,
            "docx",
            Some(temp_root.to_str().unwrap()),
            true,
        )
        .expect("Starred DOCX export should succeed");
        assert_eq!(docx_res.slide_count, 1);
        assert!(docx_res.file_path.contains("_考前重点冲刺_"));

        let docx_file = File::open(&docx_res.file_path).unwrap();
        let mut archive = ZipArchive::new(docx_file).unwrap();
        assert!(archive.by_name("word/media/slide_1.png").is_ok());
        assert!(archive.by_name("word/media/slide_2.png").is_err());
        let mut doc_xml = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut doc_xml)
            .unwrap();
        assert!(doc_xml.contains("考前重点冲刺"));
        assert!(doc_xml.contains("第2讲 Multi-Head 多头子空间"));
        assert!(doc_xml.contains("第 05 页"));
        assert!(!doc_xml.contains("自注意力"));

        let html_res = export_session_handout_scoped(
            "高等数学期末串讲",
            &slides,
            "html",
            Some(temp_root.to_str().unwrap()),
            true,
        )
        .expect("Starred HTML export should succeed");
        assert_eq!(html_res.slide_count, 1);
        let html_text = fs::read_to_string(&html_res.file_path).unwrap();
        assert!(html_text.contains("考前重点冲刺"));
        assert!(html_text.contains("P.05"));
        assert!(!html_text.contains("自注意力"));

        let md_res = export_session_handout_scoped(
            "高等数学期末串讲",
            &slides,
            "markdown",
            Some(temp_root.to_str().unwrap()),
            true,
        )
        .expect("Starred Markdown export should succeed");
        assert_eq!(md_res.slide_count, 1);
        let md_text = fs::read_to_string(&md_res.file_path).unwrap();
        assert!(md_text.contains("考前重点冲刺"));
        assert!(md_text.contains("P.05"));
        assert!(!md_text.contains("自注意力"));

        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn rejects_starred_only_export_when_zero_slides_are_starred() {
        let temp_root =
            std::env::temp_dir().join(format!("slidesnap_nostar_{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_root).unwrap();
        let mut slides = make_sample_slides(&temp_root);
        slides[0].starred = false;
        slides[1].starred = false;

        let err = export_session_handout_scoped(
            "高等数学",
            &slides,
            "docx",
            Some(temp_root.to_str().unwrap()),
            true,
        )
        .expect_err("Should reject starred_only export when 0 slides are starred");
        assert!(err.contains("重点考点"));

        let _ = fs::remove_dir_all(&temp_root);
    }
}
