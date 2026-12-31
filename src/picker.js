// ==========================================================================
// SlideSnap (咔嚓讲义) — Transparent Region Picker Controller (picker.html)
// ==========================================================================

import { bridge } from './bridge.js';
import { drawSimulatedLectureScreen } from './demoSlides.js';

const dom = {
  browserBackdrop: document.getElementById('picker-browser-backdrop'),
  viewport: document.getElementById('picker-viewport'),
  maskTop: document.getElementById('mask-top'),
  maskBottom: document.getElementById('mask-bottom'),
  maskLeft: document.getElementById('mask-left'),
  maskRight: document.getElementById('mask-right'),
  topBar: document.getElementById('picker-top-bar'),
  preset169Btn: document.getElementById('preset-16-9'),
  presetFullBtn: document.getElementById('preset-fullscreen'),
  selection: document.getElementById('picker-selection'),
  hud: document.getElementById('picker-hud'),
  coordsText: document.getElementById('picker-coords-text'),
  confirmBtn: document.getElementById('btn-picker-confirm'),
  cancelBtn: document.getElementById('btn-picker-cancel'),
};

const pickerState = {
  monitor: {
    id: null,
    x: 0,
    y: 0,
    width: window.innerWidth || 1920,
    height: window.innerHeight || 1080,
    scaleFactor: window.devicePixelRatio || 1,
  },
  // Logical CSS viewport rectangle
  rect: {
    x: 160,
    y: 110,
    width: 960,
    height: 540,
  },
  activePreset: '16:9', // '16:9' | 'full' | null
  interaction: null, // { mode: 'draw' | 'move' | 'resize', dir?, startClientX, startClientY, initialRect }
};

const MIN_SIZE = 48;

function clampRectToViewport(r) {
  const vw = Math.max(320, window.innerWidth);
  const vh = Math.max(240, window.innerHeight);
  const width = Math.max(MIN_SIZE, Math.min(vw, Math.round(r.width)));
  const height = Math.max(MIN_SIZE, Math.min(vh, Math.round(r.height)));
  const x = Math.max(0, Math.min(vw - width, Math.round(r.x)));
  const y = Math.max(0, Math.min(vh - height, Math.round(r.y)));
  return { x, y, width, height };
}

function getPhysicalRegion() {
  const vw = Math.max(1, window.innerWidth);
  const vh = Math.max(1, window.innerHeight);
  const mon = pickerState.monitor;

  // Map CSS viewport pixels to physical monitor pixels when running on HiDPI Windows displays
  const scaleX = mon && mon.width && Math.abs(mon.width - vw) > 8 ? mon.width / vw : 1;
  const scaleY = mon && mon.height && Math.abs(mon.height - vh) > 8 ? mon.height / vh : 1;
  const offsetX = mon?.x || 0;
  const offsetY = mon?.y || 0;

  return {
    x: Math.round(offsetX + pickerState.rect.x * scaleX),
    y: Math.round(offsetY + pickerState.rect.y * scaleY),
    width: Math.max(16, Math.round(pickerState.rect.width * scaleX)),
    height: Math.max(16, Math.round(pickerState.rect.height * scaleY)),
    monitorId: mon?.id ?? null,
  };
}

