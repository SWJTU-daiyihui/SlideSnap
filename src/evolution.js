// ==========================================================================
// Self-Evolution Center (v0.2.1) — In-App Online Update Checker & Wish Portal
// ==========================================================================

export function parseSemverTuple(raw) {
  const clean = String(raw || '0.0.0')
    .trim()
    .replace(/^[vV]+/, '')
    .split(/[-+]/)[0];
  const parts = clean.split('.').map((n) => Number.parseInt(n, 10) || 0);
  return [parts[0] || 0, parts[1] || 0, parts[2] || 0];
}

export function compareSemver(verA, verB) {
  const a = parseSemverTuple(verA);
  const b = parseSemverTuple(verB);
  for (let i = 0; i < 3; i++) {
    if (a[i] > b[i]) return 1;
    if (a[i] < b[i]) return -1;
  }
  return 0;
}

export function encodeStrictQueryParam(str) {
  return encodeURIComponent(String(str || '')).replace(/[!'()*.;]/g, (ch) =>
    '%' + ch.charCodeAt(0).toString(16).toUpperCase()
  );
}

export function buildGitHubIssueUrl({ repoName, wishType, inputText }) {
  const isBug = wishType === 'bug';
  const template = isBug ? 'bug_report.yml' : 'feature_request.yml';
  const prefix = isBug ? '[反馈] ' : '[许愿] ';
  const trimmed = String(inputText || '').trim().slice(0, 96);

  let rawTitle;
  if (!trimmed) {
    rawTitle = prefix;
  } else if (trimmed.startsWith('[许愿]') || trimmed.startsWith('[反馈]')) {
    rawTitle = trimmed;
  } else {
    rawTitle = `${prefix}${trimmed}`;
  }

  const encodedTitle = encodeStrictQueryParam(rawTitle);
  return `https://github.com/SWJTU-daiyihui/${repoName}/issues/new?template=${template}&title=${encodedTitle}`;
}

function sanitizeAllowedRepoUrl(candidate, repoName, fallback) {
  const prefix = `https://github.com/SWJTU-daiyihui/${repoName}`;
  if (
    typeof candidate === 'string' &&
    candidate.startsWith(prefix) &&
    !candidate.includes('..') &&
    !/[\s"'<>\\|]/.test(candidate)
  ) {
    return candidate;
  }
  return fallback;
}

function cleanChangelogText(body) {
  const raw = String(body || '').trim();
  if (!raw) {
    return '• 优化 Windows 10 / 11 高分屏流畅度与稳定性\n• 采纳小红书与 GitHub 许愿池高频建议升级体验';
  }
  return raw
    .replace(/^#{1,4}\s*/gm, '▪ ')
    .replace(/\r\n/g, '\n')
    .slice(0, 1200);
}

export async function initEvolutionCenter({
  repoName,
  bridge,
  showToast,
  inspirations = [],
}) {
  const dom = {
    btnCheckUpdate: document.getElementById('btn-check-update'),
    versionBadge: document.getElementById('app-version-badge'),
    checkUpdateLabel: document.getElementById('check-update-label'),
    btnOpenWish: document.getElementById('btn-open-wish'),

    updateBanner: document.getElementById('update-notify-banner'),
    updateBannerText: document.getElementById('update-notify-text'),

    updateModal: document.getElementById('update-modal'),
    btnCloseUpdateModal: document.getElementById('btn-close-update-modal'),
    updateModalTitle: document.getElementById('update-modal-title'),
    updateVersionCompare: document.getElementById('update-version-compare'),
    updateChangelogBody: document.getElementById('update-changelog-body'),
    btnDownloadPortable: document.getElementById('btn-download-portable-update'),
    btnOpenReleasePage: document.getElementById('btn-open-release-page'),
    btnDismissUpdate: document.getElementById('btn-dismiss-update'),

    wishModal: document.getElementById('wish-modal'),
    btnCloseWishModal: document.getElementById('btn-close-wish-modal'),
    btnTabFeature: document.getElementById('btn-wish-tab-feature'),
    btnTabBug: document.getElementById('btn-wish-tab-bug'),
    wishTitleInput: document.getElementById('wish-title-input'),
    wishChipsContainer: document.getElementById('wish-inspiration-chips'),
    wishUrlPreview: document.getElementById('wish-url-preview'),
    btnSubmitWish: document.getElementById('btn-submit-wish'),
    btnCancelWish: document.getElementById('btn-cancel-wish'),
  };

  const repoBaseUrl = `https://github.com/SWJTU-daiyihui/${repoName}`;

  const evoState = {
    currentVersion: '0.2.1',
    latestRelease: null, // { version, tagName, changelog, portableUrl, releaseUrl }
    isMockActive: false,
    isChecking: false,
    wishType: 'feature', // 'feature' | 'bug'
  };

  try {
    const v = await bridge.getAppVersion();
    if (v && String(v).trim()) {
      evoState.currentVersion = String(v).trim().replace(/^[vV]+/, '');
    }
  } catch {
    evoState.currentVersion = '0.2.1';
  }

  function renderVersionUI() {
    if (dom.versionBadge) {
      dom.versionBadge.textContent = `v${evoState.currentVersion}`;
    }

    const rel = evoState.latestRelease;
    if (rel && compareSemver(rel.version, evoState.currentVersion) > 0) {
      if (dom.btnCheckUpdate) {
        dom.btnCheckUpdate.classList.add('has-update');
      }
      if (dom.checkUpdateLabel) {
        dom.checkUpdateLabel.textContent = `可升 v${rel.version}`;
      }
      if (dom.updateBanner && dom.updateBannerText) {
        dom.updateBannerText.textContent = `✨ 发现新版本 v${rel.version} · 点此查看更新 & 一键下载升级`;
        dom.updateBanner.hidden = false;
      }
      if (dom.updateModalTitle) {
        dom.updateModalTitle.textContent = `✨ 发现新版本 v${rel.version}`;
      }
      if (dom.updateVersionCompare) {
        dom.updateVersionCompare.textContent = `当前 v${evoState.currentVersion} → 最新版 v${rel.version}`;
      }
      if (dom.updateChangelogBody) {
        dom.updateChangelogBody.textContent = rel.changelog;
      }
      if (dom.btnDownloadPortable) {
        dom.btnDownloadPortable.dataset.downloadUrl = rel.portableUrl;
      }
      if (dom.btnOpenReleasePage) {
        dom.btnOpenReleasePage.dataset.releaseUrl = rel.releaseUrl;
      }
    } else {
      if (dom.btnCheckUpdate) {
        dom.btnCheckUpdate.classList.remove('has-update');
      }
      if (dom.checkUpdateLabel) {
        dom.checkUpdateLabel.textContent = '检查更新';
      }
      if (dom.updateBanner) {
        dom.updateBanner.hidden = true;
      }
    }
  }

  function openUpdateModal() {
    if (!evoState.latestRelease || !dom.updateModal) return;
    renderVersionUI();
    dom.updateModal.hidden = false;
  }

  function closeUpdateModal() {
    if (dom.updateModal) dom.updateModal.hidden = true;
  }

  function applyMockUpdate(mockVer = '0.3.0', customNotes = '') {
    const cleanVer = String(mockVer || '0.3.0').trim().replace(/^[vV]+/, '') || '0.3.0';
    const tag = `v${cleanVer}`;
    evoState.isMockActive = true;
    evoState.latestRelease = {
      version: cleanVer,
      tagName: tag,
      changelog:
        customNotes ||
        `▪ 新增许愿池高票功能：自定义全局快捷键支持\n▪ 优化高分屏 DPI 缩放清晰度与极速启动体验\n▪ 保持 ~5MB 纯净绿色单文件免安装体积，覆盖即升`,
      portableUrl: `${repoBaseUrl}/releases/download/${tag}/${repoName}_Windows_x64_Portable.exe`,
      releaseUrl: `${repoBaseUrl}/releases/tag/${tag}`,
    };
    renderVersionUI();
  }

  if (typeof window !== 'undefined') {
    window.__triggerMockUpdate = (ver, notes) => {
      applyMockUpdate(ver, notes);
      return evoState.latestRelease;
    };
  }

  async function checkForUpdates({ manual = false } = {}) {
    if (evoState.isMockActive) {
      if (manual) {
        openUpdateModal();
      }
      return;
    }
    if (evoState.isChecking) return;
    evoState.isChecking = true;

    if (manual && dom.checkUpdateLabel) {
      dom.checkUpdateLabel.textContent = '检查中...';
    }

    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 6000);

    try {
      const resp = await fetch(
        `https://api.github.com/repos/SWJTU-daiyihui/${repoName}/releases/latest`,
        {
          method: 'GET',
          headers: { Accept: 'application/vnd.github+json' },
          signal: controller.signal,
        }
      );

      if (!resp.ok) {
        if (manual) {
          showToast(`当前已是最新版本 v${evoState.currentVersion} ✨`, '', 'success', 2800);
        }
        return;
      }

      const data = await resp.json();
      const remoteTag = String(data?.tag_name || '').trim();
      const remoteVer = remoteTag.replace(/^[vV]+/, '');

      if (remoteVer && compareSemver(remoteVer, evoState.currentVersion) > 0) {
        const defaultReleaseUrl = `${repoBaseUrl}/releases/latest`;
        const releaseUrl = sanitizeAllowedRepoUrl(data?.html_url, repoName, defaultReleaseUrl);

        const assets = Array.isArray(data?.assets) ? data.assets : [];
        const portableAsset =
          assets.find((a) => /portable.*\.exe$/i.test(a?.name || '')) ||
          assets.find((a) => /\.exe$/i.test(a?.name || ''));
        const portableUrl = sanitizeAllowedRepoUrl(
          portableAsset?.browser_download_url,
          repoName,
          releaseUrl
        );

        evoState.latestRelease = {
          version: remoteVer,
          tagName: remoteTag || `v${remoteVer}`,
          changelog: cleanChangelogText(data?.body),
          portableUrl,
          releaseUrl,
        };
        renderVersionUI();

        if (manual) {
          openUpdateModal();
        }
      } else if (manual) {
        showToast(`当前已是最新版本 v${evoState.currentVersion} ✨`, '', 'success', 2800);
      }
    } catch {
      if (manual) {
        showToast(`当前已是最新版本 v${evoState.currentVersion} ✨`, '', 'success', 2800);
      }
    } finally {
      clearTimeout(timer);
      evoState.isChecking = false;
      renderVersionUI();
    }
  }

  // Wish / Feedback Cabin Logic
  function updateWishPreview() {
    if (dom.btnTabFeature && dom.btnTabBug) {
      dom.btnTabFeature.classList.toggle('is-active', evoState.wishType === 'feature');
      dom.btnTabBug.classList.toggle('is-active', evoState.wishType === 'bug');
    }
    if (dom.wishTitleInput) {
      dom.wishTitleInput.placeholder =
        evoState.wishType === 'bug'
          ? '一句话描述遇到的问题或系统环境...'
          : '一句话描述你想加的功能或使用场景...';
    }
    const targetUrl = buildGitHubIssueUrl({
      repoName,
      wishType: evoState.wishType,
      inputText: dom.wishTitleInput ? dom.wishTitleInput.value : '',
    });
    if (dom.wishUrlPreview) {
      dom.wishUrlPreview.textContent = targetUrl;
    }
    if (dom.btnSubmitWish) {
      dom.btnSubmitWish.dataset.targetUrl = targetUrl;
    }
    return targetUrl;
  }

  function openWishModal() {
    if (!dom.wishModal) return;
    updateWishPreview();
    dom.wishModal.hidden = false;
    dom.wishTitleInput?.focus();
  }

  function closeWishModal() {
    if (dom.wishModal) dom.wishModal.hidden = true;
  }

  // Populate Inspiration Chips
  if (dom.wishChipsContainer) {
    dom.wishChipsContainer.innerHTML = '';
    inspirations.forEach((label) => {
      const chip = document.createElement('button');
      chip.type = 'button';
      chip.className = 'evo-chip';
      chip.textContent = `+ ${label}`;
      chip.addEventListener('click', () => {
        evoState.wishType = 'feature';
        if (dom.wishTitleInput) {
          dom.wishTitleInput.value = label;
          dom.wishTitleInput.focus();
        }
        updateWishPreview();
      });
      dom.wishChipsContainer.appendChild(chip);
    });
  }

  // Wire Listeners
  dom.btnCheckUpdate?.addEventListener('click', () => void checkForUpdates({ manual: true }));
  dom.updateBanner?.addEventListener('click', openUpdateModal);
  dom.btnCloseUpdateModal?.addEventListener('click', closeUpdateModal);
  dom.btnDismissUpdate?.addEventListener('click', closeUpdateModal);

  dom.btnDownloadPortable?.addEventListener('click', async () => {
    const url = dom.btnDownloadPortable.dataset.downloadUrl || `${repoBaseUrl}/releases/latest`;
    try {
      await bridge.openExternalUrl(url);
      showToast('⚡ 已拉起浏览器下载新版绿色单文件 .exe', url, 'success', 3800);
      closeUpdateModal();
    } catch (err) {
      showToast('打开下载链接失败', String(err));
    }
  });

  dom.btnOpenReleasePage?.addEventListener('click', async () => {
    const url = dom.btnOpenReleasePage.dataset.releaseUrl || `${repoBaseUrl}/releases/latest`;
    try {
      await bridge.openExternalUrl(url);
    } catch (err) {
      showToast('打开版本主页失败', String(err));
    }
  });

  dom.btnOpenWish?.addEventListener('click', openWishModal);
  dom.btnCloseWishModal?.addEventListener('click', closeWishModal);
  dom.btnCancelWish?.addEventListener('click', closeWishModal);

  dom.btnTabFeature?.addEventListener('click', () => {
    evoState.wishType = 'feature';
    updateWishPreview();
  });
  dom.btnTabBug?.addEventListener('click', () => {
    evoState.wishType = 'bug';
    updateWishPreview();
  });
  dom.wishTitleInput?.addEventListener('input', updateWishPreview);
  dom.wishTitleInput?.addEventListener('keydown', (ev) => {
    if (ev.key === 'Enter') {
      ev.preventDefault();
      dom.btnSubmitWish?.click();
    }
  });

  dom.btnSubmitWish?.addEventListener('click', async () => {
    const targetUrl = updateWishPreview();
    try {
      await bridge.openExternalUrl(targetUrl);
      showToast('🚀 已跳转至 GitHub 听劝进化池', '感谢反馈！AI 进化流水线每日自动巡检认领新愿望', 'success', 3800);
      closeWishModal();
    } catch (err) {
      showToast('打开许愿池链接失败', String(err));
    }
  });

  [dom.updateModal, dom.wishModal].forEach((modal) => {
    modal?.addEventListener('click', (ev) => {
      if (ev.target === modal) modal.hidden = true;
    });
  });

  window.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape') {
      closeUpdateModal();
      closeWishModal();
    }
  });

  renderVersionUI();
  updateWishPreview();

  // Support deterministic E2E / demo query `?mockUpdate=0.3.0`
  const params = new URLSearchParams(window.location.search);
  const mockParam = params.get('mockUpdate');
  if (mockParam) {
    applyMockUpdate(mockParam);
  } else {
    setTimeout(() => {
      void checkForUpdates({ manual: false });
    }, 1200);
  }
}
