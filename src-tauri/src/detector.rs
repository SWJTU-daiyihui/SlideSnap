use image::RgbaImage;

/// Maximum fraction of 8x8 blocks (out of 64) allowed to change while still
/// being treated as localized speaker/webcam motion (20% of 64 = 12.8 -> 12 blocks).
pub const SPEAKER_CORNER_MAX_BLOCKS: usize = 12;

#[derive(Debug, Clone)]
pub struct FrameFeatures {
    pub dhash: u64,
    pub grid_luma: [f32; 64],
}

impl FrameFeatures {
    pub fn from_image(img: &RgbaImage) -> Self {
        Self {
            dhash: compute_dhash(img),
            grid_luma: compute_grid_luminance(img),
        }
    }

    pub fn dhash_hex(&self) -> String {
        dhash_to_hex(self.dhash)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameDecision {
    /// Frame is effectively identical to the last captured stable slide.
    Unchanged,
    /// Localized motion (<= 20% of 64 blocks changed while >= 80% stayed static),
    /// e.g. bottom-right instructor webcam or mouse cursor movement.
    FilteredSpeakerCorner { changed_blocks: usize },
    /// Major slide change detected; waiting for inter-frame motion to settle for `settle_ms`.
    Stabilizing { settled_ms: u64 },
    /// Frame settled, but its perceptual dHash matched a previously captured slide in this session.
    DuplicateSkipped {
        dhash: String,
        matched_dhash: String,
        hamming_distance: u32,
    },
    /// Crisp, settled, non-duplicate slide ready to be saved & emitted!
    Captured {
        dhash: u64,
        dhash_hex: String,
    },
}

#[derive(Debug, Clone)]
pub struct DetectorParams {
    pub sensitivity: f32,
    pub settle_ms: u64,
    pub dedup_threshold: u32,
    pub filter_speaker_corner: bool,
}

impl Default for DetectorParams {
    fn default() -> Self {
        Self {
            sensitivity: 0.55,
            settle_ms: 600,
            dedup_threshold: 5,
            filter_speaker_corner: true,
        }
    }
}

#[derive(Debug, Clone)]
struct PendingCandidate {
    prev_features: FrameFeatures,
    stable_since_ms: u64,
}

/// Three-stage smart PPT flip detector:
/// 1. Corner-speaker filter (8x8 grid luminance delta <= 20% blocks ignored)
/// 2. Transition stabilization debounce (`settle_ms` inter-frame quiet window)
/// 3. Session-wide perceptual dHash deduplication (`<= dedup_threshold` Hamming distance)
#[derive(Debug, Clone)]
pub struct SlideDetector {
    params: DetectorParams,
    last_stable: Option<FrameFeatures>,
    pending: Option<PendingCandidate>,
    captured_hashes: Vec<u64>,
    pub frames_inspected: u64,
    pub duplicates_skipped: u64,
}

impl SlideDetector {
    pub fn new(params: DetectorParams) -> Self {
        Self {
            params,
            last_stable: None,
            pending: None,
            captured_hashes: Vec::new(),
            frames_inspected: 0,
            duplicates_skipped: 0,
        }
    }

    pub fn update_params(&mut self, params: DetectorParams) {
        self.params = params;
    }

    pub fn captured_hashes(&self) -> &[u64] {
        &self.captured_hashes
    }

    /// Manually registers a captured frame (e.g. from `manual_snap`) as the current baseline
    /// and adds its hash to session deduplication history.
    pub fn register_manual_capture(&mut self, img: &RgbaImage) -> String {
        let features = FrameFeatures::from_image(img);
        let hex = features.dhash_hex();
        if !self.captured_hashes.contains(&features.dhash) {
            self.captured_hashes.push(features.dhash);
        }
        self.last_stable = Some(features);
        self.pending = None;
        hex
    }

    /// Removes a deleted slide's hex dHash from deduplication memory so the slide can be recaptured if needed.
    pub fn remove_captured_hash_hex(&mut self, dhash_hex: &str) {
        if let Ok(parsed) = u64::from_str_radix(dhash_hex, 16) {
            if let Some(pos) = self.captured_hashes.iter().position(|&h| h == parsed) {
                self.captured_hashes.remove(pos);
            }
        }
    }

    fn normalized_sensitivity(&self) -> f32 {
        if self.params.sensitivity > 1.0 {
            (self.params.sensitivity / 100.0).clamp(0.05, 0.98)
        } else {
            self.params.sensitivity.clamp(0.05, 0.98)
        }
    }

    /// Per-block luminance delta threshold on `[0.0, 255.0]`.
    fn block_luma_threshold(&self) -> f32 {
        let s = self.normalized_sensitivity();
        // Ranges from ~24.1 (low sensitivity) down to ~7.4 (max sensitivity); ~15.1 at default 0.55.
        25.0 - 18.0 * s
    }

    /// Process a single video/screen frame sampled at `now_ms` (monotonic milliseconds since capture start).
    pub fn process_frame(&mut self, img: &RgbaImage, now_ms: u64) -> FrameDecision {
        self.frames_inspected += 1;
        let features = FrameFeatures::from_image(img);
        let threshold = self.block_luma_threshold();
        let soft_threshold = (threshold * 0.45).max(4.5);

        // Stage 1: Compare against last stable slide (if one exists)
        if let Some(ref stable) = self.last_stable {
            let changed_blocks = count_changed_blocks(&features.grid_luma, &stable.grid_luma, threshold);
            let soft_changed_blocks =
                count_changed_blocks(&features.grid_luma, &stable.grid_luma, soft_threshold);
            let dhash_dist = hamming_distance(features.dhash, stable.dhash);

            if changed_blocks == 0
                && soft_changed_blocks < 4
                && dhash_dist <= self.params.dedup_threshold
            {
                // Also cancels any transient bullet-comment / popup candidate that reverted to the baseline slide!
                self.pending = None;
                return FrameDecision::Unchanged;
            }

            if self.params.filter_speaker_corner {
                // Corner-speaker filter: if block changes exceeding luminance threshold are confined
                // to <= 20% of the 64 blocks (<= 12 blocks) while >= 80% (>= 52 blocks) remain unchanged,
                // ignore localized instructor/webcam/cursor motion.
                if changed_blocks <= SPEAKER_CORNER_MAX_BLOCKS
                    && soft_changed_blocks <= SPEAKER_CORNER_MAX_BLOCKS
                {
                    self.pending = None;
                    if changed_blocks == 0 && soft_changed_blocks == 0 {
                        return FrameDecision::Unchanged;
                    }
                    return FrameDecision::FilteredSpeakerCorner {
                        changed_blocks: changed_blocks.max(soft_changed_blocks),
                    };
                }
            } else if changed_blocks == 0
                && (soft_changed_blocks < 2 || dhash_dist <= self.params.dedup_threshold)
            {
                self.pending = None;
                return FrameDecision::Unchanged;
            }
        }

        // Stage 2: Transition stabilization debounce (`settle_ms`)
        match self.pending.take() {
            None => {
                if self.params.settle_ms == 0 {
                    return self.finalize_candidate(features);
                }
                self.pending = Some(PendingCandidate {
                    prev_features: features,
                    stable_since_ms: now_ms,
                });
                FrameDecision::Stabilizing { settled_ms: 0 }
            }
            Some(mut cand) => {
                let settle_block_thresh = (threshold * 0.5).max(5.0);
                let is_settled = is_inter_frame_settled(
                    &features.grid_luma,
                    &cand.prev_features.grid_luma,
                    settle_block_thresh,
                    self.params.filter_speaker_corner,
                );

                if !is_settled {
                    // Still mid-transition (e.g. wipe/fade/scroll animation or flying bullet comment):
                    // reset the quiet-window timer so blurry intermediate frames are never captured.
                    cand.prev_features = features;
                    cand.stable_since_ms = now_ms;
                    self.pending = Some(cand);
                    return FrameDecision::Stabilizing { settled_ms: 0 };
                }

                let settled_ms = now_ms.saturating_sub(cand.stable_since_ms);
                cand.prev_features = features.clone();

                if settled_ms < self.params.settle_ms {
                    self.pending = Some(cand);
                    return FrameDecision::Stabilizing { settled_ms };
                }

                // Frame has stayed stable for at least `settle_ms`! Proceed to Stage 3 deduplication.
                self.finalize_candidate(features)
            }
        }
    }

    fn finalize_candidate(&mut self, features: FrameFeatures) -> FrameDecision {
        // Stage 3: Session-wide perceptual dHash deduplication
        let mut best_match: Option<(u64, u32)> = None;
        for &prev_hash in &self.captured_hashes {
            let dist = hamming_distance(features.dhash, prev_hash);
            if dist <= self.params.dedup_threshold {
                match best_match {
                    None => best_match = Some((prev_hash, dist)),
                    Some((_, best_dist)) if dist < best_dist => best_match = Some((prev_hash, dist)),
                    _ => {}
                }
            }
        }

        if let Some((matched_hash, dist)) = best_match {
            self.duplicates_skipped += 1;
            // Update `last_stable` to this revisited slide so we don't repeatedly trigger
            // duplicate detection on subsequent static frames of the same revisited slide.
            self.last_stable = Some(features.clone());
            return FrameDecision::DuplicateSkipped {
                dhash: features.dhash_hex(),
                matched_dhash: dhash_to_hex(matched_hash),
                hamming_distance: dist,
            };
        }

        let dhash = features.dhash;
        let dhash_hex = features.dhash_hex();
        self.captured_hashes.push(dhash);
        self.last_stable = Some(features);
        FrameDecision::Captured { dhash, dhash_hex }
    }
}

/// Computes a 64-bit horizontal difference perceptual hash (`dHash`) over a 9x8 grayscale grid.
pub fn compute_dhash(img: &RgbaImage) -> u64 {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return 0;
    }

    let mut luma_9x8 = [[0.0f32; 9]; 8];
    for (row, luma_row) in luma_9x8.iter_mut().enumerate() {
        let y0 = ((row as u64 * h as u64) / 8) as u32;
        let y1 = (((row as u64 + 1) * h as u64) / 8)
            .max(y0 as u64 + 1)
            .min(h as u64) as u32;

        for (col, cell) in luma_row.iter_mut().enumerate() {
            let x0 = ((col as u64 * w as u64) / 9) as u32;
            let x1 = (((col as u64 + 1) * w as u64) / 9)
                .max(x0 as u64 + 1)
                .min(w as u64) as u32;

            *cell = rect_mean_luminance(img, x0.min(w - 1), y0.min(h - 1), x1, y1);
        }
    }

    let mut hash = 0u64;
    for row in 0..8 {
        for col in 0..8 {
            if luma_9x8[row][col] > luma_9x8[row][col + 1] {
                let bit = row * 8 + col;
                hash |= 1u64 << bit;
            }
        }
    }
    hash
}

/// Computes average luminance (`0.0..=255.0`) across an 8x8 spatial block grid (64 blocks).
pub fn compute_grid_luminance(img: &RgbaImage) -> [f32; 64] {
    let (w, h) = img.dimensions();
    let mut grid = [0.0f32; 64];
    if w == 0 || h == 0 {
        return grid;
    }

    for row in 0..8 {
        let y0 = ((row as u64 * h as u64) / 8) as u32;
        let y1 = (((row as u64 + 1) * h as u64) / 8)
            .max(y0 as u64 + 1)
            .min(h as u64) as u32;

        for col in 0..8 {
            let x0 = ((col as u64 * w as u64) / 8) as u32;
            let x1 = (((col as u64 + 1) * w as u64) / 8)
                .max(x0 as u64 + 1)
                .min(w as u64) as u32;

            grid[row * 8 + col] = rect_mean_luminance(img, x0.min(w - 1), y0.min(h - 1), x1, y1);
        }
    }
    grid
}

fn rect_mean_luminance(img: &RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32) -> f32 {
    let x_end = x1.max(x0 + 1).min(img.width());
    let y_end = y1.max(y0 + 1).min(img.height());
    // Stride mildly on very high-res blocks while sampling densely (>= 256 samples/block on 1080p)
    let step_x = (((x_end - x0) / 24).max(1)) as usize;
    let step_y = (((y_end - y0) / 24).max(1)) as usize;

    let raw = img.as_raw();
    let stride = img.width() as usize * 4;
    let mut sum = 0.0f64;
    let mut count = 0u64;

    let mut y = y0 as usize;
    while y < y_end as usize {
        let row_offset = y * stride;
        let mut x = x0 as usize;
        while x < x_end as usize {
            let idx = row_offset + x * 4;
            let r = raw[idx] as f64;
            let g = raw[idx + 1] as f64;
            let b = raw[idx + 2] as f64;
            sum += 0.299 * r + 0.587 * g + 0.114 * b;
            count += 1;
            x += step_x;
        }
        y += step_y;
    }

    if count == 0 {
        0.0
    } else {
        (sum / count as f64) as f32
    }
}

pub fn count_changed_blocks(a: &[f32; 64], b: &[f32; 64], threshold: f32) -> usize {
    a.iter()
        .zip(b.iter())
        .filter(|(&la, &lb)| (la - lb).abs() > threshold)
        .count()
}

fn is_inter_frame_settled(
    curr: &[f32; 64],
    prev: &[f32; 64],
    block_threshold: f32,
    allow_corner_motion: bool,
) -> bool {
    let mut diffs = [0.0f32; 64];
    let mut changed = 0usize;
    for i in 0..64 {
        let d = (curr[i] - prev[i]).abs();
        diffs[i] = d;
        if d > block_threshold {
            changed += 1;
        }
    }

    if !allow_corner_motion {
        let mean_all: f32 = diffs.iter().sum::<f32>() / 64.0;
        return changed <= 2 && mean_all <= 2.5;
    }

    // Even if a corner speaker webcam (<= 12 blocks) continues moving while the new slide settles,
    // the remaining >= 80% (52 blocks) of the slide body must be stationary.
    if changed > SPEAKER_CORNER_MAX_BLOCKS {
        return false;
    }
    diffs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let quiet_slice = &diffs[..52];
    let mean_quiet: f32 = quiet_slice.iter().sum::<f32>() / 52.0;
    let max_quiet = quiet_slice[51];
    max_quiet <= 3.5 && mean_quiet <= 1.5
}

pub fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

pub fn dhash_to_hex(hash: u64) -> String {
    format!("{:016x}", hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// Helper to synthesize a patterned lecture slide so different slide `seed`s produce
    /// genuinely distinct spatial layouts and perceptual dHashes.
    fn make_synthetic_slide(width: u32, height: u32, variant: u32) -> RgbaImage {
        let mut img = RgbaImage::from_pixel(width, height, Rgba([245, 247, 252, 255]));
        for y in 0..height {
            for x in 0..width {
                let mut px = [245u8, 247, 252, 255];
                match variant {
                    1 => {
                        // Top header bar + left dark diagram box + right accent cards
                        if y < height / 6 {
                            px = [24, 58, 142, 255];
                        } else if x < width / 2 && y > height / 4 && y < (height * 4) / 5 {
                            px = [35, 118, 210, 255];
                        } else if x > (width * 3) / 5 && (y / 32) % 2 == 0 {
                            px = [60, 72, 95, 255];
                        }
                    }
                    2 => {
                        // Dark theme code/architecture slide: right heavy diagram + bottom banner
                        if y > (height * 3) / 4 {
                            px = [190, 75, 28, 255];
                        } else if x > width / 3 && y > height / 6 && y < (height * 2) / 3 {
                            px = [22, 30, 48, 255];
                        } else if x < width / 4 && (y / 28) % 2 == 1 {
                            px = [42, 138, 108, 255];
                        }
                    }
                    _ => {
                        // Split checkerboard comparison matrix slide
                        let cell_x = (x * 6) / width;
                        let cell_y = (y * 5) / height;
                        if (cell_x + cell_y + variant) % 2 == 0 {
                            px = [32, 45, 78, 255];
                        } else {
                            px = [232, 185, 58, 255];
                        }
                    }
                }
                img.put_pixel(x, y, Rgba(px));
            }
        }
        img
    }

    /// Overlays an instructor webcam rectangle in the bottom-right corner (`cols 6..8, rows 5..8` = 6 blocks = 9.375% <= 20%).
    fn overlay_corner_speaker(base: &RgbaImage, luma: u8) -> RgbaImage {
        let mut frame = base.clone();
        let (w, h) = frame.dimensions();
        for y in (h * 5 / 8)..h {
            for x in (w * 6 / 8)..w {
                frame.put_pixel(x, y, Rgba([luma, luma.saturating_sub(15), luma / 2, 255]));
            }
        }
        frame
    }

    /// Blends two slides `a` and `b` (`alpha` in `0.0..=1.0`) to simulate a mid-flip dissolve/wipe transition.
    fn blend_slides(a: &RgbaImage, b: &RgbaImage, alpha: f32) -> RgbaImage {
        let (w, h) = a.dimensions();
        let mut out = RgbaImage::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let pa = a.get_pixel(x, y).0;
                let pb = b.get_pixel(x, y).0;
                let mix = |ca: u8, cb: u8| -> u8 {
                    ((ca as f32 * (1.0 - alpha)) + (cb as f32 * alpha)).round() as u8
                };
                out.put_pixel(
                    x,
                    y,
                    Rgba([mix(pa[0], pb[0]), mix(pa[1], pb[1]), mix(pa[2], pb[2]), 255]),
                );
            }
        }
        out
    }

