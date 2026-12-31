use std::io::Cursor;

use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use image::{ImageFormat, Rgba, RgbaImage};

use crate::models::{MonitorInfo, Region};

#[derive(Debug)]
pub enum CaptureError {
    InvalidRegion(String),
    DisplayUnavailable(String),
    CaptureFailed(String),
}

impl std::fmt::Display for CaptureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CaptureError::InvalidRegion(msg) => write!(f, "无效的抓拍区域: {}", msg),
            CaptureError::DisplayUnavailable(msg) => write!(f, "当前环境无可用图形显示服务: {}", msg),
            CaptureError::CaptureFailed(msg) => write!(f, "屏幕画面抓取失败: {}", msg),
        }
    }
}

/// Enumerates physical/virtual monitors via `xcap`, falling back gracefully to a 1920x1080
/// virtual descriptor if running in a headless environment without X11/Wayland.
pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    match xcap::Monitor::all() {
        Ok(monitors) if !monitors.is_empty() => monitors
            .iter()
            .enumerate()
            .map(|(idx, m)| {
                let id = m.id().unwrap_or(idx as u32);
                let width = m.width().unwrap_or(1920);
                let height = m.height().unwrap_or(1080);
                let x = m.x().unwrap_or(0);
                let y = m.y().unwrap_or(0);
                let scale_factor = (m.scale_factor().unwrap_or(1.0) as f64).max(1.0);
                let is_primary = m.is_primary().unwrap_or(idx == 0);
                let raw_name = m
                    .friendly_name()
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| m.name().ok())
                    .unwrap_or_default();
                let trimmed = raw_name.trim();
                let name = if trimmed.is_empty() {
                    format!("显示器 {} ({}×{})", idx + 1, width, height)
                } else {
                    format!("{} ({}×{})", trimmed, width, height)
                };
                MonitorInfo {
                    id,
                    name,
                    x,
                    y,
                    width,
                    height,
                    scale_factor,
                    is_primary,
                }
            })
            .collect(),
        _ => vec![MonitorInfo {
            id: 0,
            name: "主显示器 (1920×1080)".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
            is_primary: true,
        }],
    }
}

/// Captures and crops the requested screen `Region` via `xcap`.
pub fn capture_screen_region(region: &Region) -> Result<RgbaImage, CaptureError> {
    if region.width < 4 || region.height < 4 {
        return Err(CaptureError::InvalidRegion(format!(
            "宽高过小 ({}×{})",
            region.width, region.height
        )));
    }

    let monitors = xcap::Monitor::all()
        .map_err(|e| CaptureError::DisplayUnavailable(e.to_string()))?;
    if monitors.is_empty() {
        return Err(CaptureError::DisplayUnavailable(
            "未检测到连接的显示器".to_string(),
        ));
    }

    let target = region
        .monitor_id
        .and_then(|mid| monitors.iter().find(|m| m.id().ok() == Some(mid)))
        .or_else(|| {
            monitors.iter().find(|m| {
                let mx = m.x().unwrap_or(0);
                let my = m.y().unwrap_or(0);
                let mw = m.width().unwrap_or(1920) as i32;
                let mh = m.height().unwrap_or(1080) as i32;
                region.x >= mx && region.x < mx + mw && region.y >= my && region.y < my + mh
            })
        })
        .or_else(|| monitors.iter().find(|m| m.is_primary().unwrap_or(false)))
        .unwrap_or(&monitors[0]);

    let target_x = target.x().unwrap_or(0);
    let target_y = target.y().unwrap_or(0);
    let mon_unit_w = target.width().unwrap_or(1920).max(1);
    let mon_unit_h = target.height().unwrap_or(1080).max(1);

    let rel_x = if region.x >= target_x && (region.x - target_x) < mon_unit_w as i32 {
        (region.x - target_x).max(0) as u32
    } else {
        region.x.max(0) as u32
    };
    let rel_y = if region.y >= target_y && (region.y - target_y) < mon_unit_h as i32 {
        (region.y - target_y).max(0) as u32
    } else {
        region.y.max(0) as u32
    };

    let unit_crop_x = rel_x.min(mon_unit_w.saturating_sub(1));
    let unit_crop_y = rel_y.min(mon_unit_h.saturating_sub(1));
    let unit_crop_w = region.width.min(mon_unit_w.saturating_sub(unit_crop_x)).max(1);
    let unit_crop_h = region.height.min(mon_unit_h.saturating_sub(unit_crop_y)).max(1);

    // Fast path: native OS region capture
    if let Ok(direct) = target.capture_region(unit_crop_x, unit_crop_y, unit_crop_w, unit_crop_h) {
        return Ok(direct);
    }

    // Fallback: full-monitor capture + clamped software crop (handles HiDPI unit differences safely)
    let full_img = target
        .capture_image()
        .map_err(|e| CaptureError::CaptureFailed(e.to_string()))?;
    let mon_w = full_img.width().max(1);
    let mon_h = full_img.height().max(1);

    let crop_x = rel_x.min(mon_w.saturating_sub(1));
    let crop_y = rel_y.min(mon_h.saturating_sub(1));
    let crop_w = region.width.min(mon_w.saturating_sub(crop_x)).max(1);
    let crop_h = region.height.min(mon_h.saturating_sub(crop_y)).max(1);

    Ok(image::imageops::crop_imm(&full_img, crop_x, crop_y, crop_w, crop_h).to_image())
}

