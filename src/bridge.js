// ==========================================================================
// SlideSnap (咔嚓讲义) — Dual-Mode Tauri v2 & Browser Demo Bridge
// Exact IPC Contract alignment with src-tauri/src/lib.rs
// ==========================================================================

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { renderDemoSlideDataUrl, getDemoDeckSpecs } from './demoSlides.js';
import { exportHandoutInBrowser } from './handoutExporter.js';

export function isTauriRuntime() {
  return Boolean(typeof window !== 'undefined' && window.__TAURI_INTERNALS__);
}

export function normalizeRegion(region) {
  return {
    x: Math.round(Number(region?.x) || 0),
    y: Math.round(Number(region?.y) || 0),
    width: Math.max(16, Math.round(Number(region?.width) || 1280)),
    height: Math.max(16, Math.round(Number(region?.height) || 720)),
    monitorId:
      region?.monitorId !== null && region?.monitorId !== undefined && region?.monitorId !== ''
        ? Math.max(0, Math.round(Number(region.monitorId)))
        : null,
  };
}

export function normalizeCaptureConfig(config) {
  return {
    region: normalizeRegion(config?.region),
    intervalMs: Math.max(150, Math.round(Number(config?.intervalMs) || 500)),
    sensitivity: Number(config?.sensitivity ?? 0.55),
    settleMs: Math.max(0, Math.round(Number(config?.settleMs ?? 800))),
    dedupThreshold: Math.max(1, Math.round(Number(config?.dedupThreshold) || 6)),
    filterSpeakerCorner: Boolean(config?.filterSpeakerCorner ?? true),
    autoOcr: Boolean(config?.autoOcr ?? true),
    demoMode: Boolean(config?.demoMode ?? false),
  };
}

// ==========================================================================
// Browser Fallback Demo Engine (Active when opened outside Tauri .exe)
// ==========================================================================
const browserListeners = {
  'slide-captured': new Set(),
  'capture-stats': new Set(),
  'region-selected': new Set(),
};

function emitBrowserEvent(eventName, payload) {
  const set = browserListeners[eventName];
  if (!set) return;
  for (const fn of set) {
    try {
      fn(payload);
    } catch (err) {
      console.error(`[SlideSnap Bridge] Listener error for ${eventName}:`, err);
    }
  }
}

const pickerChannel =
  typeof BroadcastChannel !== 'undefined' ? new BroadcastChannel('slidesnap-region-channel') : null;

if (pickerChannel) {
  pickerChannel.onmessage = (ev) => {
    const msg = ev.data;
    if (msg && msg.type === 'region-selected' && msg.region) {
      browserEngine.region = normalizeRegion(msg.region);
      emitBrowserEvent('region-selected', browserEngine.region);
    }
  };
}

const browserEngine = {
  sessionId: 'demo-session-' + Date.now().toString(36),
  courseTitle: '高等数学期末串讲 · 第三讲',
  isCapturing: false,
  isPaused: false,
  elapsedSec: 0,
  framesInspected: 0,
  duplicatesSkipped: 0,
  slides: [],
  nextDeckCursor: 0,
  region: { x: 160, y: 120, width: 1280, height: 720, monitorId: 1 },
  config: null,
  tickTimer: null,
  slideTimer: null,
  demoAutoStopTimer: null,
  inPagePickerOpener: null,
};

function getBrowserSummary() {
  return {
    sessionId: browserEngine.sessionId,
    courseTitle: browserEngine.courseTitle,
    isCapturing: browserEngine.isCapturing,
    isPaused: browserEngine.isPaused,
    elapsedSec: browserEngine.elapsedSec,
    framesInspected: browserEngine.framesInspected,
    duplicatesSkipped: browserEngine.duplicatesSkipped,
    slidesCount: browserEngine.slides.length,
  };
}

function clearBrowserTimers() {
  if (browserEngine.tickTimer) {
    clearInterval(browserEngine.tickTimer);
    browserEngine.tickTimer = null;
  }
  if (browserEngine.slideTimer) {
    clearInterval(browserEngine.slideTimer);
    browserEngine.slideTimer = null;
  }
  if (browserEngine.demoAutoStopTimer) {
    clearTimeout(browserEngine.demoAutoStopTimer);
    browserEngine.demoAutoStopTimer = null;
  }
}

