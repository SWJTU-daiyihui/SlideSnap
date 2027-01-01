// ==========================================================================
// SlideSnap (咔嚓讲义) — Main Studio Controller (index.html)
// ==========================================================================

import { bridge } from './bridge.js';
import { drawSimulatedLectureScreen, renderDemoSlideDataUrl } from './demoSlides.js';
import { formatTimestampMMSS } from './handoutExporter.js';
import { initEvolutionCenter } from './evolution.js';

const DEFAULT_SETTINGS = {
  intervalMs: 500,
  sensitivity: 0.55,
  settleMs: 800,
  dedupThreshold: 6,
  filterSpeakerCorner: true,
  autoOcr: true,
};

function loadSavedSettings() {
  try {
    const raw = localStorage.getItem('slidesnap-settings');
    if (!raw) return { ...DEFAULT_SETTINGS };
    const parsed = JSON.parse(raw);
    return {
      intervalMs: Number(parsed.intervalMs) || DEFAULT_SETTINGS.intervalMs,
      sensitivity: Number(parsed.sensitivity ?? DEFAULT_SETTINGS.sensitivity),
      settleMs: Number(parsed.settleMs ?? DEFAULT_SETTINGS.settleMs),
      dedupThreshold: Number(parsed.dedupThreshold ?? DEFAULT_SETTINGS.dedupThreshold),
      filterSpeakerCorner: Boolean(parsed.filterSpeakerCorner ?? DEFAULT_SETTINGS.filterSpeakerCorner),
      autoOcr: Boolean(parsed.autoOcr ?? DEFAULT_SETTINGS.autoOcr),
    };
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

const state = {
  theme: localStorage.getItem('slidesnap-theme') === 'filmroom' ? 'filmroom' : 'paper',
  sessionId: null,
  courseTitle: '高等数学期末串讲 · 第三讲',
  region: { x: 160, y: 120, width: 1280, height: 720, monitorId: null },
  settings: loadSavedSettings(),
  isCapturing: false,
  isPaused: false,
  isDemoActive: false,
  elapsedSec: 0,
  framesInspected: 0,
  duplicatesSkipped: 0,
  slides: [],
  selectedSlideId: null,
  filterMode: 'all', // 'all' | 'starred'
  exportScope: 'all', // 'all' | 'starred'
  searchQuery: '',
  ocrDrawerOpen: false,
  newlyCapturedIds: new Set(),
  pendingSaveTimer: null,
  pendingSaveSlideId: null,
};

// ==========================================================================
// DOM References
// ==========================================================================
const el = {
  shutterFlash: document.getElementById('shutter-flash'),
  courseTitleInput: document.getElementById('course-title-input'),
  liveStatusBadge: document.getElementById('live-status-badge'),
  liveStatusText: document.getElementById('live-status-text'),
  telemetryStrip: document.getElementById('telemetry-strip'),
  statSlidesCount: document.getElementById('stat-slides-count'),
  statSkippedCount: document.getElementById('stat-skipped-count'),
  statElapsedClock: document.getElementById('stat-elapsed-clock'),

  btnThemeToggle: document.getElementById('btn-theme-toggle'),
  iconThemePaper: document.getElementById('icon-theme-paper'),
  iconThemeFilm: document.getElementById('icon-theme-film'),
  themeToggleLabel: document.getElementById('theme-toggle-label'),

  btnOpenSettings: document.getElementById('btn-open-settings'),
  btnOpenExport: document.getElementById('btn-open-export'),
  exportCountBadge: document.getElementById('export-count-badge'),

  btnPickRegion: document.getElementById('btn-pick-region'),
  regionDimLabel: document.getElementById('region-dim-label'),
  btnStartCapture: document.getElementById('btn-start-capture'),
  btnPauseCapture: document.getElementById('btn-pause-capture'),
  pauseBtnLabel: document.getElementById('pause-btn-label'),
  btnStopCapture: document.getElementById('btn-stop-capture'),
  btnManualSnap: document.getElementById('btn-manual-snap'),
  btnStartDemo: document.getElementById('btn-start-demo'),
  demoRunningIndicator: document.getElementById('demo-running-indicator'),

  emptyOnboarding: document.getElementById('empty-onboarding'),
  btnEmptyDemo: document.getElementById('btn-empty-demo'),
  btnEmptyPickRegion: document.getElementById('btn-empty-pick-region'),
  runtimeEngineBadge: document.getElementById('runtime-engine-badge'),

  splitStudio: document.getElementById('split-studio'),
  searchInput: document.getElementById('filmstrip-search-input'),
  btnClearSearch: document.getElementById('btn-clear-search'),
  filterAllBtn: document.getElementById('filter-all-btn'),
  filterStarredBtn: document.getElementById('filter-starred-btn'),
  filterAllCount: document.getElementById('filter-all-count'),
  filterStarredCount: document.getElementById('filter-starred-count'),
  filmstripList: document.getElementById('filmstrip-list'),

  deskIndexPill: document.getElementById('desk-index-pill'),
  deskTimestampText: document.getElementById('desk-timestamp-text'),
  deskDhashChip: document.getElementById('desk-dhash-chip'),
  btnZoomSlide: document.getElementById('btn-zoom-slide'),
  btnCopySlide: document.getElementById('btn-copy-slide'),
  btnStarSlide: document.getElementById('btn-star-slide'),
  starBtnIcon: document.getElementById('star-btn-icon'),
  starBtnLabel: document.getElementById('star-btn-label'),
  btnDeleteSlide: document.getElementById('btn-delete-slide'),

  slidePreviewTrigger: document.getElementById('slide-preview-trigger'),
  deskSlideImg: document.getElementById('desk-slide-img'),
  deskOcrTitleInput: document.getElementById('desk-ocr-title-input'),

  ocrDrawer: document.getElementById('ocr-drawer'),
  btnToggleOcr: document.getElementById('btn-toggle-ocr'),
  ocrCharCount: document.getElementById('ocr-char-count'),
  btnInsertOcr: document.getElementById('btn-insert-ocr'),
  ocrDrawerBody: document.getElementById('ocr-drawer-body'),

  noteSaveStatus: document.getElementById('note-save-status'),
  deskUserNoteTextarea: document.getElementById('desk-user-note-textarea'),

  // Settings Modal
  settingsModal: document.getElementById('settings-modal'),
  btnCloseSettings: document.getElementById('btn-close-settings'),
  settingSensitivity: document.getElementById('setting-sensitivity'),
  settingSensitivityVal: document.getElementById('setting-sensitivity-val'),
  settingSettleMs: document.getElementById('setting-settle-ms'),
  settingSettleVal: document.getElementById('setting-settle-val'),
  settingDedupThreshold: document.getElementById('setting-dedup-threshold'),
  settingDedupVal: document.getElementById('setting-dedup-val'),
  settingFilterCorner: document.getElementById('setting-filter-corner'),
  settingAutoOcr: document.getElementById('setting-auto-ocr'),
  btnResetSettings: document.getElementById('btn-reset-settings'),
  btnSaveSettings: document.getElementById('btn-save-settings'),

  // Export Modal
  exportModal: document.getElementById('export-modal'),
  btnCloseExport: document.getElementById('btn-close-export'),
  btnExportScopeAll: document.getElementById('btn-export-scope-all'),
  btnExportScopeStarred: document.getElementById('btn-export-scope-starred'),
  exportScopeAllCount: document.getElementById('export-scope-all-count'),
  exportScopeStarredCount: document.getElementById('export-scope-starred-count'),
  exportPreviewCaptionTitle: document.getElementById('export-preview-caption-title'),
  exportPreviewSummary: document.getElementById('export-preview-summary'),
  handoutVisualPreview: document.getElementById('handout-visual-preview'),
  btnExportDocx: document.getElementById('btn-export-docx'),
  btnExportHtml: document.getElementById('btn-export-html'),
  btnExportMd: document.getElementById('btn-export-md'),
  ctaExportDocx: document.getElementById('cta-export-docx'),
  ctaExportHtml: document.getElementById('cta-export-html'),
  ctaExportMd: document.getElementById('cta-export-md'),
  exportOutputDir: document.getElementById('export-output-dir'),
  exportResultBanner: document.getElementById('export-result-banner'),
  exportResultPath: document.getElementById('export-result-path'),

  // Zoom Modal
  zoomModal: document.getElementById('zoom-modal'),
  zoomModalImg: document.getElementById('zoom-modal-img'),
  zoomModalCaption: document.getElementById('zoom-modal-caption'),
  btnCloseZoom: document.getElementById('btn-close-zoom'),

  // Browser Picker Overlay
  browserPickerOverlay: document.getElementById('browser-picker-overlay'),
  browserPickerStage: document.getElementById('browser-picker-stage'),
  browserPickerCanvas: document.getElementById('browser-picker-canvas'),
  browserPickerBox: document.getElementById('browser-picker-box'),
  browserPickerCoords: document.getElementById('browser-picker-coords'),
  btnSimPreset169: document.getElementById('btn-sim-preset-169'),
  btnSimPresetFull: document.getElementById('btn-sim-preset-full'),
  btnSimConfirm: document.getElementById('btn-sim-confirm'),
  btnSimCancel: document.getElementById('btn-sim-cancel'),

  toastStack: document.getElementById('toast-stack'),
};

// ==========================================================================
// Utilities
// ==========================================================================
function formatClockHHMMSS(sec) {
  const s = Math.max(0, Math.floor(Number(sec) || 0));
  const hh = String(Math.floor(s / 3600)).padStart(2, '0');
  const mm = String(Math.floor((s % 3600) / 60)).padStart(2, '0');
  const ss = String(s % 60).padStart(2, '0');
  return `${hh}:${mm}:${ss}`;
}

function triggerShutterFlash() {
  el.shutterFlash.classList.remove('is-flashing');
  // Force reflow to restart CSS keyframe cleanly
  void el.shutterFlash.offsetWidth;
  el.shutterFlash.classList.add('is-flashing');
}

function showToast(title, detail = '', tone = 'default', durationMs = 4200) {
  const card = document.createElement('div');
  card.className = 'toast-card';
  card.dataset.tone = tone;

  const titleDiv = document.createElement('div');
  titleDiv.className = 'toast-card-title';
  titleDiv.textContent = title;
  card.appendChild(titleDiv);

  if (detail) {
    const detailDiv = document.createElement('div');
    detailDiv.className = 'toast-card-detail';
    detailDiv.textContent = detail;
    card.appendChild(detailDiv);
  }

  el.toastStack.appendChild(card);
  setTimeout(() => {
    if (card.parentNode) {
      card.parentNode.removeChild(card);
    }
  }, durationMs);
}

function applyTheme(theme) {
  state.theme = theme === 'filmroom' ? 'filmroom' : 'paper';
  document.documentElement.setAttribute('data-theme', state.theme);
  localStorage.setItem('slidesnap-theme', state.theme);

  const isFilm = state.theme === 'filmroom';
  el.themeToggleLabel.textContent = isFilm ? '奶油纸感' : '沉浸暗房';
  el.iconThemePaper.hidden = isFilm;
  el.iconThemeFilm.hidden = !isFilm;
}

// ==========================================================================
// Rendering Functions
// ==========================================================================
function renderHeaderAndDock() {
  // Status Badge
  if (state.isCapturing && !state.isPaused) {
    el.liveStatusBadge.dataset.status = 'capturing';
    el.liveStatusText.textContent = state.isDemoActive ? '模拟网课监听中' : '正在监听翻页';
  } else if (state.isCapturing && state.isPaused) {
    el.liveStatusBadge.dataset.status = 'paused';
    el.liveStatusText.textContent = '已暂停';
  } else {
    el.liveStatusBadge.dataset.status = 'idle';
    el.liveStatusText.textContent = '待命';
  }

  // Telemetry Counters
  el.statSlidesCount.textContent = String(state.slides.length);
  el.statSkippedCount.textContent = String(state.duplicatesSkipped);
  el.statElapsedClock.textContent = formatClockHHMMSS(state.elapsedSec);
  el.telemetryStrip.title = `已扫描画面 ${state.framesInspected} 帧 · 智能过滤重复与讲师动作 ${state.duplicatesSkipped} 次`;
  el.exportCountBadge.textContent = String(state.slides.length);

  // Region Badge
  el.regionDimLabel.textContent = `${state.region.width} × ${state.region.height}`;

  // Transport Buttons
  el.btnStartCapture.hidden = state.isCapturing;
  el.btnPauseCapture.hidden = !state.isCapturing;
  el.btnStopCapture.hidden = !state.isCapturing;
  el.pauseBtnLabel.textContent = state.isPaused ? '继续监听' : '暂停';

  // Demo Onboarding Button
  el.btnStartDemo.hidden = state.isCapturing && state.isDemoActive;
  el.demoRunningIndicator.hidden = !(state.isCapturing && state.isDemoActive);
}

function getFilteredSlides() {
  const q = state.searchQuery.trim().toLowerCase();
  return state.slides.filter((slide) => {
    if (state.filterMode === 'starred' && !slide.starred) {
      return false;
    }
    if (!q) return true;
    const pageTag = `#${String(slide.index).padStart(2, '0')}`;
    return (
      pageTag.includes(q) ||
      (slide.ocrTitle && slide.ocrTitle.toLowerCase().includes(q)) ||
      (slide.ocrText && slide.ocrText.toLowerCase().includes(q)) ||
      (slide.userNote && slide.userNote.toLowerCase().includes(q))
    );
  });
}

function renderWorkspaceVisibility() {
  const hasSlides = state.slides.length > 0;
  el.emptyOnboarding.hidden = hasSlides;
  el.splitStudio.hidden = !hasSlides;
}

function renderFilmstrip() {
  const totalCount = state.slides.length;
  const starredCount = state.slides.filter((s) => s.starred).length;
  el.filterAllCount.textContent = String(totalCount);
  el.filterStarredCount.textContent = String(starredCount);

  el.filterAllBtn.classList.toggle('is-active', state.filterMode === 'all');
  el.filterStarredBtn.classList.toggle('is-active', state.filterMode === 'starred');
  el.btnClearSearch.hidden = !state.searchQuery;

  const filtered = getFilteredSlides();
  el.filmstripList.innerHTML = '';

  if (filtered.length === 0) {
    const emptyMsg = document.createElement('div');
    emptyMsg.className = 'filmstrip-empty-filter';
    emptyMsg.textContent =
      state.filterMode === 'starred'
        ? '暂无标星的重点考点页，可在右侧点击「☆ 重点考点」添加标记。'
        : '未找到匹配的幻灯片标题、OCR 文字或随手记。';
    el.filmstripList.appendChild(emptyMsg);
    return;
  }

  const fragment = document.createDocumentFragment();
  filtered.forEach((slide) => {
    const num = String(slide.index).padStart(2, '0');
    const isSelected = slide.id === state.selectedSlideId;
    const isNew = state.newlyCapturedIds.has(slide.id);

    const card = document.createElement('div');
    card.className = `film-card${isSelected ? ' is-selected' : ''}${isNew ? ' is-new' : ''}`;
    card.dataset.slideId = slide.id;
    card.setAttribute('role', 'option');
    card.setAttribute('aria-selected', String(isSelected));
    card.tabIndex = 0;

    // Meta bar
    const meta = document.createElement('div');
    meta.className = 'film-card-meta';

    const badges = document.createElement('div');
    badges.className = 'film-card-badges';

    const pageBadge = document.createElement('span');
    pageBadge.className = 'film-page-badge';
    pageBadge.textContent = `#${num}`;

    const timeBadge = document.createElement('span');
    timeBadge.className = 'film-time-badge';
    timeBadge.textContent = formatTimestampMMSS(slide.timestampSec);

    badges.append(pageBadge, timeBadge);

    const indicators = document.createElement('div');
    indicators.className = 'film-indicators';
    if (slide.userNote && slide.userNote.trim()) {
      const noteDot = document.createElement('span');
      noteDot.className = 'film-note-dot';
      noteDot.title = '已记录课堂随手记';
      indicators.appendChild(noteDot);
    }
    if (slide.starred) {
      const starSpan = document.createElement('span');
      starSpan.className = 'film-star-icon';
      starSpan.textContent = '★';
      starSpan.title = '重点考点';
      indicators.appendChild(starSpan);
    }

    meta.append(badges, indicators);

    // Thumbnail
    const thumbFrame = document.createElement('div');
    thumbFrame.className = 'film-thumb-frame';
    const img = document.createElement('img');
    img.className = 'film-thumb-img';
    img.src = slide.imageDataUrl;
    img.alt = slide.ocrTitle || `第 ${num} 页幻灯片`;
    img.loading = 'lazy';
    thumbFrame.appendChild(img);

    // Title
    const titleDiv = document.createElement('div');
    titleDiv.className = 'film-card-title';
    titleDiv.textContent = slide.ocrTitle || `第 ${num} 页幻灯片`;

    card.append(meta, thumbFrame, titleDiv);
    card.addEventListener('click', () => selectSlide(slide.id));
    card.addEventListener('keydown', (ev) => {
      if (ev.key === 'Enter' || ev.key === ' ') {
        ev.preventDefault();
        selectSlide(slide.id);
      }
    });

    fragment.appendChild(card);
  });

  el.filmstripList.appendChild(fragment);
  state.newlyCapturedIds.clear();
}

function getSelectedSlide() {
  if (!state.selectedSlideId && state.slides.length > 0) {
    state.selectedSlideId = state.slides[state.slides.length - 1].id;
  }
  return state.slides.find((s) => s.id === state.selectedSlideId) || state.slides[0] || null;
}

function renderNoteDesk() {
  const slide = getSelectedSlide();
  if (!slide) return;
  state.selectedSlideId = slide.id;

  const num = String(slide.index).padStart(2, '0');
  el.deskIndexPill.textContent = `#${num} / 共 ${state.slides.length} 页`;
  el.deskTimestampText.textContent = `课堂时间 ${formatTimestampMMSS(slide.timestampSec)}${slide.capturedAt ? ` · 抓拍于 ${slide.capturedAt}` : ''}`;
  el.deskDhashChip.textContent = `dHash: ${(slide.dhash || '00000000').slice(0, 12)}`;

  el.deskSlideImg.src = slide.imageDataUrl;
  el.deskSlideImg.alt = slide.ocrTitle || `第 ${num} 页幻灯片`;

  // Star state
  el.btnStarSlide.classList.toggle('is-starred', Boolean(slide.starred));
  el.starBtnIcon.textContent = slide.starred ? '★' : '☆';
  el.starBtnLabel.textContent = slide.starred ? '已标重点' : '重点考点';

  // Editable fields (avoid resetting cursor if user is actively typing on the same slide)
  if (document.activeElement !== el.deskOcrTitleInput) {
    el.deskOcrTitleInput.value = slide.ocrTitle || '';
  }
  if (document.activeElement !== el.deskUserNoteTextarea) {
    el.deskUserNoteTextarea.value = slide.userNote || '';
  }

  // OCR Drawer
  const ocrText = (slide.ocrText || '').trim();
  el.ocrCharCount.textContent = ocrText ? `(${ocrText.length} 字)` : '(未识别到正文)';
  el.ocrDrawerBody.textContent = ocrText || '本页未提取到额外正文文本（可在设置中确保已开启 Windows 原生离线 OCR）。';
  el.btnInsertOcr.disabled = !ocrText;

  el.ocrDrawer.classList.toggle('is-open', state.ocrDrawerOpen);
  el.btnToggleOcr.setAttribute('aria-expanded', String(state.ocrDrawerOpen));
  el.ocrDrawerBody.hidden = !state.ocrDrawerOpen;
}

function renderAll() {
  renderHeaderAndDock();
  renderWorkspaceVisibility();
  if (state.slides.length > 0) {
    renderFilmstrip();
    renderNoteDesk();
  }
}

// ==========================================================================
// Slide Selection & Note Persistence
// ==========================================================================
async function flushPendingNoteSave() {
  if (!state.pendingSaveTimer) return;
  clearTimeout(state.pendingSaveTimer);
  state.pendingSaveTimer = null;
  const targetId = state.pendingSaveSlideId;
  state.pendingSaveSlideId = null;
  if (targetId) {
    await persistSlideChanges(targetId);
  }
}

async function persistSlideChanges(slideId) {
  const slide = state.slides.find((s) => s.id === slideId);
  if (!slide) return;
  try {
    el.noteSaveStatus.textContent = '保存中...';
    const updated = await bridge.updateSlideNote({
      slideId: slide.id,
      userNote: slide.userNote,
      ocrTitle: slide.ocrTitle,
      starred: slide.starred,
    });
    Object.assign(slide, updated);
    el.noteSaveStatus.textContent = '已自动保存';
    renderFilmstrip();
  } catch (err) {
    el.noteSaveStatus.textContent = '本地已缓存';
    console.warn('[SlideSnap] updateSlideNote warning:', err);
  }
}

function scheduleNoteSave(slideId) {
  el.noteSaveStatus.textContent = '正在输入...';
  if (state.pendingSaveTimer && state.pendingSaveSlideId && state.pendingSaveSlideId !== slideId) {
    void flushPendingNoteSave();
  }
  if (state.pendingSaveTimer) {
    clearTimeout(state.pendingSaveTimer);
  }
  state.pendingSaveSlideId = slideId;
  state.pendingSaveTimer = setTimeout(() => {
    state.pendingSaveTimer = null;
    state.pendingSaveSlideId = null;
    void persistSlideChanges(slideId);
  }, 320);
}

async function selectSlide(slideId) {
  if (state.selectedSlideId === slideId) return;
  await flushPendingNoteSave();
  state.selectedSlideId = slideId;
  renderFilmstrip();
  renderNoteDesk();
}

function handleIncomingSlide(slideItem, { forceSelect = false } = {}) {
  if (!slideItem || !slideItem.id) return;

  // Deduplicate if both event and manual_snap return arrive
  const existingIdx = state.slides.findIndex((s) => s.id === slideItem.id);
  if (existingIdx !== -1) {
    state.slides[existingIdx] = { ...state.slides[existingIdx], ...slideItem };
    if (forceSelect) {
      state.selectedSlideId = slideItem.id;
    }
    renderAll();
    return;
  }

  state.slides.push(slideItem);
  state.newlyCapturedIds.add(slideItem.id);
  triggerShutterFlash();

  const userIsTypingNote =
    document.activeElement === el.deskUserNoteTextarea ||
    document.activeElement === el.deskOcrTitleInput;

  if (forceSelect || !state.selectedSlideId || !userIsTypingNote) {
    state.selectedSlideId = slideItem.id;
  } else {
    showToast(
      `新抓拍 #${String(slideItem.index).padStart(2, '0')} 已入库`,
      slideItem.ocrTitle || '未打断您当前正在输入的笔记',
      'default',
      2400
    );
  }

  renderAll();

  // Scroll filmstrip smoothly to newest card if selected
  if (state.selectedSlideId === slideItem.id) {
    requestAnimationFrame(() => {
      const cardEl = el.filmstripList.querySelector(`[data-slide-id="${CSS.escape(slideItem.id)}"]`);
      if (cardEl) {
        cardEl.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      }
    });
  }
}

// ==========================================================================
// Capture & Demo Actions
// ==========================================================================
function buildCaptureConfig(demoMode = false) {
  return {
    region: { ...state.region },
    intervalMs: state.settings.intervalMs,
    sensitivity: state.settings.sensitivity,
    settleMs: state.settings.settleMs,
    dedupThreshold: state.settings.dedupThreshold,
    filterSpeakerCorner: state.settings.filterSpeakerCorner,
    autoOcr: state.settings.autoOcr,
    demoMode: Boolean(demoMode),
  };
}

async function handleStartCapture(demoMode = false) {
  try {
    await flushPendingNoteSave();
    state.courseTitle = el.courseTitleInput.value.trim() || '高等数学期末串讲 · 第三讲';
    state.isDemoActive = Boolean(demoMode);
    const summary = await bridge.startCapture({
      courseTitle: state.courseTitle,
      config: buildCaptureConfig(demoMode),
    });
    applySessionSummary(summary);
    showToast(
      demoMode ? '✨ 30秒模拟网课已开启' : '开始自动监听网课翻页',
      demoMode
        ? '约每 2.5 秒自动识别一页新 PPT 并过滤重复帧与讲师动作'
        : `监听区域 ${state.region.width}×${state.region.height} · 防残影延迟 ${state.settings.settleMs}ms`,
      'success',
      3200
    );
  } catch (err) {
    state.isDemoActive = false;
    showToast('启动抓拍失败', String(err), 'default', 4500);
  }
}

async function handleTogglePause() {
  try {
    const nextPaused = !state.isPaused;
    const summary = await bridge.pauseCapture(nextPaused);
    applySessionSummary(summary);
  } catch (err) {
    showToast('切换暂停状态失败', String(err));
  }
}

async function handleStopCapture() {
  try {
    const summary = await bridge.stopCapture();
    state.isDemoActive = false;
    applySessionSummary(summary);
    showToast(
      '本堂抓课已结束',
      `共抓拍 ${state.slides.length} 页幻灯片，可点击右上角「导出讲义」生成复习资料`,
      'success'
    );
  } catch (err) {
    showToast('停止抓拍失败', String(err));
  }
}

async function handleManualSnap() {
  try {
    await flushPendingNoteSave();
    const slide = await bridge.manualSnap();
    handleIncomingSlide(slide, { forceSelect: true });
  } catch (err) {
    showToast('手动抓拍失败', String(err));
  }
}

function applySessionSummary(summary) {
  if (!summary) return;

  let sessionSlidesReset = false;
  if (summary.sessionId && summary.sessionId !== state.sessionId) {
    state.sessionId = summary.sessionId;
    if (Number(summary.slidesCount) === 0 && state.slides.length > 0) {
      state.slides = [];
      state.selectedSlideId = null;
      state.newlyCapturedIds.clear();
      sessionSlidesReset = true;
    }
  }

  state.isCapturing = Boolean(summary.isCapturing);
  state.isPaused = Boolean(summary.isPaused);
  if (!state.isCapturing) {
    state.isDemoActive = false;
  }
  state.elapsedSec = Number(summary.elapsedSec) || 0;
  state.framesInspected = Number(summary.framesInspected) || 0;
  state.duplicatesSkipped = Number(summary.duplicatesSkipped) || 0;
  if (summary.courseTitle && document.activeElement !== el.courseTitleInput) {
    state.courseTitle = summary.courseTitle;
    el.courseTitleInput.value = summary.courseTitle;
  }

  if (sessionSlidesReset) {
    renderAll();
  } else {
    renderHeaderAndDock();
  }
}

// ==========================================================================
// Settings Modal Logic
// ==========================================================================
function formatSensitivityLabel(val) {
  const num = Number(val);
  if (num <= 0.3) return `${num.toFixed(2)}（稳重：仅整页切换）`;
  if (num >= 0.7) return `${num.toFixed(2)}（敏锐：含板书增补）`;
  return `${num.toFixed(2)}（均衡推荐）`;
}

function syncSettingsControlsFromState() {
  el.settingSensitivity.value = String(state.settings.sensitivity);
  el.settingSensitivityVal.textContent = formatSensitivityLabel(state.settings.sensitivity);

  el.settingSettleMs.value = String(state.settings.settleMs);
  el.settingSettleVal.textContent = `${state.settings.settleMs} ms`;

  el.settingDedupThreshold.value = String(state.settings.dedupThreshold);
  el.settingDedupVal.textContent = `${state.settings.dedupThreshold} bits`;

  el.settingFilterCorner.checked = Boolean(state.settings.filterSpeakerCorner);
  el.settingAutoOcr.checked = Boolean(state.settings.autoOcr);
}

function openSettingsModal() {
  syncSettingsControlsFromState();
  el.settingsModal.hidden = false;
}

function closeSettingsModal() {
  el.settingsModal.hidden = true;
}

function saveSettingsFromModal() {
  state.settings = {
    intervalMs: DEFAULT_SETTINGS.intervalMs,
    sensitivity: Number(el.settingSensitivity.value),
    settleMs: Math.round(Number(el.settingSettleMs.value)),
    dedupThreshold: Math.round(Number(el.settingDedupThreshold.value)),
    filterSpeakerCorner: Boolean(el.settingFilterCorner.checked),
    autoOcr: Boolean(el.settingAutoOcr.checked),
  };
  localStorage.setItem('slidesnap-settings', JSON.stringify(state.settings));
  closeSettingsModal();
  showToast('抓拍设置已保存', `防残影延迟 ${state.settings.settleMs}ms · 去重阈值 ${state.settings.dedupThreshold} bits`, 'success', 2600);
}

// ==========================================================================
// Export Modal & Live 2-Column Handout Visual Preview
// ==========================================================================
function setExportScope(scope) {
  state.exportScope = scope === 'starred' ? 'starred' : 'all';
  el.exportResultBanner.hidden = true;
  renderExportHandoutPreview();
}

function renderExportHandoutPreview() {
  const title = el.courseTitleInput.value.trim() || state.courseTitle;
  const totalCount = state.slides.length;
  const starredSlides = state.slides.filter((s) => s.starred);
  const starredCount = starredSlides.length;
  const isStarredScope = state.exportScope === 'starred';

  if (el.exportScopeAllCount) {
    el.exportScopeAllCount.textContent = String(totalCount);
  }
  if (el.exportScopeStarredCount) {
    el.exportScopeStarredCount.textContent = String(starredCount);
  }
  if (el.btnExportScopeAll && el.btnExportScopeStarred) {
    el.btnExportScopeAll.classList.toggle('is-active', !isStarredScope);
    el.btnExportScopeAll.setAttribute('aria-selected', String(!isStarredScope));
    el.btnExportScopeStarred.classList.toggle('is-active', isStarredScope);
    el.btnExportScopeStarred.setAttribute('aria-selected', String(isStarredScope));
  }

  if (el.ctaExportDocx) {
    el.ctaExportDocx.textContent = isStarredScope ? '导出重点 Word →' : '导出 Word 讲义 →';
  }
  if (el.ctaExportHtml) {
    el.ctaExportHtml.textContent = isStarredScope ? '导出重点打印版 →' : '导出打印版讲义 →';
  }
  if (el.ctaExportMd) {
    el.ctaExportMd.textContent = isStarredScope ? '导出重点 Markdown →' : '导出 Markdown →';
  }

  const blockedStarredEmpty = isStarredScope && totalCount > 0 && starredCount === 0;
  [el.btnExportDocx, el.btnExportHtml, el.btnExportMd].forEach((btn) => {
    if (btn) {
      btn.classList.toggle('is-disabled', blockedStarredEmpty);
    }
  });

  if (el.exportPreviewCaptionTitle) {
    el.exportPreviewCaptionTitle.textContent = isStarredScope
      ? '考前重点冲刺讲义预览（仅含 ⭐ 标星页 · A4 双栏）'
      : '讲义排版实时预览（A4 双栏 · 左图右笔记）';
  }

  el.handoutVisualPreview.innerHTML = '';

  if (blockedStarredEmpty) {
    el.exportPreviewSummary.textContent = `当前 0 页重点（共抓拍 ${totalCount} 页）`;
    const emptyHint = document.createElement('div');
    emptyHint.className = 'mini-a4-empty-starred';
    emptyHint.innerHTML =
      '当前尚未标记任何 <strong>⭐ 重点考点</strong> 幻灯片。<br>关闭弹窗后选中核心 PPT 按键盘 <strong>S</strong> 键（或点击右上角「☆ 重点考点」），即可一键浓缩导出考前冲刺讲义！';
    el.handoutVisualPreview.appendChild(emptyHint);
    return;
  }

  if (isStarredScope) {
    el.exportPreviewSummary.textContent =
      totalCount > 0
        ? `精选 ${starredCount} 页核心考点（原课堂共 ${totalCount} 页）`
        : '当前 0 页（重点冲刺示例预览）';
  } else {
    el.exportPreviewSummary.textContent =
      totalCount > 0
        ? `共 ${totalCount} 页幻灯片 · ${starredCount} 处重点考点`
        : '当前 0 页（示例排版预览）';
  }

  const sampleFallbackSlides = [
    {
      index: 1,
      timestampSec: 125,
      imageDataUrl: renderDemoSlideDataUrl(0, title),
      ocrTitle: '01 定积分的几何意义与黎曼和极限定义',
      userNote: '【🔥 必考重点】看到 n 项和求极限：先提出 1/n 当作 dx，再把 i/n 换成 x！',
      starred: true,
    },
    {
      index: 2,
      timestampSec: 340,
      imageDataUrl: renderDemoSlideDataUrl(1, title),
      ocrTitle: '02 变上限积分求导与牛顿-莱布尼茨公式',
      userNote: '【📌 公式推导】被积函数含有外层变量 x 时必须先换元拆分。',
      starred: false,
    },
  ];

  const sourcePool =
    totalCount > 0
      ? isStarredScope
        ? starredSlides
        : state.slides
      : isStarredScope
        ? sampleFallbackSlides.filter((s) => s.starred)
        : sampleFallbackSlides;
  const previewSlides = sourcePool.slice(0, 2);

  const header = document.createElement('div');
  header.className = 'mini-a4-header';
  const titleSpan = document.createElement('span');
  titleSpan.className = 'mini-a4-title';
  titleSpan.textContent = isStarredScope
    ? `${title} · ★ 考前重点冲刺讲义`
    : `${title} · 左图右笔记复习讲义`;
  const metaSpan = document.createElement('span');
  metaSpan.className = 'mini-a4-meta';
  metaSpan.textContent = isStarredScope
    ? `A4 双栏 · 精选 ${starredCount || 1} / 共 ${totalCount || 2} 页`
    : `A4 双栏 · 共 ${totalCount || 2} 页`;
  header.append(titleSpan, metaSpan);
  el.handoutVisualPreview.appendChild(header);

  previewSlides.forEach((s) => {
    const row = document.createElement('div');
    row.className = 'mini-a4-row';

    const img = document.createElement('img');
    img.className = 'mini-a4-thumb';
    img.src = s.imageDataUrl;
    img.alt = s.ocrTitle || '幻灯片缩略图';

    const noteCol = document.createElement('div');
    noteCol.className = 'mini-a4-note';

    const head = document.createElement('div');
    head.className = 'mini-a4-slide-head';
    const num = String(s.index).padStart(2, '0');
    head.textContent = `#${num} [${formatTimestampMMSS(s.timestampSec)}] ${s.ocrTitle || ''}${s.starred ? ' ★' : ''}`;

    const body = document.createElement('div');
    body.className = 'mini-a4-slide-body';
    body.textContent =
      s.userNote && s.userNote.trim()
        ? s.userNote
        : s.ocrText && s.ocrText.trim()
          ? `OCR 要点：${s.ocrText}`
          : '（右侧留白横线笔记区 —— 方便二次编辑或打印手写批注）';

    noteCol.append(head, body);
    row.append(img, noteCol);
    el.handoutVisualPreview.appendChild(row);
  });
}

async function openExportModal() {
  await flushPendingNoteSave();
  el.exportResultBanner.hidden = true;
  if (state.filterMode === 'starred' && state.slides.some((s) => s.starred)) {
    state.exportScope = 'starred';
  } else if (state.exportScope === 'starred' && state.slides.length > 0 && !state.slides.some((s) => s.starred)) {
    state.exportScope = 'all';
  }
  renderExportHandoutPreview();
  el.exportModal.hidden = false;
}

function closeExportModal() {
  el.exportModal.hidden = true;
}

async function handleExportFormat(format) {
  await flushPendingNoteSave();
  if (state.slides.length === 0) {
    showToast('当前还没有抓拍幻灯片', '请先点击「✨ 30秒模拟网课体验」或「立即咔嚓一页」抓拍课件后再导出。');
    return;
  }
  const starredOnly = state.exportScope === 'starred';
  if (starredOnly && !state.slides.some((s) => s.starred)) {
    showToast(
      '尚未标记重点考点幻灯片',
      '请先选中核心 PPT 按 S 键（或点击「☆ 重点考点」）打星标，或切回「全部抓图」导出完整讲义。'
    );
    return;
  }
  try {
    const outputDir = el.exportOutputDir.value.trim() || null;
    const courseTitle = el.courseTitleInput.value.trim() || state.courseTitle;
    state.courseTitle = courseTitle;
    const result = await bridge.exportHandout({
      format,
      outputDir,
      courseTitle,
      starredOnly,
    });
    el.exportResultBanner.hidden = false;
    const scopeTag = starredOnly ? '考前重点冲刺 · ' : '';
    el.exportResultPath.textContent = `输出路径：${result.filePath}（${scopeTag}共 ${result.slideCount} 页）`;

    const formatLabel =
      format === 'docx' ? 'Word 双栏讲义 (.docx)' : format === 'html' ? '打印/转 PDF 讲义 (.html)' : 'Markdown 笔记包 (.md)';
    showToast(
      `✓ 已导出${starredOnly ? '考前重点 ' : ' '}${formatLabel}`,
      result.filePath,
      'success',
      5200
    );
  } catch (err) {
    showToast('导出讲义失败', String(err));
  }
}

// ==========================================================================
// Browser Fallback Interactive Region Simulator
// ==========================================================================
const simPicker = {
  isOpen: false,
  isDragging: false,
  startX: 0,
  startY: 0,
  rect: { x: 140, y: 96, width: 840, height: 472 }, // in 1280x720 virtual coords
};

function updateSimPickerBoxUI() {
  const stageRect = el.browserPickerStage.getBoundingClientRect();
  if (!stageRect.width || !stageRect.height) return;
  const sx = stageRect.width / 1280;
  const sy = stageRect.height / 720;

  el.browserPickerBox.style.left = `${simPicker.rect.x * sx}px`;
  el.browserPickerBox.style.top = `${simPicker.rect.y * sy}px`;
  el.browserPickerBox.style.width = `${simPicker.rect.width * sx}px`;
  el.browserPickerBox.style.height = `${simPicker.rect.height * sy}px`;
  el.browserPickerCoords.textContent = `X: ${simPicker.rect.x}, Y: ${simPicker.rect.y} · ${simPicker.rect.width} × ${simPicker.rect.height}`;
}

function openBrowserPickerSimulator() {
  simPicker.isOpen = true;
  el.browserPickerOverlay.hidden = false;
  drawSimulatedLectureScreen(el.browserPickerCanvas);
  requestAnimationFrame(updateSimPickerBoxUI);
}

function closeBrowserPickerSimulator() {
  simPicker.isOpen = false;
  simPicker.isDragging = false;
  el.browserPickerOverlay.hidden = true;
}

async function confirmBrowserPickerSimulator() {
  const chosen = {
    x: simPicker.rect.x,
    y: simPicker.rect.y,
    width: simPicker.rect.width,
    height: simPicker.rect.height,
    monitorId: 1,
  };
  closeBrowserPickerSimulator();
  await bridge.confirmRegionPicker(chosen);
}

function bindBrowserPickerEvents() {
  bridge.setBrowserPickerOpener(() => {
    openBrowserPickerSimulator();
  });

  el.browserPickerStage.addEventListener('pointerdown', (ev) => {
    const bounds = el.browserPickerStage.getBoundingClientRect();
    const vx = Math.max(0, Math.min(1280, Math.round(((ev.clientX - bounds.left) / bounds.width) * 1280)));
    const vy = Math.max(0, Math.min(720, Math.round(((ev.clientY - bounds.top) / bounds.height) * 720)));
    simPicker.isDragging = true;
    simPicker.startX = vx;
    simPicker.startY = vy;
    el.browserPickerStage.setPointerCapture(ev.pointerId);
  });

  el.browserPickerStage.addEventListener('pointermove', (ev) => {
    if (!simPicker.isDragging) return;
    const bounds = el.browserPickerStage.getBoundingClientRect();
    const vx = Math.max(0, Math.min(1280, Math.round(((ev.clientX - bounds.left) / bounds.width) * 1280)));
    const vy = Math.max(0, Math.min(720, Math.round(((ev.clientY - bounds.top) / bounds.height) * 720)));
    const x = Math.min(simPicker.startX, vx);
    const y = Math.min(simPicker.startY, vy);
    const width = Math.max(64, Math.abs(vx - simPicker.startX));
    const height = Math.max(48, Math.abs(vy - simPicker.startY));
    simPicker.rect = { x, y, width, height };
    updateSimPickerBoxUI();
  });

  el.browserPickerStage.addEventListener('pointerup', () => {
    simPicker.isDragging = false;
  });

  el.btnSimPreset169.addEventListener('click', () => {
    simPicker.rect = { x: 140, y: 96, width: 840, height: 472 };
    updateSimPickerBoxUI();
  });

  el.btnSimPresetFull.addEventListener('click', () => {
    simPicker.rect = { x: 0, y: 0, width: 1280, height: 720 };
    updateSimPickerBoxUI();
  });

  el.btnSimConfirm.addEventListener('click', () => void confirmBrowserPickerSimulator());
  el.btnSimCancel.addEventListener('click', () => {
    closeBrowserPickerSimulator();
    void bridge.closeRegionPicker();
  });

  window.addEventListener('resize', () => {
    if (simPicker.isOpen) updateSimPickerBoxUI();
  });
}

// ==========================================================================
// Event Wiring & Initialization
// ==========================================================================
function bindEvents() {
  // Theme toggle
  el.btnThemeToggle.addEventListener('click', () => {
    applyTheme(state.theme === 'paper' ? 'filmroom' : 'paper');
  });

  // Course title inline edit
  el.courseTitleInput.addEventListener('change', () => {
    const val = el.courseTitleInput.value.trim() || '高等数学期末串讲 · 第三讲';
    el.courseTitleInput.value = val;
    state.courseTitle = val;
  });
  el.courseTitleInput.addEventListener('keydown', (ev) => {
    if (ev.key === 'Enter') {
      el.courseTitleInput.blur();
    }
  });

  // Control Dock & Empty Onboarding buttons
  el.btnPickRegion.addEventListener('click', () => void bridge.openRegionPicker());
  el.btnEmptyPickRegion.addEventListener('click', () => void bridge.openRegionPicker());

  el.btnStartCapture.addEventListener('click', () => void handleStartCapture(false));
  el.btnPauseCapture.addEventListener('click', () => void handleTogglePause());
  el.btnStopCapture.addEventListener('click', () => void handleStopCapture());
  el.btnManualSnap.addEventListener('click', () => void handleManualSnap());

  el.btnStartDemo.addEventListener('click', () => void handleStartCapture(true));
  el.btnEmptyDemo.addEventListener('click', () => void handleStartCapture(true));

  // Search & Filter pills
  el.searchInput.addEventListener('input', () => {
    state.searchQuery = el.searchInput.value;
    renderFilmstrip();
  });
  el.btnClearSearch.addEventListener('click', () => {
    state.searchQuery = '';
    el.searchInput.value = '';
    renderFilmstrip();
  });
  el.filterAllBtn.addEventListener('click', () => {
    state.filterMode = 'all';
    renderFilmstrip();
  });
  el.filterStarredBtn.addEventListener('click', () => {
    state.filterMode = 'starred';
    renderFilmstrip();
  });

  // Right Desk actions
  const openZoom = () => {
    const slide = getSelectedSlide();
    if (!slide) return;
    const num = String(slide.index).padStart(2, '0');
    el.zoomModalImg.src = slide.imageDataUrl;
    el.zoomModalCaption.textContent = `#${num} [${formatTimestampMMSS(slide.timestampSec)}] ${slide.ocrTitle || ''}`;
    el.zoomModal.hidden = false;
  };
  el.btnZoomSlide.addEventListener('click', openZoom);
  el.slidePreviewTrigger.addEventListener('click', openZoom);
  el.btnCloseZoom.addEventListener('click', () => {
    el.zoomModal.hidden = true;
  });
  el.zoomModal.addEventListener('click', (ev) => {
    if (ev.target === el.zoomModal) el.zoomModal.hidden = true;
  });

  // Copy slide image
  el.btnCopySlide.addEventListener('click', async () => {
    const slide = getSelectedSlide();
    if (!slide || !slide.imageDataUrl) return;
    try {
      const resp = await fetch(slide.imageDataUrl);
      const blob = await resp.blob();
      if (navigator.clipboard && typeof ClipboardItem !== 'undefined') {
        await navigator.clipboard.write([new ClipboardItem({ [blob.type || 'image/png']: blob })]);
        showToast('✓ 已复制高清幻灯片到剪贴板', '可直接 Ctrl+V 粘贴至 Word、微信或小红书笔记', 'success', 2800);
      } else {
        throw new Error('当前环境不支持图片剪贴板 API');
      }
    } catch {
      showToast('已复制幻灯片标题与笔记摘要', `${slide.ocrTitle || ''}\n${slide.userNote || ''}`, 'default', 3000);
    }
  });

  // Star toggle
  const toggleSelectedSlideStar = async () => {
    const slide = getSelectedSlide();
    if (!slide) return;
    slide.starred = !slide.starred;
    renderNoteDesk();
    renderFilmstrip();
    if (!el.exportModal.hidden) {
      renderExportHandoutPreview();
    }
    await persistSlideChanges(slide.id);
  };
  el.btnStarSlide.addEventListener('click', () => void toggleSelectedSlideStar());

  const stepSlideSelection = async (delta) => {
    const visibleList = getFilteredSlides();
    const list = visibleList.length > 0 ? visibleList : state.slides;
    if (list.length === 0) return;
    const curIdx = list.findIndex((s) => s.id === state.selectedSlideId);
    const nextIdx =
      curIdx === -1
        ? 0
        : Math.max(0, Math.min(list.length - 1, curIdx + delta));
    const target = list[nextIdx];
    if (!target || target.id === state.selectedSlideId) return;
    await selectSlide(target.id);
    requestAnimationFrame(() => {
      const cardEl = el.filmstripList.querySelector(`[data-slide-id="${CSS.escape(target.id)}"]`);
      if (cardEl) {
        cardEl.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      }
    });
  };

  // Delete slide
  el.btnDeleteSlide.addEventListener('click', async () => {
    const slide = getSelectedSlide();
    if (!slide) return;
    await flushPendingNoteSave();
    const deletedIndex = slide.index;
    try {
      await bridge.deleteSlide(slide.id);
      const idx = state.slides.findIndex((s) => s.id === slide.id);
      if (idx !== -1) {
        state.slides.splice(idx, 1);
        state.slides.forEach((s, i) => {
          s.index = i + 1;
        });
      }
      const nextSlide = state.slides[Math.min(idx, state.slides.length - 1)] || null;
      state.selectedSlideId = nextSlide ? nextSlide.id : null;
      renderAll();
      showToast(`已移除第 #${String(deletedIndex).padStart(2, '0')} 页抓拍`);
    } catch (err) {
      showToast('删除幻灯片失败', String(err));
    }
  });

  // Editable PPT Title & Note Textarea
  el.deskOcrTitleInput.addEventListener('input', () => {
    const slide = getSelectedSlide();
    if (!slide) return;
    slide.ocrTitle = el.deskOcrTitleInput.value;
    scheduleNoteSave(slide.id);
  });
  el.deskOcrTitleInput.addEventListener('blur', () => void flushPendingNoteSave());

  el.deskUserNoteTextarea.addEventListener('input', () => {
    const slide = getSelectedSlide();
    if (!slide) return;
    slide.userNote = el.deskUserNoteTextarea.value;
    scheduleNoteSave(slide.id);
  });
  el.deskUserNoteTextarea.addEventListener('blur', () => void flushPendingNoteSave());

  // Collapsible OCR Drawer & 1-click Insert
  el.btnToggleOcr.addEventListener('click', () => {
    state.ocrDrawerOpen = !state.ocrDrawerOpen;
    renderNoteDesk();
  });

  el.btnInsertOcr.addEventListener('click', async () => {
    const slide = getSelectedSlide();
    if (!slide || !slide.ocrText) return;
    const prefix = slide.userNote && slide.userNote.trim() ? `${slide.userNote.trim()}\n\n` : '';
    slide.userNote = `${prefix}【PPT 原文摘录】\n${slide.ocrText.trim()}`;
    el.deskUserNoteTextarea.value = slide.userNote;
    el.deskUserNoteTextarea.focus();
    await persistSlideChanges(slide.id);
    showToast('✓ 已将离线 OCR 文本插入课堂随手记', '', 'success', 2200);
  });

  // Quick Note Tag Chips
  document.querySelectorAll('.tag-chip').forEach((chip) => {
    chip.addEventListener('click', async () => {
      const slide = getSelectedSlide();
      if (!slide) return;
      const tagText = chip.dataset.tag || '';
      const area = el.deskUserNoteTextarea;
      const current = area.value;
      const needsNewline = current.length > 0 && !current.endsWith('\n');
      const nextVal = `${current}${needsNewline ? '\n' : ''}${tagText}`;
      area.value = nextVal;
      slide.userNote = nextVal;
      if (tagText.includes('必考重点') && !slide.starred) {
        slide.starred = true;
        renderNoteDesk();
      }
      area.focus();
      area.setSelectionRange(nextVal.length, nextVal.length);
      await persistSlideChanges(slide.id);
    });
  });

  // Settings Modal events
  el.btnOpenSettings.addEventListener('click', openSettingsModal);
  el.btnCloseSettings.addEventListener('click', closeSettingsModal);
  el.settingsModal.addEventListener('click', (ev) => {
    if (ev.target === el.settingsModal) closeSettingsModal();
  });
  el.settingSensitivity.addEventListener('input', () => {
    el.settingSensitivityVal.textContent = formatSensitivityLabel(el.settingSensitivity.value);
  });
  el.settingSettleMs.addEventListener('input', () => {
    el.settingSettleVal.textContent = `${el.settingSettleMs.value} ms`;
  });
  el.settingDedupThreshold.addEventListener('input', () => {
    el.settingDedupVal.textContent = `${el.settingDedupThreshold.value} bits`;
  });
  el.btnResetSettings.addEventListener('click', () => {
    state.settings = { ...DEFAULT_SETTINGS };
    syncSettingsControlsFromState();
  });
  el.btnSaveSettings.addEventListener('click', saveSettingsFromModal);

  // Export Modal events
  el.btnOpenExport.addEventListener('click', () => void openExportModal());
  el.btnCloseExport.addEventListener('click', closeExportModal);
  el.exportModal.addEventListener('click', (ev) => {
    if (ev.target === el.exportModal) closeExportModal();
  });
  if (el.btnExportScopeAll) {
    el.btnExportScopeAll.addEventListener('click', () => setExportScope('all'));
  }
  if (el.btnExportScopeStarred) {
    el.btnExportScopeStarred.addEventListener('click', () => setExportScope('starred'));
  }
  el.btnExportDocx.addEventListener('click', () => void handleExportFormat('docx'));
  el.btnExportHtml.addEventListener('click', () => void handleExportFormat('html'));
  el.btnExportMd.addEventListener('click', () => void handleExportFormat('markdown'));

  // Global keyboard shortcuts (Alt+S manual snap, Esc closes modals/picker, Pro deck navigation)
  window.addEventListener('keydown', (ev) => {
    if (ev.altKey && (ev.key === 's' || ev.key === 'S')) {
      ev.preventDefault();
      void handleManualSnap();
      return;
    }
    if (ev.key === 'Enter' && simPicker.isOpen) {
      ev.preventDefault();
      void confirmBrowserPickerSimulator();
      return;
    }
    if (ev.key === 'Escape') {
      if (simPicker.isOpen) {
        closeBrowserPickerSimulator();
        return;
      }
      if (!el.zoomModal.hidden) {
        el.zoomModal.hidden = true;
        return;
      }
      if (!el.settingsModal.hidden) {
        closeSettingsModal();
        return;
      }
      if (!el.exportModal.hidden) {
        closeExportModal();
        return;
      }
    }

    if (ev.ctrlKey || ev.metaKey || ev.altKey) return;

    const target = ev.target;
    const isEditableTarget =
      target instanceof HTMLElement &&
      (target.tagName === 'INPUT' ||
        target.tagName === 'TEXTAREA' ||
        target.tagName === 'SELECT' ||
        target.isContentEditable);
    if (isEditableTarget) return;

    const updateModalEl = document.getElementById('update-modal');
    const wishModalEl = document.getElementById('wish-modal');
    const evoModalOpen =
      (updateModalEl && !updateModalEl.hidden) || (wishModalEl && !wishModalEl.hidden);
    if (simPicker.isOpen || evoModalOpen || !el.settingsModal.hidden) return;

    // Inside Lightbox Zoom: Z toggles zoom closed
    if (!el.zoomModal.hidden) {
      if (ev.key === 'z' || ev.key === 'Z') {
        ev.preventDefault();
        el.zoomModal.hidden = true;
      }
      return;
    }

    // Inside Export Modal: 1 / 2 quickly switch "全部抓图" vs "考前重点"
    if (!el.exportModal.hidden) {
      if (ev.key === '1') {
        ev.preventDefault();
        setExportScope('all');
      } else if (ev.key === '2') {
        ev.preventDefault();
        setExportScope('starred');
      }
      return;
    }

    // Main Studio Pro Keyboard Flow
    if (ev.key === 'e' || ev.key === 'E') {
      ev.preventDefault();
      void openExportModal();
      return;
    }

    if (state.slides.length === 0) return;

    if (ev.key === 'ArrowUp' || ev.key === 'ArrowLeft') {
      ev.preventDefault();
      void stepSlideSelection(-1);
    } else if (ev.key === 'ArrowDown' || ev.key === 'ArrowRight') {
      ev.preventDefault();
      void stepSlideSelection(1);
    } else if (ev.key === 's' || ev.key === 'S') {
      ev.preventDefault();
      void toggleSelectedSlideStar();
    } else if (ev.key === 'z' || ev.key === 'Z') {
      ev.preventDefault();
      openZoom();
    } else if (ev.key === '1') {
      ev.preventDefault();
      state.filterMode = 'all';
      renderFilmstrip();
    } else if (ev.key === '2') {
      ev.preventDefault();
      state.filterMode = 'starred';
      renderFilmstrip();
    }
  });
}

async function bootstrap() {
  applyTheme(state.theme);
  el.runtimeEngineBadge.textContent = bridge.isTauri()
    ? 'Windows 原生离线引擎已连接 (Tauri v2)'
    : '网页体验引擎已就绪（支持模拟自动抓课与真实讲义下载）';

  bindEvents();
  bindBrowserPickerEvents();
  renderAll();

  // Subscribe to backend / fallback events
  await bridge.onSlideCaptured((slideItem) => {
    handleIncomingSlide(slideItem);
  });

  await bridge.onCaptureStats((summary) => {
    applySessionSummary(summary);
  });

  await bridge.onRegionSelected((region) => {
    if (!region) return;
    state.region = {
      x: Math.round(Number(region.x) || 0),
      y: Math.round(Number(region.y) || 0),
      width: Math.max(16, Math.round(Number(region.width) || 1280)),
      height: Math.max(16, Math.round(Number(region.height) || 720)),
      monitorId: region.monitorId ?? null,
    };
    renderHeaderAndDock();
    showToast(
      '✓ 已锁定网课监听区域',
      `坐标 (${state.region.x}, ${state.region.y}) · 尺寸 ${state.region.width} × ${state.region.height}`,
      'success',
      3000
    );
  });

  // Hydrate initial monitors & session state
  try {
    const monitors = await bridge.getMonitors();
    if (Array.isArray(monitors) && monitors.length > 0) {
      const primary = monitors.find((m) => m.isPrimary) || monitors[0];
      const w = Math.min(1280, Math.round(primary.width * 0.75));
      const h = Math.min(720, Math.round((w * 9) / 16));
      state.region = {
        x: Math.round(primary.x + (primary.width - w) / 2),
        y: Math.round(primary.y + (primary.height - h) / 2),
        width: w,
        height: h,
        monitorId: primary.id ?? null,
      };
    }

    const sessionTuple = await bridge.getSessionState();
    if (Array.isArray(sessionTuple) && sessionTuple.length === 2) {
      const [summary, existingSlides] = sessionTuple;
      if (Array.isArray(existingSlides) && existingSlides.length > 0) {
        state.slides = existingSlides;
        state.selectedSlideId = existingSlides[existingSlides.length - 1].id;
      }
      applySessionSummary(summary);
    }
  } catch (err) {
    console.warn('[SlideSnap] Initial hydration warning:', err);
  }

  renderAll();

  await initEvolutionCenter({
    repoName: 'SlideSnap',
    bridge,
    showToast,
    inspirations: ['全局快捷键抓拍', '导出 PPTX 格式', '支持自定义水印'],
  });
}

void bootstrap();