/// Encodes an `RgbaImage` as raw PNG bytes.
pub fn encode_png_bytes(img: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::with_capacity(64 * 1024));
    img.write_to(&mut buf, ImageFormat::Png)
        .map_err(|e| format!("PNG 编码失败: {}", e))?;
    Ok(buf.into_inner())
}

/// Encodes raw PNG bytes into a `data:image/png;base64,...` data URL.
pub fn png_bytes_to_data_url(png_bytes: &[u8]) -> String {
    format!(
        "data:image/png;base64,{}",
        BASE64_STANDARD.encode(png_bytes)
    )
}

/// Encodes an `RgbaImage` directly into a `data:image/png;base64,...` data URL.
pub fn encode_png_data_url(img: &RgbaImage) -> Result<String, String> {
    let bytes = encode_png_bytes(img)?;
    Ok(png_bytes_to_data_url(&bytes))
}

/// Metadata & curated Chinese lecture content for each synthetic slide in `DemoSlideGenerator`.
#[derive(Debug, Clone)]
pub struct DemoSlideMeta {
    pub slide_index: usize,
    pub ascii_tag: &'static str,
    pub ascii_subtitle: &'static str,
    pub ocr_title: &'static str,
    pub ocr_text: &'static str,
    pub accent_rgb: [u8; 3],
}

