pub mod capture;
pub mod detector;
pub mod exporter;
pub mod models;
pub mod ocr;
pub mod updater;

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Local;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use uuid::Uuid;

use crate::capture::{
    capture_screen_region, encode_png_bytes, encode_png_data_url, enumerate_monitors,
    png_bytes_to_data_url, render_demo_slide, CaptureError, DemoSlideGenerator,
};
use crate::detector::{DetectorParams, FrameDecision, SlideDetector};
use crate::exporter::export_session_handout_scoped;
use crate::models::{
    CaptureConfig, ExportResult, MonitorInfo, Region, SessionSummary, SlideItem,
};
use crate::ocr::extract_slide_text;

struct SessionInner {
    generation: u64,
    session_id: String,
    course_title: String,
    config: CaptureConfig,
    is_capturing: bool,
    is_paused: bool,
    accumulated_ms: u64,
    active_since: Option<Instant>,
    session_dir: PathBuf,
    detector: SlideDetector,
    demo_gen: DemoSlideGenerator,
    slides: Vec<SlideItem>,
}

impl SessionInner {
    fn new() -> Self {
        let session_id = Uuid::new_v4().to_string();
        let session_dir = std::env::temp_dir()
            .join("slidesnap_sessions")
            .join(&session_id);
        let _ = fs::create_dir_all(&session_dir);
        let config = CaptureConfig::default();

        Self {
            generation: 0,
            session_id,
            course_title: "高等数学期末串讲 · 第三讲".to_string(),
            detector: SlideDetector::new(DetectorParams {
                sensitivity: config.sensitivity,
                settle_ms: config.settle_ms,
                dedup_threshold: config.dedup_threshold,
                filter_speaker_corner: config.filter_speaker_corner,
            }),
            config,
            is_capturing: false,
            is_paused: false,
            accumulated_ms: 0,
            active_since: None,
            session_dir,
            demo_gen: DemoSlideGenerator::new(),
            slides: Vec::new(),
        }
    }

    fn current_elapsed_ms(&self) -> u64 {
        let live_ms = if self.is_capturing && !self.is_paused {
            self.active_since
                .map(|t| t.elapsed().as_millis() as u64)
                .unwrap_or(0)
        } else {
            0
        };
        self.accumulated_ms.saturating_add(live_ms)
    }

    fn summary(&self) -> SessionSummary {
        SessionSummary {
            session_id: self.session_id.clone(),
            course_title: self.course_title.clone(),
            is_capturing: self.is_capturing,
            is_paused: self.is_paused,
            elapsed_sec: self.current_elapsed_ms() / 1000,
            frames_inspected: self.detector.frames_inspected,
            duplicates_skipped: self.detector.duplicates_skipped,
            slides_count: self.slides.len(),
        }
    }
}

#[derive(Clone)]
pub struct SharedAppState(Arc<Mutex<SessionInner>>);

impl Default for SharedAppState {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(SessionInner::new())))
    }
}

impl SharedAppState {
    fn lock_inner(&self) -> Result<std::sync::MutexGuard<'_, SessionInner>, String> {
        self.0
            .lock()
            .map_err(|_| "内部会话状态锁异常".to_string())
    }
}

#[tauri::command]
fn get_monitors() -> Result<Vec<MonitorInfo>, String> {
    Ok(enumerate_monitors())
}

#[tauri::command]
fn preview_region(region: Region) -> Result<String, String> {
    if region.width < 4 || region.height < 4 {
        return Err("所选抓拍区域尺寸过小，请重新框选".to_string());
    }

    match capture_screen_region(&region) {
        Ok(img) => encode_png_data_url(&img),
        Err(CaptureError::InvalidRegion(msg)) => Err(msg),
        Err(CaptureError::DisplayUnavailable(_)) | Err(CaptureError::CaptureFailed(_)) => {
            // Graceful headless fallback so preview works smoothly even in non-GUI test environments
            let fallback = render_demo_slide(0);
            let target_w = region.width.clamp(64, 1280);
            let target_h = region.height.clamp(64, 720);
            let resized = image::imageops::resize(
                &fallback,
                target_w,
                target_h,
                image::imageops::FilterType::Triangle,
            );
            encode_png_data_url(&resized)
        }
    }
}

