// ==========================================================================
// SlideSnap (咔嚓讲义) — High-Resolution Canvas Lecture Slide Renderer
// Used by Browser Fallback Demo Engine & Simulated Lecture Region Picker
// ==========================================================================

const SLIDE_DECK_SPECS = [
  {
    chapter: 'LECTURE 03 · 微积分核心串讲',
    ocrTitle: '01 定积分的几何意义与黎曼和极限定义',
    ocrText:
      '1. 黎曼和定义：∫[a,b] f(x)dx = lim(λ→0) Σ f(ξ_i) Δx_i\n' +
      '2. 几何意义：曲边梯形的「代数面积」（x 轴上方为正，下方为负）\n' +
      '3. 可积充分条件：闭区间 [a,b] 上连续函数必可积；有界且仅有有限个间断点亦必可积。\n' +
      '4. 期末高频题型：利用定积分定义求 n 项和极限（提 1/n，找 i/n → x）。',
    suggestedNote: '【🔥 必考重点】看到 n 项和求极限：先提出 1/n 当作 dx，再把 i/n 替换成 x，区间直接取 [0, 1]！',
    dhash: 'a94c3e71b208d56f',
    starred: true,
    drawKind: 'riemann',
  },
  {
    chapter: 'LECTURE 03 · 微积分基本定理',
    ocrTitle: '02 变上限积分求导与牛顿-莱布尼茨公式',
    ocrText:
      '定理 1（变限积分求导）：d/dx [ ∫[φ(x), ψ(x)] f(t)dt ] = f(ψ(x))·ψ\'(x) - f(φ(x))·φ\'(x)\n' +
      '定理 2（Newton-Leibniz）：若 F\'(x) = f(x)，则 ∫[a,b] f(x)dx = F(b) - F(a)\n' +
      '易错警示：被积函数 f(x, t) 含有外层变量 x 时，必须先换元或拆出 x，严禁直接套公式求导！',
    suggestedNote: '【📌 公式推导】洛必达法则配合变限积分求极限是填空压轴常客，注意先检查被积函数里有没有混进 x！',
    dhash: 'c3187a52e04fd193',
    starred: true,
    drawKind: 'newton',
  },
  {
    chapter: 'LECTURE 03 · 积分计算方法论',
    ocrTitle: '03 分部积分法与「反对幂指三」选 u 优先级',
    ocrText:
      '分部积分公式：∫ u dv = u·v - ∫ v du\n' +
      '选 u 黄金口诀：「反（反三角）→ 对（对数）→ 幂（幂函数）→ 指（指数）→ 三（三角函数）」\n' +
      '谁排在前面谁留作 u，排在后面凑进 dv！\n' +
      '进阶技巧：高次幂 × 指数/三角（如 ∫ x³·e^(2x) dx）直接使用「表格法（上正下负交替连线）」30秒秒杀。',
    suggestedNote: '',
    dhash: '7e29b4108c63fa45',
    starred: false,
    drawKind: 'liate',
  },
  {
    chapter: 'LECTURE 03 · 中值定理与级数逼近',
    ocrTitle: '04 泰勒公式与麦克劳林展开前五项速记表',
    ocrText:
      '带佩亚诺余项展开（x → 0 等价无穷小升级版）：\n' +
      '• sin x = x - x³/6 + x⁵/120 + o(x⁵)\n' +
      '• cos x = 1 - x²/2 + x⁴/24 + o(x⁴)\n' +
      '• ln(1+x) = x - x²/2 + x³/3 + o(x³)\n' +
      '• e^x = 1 + x + x²/2 + x³/6 + o(x³)\n' +
      '原则：加减法求极限出现抵消时，展开阶数必须与分母同阶（「上下同阶原则」）。',
    suggestedNote: '【🔥 必考重点】sin x 和 tan x 差一个 1/3 x³：tan x - sin x ~ (1/2)x³，考前必背！',
    dhash: '54f08d3bc1729ae6',
    starred: true,
    drawKind: 'taylor',
  },
  {
    chapter: 'LECTURE 03 · 多元函数微分学',
    ocrTitle: '05 偏导数、全微分存在性与梯度最速上升方向',
    ocrText:
      '关系链条：偏导数连续 ⇒ 可微（全微分存在）⇒ 偏导数存在 & 函数连续（注意：偏导存在推不出连续！）\n' +
      '梯度向量：grad f(x₀, y₀) = (f_x, f_y)，指向函数值增长最快的方向，模长为最大方向导数。\n' +
      '几何性质：梯度向量处处垂直于过该点的等值线 f(x, y) = C。',
    suggestedNote: '',
    dhash: '91ab62c74e3508df',
    starred: false,
    drawKind: 'gradient',
  },
  {
    chapter: 'LECTURE 03 · 期末命题全景复盘',
    ocrTitle: '06 近五年期末真题分值权重与考前冲刺清单',
    ocrText:
      '卷面分值结构（满分 100 分）：\n' +
      '• 定积分计算与反常积分敛散性：28 分（必拿基础分）\n' +
      '• 极限与泰勒公式 / 变限积分：22 分\n' +
      '• 多元微分极值与拉格朗日乘数法：20 分\n' +
      '• 微分中值定理证明与常微分方程：30 分（拉开差距）',
    suggestedNote: '【❓ 课后复盘】今晚把近三年真题里的拉格朗日乘数法应用题和反常积分审敛各刷 3 道。',
    dhash: '3d84e719a5bc2061',
    starred: false,
    drawKind: 'examChart',
  },
];