pub const DEMO_LECTURE_SLIDES: [DemoSlideMeta; 6] = [
    DemoSlideMeta {
        slide_index: 0,
        ascii_tag: "01 TRANSFORMER ARCHITECTURE",
        ascii_subtitle: "ENCODER-DECODER & SELF-ATTENTION OVERVIEW",
        ocr_title: "第 1 讲 · Transformer 架构与自注意力总览",
        ocr_text: "• 摒弃 RNN 顺序依赖，基于 Self-Attention 实现全序列并行建模\n• Encoder-Decoder 双栈结构：多头注意力 + 前馈网络 (FFN)\n• 残差连接 (Residual) 与 LayerNorm 保障深层网络梯度稳定",
        accent_rgb: [30, 78, 184],
    },
    DemoSlideMeta {
        slide_index: 1,
        ascii_tag: "02 SCALED DOT-PRODUCT ATTENTION",
        ascii_subtitle: "SOFTMAX( Q * K^T / SQRT(D_K) ) * V",
        ocr_title: "核心公式 · 缩放点积注意力 (Scaled Dot-Product)",
        ocr_text: "• 核心公式：Attention(Q, K, V) = softmax(QK^T / √d_k) V\n• 缩放因子 √d_k 抑制高维内积方差膨胀，防止 Softmax 落入梯度饱和区\n• Causal Mask 上三角负无穷掩码确保自回归解码不泄露未来 Token",
        accent_rgb: [15, 118, 110],
    },
    DemoSlideMeta {
        slide_index: 2,
        ascii_tag: "03 MULTI-HEAD SUBSPACE PROJECTION",
        ascii_subtitle: "CONCAT( HEAD_1 ... HEAD_H ) * W_O",
        ocr_title: "多头注意力 · Multi-Head 子空间特征解耦",
        ocr_text: "• 将 d_model 投影至 h 个独立低维子空间 (d_k = d_model / h)\n• 不同注意力头分别关注局部句法结构、指代消解与长程语义关联\n• 时间与显存复杂度均为 O(N² · d)，长文本场景需关注序列平方瓶颈",
        accent_rgb: [109, 40, 217],
    },
    DemoSlideMeta {
        slide_index: 3,
        ascii_tag: "04 POSITIONAL ENCODING & ROPE",
        ascii_subtitle: "ROTARY POSITION EMBEDDING IN COMPLEX PLANE",
        ocr_title: "位置编码演进 · 正余弦编码与 RoPE 旋转位置编码",
        ocr_text: "• 纯注意力机制具有置换不变性，必须显式注入词序位置信息\n• RoPE 通过二维复平面旋转矩阵将绝对位置转化为内积中的相对距离衰减\n• 天然兼容线性注意力与长上下文外推 (NTK-Aware / YaRN)",
        accent_rgb: [194, 65, 12],
    },
    DemoSlideMeta {
        slide_index: 4,
        ascii_tag: "05 KV CACHE & FLASH-ATTENTION",
        ascii_subtitle: "GPU SRAM TILING & IO-AWARE MEMORY HIERARCHY",
        ocr_title: "推理与训练加速 · KV Cache 与 FlashAttention",
        ocr_text: "• KV Cache 缓存历史步 Key/Value 张量，自回归单步解码降至 O(N)\n• FlashAttention 利用 GPU 片上高速 SRAM 分块计算在线 Softmax\n• 避免实例化完整 N×N 注意力矩阵，HBM 显存读写大幅降低",
        accent_rgb: [180, 35, 78],
    },
    DemoSlideMeta {
        slide_index: 5,
        ascii_tag: "06 PARAMETER-EFFICIENT FINETUNING",
        ascii_subtitle: "LORA LOW-RANK ADAPTATION: W = W_0 + B * A",
        ocr_title: "本章总结与思考 · 大模型高效微调 (LoRA)",
        ocr_text: "• 冻结预训练主干权重 W_0，仅训练低秩旁路矩阵 ΔW = B·A (r ≪ d)\n• 可训练参数量减少 99%+，训练显存降低约 2/3，推理期可无缝合并零延迟\n• 课后思考题：当 d=4096, r=8 时，单层线性投影参数压缩比是多少？",
        accent_rgb: [14, 116, 144],
    },
];

pub fn get_demo_slide_meta(slide_idx: usize) -> &'static DemoSlideMeta {
    &DEMO_LECTURE_SLIDES[slide_idx % DEMO_LECTURE_SLIDES.len()]
}

#[derive(Debug, Clone, Copy)]
enum DemoStep {
    /// Crisp static slide (with optional subtle speaker PiP phase `Some(phase)`).
    Static {
        slide: usize,
        speaker_phase: Option<u8>,
    },
    /// Animated wipe/blend transition between two slides (should be filtered by `settle_ms`).
    Transition {
        from: usize,
        to: usize,
        progress_pct: u8,
    },
}

/// Pure-Rust 1280x720 synthetic online-course generator (`demo_mode: true`).
/// Produces realistic academic slides, bottom-right webcam speaker movements,
/// wipe transitions, and slide back-flips so users can watch smart capture + deduplication live!
#[derive(Debug, Clone)]
pub struct DemoSlideGenerator {
    tick: usize,
    last_active_slide: usize,
}

impl Default for DemoSlideGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl DemoSlideGenerator {
    pub fn new() -> Self {
        Self {
            tick: 0,
            last_active_slide: 0,
        }
    }

    pub fn active_slide_index(&self) -> usize {
        self.last_active_slide
    }