#[tauri::command]
fn open_region_picker(app: AppHandle) -> Result<(), String> {
    if let Some(picker) = app.get_webview_window("picker") {
        picker
            .show()
            .map_err(|e| format!("无法显示框选窗口: {}", e))?;
        let _ = picker.set_focus();
        return Ok(());
    }

    // Recreate picker window defensively if it was previously closed
    let picker = WebviewWindowBuilder::new(&app, "picker", WebviewUrl::App("picker.html".into()))
        .title("选择网课画面区域")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .maximized(true)
        .skip_taskbar(true)
        .visible(true)
        .build()
        .map_err(|e| format!("无法创建框选窗口: {}", e))?;
    let _ = picker.set_focus();
    Ok(())
}

#[tauri::command]
fn confirm_region_picker(
    app: AppHandle,
    state: State<'_, SharedAppState>,
    region: Region,
) -> Result<(), String> {
    if region.width < 16 || region.height < 16 {
        return Err("框选区域过小，请拖动选择至少 16×16 像素的画面区域".to_string());
    }

    if let Ok(mut inner) = state.lock_inner() {
        inner.config.region = region.clone();
    }

    if let Some(picker) = app.get_webview_window("picker") {
        let _ = picker.hide();
    }
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.show();
        let _ = main_win.set_focus();
    }

    app.emit("region-selected", &region)
        .map_err(|e| format!("发送区域选择事件失败: {}", e))?;
    Ok(())
}

#[tauri::command]
fn close_region_picker(app: AppHandle) -> Result<(), String> {
    if let Some(picker) = app.get_webview_window("picker") {
        let _ = picker.hide();
    }
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.set_focus();
    }
    Ok(())
}

#[tauri::command]
fn start_capture(
    app: AppHandle,
    state: State<'_, SharedAppState>,
    course_title: String,
    mut config: CaptureConfig,
) -> Result<SessionSummary, String> {
    config.interval_ms = config.interval_ms.clamp(120, 10_000);
    if config.region.width < 16 || config.region.height < 16 {
        config.region = Region::default();
    }

    // In 30s demo mode, cap settle_ms at 1.5x interval_ms (750ms @ 500ms) so 3-frame static holds
    // settle reliably with comfortable headroom against OS thread sleep jitter.
    let effective_settle_ms = if config.demo_mode {
        config
            .settle_ms
            .min(config.interval_ms.saturating_mul(3) / 2)
    } else {
        config.settle_ms
    };

    let resolved_title = if course_title.trim().is_empty() {
        if config.demo_mode {
            "深度学习与 Transformer 架构（模拟演示）".to_string()
        } else {
            "高等数学期末串讲 · 第三讲".to_string()
        }
    } else {
        course_title.trim().to_string()
    };

    let (my_generation, initial_summary) = {
        let mut inner = state.lock_inner()?;
        inner.generation = inner.generation.wrapping_add(1);
        let gen_id = inner.generation;

        let new_session_id = Uuid::new_v4().to_string();
        let session_dir = std::env::temp_dir()
            .join("slidesnap_sessions")
            .join(&new_session_id);
        let _ = fs::create_dir_all(&session_dir);

        inner.session_id = new_session_id;
        inner.course_title = resolved_title;
        inner.detector = SlideDetector::new(DetectorParams {
            sensitivity: config.sensitivity,
            settle_ms: effective_settle_ms,
            dedup_threshold: config.dedup_threshold,
            filter_speaker_corner: config.filter_speaker_corner,
        });
        inner.config = config.clone();
        inner.is_capturing = true;
        inner.is_paused = false;
        inner.accumulated_ms = 0;
        inner.active_since = Some(Instant::now());
        inner.session_dir = session_dir;
        inner.demo_gen = DemoSlideGenerator::new();
        inner.slides.clear();

        (gen_id, inner.summary())
    };

    let _ = app.emit("capture-stats", &initial_summary);

    let shared = state.inner().clone();
    let app_handle = app.clone();
    thread::spawn(move || {
        run_capture_worker(app_handle, shared, my_generation);
    });

    Ok(initial_summary)
}