    #[test]
    fn dhash_distinguishes_different_slides_and_matches_identical_slides() {
        let s1 = make_synthetic_slide(320, 180, 1);
        let s1_copy = make_synthetic_slide(320, 180, 1);
        let s2 = make_synthetic_slide(320, 180, 2);

        let h1 = compute_dhash(&s1);
        let h1_copy = compute_dhash(&s1_copy);
        let h2 = compute_dhash(&s2);

        assert_eq!(hamming_distance(h1, h1_copy), 0);
        assert!(
            hamming_distance(h1, h2) > 10,
            "Distinct slides must have large dHash distance, got {}",
            hamming_distance(h1, h2)
        );
        assert_eq!(dhash_to_hex(h1).len(), 16);
    }

    #[test]
    fn corner_speaker_filter_ignores_bottom_right_webcam_motion() {
        let mut detector = SlideDetector::new(DetectorParams {
            sensitivity: 0.6,
            settle_ms: 400,
            dedup_threshold: 5,
            filter_speaker_corner: true,
        });

        let slide1 = make_synthetic_slide(320, 180, 1);
        // Initial slide settles after 400ms
        assert!(matches!(
            detector.process_frame(&slide1, 0),
            FrameDecision::Stabilizing { .. }
        ));
        assert!(matches!(
            detector.process_frame(&slide1, 450),
            FrameDecision::Captured { .. }
        ));

        // Now instructor moves wildly in bottom-right corner (6 of 64 blocks = 9.375% <= 20%)
        let speaker_dark = overlay_corner_speaker(&slide1, 20);
        let speaker_bright = overlay_corner_speaker(&slide1, 240);

        let d1 = detector.process_frame(&speaker_dark, 900);
        assert!(
            matches!(d1, FrameDecision::FilteredSpeakerCorner { changed_blocks } if changed_blocks <= SPEAKER_CORNER_MAX_BLOCKS),
            "Expected corner speaker motion to be filtered, got {:?}",
            d1
        );

        let d2 = detector.process_frame(&speaker_bright, 1400);
        assert!(
            matches!(d2, FrameDecision::FilteredSpeakerCorner { .. } | FrameDecision::Unchanged),
            "Expected continued corner motion to be filtered, got {:?}",
            d2
        );
    }