    /// Generates the next 1280x720 lecture video frame along with the active demo slide index.
    pub fn next_frame(&mut self) -> (RgbaImage, usize) {
        const SCRIPT: &[DemoStep] = &[
            // Slide 1 settles -> Captured (#1)
            DemoStep::Static { slide: 0, speaker_phase: Some(0) },
            DemoStep::Static { slide: 0, speaker_phase: Some(0) },
            DemoStep::Static { slide: 0, speaker_phase: Some(0) },
            // Instructor moves in bottom-right webcam -> Corner-speaker filter ignores!
            DemoStep::Static { slide: 0, speaker_phase: Some(1) },
            DemoStep::Static { slide: 0, speaker_phase: Some(2) },
            // Animated slide wipe transition 1 -> 2 -> Debounce waits!
            DemoStep::Transition { from: 0, to: 1, progress_pct: 45 },
            // Slide 2 settles -> Captured (#2)
            DemoStep::Static { slide: 1, speaker_phase: Some(0) },
            DemoStep::Static { slide: 1, speaker_phase: Some(0) },
            DemoStep::Static { slide: 1, speaker_phase: Some(0) },
            // Webcam motion on Slide 2 -> Ignored!
            DemoStep::Static { slide: 1, speaker_phase: Some(3) },
            // Transition 2 -> 3
            DemoStep::Transition { from: 1, to: 2, progress_pct: 55 },
            // Slide 3 settles -> Captured (#3)
            DemoStep::Static { slide: 2, speaker_phase: Some(0) },
            DemoStep::Static { slide: 2, speaker_phase: Some(0) },
            DemoStep::Static { slide: 2, speaker_phase: Some(0) },
            DemoStep::Static { slide: 2, speaker_phase: Some(1) },
            // Lecturer flips BACK to Slide 1! -> Deduplication skips & increments duplicates_skipped!
            DemoStep::Static { slide: 0, speaker_phase: Some(0) },
            DemoStep::Static { slide: 0, speaker_phase: Some(0) },
            DemoStep::Static { slide: 0, speaker_phase: Some(0) },
            // Transition 1 -> 4
            DemoStep::Transition { from: 0, to: 3, progress_pct: 50 },
            // Slide 4 settles -> Captured (#4)
            DemoStep::Static { slide: 3, speaker_phase: Some(0) },
            DemoStep::Static { slide: 3, speaker_phase: Some(0) },
            DemoStep::Static { slide: 3, speaker_phase: Some(0) },
            DemoStep::Static { slide: 3, speaker_phase: Some(2) },
            // Slide 5 settles -> Captured (#5)
            DemoStep::Transition { from: 3, to: 4, progress_pct: 40 },
            DemoStep::Static { slide: 4, speaker_phase: Some(0) },
            DemoStep::Static { slide: 4, speaker_phase: Some(0) },
            DemoStep::Static { slide: 4, speaker_phase: Some(0) },
            // Lecturer briefly revisits Slide 2 -> Deduplication skips #2!
            DemoStep::Static { slide: 1, speaker_phase: Some(0) },
            DemoStep::Static { slide: 1, speaker_phase: Some(0) },
            DemoStep::Static { slide: 1, speaker_phase: Some(0) },
            // Slide 6 settles -> Captured (#6)
            DemoStep::Transition { from: 1, to: 5, progress_pct: 60 },
            DemoStep::Static { slide: 5, speaker_phase: Some(0) },
            DemoStep::Static { slide: 5, speaker_phase: Some(0) },
            DemoStep::Static { slide: 5, speaker_phase: Some(0) },
            DemoStep::Static { slide: 5, speaker_phase: Some(3) },
        ];

        let step = SCRIPT[self.tick % SCRIPT.len()];
        self.tick += 1;

        match step {
            DemoStep::Static {
                slide,
                speaker_phase,
            } => {
                self.last_active_slide = slide;
                let mut img = render_demo_slide(slide);
                if let Some(phase) = speaker_phase {
                    draw_speaker_pip(&mut img, phase);
                }
                (img, slide)
            }
            DemoStep::Transition {
                from,
                to,
                progress_pct,
            } => {
                self.last_active_slide = to;
                let img_a = render_demo_slide(from);
                let img_b = render_demo_slide(to);
                let wipe = render_wipe_transition(&img_a, &img_b, progress_pct);
                (wipe, to)
            }
        }
    }
}