const renderedCache = new Map();

function drawRoundedRect(ctx, x, y, w, h, r) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}

function drawSlideChrome(ctx, spec, pageNum, totalPages, courseTitle) {
  const W = 1280;
  const H = 720;

  // Warm Academic Ivory Slide Background
  ctx.fillStyle = '#FDFBF7';
  ctx.fillRect(0, 0, W, H);

  // Top Editorial Accent Bar (Terracotta + Charcoal)
  ctx.fillStyle = '#1C1B18';
  ctx.fillRect(0, 0, W, 10);
  ctx.fillStyle = '#D95D39';
  ctx.fillRect(0, 0, Math.round((W * pageNum) / totalPages), 10);

  // Header Eyebrow & Course Tag
  ctx.fillStyle = '#D95D39';
  ctx.font = '700 18px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText(spec.chapter, 64, 58);

  ctx.fillStyle = '#7C766B';
  ctx.font = '600 17px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.textAlign = 'right';
  ctx.fillText(courseTitle || '高等数学期末串讲 · 第三讲', W - 64, 58);
  ctx.textAlign = 'left';

  // Main Slide Title
  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 38px "Plus Jakarta Sans", "PingFang SC", "Microsoft YaHei", sans-serif';
  ctx.fillText(spec.ocrTitle, 64, 112);

  // Divider Hairline
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(64, 136);
  ctx.lineTo(W - 64, 136);
  ctx.stroke();

  // Footer Bar
  ctx.fillStyle = '#F3EFE8';
  ctx.fillRect(0, H - 48, W, 48);
  ctx.fillStyle = '#7C766B';
  ctx.font = '600 15px "JetBrains Mono", Consolas, monospace';
  ctx.fillText('SlideSnap Live Lecture Deck · 2026 Final Review', 64, H - 18);

  ctx.textAlign = 'right';
  ctx.fillStyle = '#1C1B18';
  ctx.fillText(`SLIDE ${String(pageNum).padStart(2, '0')} / ${String(totalPages).padStart(2, '0')}`, W - 64, H - 18);
  ctx.textAlign = 'left';
}

