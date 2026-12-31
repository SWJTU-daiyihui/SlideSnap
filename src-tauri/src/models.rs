use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Region {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub monitor_id: Option<u32>,
}

impl Default for Region {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 1280,
            height: 720,
            monitor_id: Some(0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CaptureConfig {
    #[serde(default)]
    pub region: Region,
    #[serde(default = "default_interval_ms")]
    pub interval_ms: u64,
    #[serde(default = "default_sensitivity")]
    pub sensitivity: f32,
    #[serde(default = "default_settle_ms")]
    pub settle_ms: u64,
    #[serde(default = "default_dedup_threshold")]
    pub dedup_threshold: u32,
    #[serde(default = "default_true")]
    pub filter_speaker_corner: bool,
    #[serde(default = "default_true")]
    pub auto_ocr: bool,
    #[serde(default)]
    pub demo_mode: bool,
}

fn default_interval_ms() -> u64 {
    500
}

fn default_sensitivity() -> f32 {
    0.55
}

fn default_settle_ms() -> u64 {
    600
}

fn default_dedup_threshold() -> u32 {
    5
}

fn default_true() -> bool {
    true
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            region: Region::default(),
            interval_ms: default_interval_ms(),
            sensitivity: default_sensitivity(),
            settle_ms: default_settle_ms(),
            dedup_threshold: default_dedup_threshold(),
            filter_speaker_corner: true,
            auto_ocr: true,
            demo_mode: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SlideItem {
    pub id: String,
    pub index: usize,
    pub timestamp_sec: u64,
    pub captured_at: String,
    pub image_path: String,
    pub image_data_url: String,
    pub ocr_title: String,
    pub ocr_text: String,
    pub user_note: String,
    pub starred: bool,
    pub dhash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub session_id: String,
    pub course_title: String,
    pub is_capturing: bool,
    pub is_paused: bool,
    pub elapsed_sec: u64,
    pub frames_inspected: u64,
    pub duplicates_skipped: u64,
    pub slides_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub format: String,
    pub file_path: String,
    pub slide_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_structs_serialize_exact_camel_case_keys() {
        let monitor = MonitorInfo {
            id: 1,
            name: "Primary".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale_factor: 1.25,
            is_primary: true,
        };
        let m_json = serde_json::to_value(&monitor).unwrap();
        assert_eq!(m_json["scaleFactor"], 1.25);
        assert_eq!(m_json["isPrimary"], true);

        let cfg = CaptureConfig {
            region: Region {
                x: 100,
                y: 80,
                width: 1280,
                height: 720,
                monitor_id: Some(1),
            },
            interval_ms: 500,
            sensitivity: 0.6,
            settle_ms: 600,
            dedup_threshold: 5,
            filter_speaker_corner: true,
            auto_ocr: true,
            demo_mode: false,
        };
        let c_json = serde_json::to_value(&cfg).unwrap();
        assert_eq!(c_json["region"]["monitorId"], 1);
        assert_eq!(c_json["intervalMs"], 500);
        assert_eq!(c_json["settleMs"], 600);
        assert_eq!(c_json["dedupThreshold"], 5);
        assert_eq!(c_json["filterSpeakerCorner"], true);
        assert_eq!(c_json["autoOcr"], true);
        assert_eq!(c_json["demoMode"], false);

        let summary = SessionSummary {
            session_id: "s-1".into(),
            course_title: "数据结构与算法".into(),
            is_capturing: true,
            is_paused: false,
            elapsed_sec: 42,
            frames_inspected: 84,
            duplicates_skipped: 3,
            slides_count: 6,
        };
        let s_json = serde_json::to_value(&summary).unwrap();
        assert_eq!(s_json["sessionId"], "s-1");
        assert_eq!(s_json["courseTitle"], "数据结构与算法");
        assert_eq!(s_json["isCapturing"], true);
        assert_eq!(s_json["isPaused"], false);
        assert_eq!(s_json["elapsedSec"], 42);
        assert_eq!(s_json["framesInspected"], 84);
        assert_eq!(s_json["duplicatesSkipped"], 3);
        assert_eq!(s_json["slidesCount"], 6);

        let slide = SlideItem {
            id: "id-1".into(),
            index: 1,
            timestamp_sec: 12,
            captured_at: "10:05:12".into(),
            image_path: "/tmp/s1.png".into(),
            image_data_url: "data:image/png;base64,AAA".into(),
            ocr_title: "第一章 绪论".into(),
            ocr_text: "时间复杂度分析".into(),
            user_note: "重点考".into(),
            starred: true,
            dhash: "0123456789abcdef".into(),
        };
        let sl_json = serde_json::to_value(&slide).unwrap();
        assert_eq!(sl_json["timestampSec"], 12);
        assert_eq!(sl_json["capturedAt"], "10:05:12");
        assert_eq!(sl_json["imagePath"], "/tmp/s1.png");
        assert_eq!(sl_json["imageDataUrl"], "data:image/png;base64,AAA");
        assert_eq!(sl_json["ocrTitle"], "第一章 绪论");
        assert_eq!(sl_json["ocrText"], "时间复杂度分析");
        assert_eq!(sl_json["userNote"], "重点考");

        let exp = ExportResult {
            format: "docx".into(),
            file_path: "/tmp/out.docx".into(),
            slide_count: 6,
        };
        let e_json = serde_json::to_value(&exp).unwrap();
        assert_eq!(e_json["filePath"], "/tmp/out.docx");
        assert_eq!(e_json["slideCount"], 6);
    }
}