/// Renders a crisp 1280x720 synthetic academic PPT slide in pure Rust.
/// Every slide index `0..6` uses a distinct macro layout + diagram geometry so perceptual dHashes
/// are widely separated while remaining crystal-clear in previews and exported handouts.
pub fn render_demo_slide(slide_idx: usize) -> RgbaImage {
    let w = 1280u32;
    let h = 720u32;
    let meta = get_demo_slide_meta(slide_idx);
    let accent = Rgba([meta.accent_rgb[0], meta.accent_rgb[1], meta.accent_rgb[2], 255]);
    let dark_ink = Rgba([20, 29, 48, 255]);
    let muted_ink = Rgba([88, 102, 126, 255]);
    let card_bg = Rgba([255, 255, 255, 255]);

    // Soft off-white academic canvas
    let mut img = RgbaImage::from_pixel(w, h, Rgba([243, 246, 252, 255]));

    // Top header banner (varies position/style subtly + distinct accent bar)
    fill_rect(&mut img, 0, 0, w, 96, accent);
    fill_rect(
        &mut img,
        0,
        96,
        w,
        6,
        Rgba([248, 191, 60, 255]),
    );

    // Slide header text rendered via built-in 5x7 pixel bitmap font
    draw_bitmap_text(&mut img, 42, 24, meta.ascii_tag, 4, Rgba([255, 255, 255, 255]));
    draw_bitmap_text(
        &mut img,
        44,
        62,
        meta.ascii_subtitle,
        2,
        Rgba([222, 235, 255, 255]),
    );

    // Top-right page badge
    fill_rect(&mut img, 1085, 22, 155, 50, Rgba([15, 23, 42, 215]));
    let page_label = format!("PAGE 0{}/06", (slide_idx % 6) + 1);
    draw_bitmap_text(&mut img, 1105, 39, &page_label, 2, Rgba([252, 211, 77, 255]));

    // Distinct slide body macro-layouts so every slide has unique visual structure & dHash (>15 bits apart)
    match slide_idx % 6 {
        0 => {
            // Layout 0: Left dark architecture tower + 3 right horizontal cards
            fill_rect(&mut img, 44, 132, 500, 510, Rgba([22, 34, 62, 255]));
            fill_rect(&mut img, 84, 168, 420, 110, Rgba([49, 112, 228, 255]));
            draw_bitmap_text(&mut img, 116, 210, "MULTI-HEAD ATTN", 3, card_bg);
            fill_rect(&mut img, 84, 316, 420, 110, Rgba([16, 185, 129, 255]));
            draw_bitmap_text(&mut img, 124, 358, "ADD & LAYERNORM", 3, card_bg);
            fill_rect(&mut img, 84, 464, 420, 110, Rgba([245, 158, 11, 255]));
            draw_bitmap_text(&mut img, 134, 506, "FEED-FORWARD", 3, dark_ink);

            for i in 0..3u32 {
                let cy = 136 + i * 172;
                fill_rect(&mut img, 584, cy, 648, 148, card_bg);
                fill_rect(&mut img, 584, cy, 14, 148, accent);
                fill_rect(&mut img, 622, cy + 28, 360 - i * 40, 20, dark_ink);
                fill_rect(&mut img, 622, cy + 68, 560, 14, muted_ink);
                fill_rect(&mut img, 622, cy + 98, 490, 14, Rgba([148, 163, 184, 255]));
            }
        }
        1 => {
            // Layout 1: Top wide formula banner + Bottom-Right dark Q*K^T attention heatmap matrix
            fill_rect(&mut img, 44, 128, 1192, 136, Rgba([18, 46, 52, 255]));
            draw_bitmap_text(
                &mut img,
                84,
                178,
                "ATTN(Q,K,V) = SOFTMAX( Q*K^T / SQRT(D) ) * V",
                3,
                Rgba([110, 231, 183, 255]),
            );

            // Left notes card
            fill_rect(&mut img, 44, 292, 460, 350, card_bg);
            fill_rect(&mut img, 44, 292, 460, 12, accent);
            for row in 0..5u32 {
                fill_rect(&mut img, 76, 336 + row * 58, 28, 28, accent);
                fill_rect(&mut img, 122, 342 + row * 58, 340 - (row % 2) * 50, 16, dark_ink);
            }

            // Right large 6x5 attention matrix heatmap
            fill_rect(&mut img, 536, 292, 700, 350, Rgba([24, 32, 48, 255]));
            for r in 0..5u32 {
                for c in 0..6u32 {
                    let masked = c > r + 1;
                    let color = if masked {
                        Rgba([38, 48, 68, 255])
                    } else if c == r {
                        Rgba([250, 204, 21, 255])
                    } else {
                        Rgba([20, 184, 166, 255])
                    };
                    fill_rect(&mut img, 568 + c * 108, 320 + r * 60, 92, 46, color);
                }
            }
        }
        2 => {
            // Layout 2: 4 vertical Multi-Head columns across center + wide dark bottom concat bar
            let head_colors = [
                Rgba([124, 58, 237, 255]),
                Rgba([37, 99, 235, 255]),
                Rgba([219, 39, 119, 255]),
                Rgba([5, 150, 105, 255]),
            ];
            for h_idx in 0..4u32 {
                let hx = 48 + h_idx * 304;
                fill_rect(&mut img, hx, 134, 276, 330, card_bg);
                fill_rect(&mut img, hx, 134, 276, 76, head_colors[h_idx as usize]);
                let title = format!("HEAD #{}", h_idx + 1);
                draw_bitmap_text(&mut img, hx + 52, 160, &title, 3, card_bg);
                fill_rect(&mut img, hx + 28, 240, 220, 90, Rgba([230, 236, 248, 255]));
                fill_rect(&mut img, hx + 28, 356, 190, 18, dark_ink);
                fill_rect(&mut img, hx + 28, 392, 150, 14, muted_ink);
            }
            fill_rect(&mut img, 48, 494, 920, 148, Rgba([28, 22, 56, 255]));
            draw_bitmap_text(
                &mut img,
                92,
                554,
                "CONCAT(H1, H2, H3, H4) * W_O  -->  O(N^2 * D)",
                3,
                Rgba([233, 213, 255, 255]),
            );
        }
        3 => {
            // Layout 3: Diagonal/Circular RoPE dark canvas on Right-Center + Left stacked wave bars
            for band in 0..6u32 {
                let by = 136 + band * 84;
                let bw = 260 + ((band * 97) % 340);
                let col = if band % 2 == 0 {
                    Rgba([234, 88, 12, 255])
                } else {
                    Rgba([30, 41, 59, 255])
                };
                fill_rect(&mut img, 48, by, bw, 58, col);
            }
            fill_rect(&mut img, 660, 136, 572, 340, Rgba([23, 23, 38, 255]));
            draw_circle(&mut img, 946, 306, 128, Rgba([251, 146, 60, 255]));
            draw_circle(&mut img, 946, 306, 86, Rgba([23, 23, 38, 255]));
            draw_circle(&mut img, 946, 306, 32, Rgba([56, 189, 248, 255]));
            draw_bitmap_text(&mut img, 760, 158, "ROPE ROTATION MATRIX", 3, card_bg);
        }
        4 => {
            // Layout 4: Two-tier GPU Memory Hierarchy (Top dark HBM block, Middle bright SRAM tiles, Left metrics)
            fill_rect(&mut img, 48, 132, 360, 512, Rgba([136, 19, 55, 255]));
            draw_bitmap_text(&mut img, 84, 180, "IO-AWARE", 4, card_bg);
            draw_bitmap_text(&mut img, 84, 235, "FLASH ATTN", 3, Rgba([253, 224, 71, 255]));
            fill_rect(&mut img, 84, 310, 288, 130, Rgba([255, 241, 242, 255]));
            draw_bitmap_text(&mut img, 108, 362, "SRAM 19 TB/S", 3, dark_ink);
            fill_rect(&mut img, 84, 470, 288, 130, Rgba([30, 41, 59, 255]));
            draw_bitmap_text(&mut img, 108, 522, "HBM  1.5 TB/S", 3, card_bg);

            // Right tiled checkerboard block
            fill_rect(&mut img, 444, 132, 788, 336, card_bg);
            for tr in 0..4u32 {
                for tc in 0..6u32 {
                    let c = if (tr + tc) % 2 == 0 {
                        Rgba([244, 63, 94, 255])
                    } else {
                        Rgba([241, 245, 249, 255])
                    };
                    fill_rect(&mut img, 478 + tc * 122, 162 + tr * 72, 104, 56, c);
                }
            }
            fill_rect(&mut img, 444, 492, 520, 152, dark_ink);
            draw_bitmap_text(&mut img, 478, 554, "KV CACHE: O(N) STEP", 3, Rgba([103, 232, 249, 255]));
        }
        _ => {
            // Layout 5: LoRA Frozen W0 large cyan/navy square + Slim low-rank orange bottleneck blocks
            fill_rect(&mut img, 56, 152, 420, 470, Rgba([15, 52, 96, 255]));
            draw_bitmap_text(&mut img, 118, 350, "FROZEN W_0", 4, card_bg);
            draw_bitmap_text(&mut img, 122, 410, "(4096 X 4096)", 3, Rgba([125, 211, 252, 255]));

            // Plus sign
            fill_rect(&mut img, 514, 372, 68, 20, dark_ink);
            fill_rect(&mut img, 538, 348, 20, 68, dark_ink);

            // Low-rank B & A slim matrices
            fill_rect(&mut img, 622, 168, 120, 438, Rgba([245, 158, 11, 255]));
            draw_bitmap_text(&mut img, 658, 370, "B", 4, dark_ink);

            fill_rect(&mut img, 782, 316, 420, 120, Rgba([234, 88, 12, 255]));
            draw_bitmap_text(&mut img, 940, 360, "A (RANK R=8)", 3, card_bg);

            fill_rect(&mut img, 782, 152, 420, 128, card_bg);
            draw_bitmap_text(&mut img, 812, 204, "99.6% PARAMS SAVED", 3, accent);
        }
    }

    // Bottom course progress footer bar (outside bottom-right webcam region)
    fill_rect(&mut img, 0, 694, w, 26, Rgba([15, 23, 42, 255]));
    let progress_w = ((slide_idx as u32 % 6) + 1) * w / 6;
    fill_rect(&mut img, 0, 694, progress_w, 8, Rgba([56, 189, 248, 255]));

    img
}