    #[test]
    fn transition_debounce_waits_for_frames_to_settle_and_cancels_transient_popups() {
        let mut detector = SlideDetector::new(DetectorParams {
            sensitivity: 0.55,
            settle_ms: 500,
            dedup_threshold: 5,
            filter_speaker_corner: true,
        });

        let slide1 = make_synthetic_slide(320, 180, 1);
        let slide2 = make_synthetic_slide(320, 180, 2);

        // Capture Slide 1
        detector.process_frame(&slide1, 0);
        assert!(matches!(
            detector.process_frame(&slide1, 500),
            FrameDecision::Captured { .. }
        ));

        // 1) Transient flying bullet comment / full-screen flash at t=1000ms that disappears at t=1200ms
        let flash = blend_slides(&slide1, &slide2, 0.5);
        assert!(matches!(
            detector.process_frame(&flash, 1000),
            FrameDecision::Stabilizing { .. }
        ));
        // Reverts to slide1 before settle_ms -> cancelled cleanly without capturing!
        assert_eq!(
            detector.process_frame(&slide1, 1200),
            FrameDecision::Unchanged
        );

        // 2) Real multi-frame fade transition from Slide 1 -> Slide 2
        let mid1 = blend_slides(&slide1, &slide2, 0.30);
        let mid2 = blend_slides(&slide1, &slide2, 0.65);

        assert_eq!(
            detector.process_frame(&mid1, 2000),
            FrameDecision::Stabilizing { settled_ms: 0 }
        );
        // Still moving at t=2300ms -> resets timer to 0!
        assert_eq!(
            detector.process_frame(&mid2, 2300),
            FrameDecision::Stabilizing { settled_ms: 0 }
        );
        // Arrives at final Slide 2 at t=2600ms -> still transitioning from mid2 -> Slide 2, so timer resets to t=2600
        assert_eq!(
            detector.process_frame(&slide2, 2600),
            FrameDecision::Stabilizing { settled_ms: 0 }
        );
        // At t=2900ms (only 300ms settled < 500ms) -> still stabilizing
        assert_eq!(
            detector.process_frame(&slide2, 2900),
            FrameDecision::Stabilizing { settled_ms: 300 }
        );
        // At t=3150ms (550ms settled >= 500ms) -> emits crisp Slide 2!
        assert!(matches!(
            detector.process_frame(&slide2, 3150),
            FrameDecision::Captured { .. }
        ));
        assert_eq!(detector.captured_hashes().len(), 2);
    }