function createBrowserSlideItem({ autoOcr = true, prefillDemoNotes = false } = {}) {
  const deck = getDemoDeckSpecs();
  const cursor = browserEngine.nextDeckCursor;
  const spec = deck[cursor % deck.length];
  const cycleRound = Math.floor(cursor / deck.length);
  browserEngine.nextDeckCursor += 1;

  const index = browserEngine.slides.length + 1;
  const now = new Date();
  const capturedAt = now.toTimeString().slice(0, 8);
  const imageDataUrl = renderDemoSlideDataUrl(cursor % deck.length, browserEngine.courseTitle);

  const titleSuffix = cycleRound > 0 ? `（补充讲评 ${cycleRound + 1}）` : '';
  const ocrTitle = autoOcr ? `${spec.ocrTitle}${titleSuffix}` : `第 ${String(index).padStart(2, '0')} 页抓拍幻灯片`;
  const ocrText = autoOcr ? spec.ocrText : '';

  const item = {
    id: `slide-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
    index,
    timestampSec: browserEngine.elapsedSec,
    capturedAt,
    imagePath: `C:\\Users\\Student\\Documents\\SlideSnap\\session\\slide_${String(index).padStart(2, '0')}.png`,
    imageDataUrl,
    ocrTitle,
    ocrText,
    userNote: prefillDemoNotes ? spec.suggestedNote : '',
    starred: prefillDemoNotes ? Boolean(spec.starred) : false,
    dhash: spec.dhash,
  };

  browserEngine.slides.push(item);
  return { ...item };
}

function startBrowserCaptureLoop({ courseTitle, config }) {
  clearBrowserTimers();

  const normalized = normalizeCaptureConfig(config);
  browserEngine.config = normalized;
  browserEngine.region = normalized.region;
  if (courseTitle && courseTitle.trim()) {
    browserEngine.courseTitle = courseTitle.trim();
  }

  // Always start a fresh session cleanly, matching Rust start_capture 100%
  browserEngine.slides = [];
  browserEngine.nextDeckCursor = 0;
  browserEngine.elapsedSec = 0;
  browserEngine.framesInspected = 0;
  browserEngine.duplicatesSkipped = 0;

  browserEngine.sessionId = 'session-' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 6);
  browserEngine.isCapturing = true;
  browserEngine.isPaused = false;

  const autoOcr = normalized.autoOcr;
  const isDemo = normalized.demoMode;

  // Immediate first slide snap after short settle delay so user feels instant responsiveness!
  setTimeout(() => {
    if (!browserEngine.isCapturing || browserEngine.isPaused) return;
    browserEngine.framesInspected += 3;
    browserEngine.duplicatesSkipped += 1;
    const firstSlide = createBrowserSlideItem({ autoOcr, prefillDemoNotes: isDemo });
    emitBrowserEvent('slide-captured', firstSlide);
    emitBrowserEvent('capture-stats', getBrowserSummary());
  }, 550);

  // 1s telemetry heartbeat (simulating frame scanning + speaker corner motion filtering)
  browserEngine.tickTimer = setInterval(() => {
    if (!browserEngine.isCapturing || browserEngine.isPaused) return;
    browserEngine.elapsedSec += 1;
    browserEngine.framesInspected += 2;
    if (normalized.filterSpeakerCorner || browserEngine.elapsedSec % 2 === 0) {
      browserEngine.duplicatesSkipped += browserEngine.elapsedSec % 3 === 0 ? 2 : 1;
    }
    emitBrowserEvent('capture-stats', getBrowserSummary());
  }, 1000);

  // Periodic slide flip detection (~2.4s in 30s Demo Mode, ~3.8s in normal simulated watch)
  const flipInterval = isDemo ? 2450 : 3800;
  let demoSnappedInRun = 1;
  const maxDemoSlides = getDemoDeckSpecs().length;

  browserEngine.slideTimer = setInterval(() => {
    if (!browserEngine.isCapturing || browserEngine.isPaused) return;
    if (isDemo && demoSnappedInRun >= maxDemoSlides) {
      return;
    }
    demoSnappedInRun += 1;
    const slide = createBrowserSlideItem({ autoOcr, prefillDemoNotes: isDemo });
    emitBrowserEvent('slide-captured', slide);
    emitBrowserEvent('capture-stats', getBrowserSummary());
  }, flipInterval);

  if (isDemo) {
    browserEngine.demoAutoStopTimer = setTimeout(() => {
      if (browserEngine.isCapturing) {
        clearBrowserTimers();
        browserEngine.isCapturing = false;
        browserEngine.isPaused = false;
        emitBrowserEvent('capture-stats', getBrowserSummary());
      }
    }, 30000);
  }

  const summary = getBrowserSummary();
  emitBrowserEvent('capture-stats', summary);
  return summary;
}

// ==========================================================================
// Unified Public Bridge API
// ==========================================================================
export const bridge = {
  isTauri: isTauriRuntime,

  setBrowserPickerOpener(fn) {
    browserEngine.inPagePickerOpener = fn;
  },

  async getMonitors() {
    if (isTauriRuntime()) {
      return await invoke('get_monitors');
    }
    return [
      {
        id: 1,
        name: 'Primary Display (1920×1080)',
        x: 0,
        y: 0,
        width: typeof window !== 'undefined' ? window.screen?.width || 1920 : 1920,
        height: typeof window !== 'undefined' ? window.screen?.height || 1080 : 1080,
        scaleFactor: typeof window !== 'undefined' ? window.devicePixelRatio || 1 : 1,
        isPrimary: true,
      },
    ];
  },

  async previewRegion(region) {
    const normalized = normalizeRegion(region);
    if (isTauriRuntime()) {
      return await invoke('preview_region', { region: normalized });
    }
    return renderDemoSlideDataUrl(0, browserEngine.courseTitle);
  },

  async openRegionPicker() {
    if (isTauriRuntime()) {
      return await invoke('open_region_picker');
    }
    if (typeof browserEngine.inPagePickerOpener === 'function') {
      browserEngine.inPagePickerOpener(browserEngine.region);
    }
  },

  async confirmRegionPicker(region) {
    const normalized = normalizeRegion(region);
    if (isTauriRuntime()) {
      return await invoke('confirm_region_picker', { region: normalized });
    }
    browserEngine.region = normalized;
    emitBrowserEvent('region-selected', normalized);
    if (pickerChannel) {
      pickerChannel.postMessage({ type: 'region-selected', region: normalized });
    }
  },

  async closeRegionPicker() {
    if (isTauriRuntime()) {
      return await invoke('close_region_picker');
    }
    if (pickerChannel) {
      pickerChannel.postMessage({ type: 'picker-closed' });
    }
  },

  async startCapture({ courseTitle, config }) {
    const normalizedConfig = normalizeCaptureConfig(config);
    const cleanTitle = String(courseTitle || '高等数学期末串讲 · 第三讲').trim() || '高等数学期末串讲 · 第三讲';
    if (isTauriRuntime()) {
      return await invoke('start_capture', {
        courseTitle: cleanTitle,
        config: normalizedConfig,
      });
    }
    return startBrowserCaptureLoop({
      courseTitle: cleanTitle,
      config: normalizedConfig,
    });
  },

  async pauseCapture(paused) {
    const boolPaused = Boolean(paused);
    if (isTauriRuntime()) {
      return await invoke('pause_capture', { paused: boolPaused });
    }
    if (browserEngine.isCapturing) {
      browserEngine.isPaused = boolPaused;
    }
    const summary = getBrowserSummary();
    emitBrowserEvent('capture-stats', summary);
    return summary;
  },

  async stopCapture() {
    if (isTauriRuntime()) {
      return await invoke('stop_capture');
    }
    clearBrowserTimers();
    browserEngine.isCapturing = false;
    browserEngine.isPaused = false;
    const summary = getBrowserSummary();
    emitBrowserEvent('capture-stats', summary);
    return summary;
  },

  async manualSnap() {
    if (isTauriRuntime()) {
      return await invoke('manual_snap');
    }
    browserEngine.framesInspected += 1;
    const autoOcr = browserEngine.config ? browserEngine.config.autoOcr : true;
    const item = createBrowserSlideItem({ autoOcr, prefillDemoNotes: false });
    emitBrowserEvent('slide-captured', item);
    emitBrowserEvent('capture-stats', getBrowserSummary());
    return item;
  },

  async getSessionState() {
    if (isTauriRuntime()) {
      return await invoke('get_session_state');
    }
    return [getBrowserSummary(), browserEngine.slides.map((s) => ({ ...s }))];
  },

  async updateSlideNote({ slideId, userNote, ocrTitle, starred }) {
    if (isTauriRuntime()) {
      return await invoke('update_slide_note', {
        slideId: String(slideId),
        userNote: String(userNote ?? ''),
        ocrTitle: ocrTitle !== undefined && ocrTitle !== null ? String(ocrTitle) : null,
        starred: starred !== undefined && starred !== null ? Boolean(starred) : null,
      });
    }
    const target = browserEngine.slides.find((s) => s.id === slideId);
    if (!target) {
      throw new Error(`未找到幻灯片 ${slideId}`);
    }
    if (userNote !== undefined && userNote !== null) {
      target.userNote = String(userNote);
    }
    if (ocrTitle !== undefined && ocrTitle !== null) {
      target.ocrTitle = String(ocrTitle);
    }
    if (starred !== undefined && starred !== null) {
      target.starred = Boolean(starred);
    }
    return { ...target };
  },

  async deleteSlide(slideId) {
    if (isTauriRuntime()) {
      return await invoke('delete_slide', { slideId: String(slideId) });
    }
    const idx = browserEngine.slides.findIndex((s) => s.id === slideId);
    if (idx !== -1) {
      browserEngine.slides.splice(idx, 1);
      browserEngine.slides.forEach((s, i) => {
        s.index = i + 1;
      });
      emitBrowserEvent('capture-stats', getBrowserSummary());
    }
  },

  async exportHandout({ format, outputDir, courseTitle, starredOnly = false }) {
    const cleanDir = outputDir && String(outputDir).trim() ? String(outputDir).trim() : null;
    const cleanTitle = courseTitle && String(courseTitle).trim() ? String(courseTitle).trim() : null;
    const onlyStarred = Boolean(starredOnly);
    if (isTauriRuntime()) {
      return await invoke('export_handout', {
        format: String(format),
        outputDir: cleanDir,
        courseTitle: cleanTitle,
        starredOnly: onlyStarred,
      });
    }
    if (cleanTitle) {
      browserEngine.courseTitle = cleanTitle;
    }
    return exportHandoutInBrowser({
      format: String(format),
      outputDir: cleanDir,
      courseTitle: cleanTitle || browserEngine.courseTitle,
      slides: browserEngine.slides,
      starredOnly: onlyStarred,
    });
  },

  async onSlideCaptured(callback) {
    if (isTauriRuntime()) {
      return await listen('slide-captured', (event) => callback(event.payload));
    }
    browserListeners['slide-captured'].add(callback);
    return () => browserListeners['slide-captured'].delete(callback);
  },

  async onCaptureStats(callback) {
    if (isTauriRuntime()) {
      return await listen('capture-stats', (event) => callback(event.payload));
    }
    browserListeners['capture-stats'].add(callback);
    return () => browserListeners['capture-stats'].delete(callback);
  },

  async getAppVersion() {
    if (isTauriRuntime()) {
      return await invoke('get_app_version');
    }
    return '0.2.2';
  },

  async openExternalUrl(url) {
    const targetUrl = String(url || '').trim();
    if (!targetUrl) return;
    if (typeof window !== 'undefined') {
      window.__lastOpenedExternalUrl = targetUrl;
    }
    if (isTauriRuntime()) {
      return await invoke('open_external_url', { url: targetUrl });
    }
    if (typeof window !== 'undefined' && typeof window.open === 'function') {
      window.open(targetUrl, '_blank', 'noopener,noreferrer');
    }
  },

  async onRegionSelected(callback) {
    if (isTauriRuntime()) {
      return await listen('region-selected', (event) => callback(event.payload));
    }
    browserListeners['region-selected'].add(callback);
    return () => browserListeners['region-selected'].delete(callback);
  },
};