/// Draws a realistic Picture-in-Picture instructor webcam box strictly inside the bottom-right
/// 2x2 grid tiles (`x in 980..1264, y in 548..684`, <= 4 of 64 blocks = 6.25% <= 20%).
fn draw_speaker_pip(img: &mut RgbaImage, phase: u8) {
    let x0 = 992u32;
    let y0 = 548u32;
    let pw = 256u32;
    let ph = 136u32;

    // Webcam frame border
    fill_rect(img, x0 - 4, y0 - 4, pw + 8, ph + 8, Rgba([15, 23, 42, 255]));
    // Studio background shifts brightness/pose with `phase` to simulate real lecturer motion
    let bg_luma = match phase % 4 {
        0 => [34, 48, 72],
        1 => [185, 198, 218],
        2 => [58, 92, 118],
        _ => [215, 178, 132],
    };
    fill_rect(img, x0, y0, pw, ph, Rgba([bg_luma[0], bg_luma[1], bg_luma[2], 255]));

    // Animated lecturer silhouette (shifts horizontally with phase)
    let head_cx = x0 + 116 + ((phase as u32 % 4) * 14);
    let head_cy = y0 + 50;
    draw_circle(img, head_cx, head_cy, 24, Rgba([242, 202, 172, 255]));
    fill_rect(
        img,
        head_cx.saturating_sub(46),
        y0 + 78,
        92,
        58,
        Rgba([22, 30, 46, 255]),
    );

    // Live audio indicator badge
    fill_rect(img, x0 + 10, y0 + 10, 56, 20, Rgba([220, 38, 38, 255]));
    draw_bitmap_text(img, x0 + 17, y0 + 13, "LIVE", 2, Rgba([255, 255, 255, 255]));
}