function renderOverlay() {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const { x, y, width, height } = pickerState.rect;

  // Update 4-quadrant dim mask around selection hole
  dom.maskTop.style.left = '0px';
  dom.maskTop.style.top = '0px';
  dom.maskTop.style.width = `${vw}px`;
  dom.maskTop.style.height = `${y}px`;

  dom.maskBottom.style.left = '0px';
  dom.maskBottom.style.top = `${y + height}px`;
  dom.maskBottom.style.width = `${vw}px`;
  dom.maskBottom.style.height = `${Math.max(0, vh - (y + height))}px`;

  dom.maskLeft.style.left = '0px';
  dom.maskLeft.style.top = `${y}px`;
  dom.maskLeft.style.width = `${x}px`;
  dom.maskLeft.style.height = `${height}px`;

  dom.maskRight.style.left = `${x + width}px`;
  dom.maskRight.style.top = `${y}px`;
  dom.maskRight.style.width = `${Math.max(0, vw - (x + width))}px`;
  dom.maskRight.style.height = `${height}px`;

  // Selection box
  dom.selection.style.left = `${x}px`;
  dom.selection.style.top = `${y}px`;
  dom.selection.style.width = `${width}px`;
  dom.selection.style.height = `${height}px`;

  // Preset pill active states
  dom.preset169Btn.classList.toggle('is-active', pickerState.activePreset === '16:9');
  dom.presetFullBtn.classList.toggle('is-active', pickerState.activePreset === 'full');

  // Coordinate readout using physical target pixels
  const phys = getPhysicalRegion();
  dom.coordsText.textContent = `${phys.x}, ${phys.y} · ${phys.width} × ${phys.height}`;

  // Position Floating HUD smartly near bottom-right of selection without clipping off-screen
  const hudRect = dom.hud.getBoundingClientRect();
  const hudW = hudRect.width || 360;
  const hudH = hudRect.height || 46;

  let hudLeft = x + width - hudW;
  hudLeft = Math.max(12, Math.min(vw - hudW - 12, hudLeft));

  let hudTop = y + height + 12;
  if (hudTop + hudH > vh - 12) {
    // Flip above selection if room, otherwise dock cleanly inside bottom-right of selection
    if (y - hudH - 12 >= 68) {
      hudTop = y - hudH - 12;
    } else {
      hudTop = Math.max(68, y + height - hudH - 14);
      hudLeft = Math.max(12, Math.min(vw - hudW - 12, x + width - hudW - 14));
    }
  }

  dom.hud.style.left = `${hudLeft}px`;
  dom.hud.style.top = `${hudTop}px`;
}

function applyPreset169() {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  let targetW = Math.min(1280, Math.round(vw * 0.72));
  let targetH = Math.round((targetW * 9) / 16);
  if (targetH > vh * 0.76) {
    targetH = Math.round(vh * 0.76);
    targetW = Math.round((targetH * 16) / 9);
  }
  pickerState.rect = clampRectToViewport({
    x: Math.round((vw - targetW) / 2),
    y: Math.round((vh - targetH) / 2) + 12,
    width: targetW,
    height: targetH,
  });
  pickerState.activePreset = '16:9';
  renderOverlay();
}

function applyPresetFullscreen() {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  pickerState.rect = {
    x: 0,
    y: 0,
    width: vw,
    height: vh,
  };
  pickerState.activePreset = 'full';
  renderOverlay();
}

async function handleConfirm() {
  const region = getPhysicalRegion();
  try {
    await bridge.confirmRegionPicker(region);
    if (!bridge.isTauri()) {
      // If opened directly as /picker.html in a browser tab, show feedback or return to main studio
      if (window.opener) {
        window.close();
      } else {
        dom.coordsText.textContent = `✓ 已确认 ${region.width} × ${region.height}`;
      }
    }
  } catch (err) {
    console.error('[SlideSnap Picker] confirm error:', err);
  }
}

async function handleCancel() {
  try {
    await bridge.closeRegionPicker();
    if (!bridge.isTauri() && window.opener) {
      window.close();
    }
  } catch (err) {
    console.error('[SlideSnap Picker] close error:', err);
  }
}