function drawRiemannVisual(ctx) {
  // Left Formula & Key Points Panel
  drawRoundedRect(ctx, 64, 166, 540, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.stroke();

  // Formula Box
  drawRoundedRect(ctx, 92, 196, 484, 98, 10);
  ctx.fillStyle = '#FCF1EC';
  ctx.fill();
  ctx.strokeStyle = '#F0C5B6';
  ctx.stroke();

  ctx.fillStyle = '#D95D39';
  ctx.font = '700 16px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('核心极限定义（黎曼和）', 114, 226);

  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 26px "JetBrains Mono", Georgia, serif';
  ctx.fillText('∫[a,b] f(x)dx = lim  Σ f(ξᵢ)·Δxᵢ', 114, 268);

  const bullets = [
    ['01 分割与近似', '将 [a, b] 任意切分为 n 个小区间，以直代曲'],
    ['02 代数面积符号', 'x 轴上方积分为正 (+)，x 轴下方积分为负 (-)'],
    ['03 期末秒杀套路', '见到 lim (1/n)·Σ f(i/n) 直接转化为 ∫[0,1] f(x)dx'],
  ];
  bullets.forEach(([head, desc], idx) => {
    const y = 340 + idx * 92;
    ctx.fillStyle = '#1C1B18';
    ctx.font = '700 21px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(head, 96, y);
    ctx.fillStyle = '#57534C';
    ctx.font = '400 18px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(desc, 96, y + 32);
  });

  // Right Riemann Integral Plot
  drawRoundedRect(ctx, 636, 166, 580, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.stroke();

  const ox = 700;
  const oy = 545;
  const pw = 450;
  const f = (t) => 75 + 185 * Math.sin(t * 2.45 + 0.35) * (0.65 + 0.35 * t);

  // Draw 9 Riemann Rectangles
  const n = 9;
  const barW = pw / n;
  for (let i = 0; i < n; i++) {
    const tMid = (i + 0.5) / n;
    const bh = f(tMid);
    const bx = ox + i * barW;
    ctx.fillStyle = i === 4 ? 'rgba(217, 93, 57, 0.34)' : 'rgba(37, 121, 83, 0.17)';
    ctx.strokeStyle = i === 4 ? '#D95D39' : '#257953';
    ctx.lineWidth = 1.8;
    ctx.fillRect(bx + 2, oy - bh, barW - 4, bh);
    ctx.strokeRect(bx + 2, oy - bh, barW - 4, bh);
  }

  // Smooth Curve f(x)
  ctx.beginPath();
  ctx.strokeStyle = '#D95D39';
  ctx.lineWidth = 4;
  for (let px = 0; px <= pw; px += 4) {
    const t = px / pw;
    const py = oy - f(t);
    if (px === 0) ctx.moveTo(ox + px, py);
    else ctx.lineTo(ox + px, py);
  }
  ctx.stroke();

  // Axes
  ctx.strokeStyle = '#1C1B18';
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.moveTo(ox - 16, oy);
  ctx.lineTo(ox + pw + 26, oy);
  ctx.moveTo(ox, oy + 18);
  ctx.lineTo(ox, 210);
  ctx.stroke();

  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 18px "JetBrains Mono", monospace';
  ctx.fillText('y = f(x)', ox + 22, 232);
  ctx.fillText('a', ox + 4, oy + 28);
  ctx.fillText('ξᵢ', ox + 4.35 * barW, oy + 28);
  ctx.fillText('b', ox + pw - 8, oy + 28);
}

function drawNewtonVisual(ctx) {
  // Top Theorem Banner
  drawRoundedRect(ctx, 64, 166, 1152, 134, 14);
  ctx.fillStyle = '#1C1B18';
  ctx.fill();

  ctx.fillStyle = '#E5A23C';
  ctx.font = '700 16px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('FUNDAMENTAL THEOREM OF CALCULUS · 变限积分链式求导通式', 96, 204);

  ctx.fillStyle = '#FAF8F5';
  ctx.font = '700 30px "JetBrains Mono", Georgia, serif';
  ctx.fillText("d/dx [ ∫_φ(x)^ψ(x) f(t)dt ]  =  f(ψ(x))·ψ'(x)  −  f(φ(x))·φ'(x)", 96, 258);

  // Bottom 2 Comparative Cards
  const panels = [
    {
      x: 64,
      tag: '标准题型 · 直接求导',
      tagBg: '#E6F4EC',
      tagColor: '#257953',
      title: '被积函数仅含积分变量 t',
      formula: 'Φ(x) = ∫[0, x²] sin(t²) dt',
      step1: "上代入 × 上求导：sin((x²)²) · (x²)'",
      step2: '结果：2x · sin(x⁴)  （一步到位）',
    },
    {
      x: 656,
      tag: '高频陷阱 · 必须先换元',
      tagBg: '#FCEEE9',
      tagColor: '#D95D39',
      title: '被积函数混有外层变量 x',
      formula: 'Ψ(x) = ∫[0, x] (x − t)·f(t) dt',
      step1: '严禁直接求导！先拆成 x∫f(t)dt − ∫t·f(t)dt',
      step2: "再按乘积法则求导：Ψ'(x) = ∫[0, x] f(t) dt",
    },
  ];

  panels.forEach((p) => {
    drawRoundedRect(ctx, p.x, 324, 560, 308, 14);
    ctx.fillStyle = '#FFFFFF';
    ctx.fill();
    ctx.strokeStyle = '#E4DDD1';
    ctx.lineWidth = 2;
    ctx.stroke();

    drawRoundedRect(ctx, p.x + 28, 350, 198, 34, 17);
    ctx.fillStyle = p.tagBg;
    ctx.fill();
    ctx.fillStyle = p.tagColor;
    ctx.font = '700 15px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(p.tag, p.x + 44, 373);

    ctx.fillStyle = '#1C1B18';
    ctx.font = '700 24px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(p.title, p.x + 28, 424);

    drawRoundedRect(ctx, p.x + 28, 444, 504, 58, 8);
    ctx.fillStyle = '#F5F1EA';
    ctx.fill();
    ctx.fillStyle = '#1C1B18';
    ctx.font = '700 22px "JetBrains Mono", monospace';
    ctx.fillText(p.formula, p.x + 46, 481);

    ctx.fillStyle = '#534F48';
    ctx.font = '600 18px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText('• ' + p.step1, p.x + 28, 544);
    ctx.fillStyle = p.tagColor;
    ctx.font = '700 19px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText('✓ ' + p.step2, p.x + 28, 586);
  });
}

function drawLiateVisual(ctx) {
  // Staircase Priority Diagram on Left
  drawRoundedRect(ctx, 64, 166, 620, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 22px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('选 u 优先级阶梯（越靠左越优先留作 u）', 92, 208);

  const steps = [
    { char: '反', label: '反三角函数  arcsin x, arctan x', color: '#D95D39' },
    { char: '对', label: '对数函数    ln x, log_a x', color: '#C67D19' },
    { char: '幂', label: '幂函数      xⁿ (n ≥ 1)', color: '#257953' },
    { char: '指', label: '指数函数    eˣ, aˣ  (优先凑 dv)', color: '#3E5C76' },
    { char: '三', label: '三角函数    sin x, cos x (优先凑 dv)', color: '#534F48' },
  ];

  steps.forEach((s, idx) => {
    const x = 92 + idx * 24;
    const y = 234 + idx * 72;
    const w = 468 - idx * 12;
    drawRoundedRect(ctx, x, y, w, 56, 10);
    ctx.fillStyle = '#FAF8F5';
    ctx.fill();
    ctx.strokeStyle = s.color;
    ctx.lineWidth = 2;
    ctx.stroke();

    drawRoundedRect(ctx, x + 10, y + 9, 38, 38, 8);
    ctx.fillStyle = s.color;
    ctx.fill();
    ctx.fillStyle = '#FFFFFF';
    ctx.font = '700 20px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(s.char, x + 19, y + 35);

    ctx.fillStyle = '#1C1B18';
    ctx.font = '600 18px "Plus Jakarta Sans", "JetBrains Mono", sans-serif';
    ctx.fillText(s.label, x + 62, y + 35);
  });

  // Right Tabular Method Box
  drawRoundedRect(ctx, 712, 166, 504, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#D95D39';
  ctx.font = '700 18px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('实战秒杀 · 表格法计算 ∫ x²·eˣ dx', 742, 208);

  const rows = [
    ['求导列 (u)', '符号', '积分列 (dv)'],
    ['x²', '＋', 'eˣ'],
    ['2x', '－', 'eˣ'],
    ['2', '＋', 'eˣ'],
    ['0 (终止)', ' ', 'eˣ'],
  ];
  rows.forEach((r, i) => {
    const ry = 238 + i * 56;
    ctx.fillStyle = i === 0 ? '#1C1B18' : i % 2 === 1 ? '#FAF8F5' : '#F2EEE7';
    drawRoundedRect(ctx, 742, ry, 444, 46, 7);
    ctx.fill();

    ctx.fillStyle = i === 0 ? '#FFFFFF' : '#1C1B18';
    ctx.font = i === 0 ? '700 17px "Plus Jakarta Sans", sans-serif' : '700 20px "JetBrains Mono", monospace';
    ctx.fillText(r[0], 768, ry + 30);
    ctx.fillStyle = i === 0 ? '#FFFFFF' : '#D95D39';
    ctx.fillText(r[1], 942, ry + 30);
    ctx.fillStyle = i === 0 ? '#FFFFFF' : '#257953';
    ctx.fillText(r[2], 1068, ry + 30);
  });

  drawRoundedRect(ctx, 742, 536, 444, 68, 10);
  ctx.fillStyle = '#FCEEE9';
  ctx.fill();
  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 21px "JetBrains Mono", monospace';
  ctx.fillText('= (x² − 2x + 2)·eˣ + C', 768, 578);
}

function drawTaylorVisual(ctx) {
  // Left Maclaurin Table
  drawRoundedRect(ctx, 64, 166, 620, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.stroke();

  const formulas = [
    ['sin x', 'x − x³/3! + x⁵/5! + o(x⁵)'],
    ['cos x', '1 − x²/2! + x⁴/4! + o(x⁴)'],
    ['tan x', 'x + x³/3 + 2x⁵/15 + o(x⁵)'],
    ['eˣ', '1 + x + x²/2! + x³/3! + o(x³)'],
    ['ln(1+x)', 'x − x²/2 + x³/3 − x⁴/4 + o(x⁴)'],
  ];

  formulas.forEach(([lhs, rhs], idx) => {
    const y = 192 + idx * 84;
    drawRoundedRect(ctx, 90, y, 568, 68, 9);
    ctx.fillStyle = idx === 0 || idx === 2 ? '#FCF2ED' : '#FAF8F5';
    ctx.fill();
    ctx.strokeStyle = idx === 0 || idx === 2 ? '#F0C5B6' : '#EAE4DA';
    ctx.lineWidth = 1.5;
    ctx.stroke();

    ctx.fillStyle = '#D95D39';
    ctx.font = '700 22px "JetBrains Mono", monospace';
    ctx.fillText(lhs, 112, y + 42);

    ctx.fillStyle = '#1C1B18';
    ctx.font = '600 21px "JetBrains Mono", monospace';
    ctx.fillText('=  ' + rhs, 224, y + 42);
  });

  // Right Polynomial Approximation Plot
  drawRoundedRect(ctx, 712, 166, 504, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 20px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('高阶泰勒多项式逼近 sin(x) 示意图', 742, 206);

  const cx = 964;
  const cy = 415;
  const scaleX = 56;
  const scaleY = 92;

  // Axes
  ctx.strokeStyle = '#C9C0B1';
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(742, cy);
  ctx.lineTo(1186, cy);
  ctx.moveTo(cx, 240);
  ctx.lineTo(cx, 590);
  ctx.stroke();

  const plotCurve = (fn, color, width, dash = []) => {
    ctx.save();
    ctx.beginPath();
    ctx.rect(742, 236, 444, 360);
    ctx.clip();
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.setLineDash(dash);
    ctx.beginPath();
    for (let px = 742; px <= 1186; px += 3) {
      const x = (px - cx) / scaleX;
      const y = fn(x);
      const py = cy - y * scaleY;
      if (px === 742) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    }
    ctx.stroke();
    ctx.restore();
  };

  plotCurve((x) => x, '#9A9387', 2, [6, 6]);
  plotCurve((x) => x - (x ** 3) / 6, '#C67D19', 2.6);
  plotCurve((x) => Math.sin(x), '#D95D39', 4);

  // Legend
  ctx.font = '700 15px "JetBrains Mono", sans-serif';
  ctx.fillStyle = '#D95D39';
  ctx.fillText('━ sin x', 756, 588);
  ctx.fillStyle = '#C67D19';
  ctx.fillText('━ P₃(x) = x − x³/6', 858, 588);
  ctx.fillStyle = '#7C766B';
  ctx.fillText('┄ P₁(x) = x', 1058, 588);
}

function drawGradientVisual(ctx) {
  // Left Logic Chain
  drawRoundedRect(ctx, 64, 166, 584, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 22px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('多元微分概念强弱推导链（选择题必考）', 92, 210);

  const nodes = [
    { y: 244, text: '一阶偏导数 f_x, f_y 连续', badge: '最强充分条件', bg: '#FCEEE9', border: '#D95D39' },
    { y: 348, text: '函数 f(x, y) 可微（全微分 dz 存在）', badge: '核心枢纽', bg: '#FDF3E1', border: '#C67D19' },
    { y: 452, text: '偏导数存在   且   多元函数连续', badge: '必要结论（不可逆推！）', bg: '#E6F4EC', border: '#257953' },
  ];

  nodes.forEach((n, idx) => {
    drawRoundedRect(ctx, 96, n.y, 520, 72, 10);
    ctx.fillStyle = n.bg;
    ctx.fill();
    ctx.strokeStyle = n.border;
    ctx.lineWidth = 2;
    ctx.stroke();

    ctx.fillStyle = '#1C1B18';
    ctx.font = '700 20px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(n.text, 118, n.y + 32);

    ctx.fillStyle = n.border;
    ctx.font = '600 15px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(n.badge, 118, n.y + 56);

    if (idx < 2) {
      ctx.fillStyle = '#1C1B18';
      ctx.font = '700 22px "JetBrains Mono", monospace';
      ctx.fillText('⇓  充分不必要', 290, n.y + 98);
    }
  });

  // Right Contour & Orthogonal Gradient Field
  drawRoundedRect(ctx, 676, 166, 540, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 20px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('等值线 f(x,y)=C 与正交梯度向量 ∇f', 706, 208);

  const cx = 946;
  const cy = 415;
  [175, 132, 90, 48].forEach((rx, i) => {
    ctx.beginPath();
    ctx.ellipse(cx, cy, rx, rx * 0.68, -0.22, 0, Math.PI * 2);
    ctx.fillStyle = i === 3 ? 'rgba(217, 93, 57, 0.22)' : 'rgba(217, 93, 57, 0.05)';
    ctx.fill();
    ctx.strokeStyle = i === 3 ? '#D95D39' : '#C9C0B1';
    ctx.lineWidth = 2;
    ctx.stroke();
  });

  // Gradient Vectors pointing inward toward peak
  const arrows = [
    [cx - 140, cy + 56, cx - 72, cy + 28],
    [cx + 132, cy - 64, cx + 68, cy - 32],
    [cx + 38, cy + 106, cx + 18, cy + 52],
  ];
  arrows.forEach(([x1, y1, x2, y2]) => {
    ctx.strokeStyle = '#D95D39';
    ctx.lineWidth = 3.5;
    ctx.beginPath();
    ctx.moveTo(x1, y1);
    ctx.lineTo(x2, y2);
    ctx.stroke();

    ctx.fillStyle = '#D95D39';
    ctx.beginPath();
    ctx.arc(x2, y2, 5.5, 0, Math.PI * 2);
    ctx.fill();
  });

  ctx.fillStyle = '#D95D39';
  ctx.font = '700 19px "JetBrains Mono", monospace';
  ctx.fillText('∇f = (∂f/∂x, ∂f/∂y)', 716, 594);
}

function drawExamChartVisual(ctx) {
  drawRoundedRect(ctx, 64, 166, 1152, 466, 14);
  ctx.fillStyle = '#FFFFFF';
  ctx.fill();
  ctx.strokeStyle = '#E4DDD1';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#1C1B18';
  ctx.font = '700 22px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('近五年期末试卷模块分值分布（满分 100 分）', 100, 214);

  const bars = [
    { label: '微分中值定理证明 & 常微分方程', score: 30, color: '#D95D39' },
    { label: '定积分计算、几何应用 & 反常积分', score: 28, color: '#257953' },
    { label: '函数极限、泰勒展开 & 变限积分', score: 22, color: '#C67D19' },
    { label: '多元函数极值 & 拉格朗日乘数法', score: 20, color: '#3E5C76' },
  ];

  bars.forEach((b, idx) => {
    const y = 252 + idx * 86;
    ctx.fillStyle = '#1C1B18';
    ctx.font = '600 19px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(b.label, 100, y + 26);

    drawRoundedRect(ctx, 456, y + 4, 620, 34, 8);
    ctx.fillStyle = '#F2EEE7';
    ctx.fill();

    const fillW = Math.round((620 * b.score) / 35);
    drawRoundedRect(ctx, 456, y + 4, fillW, 34, 8);
    ctx.fillStyle = b.color;
    ctx.fill();

    ctx.fillStyle = '#1C1B18';
    ctx.font = '700 20px "JetBrains Mono", monospace';
    ctx.fillText(`${b.score} 分`, 1096, y + 28);
  });
}

/**
 * Renders one of the 6 lecture slides to a crisp 1280x720 PNG Data URL.
 */
export function renderDemoSlideDataUrl(slideIndexZeroBased, courseTitle) {
  const idx = ((slideIndexZeroBased % SLIDE_DECK_SPECS.length) + SLIDE_DECK_SPECS.length) % SLIDE_DECK_SPECS.length;
  const cacheKey = `${idx}::${courseTitle || ''}`;
  if (renderedCache.has(cacheKey)) {
    return renderedCache.get(cacheKey);
  }

  const spec = SLIDE_DECK_SPECS[idx];
  const canvas = document.createElement('canvas');
  canvas.width = 1280;
  canvas.height = 720;
  const ctx = canvas.getContext('2d');

  drawSlideChrome(ctx, spec, idx + 1, SLIDE_DECK_SPECS.length, courseTitle);

  switch (spec.drawKind) {
    case 'riemann':
      drawRiemannVisual(ctx);
      break;
    case 'newton':
      drawNewtonVisual(ctx);
      break;
    case 'liate':
      drawLiateVisual(ctx);
      break;
    case 'taylor':
      drawTaylorVisual(ctx);
      break;
    case 'gradient':
      drawGradientVisual(ctx);
      break;
    default:
      drawExamChartVisual(ctx);
      break;
  }

  const dataUrl = canvas.toDataURL('image/png');
  renderedCache.set(cacheKey, dataUrl);
  return dataUrl;
}

export function getDemoDeckSpecs() {
  return SLIDE_DECK_SPECS;
}

/**
 * Draws a realistic simulated desktop lecture player onto a canvas
 * for the Browser Fallback Region Picker experience.
 */
export function drawSimulatedLectureScreen(canvas) {
  if (!canvas) return;
  const W = 1280;
  const H = 720;
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext('2d');

  // Desktop Wallpaper (Warm Slate)
  ctx.fillStyle = '#24272D';
  ctx.fillRect(0, 0, W, H);

  // Simulated Online Meeting / Video Player Window
  drawRoundedRect(ctx, 110, 48, 1060, 604, 12);
  ctx.fillStyle = '#181A1E';
  ctx.fill();
  ctx.strokeStyle = '#3B4049';
  ctx.lineWidth = 2;
  ctx.stroke();

  // Window Title Bar
  ctx.fillStyle = '#8E939E';
  ctx.font = '600 14px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('在线课堂直播间 — 高等数学期末串讲 · 第三讲 (共享屏幕中)', 136, 78);

  // Inner PPT Slide Area (x: 140, y: 96, w: 840, h: 472)
  const slideCanvas = document.createElement('canvas');
  slideCanvas.width = 1280;
  slideCanvas.height = 720;
  const sctx = slideCanvas.getContext('2d');
  drawSlideChrome(sctx, SLIDE_DECK_SPECS[0], 1, 6, '高等数学期末串讲 · 第三讲');
  drawRiemannVisual(sctx);
  ctx.drawImage(slideCanvas, 140, 96, 840, 472);

  // Right Chat / Corner Speaker Webcam Box (demonstrates speaker motion corner!)
  drawRoundedRect(ctx, 996, 96, 154, 118, 8);
  ctx.fillStyle = '#2B2F37';
  ctx.fill();
  ctx.fillStyle = '#E5A23C';
  ctx.font = '700 12px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('讲师摄像头 (自动过滤)', 1010, 198);

  // Simple Instructor Silhouette
  ctx.fillStyle = '#6A707C';
  ctx.beginPath();
  ctx.arc(1073, 138, 18, 0, Math.PI * 2);
  ctx.fill();
  ctx.beginPath();
  ctx.arc(1073, 178, 30, Math.PI, 0);
  ctx.fill();

  // Chat list lines
  drawRoundedRect(ctx, 996, 228, 154, 340, 8);
  ctx.fillStyle = '#202329';
  ctx.fill();
  ctx.fillStyle = '#7C828E';
  ctx.font = '600 12px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
  ctx.fillText('课堂讨论区', 1012, 254);
  ['同学A: 这个公式太清楚了', '同学B: 黎曼和必考！', '同学C: 老师讲慢一点~'].forEach((msg, i) => {
    ctx.fillStyle = '#9EA4B0';
    ctx.font = '400 11px "Plus Jakarta Sans", "Microsoft YaHei", sans-serif';
    ctx.fillText(msg, 1012, 286 + i * 28);
  });

  // Bottom Taskbar
  ctx.fillStyle = '#141518';
  ctx.fillRect(0, H - 36, W, 36);
  ctx.fillStyle = '#9EA4B0';
  ctx.font = '600 12px "JetBrains Mono", monospace';
  ctx.fillText('提示：拖拽框选中间的白色 PPT 课件区域（例如 X:140, Y:96 · 840×472）', 24, H - 14);
}