fn render_wipe_transition(from: &RgbaImage, to: &RgbaImage, progress_pct: u8) -> RgbaImage {
    let (w, h) = from.dimensions();
    let split_x = (w * (progress_pct.clamp(10, 90) as u32)) / 100;
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let px = if x + 40 < split_x {
                *to.get_pixel(x, y)
            } else if x > split_x + 40 {
                *from.get_pixel(x, y)
            } else {
                // Soft blend seam in the transition zone
                let t = (x + 40 - split_x) as f32 / 80.0;
                let pa = to.get_pixel(x, y).0;
                let pb = from.get_pixel(x, y).0;
                Rgba([
                    (pa[0] as f32 * (1.0 - t) + pb[0] as f32 * t) as u8,
                    (pa[1] as f32 * (1.0 - t) + pb[1] as f32 * t) as u8,
                    (pa[2] as f32 * (1.0 - t) + pb[2] as f32 * t) as u8,
                    255,
                ])
            };
            out.put_pixel(x, y, px);
        }
    }
    out
}

fn fill_rect(img: &mut RgbaImage, x0: u32, y0: u32, w: u32, h: u32, color: Rgba<u8>) {
    let max_x = (x0 + w).min(img.width());
    let max_y = (y0 + h).min(img.height());
    for y in y0.min(img.height())..max_y {
        for x in x0.min(img.width())..max_x {
            img.put_pixel(x, y, color);
        }
    }
}