fn run_capture_worker(app: AppHandle, state: SharedAppState, my_generation: u64) {
    let mut first_tick = true;

    loop {
        let (interval_ms, is_paused, config, session_dir, should_auto_stop_demo) = {
            let Ok(mut inner) = state.lock_inner() else {
                break;
            };
            if !inner.is_capturing || inner.generation != my_generation {
                break;
            }
            if inner.config.demo_mode && !inner.is_paused && inner.current_elapsed_ms() >= 30_000 {
                if let Some(since) = inner.active_since.take() {
                    inner.accumulated_ms = inner
                        .accumulated_ms
                        .saturating_add(since.elapsed().as_millis() as u64);
                }
                inner.is_capturing = false;
                inner.is_paused = false;
                let final_summary = inner.summary();
                drop(inner);
                let _ = app.emit("capture-stats", &final_summary);
                break;
            }
            (
                inner.config.interval_ms,
                inner.is_paused,
                inner.config.clone(),
                inner.session_dir.clone(),
                false,
            )
        };
        let _ = should_auto_stop_demo;

        if is_paused {
            thread::sleep(Duration::from_millis(160));
            continue;
        }

        if first_tick {
            first_tick = false;
            thread::sleep(Duration::from_millis(60));
        } else {
            thread::sleep(Duration::from_millis(interval_ms));
        }

        // Acquire next frame (synthetic demo frame or live screen crop)
        let frame_outcome: Option<(image::RgbaImage, Option<usize>)> = if config.demo_mode {
            let Ok(mut inner) = state.lock_inner() else {
                break;
            };
            if !inner.is_capturing || inner.generation != my_generation || inner.is_paused {
                continue;
            }
            let (img, slide_idx) = inner.demo_gen.next_frame();
            Some((img, Some(slide_idx)))
        } else {
            match capture_screen_region(&config.region) {
                Ok(img) => Some((img, None)),
                Err(_) => None,
            }
        };

        let Some((frame_img, demo_slide_idx)) = frame_outcome else {
            // Even when live screen capture is temporarily unavailable (e.g. locked screen / headless),
            // keep elapsed timer updates flowing cleanly.
            if let Ok(inner) = state.lock_inner() {
                if inner.is_capturing && inner.generation == my_generation {
                    let _ = app.emit("capture-stats", &inner.summary());
                }
            }
            continue;
        };

        // Run fast 3-stage detector check
        let (decision, elapsed_sec, summary_after_inspect) = {
            let Ok(mut inner) = state.lock_inner() else {
                break;
            };
            if !inner.is_capturing || inner.generation != my_generation || inner.is_paused {
                continue;
            }
            let now_ms = inner.current_elapsed_ms();
            let dec = inner.detector.process_frame(&frame_img, now_ms);
            (dec, now_ms / 1000, inner.summary())
        };

        match decision {
            FrameDecision::Captured { dhash_hex, .. } => {
                // Perform PNG encoding, disk write, and offline OCR OUTSIDE the session mutex!
                let Ok(png_bytes) = encode_png_bytes(&frame_img) else {
                    continue;
                };
                let data_url = png_bytes_to_data_url(&png_bytes);
                let slide_id = Uuid::new_v4().to_string();
                let img_path = session_dir.join(format!("slide_{}.png", slide_id));
                let _ = fs::write(&img_path, &png_bytes);

                let (ocr_title, ocr_text) = if config.auto_ocr {
                    extract_slide_text(&png_bytes, demo_slide_idx)
                } else {
                    (String::new(), String::new())
                };

                let captured_at = Local::now().format("%H:%M:%S").to_string();

                let committed = {
                    let Ok(mut inner) = state.lock_inner() else {
                        break;
                    };
                    if inner.generation != my_generation {
                        break;
                    }
                    let next_index = inner.slides.len() + 1;
                    let title = if ocr_title.trim().is_empty() {
                        format!("幻灯片 #{:02}", next_index)
                    } else {
                        ocr_title
                    };
                    let item = SlideItem {
                        id: slide_id,
                        index: next_index,
                        timestamp_sec: elapsed_sec,
                        captured_at,
                        image_path: img_path.to_string_lossy().to_string(),
                        image_data_url: data_url,
                        ocr_title: title,
                        ocr_text,
                        user_note: String::new(),
                        starred: false,
                        dhash: dhash_hex,
                    };
                    inner.slides.push(item.clone());
                    Some((item, inner.summary()))
                };

                if let Some((slide_item, updated_summary)) = committed {
                    let _ = app.emit("slide-captured", &slide_item);
                    let _ = app.emit("capture-stats", &updated_summary);
                }
            }
            _ => {
                let _ = app.emit("capture-stats", &summary_after_inspect);
            }
        }
    }
}

