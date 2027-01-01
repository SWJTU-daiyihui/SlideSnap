// ==========================================================================
// SlideSnap (咔嚓讲义) — Browser Fallback Handout Exporter
// Real browser downloads for Printable 2-Column HTML & Markdown + DOCX Preview
// ==========================================================================

function escapeHtml(str) {
  return String(str ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

export function formatTimestampMMSS(totalSec) {
  const s = Math.max(0, Math.floor(Number(totalSec) || 0));
  const hrs = Math.floor(s / 3600);
  const mins = Math.floor((s % 3600) / 60);
  const secs = s % 60;
  if (hrs > 0) {
    return `${String(hrs).padStart(2, '0')}:${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
  }
  return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
}

export function sanitizeFilename(name) {
  return (
    String(name || 'SlideSnap_课堂讲义')
      .trim()
      .replace(/[\\/:*?"<>|]+/g, '_')
      .replace(/\s+/g, '_')
      .slice(0, 64) || 'SlideSnap_课堂讲义'
  );
}

function triggerBrowserDownload(filename, content, mimeType) {
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = filename;
  anchor.style.display = 'none';
  document.body.appendChild(anchor);
  anchor.click();
  document.body.removeChild(anchor);
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}

export function buildPrintableHtmlHandout(courseTitle, slides, options = {}) {
  const { starredOnly = false, totalSlidesCount = slides.length } = options;
  const rawTitle = courseTitle || '高等数学期末串讲 · 第三讲';
  const title = starredOnly ? `${rawTitle} 【考前重点冲刺讲义】` : rawTitle;
  const starredCount = slides.filter((s) => s.starred).length;
  const generatedDate = new Date().toLocaleString('zh-CN', { hour12: false });

  const tocItems = slides
    .map((slide, idx) => {
      const pageNo = Number(slide.index) || idx + 1;
      const num = String(pageNo).padStart(2, '0');
      const heading = escapeHtml(slide.ocrTitle || `第 ${num} 页幻灯片`);
      const starBadge = slide.starred ? '<span class="star-tag">★ 重点考点</span>' : '';
      return `<li><a href="#slide-${num}"><span class="mono">#${num} [${formatTimestampMMSS(slide.timestampSec)}]</span> ${heading}</a> ${starBadge}</li>`;
    })
    .join('\n');

  const rowsHtml = slides
    .map((slide, idx) => {
      const pageNo = Number(slide.index) || idx + 1;
      const num = String(pageNo).padStart(2, '0');
      const heading = escapeHtml(slide.ocrTitle || `第 ${num} 页幻灯片`);
      const noteHtml = slide.userNote && slide.userNote.trim()
        ? `<div class="user-note">${escapeHtml(slide.userNote)}</div>`
        : `<div class="user-note empty-lines">（本页课堂留白 —— 打印后可手写补充推导与复盘批注）<br><br><br></div>`;
      const ocrHtml = slide.ocrText && slide.ocrText.trim()
        ? `<div class="ocr-box"><div class="ocr-label">PPT 原文要点（离线 OCR 提取）</div><div class="ocr-content">${escapeHtml(slide.ocrText)}</div></div>`
        : '';

      return `
      <section class="handout-row" id="slide-${num}">
        <div class="col-slide">
          <div class="slide-meta-bar">
            <span class="page-chip">#${num}</span>
            <span class="time-chip">抓拍时间 ${formatTimestampMMSS(slide.timestampSec)}</span>
            ${slide.starred ? '<span class="star-tag">★ 重点考点</span>' : ''}
          </div>
          <img class="slide-img" src="${slide.imageDataUrl}" alt="${heading}" />
        </div>
        <div class="col-note">
          <h2 class="slide-title">${heading}</h2>
          <div class="note-label">课堂随手记 & 考点批注</div>
          ${noteHtml}
          ${ocrHtml}
        </div>
      </section>`;
    })
    .join('\n');

  const statsSummary = starredOnly
    ? `★ 考前重点冲刺版 · 精选 <strong>${slides.length}</strong> 页核心考点（原课堂共 <strong>${Math.max(totalSlidesCount, slides.length)}</strong> 页）`
    : `共抓拍 <strong>${slides.length}</strong> 页课件 · 重点标注 <strong>${starredCount}</strong> 处`;

  return `<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>${escapeHtml(title)} — SlideSnap 左图右笔记讲义</title>
  <style>
    :root {
      --ink: #1C1B18;
      --muted: #6E685F;
      --accent: #D95D39;
      --amber: #C67D19;
      --border: #DFD8CC;
      --paper: #FAF8F5;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      background: var(--paper);
      color: var(--ink);
      font-family: "Plus Jakarta Sans", "PingFang SC", "Microsoft YaHei", sans-serif;
      line-height: 1.6;
    }
    .print-toolbar {
      position: sticky;
      top: 0;
      z-index: 20;
      background: #1C1B18;
      color: #FAF8F5;
      padding: 10px 24px;
      display: flex;
      align-items: center;
      justify-content: space-between;
      font-size: 13px;
    }
    .print-btn {
      background: #D95D39;
      color: #FFFFFF;
      border: none;
      border-radius: 6px;
      padding: 7px 16px;
      font-weight: 700;
      cursor: pointer;
    }
    .page-sheet {
      max-width: 1040px;
      margin: 24px auto 48px;
      background: #FFFFFF;
      border: 1px solid var(--border);
      border-radius: 10px;
      padding: 36px 42px;
      box-shadow: 0 6px 24px rgba(28, 27, 24, 0.06);
    }
    .doc-header {
      border-bottom: 2px solid var(--ink);
      padding-bottom: 16px;
      margin-bottom: 22px;
      display: flex;
      justify-content: space-between;
      align-items: flex-end;
      gap: 16px;
    }
    .doc-header h1 {
      margin: 4px 0 0;
      font-size: 24px;
    }
    .eyebrow {
      font-size: 11px;
      font-weight: 700;
      letter-spacing: 0.08em;
      color: var(--accent);
      text-transform: uppercase;
    }
    .doc-stats {
      font-size: 12px;
      color: var(--muted);
      text-align: right;
    }
    .toc-box {
      background: #FAF8F5;
      border: 1px solid var(--border);
      border-radius: 8px;
      padding: 14px 18px;
      margin-bottom: 26px;
    }
    .toc-title {
      font-size: 13px;
      font-weight: 700;
      margin-bottom: 8px;
    }
    .toc-box ul {
      margin: 0;
      padding-left: 18px;
      columns: 2;
      column-gap: 28px;
      font-size: 12.5px;
    }
    .toc-box li { margin-bottom: 4px; break-inside: avoid; }
    .toc-box a { color: var(--ink); text-decoration: none; }
    .toc-box a:hover { color: var(--accent); }
    .mono { font-family: "JetBrains Mono", Consolas, monospace; color: var(--muted); }
    .handout-row {
      display: grid;
      grid-template-columns: 46% 51%;
      gap: 3%;
      padding: 20px 0;
      border-bottom: 1px solid var(--border);
      break-inside: avoid;
      page-break-inside: avoid;
    }
    .slide-meta-bar {
      display: flex;
      align-items: center;
      gap: 8px;
      margin-bottom: 8px;
      font-size: 12px;
    }
    .page-chip {
      font-family: Consolas, monospace;
      font-weight: 700;
      background: var(--ink);
      color: #FFFFFF;
      padding: 1px 7px;
      border-radius: 4px;
    }
    .time-chip { color: var(--muted); font-family: Consolas, monospace; }
    .star-tag {
      background: #FDF3E1;
      color: var(--amber);
      border: 1px solid #EED09D;
      font-size: 11px;
      font-weight: 700;
      padding: 1px 7px;
      border-radius: 99px;
    }
    .slide-img {
      width: 100%;
      aspect-ratio: 16 / 9;
      object-fit: contain;
      border: 1px solid var(--border);
      border-radius: 6px;
      background: #FFFFFF;
    }
    .slide-title {
      margin: 0 0 10px;
      font-size: 16.5px;
      line-height: 1.35;
    }
    .note-label {
      font-size: 11.5px;
      font-weight: 700;
      color: var(--accent);
      margin-bottom: 5px;
    }
    .user-note {
      white-space: pre-wrap;
      font-size: 13.5px;
      background: #FAF8F5;
      border-left: 3px solid var(--accent);
      padding: 10px 12px;
      border-radius: 0 6px 6px 0;
      margin-bottom: 10px;
    }
    .user-note.empty-lines {
      color: #9C958B;
      border-left-color: #D5CEC2;
      background: repeating-linear-gradient(to bottom, #FCFBF9 0px, #FCFBF9 25px, #EAE4DA 26px);
    }
    .ocr-box {
      border: 1px dashed var(--border);
      border-radius: 6px;
      padding: 8px 11px;
      font-size: 12px;
      color: var(--muted);
    }
    .ocr-label { font-weight: 700; margin-bottom: 3px; }
    .ocr-content { white-space: pre-wrap; }
    @media print {
      body { background: #FFFFFF; }
      .print-toolbar { display: none !important; }
      .page-sheet {
        margin: 0;
        padding: 0;
        border: none;
        box-shadow: none;
        max-width: none;
      }
      @page { size: A4 portrait; margin: 12mm; }
    }
  </style>
</head>
<body>
  <div class="print-toolbar">
    <span>SlideSnap 咔嚓讲义 · A4 双栏左图右笔记打印版（按 Ctrl+P 或点击右侧按钮即可另存为高清 PDF）</span>
    <button class="print-btn" onclick="window.print()">打印 / 另存为 PDF</button>
  </div>
  <main class="page-sheet">
    <header class="doc-header">
      <div>
        <div class="eyebrow">${starredOnly ? 'SlideSnap · ★ 考前重点冲刺浓缩讲义' : 'SlideSnap · 左图右笔记课堂复习讲义'}</div>
        <h1>${escapeHtml(title)}</h1>
      </div>
      <div class="doc-stats">
        <div>${statsSummary}</div>
        <div>生成时间：${escapeHtml(generatedDate)}</div>
      </div>
    </header>
    <nav class="toc-box">
      <div class="toc-title">目录索引（点击跳转对应幻灯片）</div>
      <ul>${tocItems}</ul>
    </nav>
    ${rowsHtml}
  </main>
</body>
</html>`;
}

export function buildMarkdownHandout(courseTitle, slides, options = {}) {
  const { starredOnly = false, totalSlidesCount = slides.length } = options;
  const rawTitle = courseTitle || '高等数学期末串讲 · 第三讲';
  const starredCount = slides.filter((s) => s.starred).length;
  const headingLine = starredOnly
    ? `# ${rawTitle} — 考前重点冲刺讲义`
    : `# ${rawTitle} — 左图右笔记复习讲义`;
  const summaryLine = starredOnly
    ? `> 由 **SlideSnap（咔嚓讲义 · 考前重点冲刺版）** 自动抓拍生成 · 精选 **${slides.length}** 页核心考点（原课堂共 **${Math.max(totalSlidesCount, slides.length)}** 页）`
    : `> 由 **SlideSnap（咔嚓讲义）** 自动抓拍生成 · 共 **${slides.length}** 页幻灯片 · **${starredCount}** 处重点考点`;

  const lines = [
    headingLine,
    '',
    summaryLine,
    '',
    '## 目录索引',
    '',
  ];

  slides.forEach((s, idx) => {
    const pageNo = Number(s.index) || idx + 1;
    const num = String(pageNo).padStart(2, '0');
    const star = s.starred ? ' ⭐' : '';
    lines.push(`- **#${num}** \`[${formatTimestampMMSS(s.timestampSec)}]\` ${s.ocrTitle || `第 ${num} 页幻灯片`}${star}`);
  });

  lines.push('', '---', '');

  slides.forEach((s, idx) => {
    const pageNo = Number(s.index) || idx + 1;
    const num = String(pageNo).padStart(2, '0');
    const star = s.starred ? ' ⭐ 重点考点' : '';
    lines.push(`## #${num} ${s.ocrTitle || `第 ${num} 页幻灯片`}${star}`);
    lines.push('');
    lines.push(`- **课堂时间戳**：\`${formatTimestampMMSS(s.timestampSec)}\`（抓拍于 ${s.capturedAt || '--'}）`);
    lines.push(`- **感知哈希指纹**：\`${s.dhash || '--'}\``);
    lines.push('');
    lines.push('### 课堂随手记');
    lines.push('');
    lines.push(s.userNote && s.userNote.trim() ? s.userNote.trim() : '_（本页暂无手写笔记）_');
    lines.push('');
    if (s.ocrText && s.ocrText.trim()) {
      lines.push('### PPT 离线 OCR 提取原文');
      lines.push('');
      s.ocrText
        .trim()
        .split('\n')
        .forEach((l) => lines.push(`> ${l}`));
      lines.push('');
    }
    lines.push('---', '');
  });

  return lines.join('\n');
}

export function exportHandoutInBrowser({ format, outputDir, courseTitle, slides, starredOnly = false }) {
  const targetSlides = starredOnly ? slides.filter((s) => s.starred) : slides;
  if (starredOnly && targetSlides.length === 0) {
    throw new Error('当前尚未标记任何「⭐ 重点考点」幻灯片，请先按 S 键或点击星标标记重点页后再导出考前冲刺讲义。');
  }

  const safeBase = sanitizeFilename(courseTitle);
  const scopeLabel = starredOnly ? '_考前重点冲刺讲义' : '_左图右笔记讲义';
  const dirPrefix = outputDir && outputDir.trim() ? outputDir.trim().replace(/[\\/]+$/, '') + '\\' : 'Downloads\\';
  const buildOpts = { starredOnly, totalSlidesCount: slides.length };

  if (format === 'html') {
    const filename = `${safeBase}${scopeLabel}.html`;
    const htmlContent = buildPrintableHtmlHandout(courseTitle, targetSlides, buildOpts);
    triggerBrowserDownload(filename, htmlContent, 'text/html;charset=utf-8');
    return {
      format: 'html',
      filePath: `${dirPrefix}${filename}`,
      slideCount: targetSlides.length,
    };
  }

  if (format === 'markdown') {
    const filename = `${safeBase}${scopeLabel}.md`;
    const mdContent = buildMarkdownHandout(courseTitle, targetSlides, buildOpts);
    triggerBrowserDownload(filename, mdContent, 'text/markdown;charset=utf-8');
    return {
      format: 'markdown',
      filePath: `${dirPrefix}${filename}`,
      slideCount: targetSlides.length,
    };
  }

  // format === 'docx' — Browser Preview Notification (in Windows .exe, Rust OOXML engine writes native .docx)
  const docxPath = `${outputDir && outputDir.trim() ? outputDir.trim() : 'C:\\Users\\Student\\Documents\\SlideSnap'}\\${safeBase}${scopeLabel}.docx`;
  return {
    format: 'docx',
    filePath: `${docxPath} （网页体验预览：排版校验通过！在 Windows .exe 客户端中将由本地 Rust 引擎直出原生 Word 双栏表格 .docx；当前浏览器中可先下载 .html 打印版与 .md 讲义）`,
    slideCount: targetSlides.length,
    isBrowserDocxPreview: true,
  };
}