fn draw_circle(img: &mut RgbaImage, cx: u32, cy: u32, radius: u32, color: Rgba<u8>) {
    let r2 = (radius as i64) * (radius as i64);
    let min_x = cx.saturating_sub(radius);
    let max_x = (cx + radius).min(img.width().saturating_sub(1));
    let min_y = cy.saturating_sub(radius);
    let max_y = (cy + radius).min(img.height().saturating_sub(1));
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as i64 - cx as i64;
            let dy = y as i64 - cy as i64;
            if dx * dx + dy * dy <= r2 {
                img.put_pixel(x, y, color);
            }
        }
    }
}

/// Compact 5x7 uppercase ASCII & math symbol bitmap font so zero external `.ttf` files are needed!
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '=' => [0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000],
        '*' => [0b00000, 0b10101, 0b01110, 0b11111, 0b01110, 0b10101, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00010, 0b00100],
        '_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
        '^' => [0b00100, 0b01010, 0b10001, 0b00000, 0b00000, 0b00000, 0b00000],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '#' => [0b01010, 0b11111, 0b01010, 0b01010, 0b11111, 0b01010, 0b00000],
        '&' => [0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101],
        '>' => [0b10000, 0b01000, 0b00100, 0b00010, 0b00100, 0b01000, 0b10000],
        _ => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
    }
}

fn draw_bitmap_text(
    img: &mut RgbaImage,
    start_x: u32,
    start_y: u32,
    text: &str,
    scale: u32,
    color: Rgba<u8>,
) {
    let mut cursor_x = start_x;
    let scale = scale.max(1);
    for ch in text.chars() {
        let rows = glyph_5x7(ch);
        for (r_idx, &row_bits) in rows.iter().enumerate() {
            for col in 0..5u32 {
                if (row_bits >> (4 - col)) & 1 == 1 {
                    fill_rect(
                        img,
                        cursor_x + col * scale,
                        start_y + (r_idx as u32) * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
        cursor_x += 6 * scale;
        if cursor_x >= img.width().saturating_sub(6 * scale) {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detector::{compute_dhash, hamming_distance, DetectorParams, FrameDecision, SlideDetector};

    #[test]
    fn all_six_demo_slides_have_distinct_perceptual_hashes() {
        let hashes: Vec<u64> = (0..6)
            .map(|idx| compute_dhash(&render_demo_slide(idx)))
            .collect();

        for i in 0..hashes.len() {
            for j in (i + 1)..hashes.len() {
                let dist = hamming_distance(hashes[i], hashes[j]);
                assert!(
                    dist > 8,
                    "Demo slide {} and {} dHashes too close: hamming={}",
                    i,
                    j,
                    dist
                );
            }
        }
    }

    #[test]
    fn demo_slide_generator_drives_full_capture_and_dedup_pipeline() {
        let mut gen = DemoSlideGenerator::new();
        let mut detector = SlideDetector::new(DetectorParams {
            sensitivity: 0.55,
            settle_ms: 500,
            dedup_threshold: 5,
            filter_speaker_corner: true,
        });

        let mut captured_count = 0usize;
        for step in 0..35u64 {
            let (frame, _slide_idx) = gen.next_frame();
            if let FrameDecision::Captured { .. } = detector.process_frame(&frame, step * 500) {
                captured_count += 1;
            }
        }

        assert_eq!(
            captured_count, 6,
            "35-step demo lecture script should capture all 6 unique slides"
        );
        assert_eq!(
            detector.duplicates_skipped, 2,
            "35-step demo lecture script should skip exactly 2 revisited duplicate slides"
        );
    }
}