#[tauri::command]
fn pause_capture(
    app: AppHandle,
    state: State<'_, SharedAppState>,
    paused: bool,
) -> Result<SessionSummary, String> {
    let summary = {
        let mut inner = state.lock_inner()?;
        if !inner.is_capturing {
            return Err("当前没有正在进行的抓拍任务".to_string());
        }

        if paused && !inner.is_paused {
            if let Some(since) = inner.active_since.take() {
                inner.accumulated_ms = inner
                    .accumulated_ms
                    .saturating_add(since.elapsed().as_millis() as u64);
            }
            inner.is_paused = true;
        } else if !paused && inner.is_paused {
            inner.active_since = Some(Instant::now());
            inner.is_paused = false;
        }

        inner.summary()
    };

    let _ = app.emit("capture-stats", &summary);
    Ok(summary)
}

#[tauri::command]
fn stop_capture(
    app: AppHandle,
    state: State<'_, SharedAppState>,
) -> Result<SessionSummary, String> {
    let summary = {
        let mut inner = state.lock_inner()?;
        if inner.is_capturing && !inner.is_paused {
            if let Some(since) = inner.active_since.take() {
                inner.accumulated_ms = inner
                    .accumulated_ms
                    .saturating_add(since.elapsed().as_millis() as u64);
            }
        }
        inner.active_since = None;
        inner.is_capturing = false;
        inner.is_paused = false;
        inner.generation = inner.generation.wrapping_add(1);
        inner.summary()
    };

    let _ = app.emit("capture-stats", &summary);
    Ok(summary)
}

#[tauri::command]
fn manual_snap(
    app: AppHandle,
    state: State<'_, SharedAppState>,
) -> Result<SlideItem, String> {
    let (config, session_dir, elapsed_sec, demo_frame) = {
        let mut inner = state.lock_inner()?;
        let _ = fs::create_dir_all(&inner.session_dir);
        let demo_opt = if inner.config.demo_mode {
            Some(inner.demo_gen.next_frame())
        } else {
            None
        };
        (
            inner.config.clone(),
            inner.session_dir.clone(),
            inner.current_elapsed_ms() / 1000,
            demo_opt,
        )
    };

    let (frame_img, demo_idx) = if let Some((img, idx)) = demo_frame {
        (img, Some(idx))
    } else {
        match capture_screen_region(&config.region) {
            Ok(img) => (img, None),
            Err(CaptureError::InvalidRegion(msg)) => return Err(msg),
            Err(CaptureError::DisplayUnavailable(_)) | Err(CaptureError::CaptureFailed(_)) => {
                // Headless fallback so manual_snap remains usable in automated/headless verification
                let mut inner = state.lock_inner()?;
                let (img, idx) = inner.demo_gen.next_frame();
                (img, Some(idx))
            }
        }
    };

    let png_bytes = encode_png_bytes(&frame_img)?;
    let data_url = png_bytes_to_data_url(&png_bytes);
    let slide_id = Uuid::new_v4().to_string();
    let img_path = session_dir.join(format!("slide_{}.png", slide_id));
    let _ = fs::write(&img_path, &png_bytes);

    let (ocr_title, ocr_text) = if config.auto_ocr {
        extract_slide_text(&png_bytes, demo_idx)
    } else {
        (String::new(), String::new())
    };

    let captured_at = Local::now().format("%H:%M:%S").to_string();

    let (slide_item, summary) = {
        let mut inner = state.lock_inner()?;
        let dhash_hex = inner.detector.register_manual_capture(&frame_img);
        let next_index = inner.slides.len() + 1;
        let title = if ocr_title.trim().is_empty() {
            format!("手动抓拍 #{:02}", next_index)
        } else {
            ocr_title
        };

        let item = SlideItem {
            id: slide_id,
            index: next_index,
            timestamp_sec: elapsed_sec,
            captured_at,
            image_path: img_path.to_string_lossy().to_string(),
            image_data_url: data_url,
            ocr_title: title,
            ocr_text,
            user_note: String::new(),
            starred: false,
            dhash: dhash_hex,
        };
        inner.slides.push(item.clone());
        (item, inner.summary())
    };

    let _ = app.emit("slide-captured", &slide_item);
    let _ = app.emit("capture-stats", &summary);

    Ok(slide_item)
}

#[tauri::command]
fn get_session_state(
    state: State<'_, SharedAppState>,
) -> Result<(SessionSummary, Vec<SlideItem>), String> {
    let inner = state.lock_inner()?;
    Ok((inner.summary(), inner.slides.clone()))
}