    #[test]
    fn deduplication_skips_revisited_slides_and_increments_counter_once() {
        let mut detector = SlideDetector::new(DetectorParams {
            sensitivity: 0.55,
            settle_ms: 300,
            dedup_threshold: 5,
            filter_speaker_corner: true,
        });

        let slide1 = make_synthetic_slide(320, 180, 1);
        let slide2 = make_synthetic_slide(320, 180, 2);
        let slide3 = make_synthetic_slide(320, 180, 3);

        // Capture Slide 1
        detector.process_frame(&slide1, 0);
        assert!(matches!(
            detector.process_frame(&slide1, 300),
            FrameDecision::Captured { .. }
        ));

        // Flip to Slide 2 -> Capture Slide 2
        detector.process_frame(&slide2, 600);
        assert!(matches!(
            detector.process_frame(&slide2, 950),
            FrameDecision::Captured { .. }
        ));
        assert_eq!(detector.duplicates_skipped, 0);

        // Lecturer flips BACK to Slide 1 -> settles -> skipped as duplicate!
        detector.process_frame(&slide1, 1300);
        let revisit = detector.process_frame(&slide1, 1650);
        assert!(
            matches!(revisit, FrameDecision::DuplicateSkipped { .. }),
            "Expected DuplicateSkipped on back-flip to Slide 1, got {:?}",
            revisit
        );
        assert_eq!(detector.duplicates_skipped, 1);

        // Staying on revisited Slide 1 should NOT re-increment duplicates_skipped
        assert_eq!(
            detector.process_frame(&slide1, 2000),
            FrameDecision::Unchanged
        );
        assert_eq!(detector.duplicates_skipped, 1);

        // Flipping forward to brand-new Slide 3 captures normally
        detector.process_frame(&slide3, 2400);
        assert!(matches!(
            detector.process_frame(&slide3, 2750),
            FrameDecision::Captured { .. }
        ));
        assert_eq!(detector.captured_hashes().len(), 3);
        assert_eq!(detector.duplicates_skipped, 1);
    }
}