function bindPointerInteractions() {
  // Prevent pointerdown on top preset bar or HUD from starting a draw drag
  dom.topBar.addEventListener('pointerdown', (ev) => ev.stopPropagation());
  dom.hud.addEventListener('pointerdown', (ev) => ev.stopPropagation());

  // Resize handles
  document.querySelectorAll('.picker-handle').forEach((handle) => {
    handle.addEventListener('pointerdown', (ev) => {
      ev.stopPropagation();
      ev.preventDefault();
      pickerState.activePreset = null;
      pickerState.interaction = {
        mode: 'resize',
        dir: handle.dataset.dir,
        startClientX: ev.clientX,
        startClientY: ev.clientY,
        initialRect: { ...pickerState.rect },
      };
      window.setPointerCapture?.(ev.pointerId);
    });
  });

  // Move inside selection rectangle
  dom.selection.addEventListener('pointerdown', (ev) => {
    if (ev.target.classList.contains('picker-handle')) return;
    ev.stopPropagation();
    ev.preventDefault();
    pickerState.activePreset = null;
    pickerState.interaction = {
      mode: 'move',
      startClientX: ev.clientX,
      startClientY: ev.clientY,
      initialRect: { ...pickerState.rect },
    };
  });

  // Drag anywhere on viewport to draw a brand-new selection rectangle
  dom.viewport.addEventListener('pointerdown', (ev) => {
    if (ev.button !== 0) return;
    ev.preventDefault();
    pickerState.activePreset = null;
    pickerState.interaction = {
      mode: 'draw',
      startClientX: ev.clientX,
      startClientY: ev.clientY,
      initialRect: { x: ev.clientX, y: ev.clientY, width: MIN_SIZE, height: MIN_SIZE },
    };
  });

  window.addEventListener('pointermove', (ev) => {
    const act = pickerState.interaction;
    if (!act) return;

    const dx = ev.clientX - act.startClientX;
    const dy = ev.clientY - act.startClientY;

    if (act.mode === 'draw') {
      const x1 = Math.min(act.startClientX, ev.clientX);
      const y1 = Math.min(act.startClientY, ev.clientY);
      const w = Math.max(MIN_SIZE, Math.abs(ev.clientX - act.startClientX));
      const h = Math.max(MIN_SIZE, Math.abs(ev.clientY - act.startClientY));
      pickerState.rect = clampRectToViewport({ x: x1, y: y1, width: w, height: h });
      renderOverlay();
      return;
    }

    if (act.mode === 'move') {
      pickerState.rect = clampRectToViewport({
        x: act.initialRect.x + dx,
        y: act.initialRect.y + dy,
        width: act.initialRect.width,
        height: act.initialRect.height,
      });
      renderOverlay();
      return;
    }

    if (act.mode === 'resize') {
      let { x, y, width, height } = act.initialRect;
      const dir = act.dir || '';
      if (dir.includes('e')) {
        width = Math.max(MIN_SIZE, width + dx);
      }
      if (dir.includes('s')) {
        height = Math.max(MIN_SIZE, height + dy);
      }
      if (dir.includes('w')) {
        const nextX = Math.min(x + width - MIN_SIZE, x + dx);
        width = width + (x - nextX);
        x = nextX;
      }
      if (dir.includes('n')) {
        const nextY = Math.min(y + height - MIN_SIZE, y + dy);
        height = height + (y - nextY);
        y = nextY;
      }
      pickerState.rect = clampRectToViewport({ x, y, width, height });
      renderOverlay();
    }
  });

  window.addEventListener('pointerup', () => {
    pickerState.interaction = null;
  });
}

async function initPicker() {
  // In pure browser preview (not Tauri transparent window), show simulated lecture desktop behind dim mask
  if (!bridge.isTauri()) {
    dom.browserBackdrop.hidden = false;
    drawSimulatedLectureScreen(dom.browserBackdrop);
  }

  try {
    const monitors = await bridge.getMonitors();
    if (Array.isArray(monitors) && monitors.length > 0) {
      const primary = monitors.find((m) => m.isPrimary) || monitors[0];
      pickerState.monitor = primary;
    }
  } catch (err) {
    console.warn('[SlideSnap Picker] monitor lookup fallback:', err);
  }

  applyPreset169();
  bindPointerInteractions();

  dom.preset169Btn.addEventListener('click', applyPreset169);
  dom.presetFullBtn.addEventListener('click', applyPresetFullscreen);
  dom.confirmBtn.addEventListener('click', () => void handleConfirm());
  dom.cancelBtn.addEventListener('click', () => void handleCancel());

  window.addEventListener('keydown', (ev) => {
    if (ev.key === 'Enter') {
      ev.preventDefault();
      void handleConfirm();
    } else if (ev.key === 'Escape') {
      ev.preventDefault();
      void handleCancel();
    }
  });

  window.addEventListener('resize', () => {
    if (pickerState.activePreset === '16:9') {
      applyPreset169();
    } else if (pickerState.activePreset === 'full') {
      applyPresetFullscreen();
    } else {
      pickerState.rect = clampRectToViewport(pickerState.rect);
      renderOverlay();
    }
  });
}

void initPicker();