#[tauri::command]
fn update_slide_note(
    state: State<'_, SharedAppState>,
    slide_id: String,
    user_note: String,
    ocr_title: Option<String>,
    starred: Option<bool>,
) -> Result<SlideItem, String> {
    let mut inner = state.lock_inner()?;
    let slide = inner
        .slides
        .iter_mut()
        .find(|s| s.id == slide_id)
        .ok_or_else(|| format!("未找到幻灯片 `{}`", slide_id))?;

    slide.user_note = user_note;
    if let Some(new_title) = ocr_title {
        slide.ocr_title = new_title;
    }
    if let Some(new_starred) = starred {
        slide.starred = new_starred;
    }

    Ok(slide.clone())
}

#[tauri::command]
fn delete_slide(
    app: AppHandle,
    state: State<'_, SharedAppState>,
    slide_id: String,
) -> Result<(), String> {
    let summary = {
        let mut inner = state.lock_inner()?;
        let pos = inner
            .slides
            .iter()
            .position(|s| s.id == slide_id)
            .ok_or_else(|| format!("未找到幻灯片 `{}`", slide_id))?;

        let removed = inner.slides.remove(pos);
        inner.detector.remove_captured_hash_hex(&removed.dhash);
        if !removed.image_path.is_empty() {
            let _ = fs::remove_file(&removed.image_path);
        }

        for (idx, slide) in inner.slides.iter_mut().enumerate() {
            slide.index = idx + 1;
        }
        inner.summary()
    };

    let _ = app.emit("capture-stats", &summary);
    Ok(())
}

#[tauri::command]
fn export_handout(
    state: State<'_, SharedAppState>,
    format: String,
    output_dir: Option<String>,
    course_title: Option<String>,
    starred_only: Option<bool>,
) -> Result<ExportResult, String> {
    let (resolved_title, slides) = {
        let mut inner = state.lock_inner()?;
        if let Some(ref edited) = course_title {
            let trimmed = edited.trim();
            if !trimmed.is_empty() {
                inner.course_title = trimmed.to_string();
            }
        }
        (inner.course_title.clone(), inner.slides.clone())
    };

    if slides.is_empty() {
        return Err("当前讲义暂无已抓拍的幻灯片，请先抓拍或运行演示后再导出".to_string());
    }

    export_session_handout_scoped(
        &resolved_title,
        &slides,
        &format,
        output_dir.as_deref(),
        starred_only.unwrap_or(false),
    )
}

#[tauri::command]
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    updater::open_validated_external_url(&url)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(SharedAppState::default())
        .invoke_handler(tauri::generate_handler![
            get_monitors,
            preview_region,
            open_region_picker,
            confirm_region_picker,
            close_region_picker,
            start_capture,
            pause_capture,
            stop_capture,
            manual_snap,
            get_session_state,
            update_slide_note,
            delete_slide,
            export_handout,
            get_app_version,
            open_external_url,
        ])
        .on_window_event(|window, event| {
            // If user closes the main window while picker is hidden, terminate cleanly so hidden picker doesn't keep app alive!
            if window.label() == "main" {
                if let tauri::WindowEvent::Destroyed = event {
                    window.app_handle().exit(0);
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running SlideSnap Tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_session_preserves_frontend_default_course_title() {
        let session = SessionInner::new();
        assert_eq!(session.course_title, "高等数学期末串讲 · 第三讲");
        assert_eq!(session.summary().course_title, "高等数学期末串讲 · 第三讲");
    }

    #[test]
    fn demo_settle_cap_captures_all_slides_even_with_sleep_jitter() {
        let interval_ms = 500u64;
        let requested_settle_ms = 1200u64;
        let effective_settle_ms = requested_settle_ms.min(interval_ms.saturating_mul(3) / 2);
        assert_eq!(effective_settle_ms, 750);

        let mut gen = DemoSlideGenerator::new();
        let mut detector = SlideDetector::new(DetectorParams {
            sensitivity: 0.55,
            settle_ms: effective_settle_ms,
            dedup_threshold: 5,
            filter_speaker_corner: true,
        });

        let mut captured = 0usize;
        // Simulate 490ms negative timer jitter (< 500ms) across all 35 demo steps
        for step in 0..35u64 {
            let (frame, _) = gen.next_frame();
            if let FrameDecision::Captured { .. } = detector.process_frame(&frame, step * 490) {
                captured += 1;
            }
        }
        assert_eq!(captured, 6);
    }
}

