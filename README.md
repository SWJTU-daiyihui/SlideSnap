<div align="center">

# 📸 SlideSnap · 咔嚓讲义

**“老师上网课/开会不发课件？框选画面自动识别 PPT 翻页静默抓图，下课 1 秒生成『左图右笔记』Word / PDF 复习讲义”**

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011%20(x64)-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/SWJTU-daiyihui/SlideSnap/releases/latest)
[![Size](https://img.shields.io/badge/体积-~6MB%20轻量免安装-D95D39?style=flat-square)](https://github.com/SWJTU-daiyihui/SlideSnap/releases/latest)
[![Privacy](https://img.shields.io/badge/隐私-100%25%20纯本地零上传-2E7D32?style=flat-square)](#2-零体积白嫖-windows-原生离线-ocr)
[![License](https://img.shields.io/badge/开源协议-MIT%20免费无广告-1C1B18?style=flat-square)](./LICENSE)
[![Build & Release Windows EXE](https://github.com/SWJTU-daiyihui/SlideSnap/actions/workflows/release.yml/badge.svg)](https://github.com/SWJTU-daiyihui/SlideSnap/actions/workflows/release.yml)

[**📥 一键前往 Releases 下载 `.exe`**](https://github.com/SWJTU-daiyihui/SlideSnap/releases/latest) · [**✨ 四大核心黑科技**](#-四大核心亮点为什么它比手动截图好用-100-倍) · [**🛡️ 蓝框安心运行教学**](#️-首次双击弹出蓝色框windows-已保护你的电脑怎么办) · [**🚀 3 步极速上手**](#-3-步极速上手指南) · [**🛠️ 开发者本地构建**](#️-开发者构建与架构说明)

</div>

---

> 💡 **如果你是从小红书种草找过来的同学 / 打工人：**
> 不用懂任何编程代码！直接点击 **[👉 官方 Releases 下载页](https://github.com/SWJTU-daiyihui/SlideSnap/releases/latest)**（或往下翻看 **[📥 小白安心下载指南](#-小白安心下载指南来自小红书的同学请直接看这里)**），下载 **`SlideSnap_Windows_x64_Portable.exe`** 双击就能免费用。如果觉得帮到了你的期末周 / 考研 / 会议纪要，欢迎点击本页面右上角的 **⭐ Star（小星星）** 支持开源作者！

---

## 😩 为什么我们需要 SlideSnap？（痛点终结对比）

上网课、刷考研视频、听线上行业峰会、开腾讯会议/飞书会议时，最崩溃的瞬间莫过于：**主讲人不发 PPT 原件，翻页还贼快！**

| 场景维度 | ❌ 传统崩溃做法（手动截图 / 臃肿录屏软件） | ✅ 用 **SlideSnap · 咔嚓讲义** 之后 |
| :--- | :--- | :--- |
| **听课专注度** | 左手死盯 `Win+Shift+S` / `Alt+A`，生怕慢半秒老师就翻页，**图截到了，老师讲的重点一句没听进去** | **框选一次视频区就不用管了**，安心喝茶听讲，PPT 一翻页后台自动静默咔嚓抓图 |
| **画面干净度** | 经常手快截到**翻页半透明残影**、**满屏飘过的弹幕**，或者老师往回翻一页自己又重复截一堆废图 | **三阶防残影算法**自动避开翻页动画、忽略右下角老师摄像头晃动，**往回翻旧页自动感知哈希去重** |
| **找重点效率** | 桌面上堆满 `截图_01.png` 到 `截图_96.png`，期末复习想找某张公式图只能一张张点开看眼瞎 | **0 体积白嫖 Windows 原生离线 OCR**，每抓一页自动提取 PPT 大标题当目录，支持**关键词秒搜全文** |
| **课后整理耗时** | 下课还要花 **1~2 小时**把几十张图一张张拖进 Word 调大小、对齐表格，排版排到怀疑人生 | 下课点一下导出，**1 秒直出排版绝美的「左图右笔记」双栏 Word (`.docx`) / 高清可打印 PDF (`.html`) / Markdown** |
| **软件纯粹度** | 动辄 **300MB+** 安装包、强制手机号登录、免费版限导出 5 页、到处加水印弹窗卖 VIP 会员 | **约 6MB 单文件绿色免安装**，**100% 纯本地运行不连外网**，无账号、无水印、无内购，MIT 永久开源免费 |

---

## ✨ 四大核心亮点（为什么它比手动截图好用 100 倍？）

### 1. 🎯 三阶防残影翻页算法（稳、准、不重复）
很多简易定时截图工具“每隔 5 秒无脑截一张”，结果截出来全是重复图和翻页模糊残影。SlideSnap 内置纯 Rust 编写的三阶视觉过滤引擎：
- **第一阶 · 角落人影智能屏蔽**：将监控画面划分为 `8 × 8` 亮度网格。如果画面变化集中在 **≤ 20%** 的局部区块（例如右下角/右上角老师真人在摄像头里讲课挥手、喝水），而主体课件区没变，算法会**自动判定为人影干扰并静默忽略**。
- **第二阶 · 稳像防抖延迟（`settleMs`）**：检测到大幅翻页动作后，不会立刻抢拍正在滑动的过渡动画或飘过的弹幕，而是等待画面连续稳定（默认 `800ms`，可自由调节）达到最清晰的一帧再按下快门。
- **第三阶 · `64-bit dHash` 感知哈希全局去重**：每张候选幻灯片都会与本节课已抓拍的所有历史页面对比汉明距离（Hamming Distance）。就算老师中途往回翻 3 页串讲知识点，也**绝不会重复塞进你的讲义里**！

### 2. 🔍 零体积白嫖 Windows 原生离线 OCR
为什么别人带文字识别的软件动不动就要塞进三四百 MB 的推理模型，甚至偷偷把你的保密会议截图上传到云端服务器识别？
- SlideSnap 直接调用 Windows 10 / 11 系统底层自带的 **`Windows.Media.Ocr`** 原生离线引擎。
- **额外安装包体积 = `0 MB`**，**网络流量消耗 = `0 KB`**（哪怕拔掉网线开飞行模式也照样毫秒级识别！）。
- 自动把每页 PPT 最醒目的大标题提取为卡片标题，并支持在左侧胶片栏**实时搜索 PPT 正文文字与你的课堂笔记**，一键把识别出的公式定义或要点插入右侧随手记。

### 3. 📄 三种神仙「左图右笔记」讲义一键直出
不管你是**打印党**、**iPad 手写党**还是 **Notion / Obsidian 双链笔记党**，下课 1 秒直接交付成品：

```text
┌──────────────────────────────────────────────────────────────────────┐
│  📘 高等数学期末串讲 · 第三讲                    共 28 页 · SlideSnap │
├──────────────────────────────────┬───────────────────────────────────┤
│  [ #01 · 04:18 ]                 │  📌 泰勒公式与拉格朗日余项         │
│  ┌────────────────────────────┐  │  ───────────────────────────────  │
│  │                            │  │  🔥 必考重点：老师强调期末大题第   │
│  │     高清无残影 PPT 原图     │  │  二道必考麦克劳林展开到 x^4 项！   │
│  │       (16:9 清晰内嵌)       │  │                                   │
│  │                            │  │  [OCR 要点] f(x) = f(x0) + ...    │
│  └────────────────────────────┘  │  注意余项估计时的区间开闭条件。    │
├──────────────────────────────────┼───────────────────────────────────┤
│  [ #02 · 09:42 ] ...             │  ⭐ 重点考点 ...                   │
└──────────────────────────────────┴───────────────────────────────────┘
```

- **📝 原生可编辑 Word 讲义 (`.docx`)**：纯 Rust 直接构建标准 OOXML 双栏表格文档（无需电脑安装 Office 组件也能生成），左栏自动内嵌高清 PPT 截图与课堂时间戳，右栏整齐排好标题、OCR 摘要与你的随手记，打开 Word / WPS 就能继续二次排版！
- **🖨️ 高清打印 / 一键转 PDF 讲义 (`.html`)**：单文件内嵌无损高清图片与专为 A4 纸优化的 `@media print` 印刷级双栏样式、章节目录与 `⭐ 重点考点` 角标。浏览器双击打开按 `Ctrl + P` -> **另存为 PDF**，导进 iPad GoodNotes / Notability 手写刷题颜值拉满！
- **🗂️ Notion / Obsidian 笔记包 (`.md`)**：自动输出结构化 Markdown 文件并配套独立 `images/` 本地高清图片文件夹，拖进知识库即刻归档。
- **⭐ 考前重点冲刺浓缩导出 (`v0.2.2` 新增)**：上完几百页水课只想背核心考点？按键盘 **`S`** 键给关键 PPT 打星标，导出弹窗一键切到 **「⭐ 考前重点」**，1 秒生成只含干货星标页的浓缩冲刺讲义（自动保留原课件页码与课堂时间轴对照）！

### 4. 🎨 奶油纸感 & 沉浸暗房双主题 + Apple 级流体材质体验
- **双色高颜值工作台**：支持一键切换小红书爆款护眼 **「奶油纸感亮色模式 (Warm Ivory Paper)」** 与深夜关灯刷课专属 **「沉浸暗房模式 (Slate Filmroom)」**。
- **Apple HIG 级 Liquid Glass 多层高光材质、同心圆角与极客键盘流**：悬浮顶栏、控制坞、模态面板与导出分段控制器采用多层光学玻璃材质（顶部镜面高光斜切边 + 精细内描边 + 柔和投影）、严格对齐 `R_outer = R_inner + padding` 同心圆角、SF/苹方光学字距与 `tabular-nums` 等宽数字；全局支持 `↑↓/←→` 极速切页、`S` 键标星重点、`E` 键导出、`Z` 键放大原图、`1/2` 秒切全部与重点。
- **开箱即试，无需找视频**：刚下载好手头没开网课？直接点击顶部醒目的 **「✨ 30秒模拟网课体验」** 按钮，软件内置合成讲义演示引擎会自动模拟课件翻页、角落老师走动过滤与重复页拦截，让你 30 秒直观感受照片像拍立得一样自动滑入胶片栏的丝滑爽感！

---

## 📥 小白安心下载指南（来自小红书的同学请直接看这里！）

### 第一步：找到下载入口并选对 `.exe` 文件

1. 直接点击 👉 **[官方 Releases 最新版下载页 (`SWJTU-daiyihui/SlideSnap`)](https://github.com/SWJTU-daiyihui/SlideSnap/releases/latest)**（或看本网页右侧边栏 **`Releases`**；也可以点上方 **[`Actions` 自动构建页](https://github.com/SWJTU-daiyihui/SlideSnap/actions)** -> 点进最新绿色打钩 ✅ 记录 -> 底部 `Artifacts` 下载 `SlideSnap-Windows-EXE`）。
2. 在下载文件列表中，你会看到两个 `.exe`，按需挑一个下载即可：

| 文件名称 | 推荐指数 | 一句话教你怎么选 |
| :--- | :---: | :--- |
| **`SlideSnap_Windows_x64_Portable.exe`**<br>*(绿色单文件免安装版)* | 🌟🌟🌟🌟🌟<br>**强烈推荐** | **双击直接运行！** 只有约 5MB 的单个文件，不需要安装、不需要管理员权限、不在电脑留任何注册表垃圾。放桌面或 U 盘随开随用，不想要了直接删掉这个文件就彻底干干净净！ |
| **`SlideSnap_0.2.2_x64-setup.exe`**<br>*(标准桌面安装包版)* | 🌟🌟🌟🌟 | 传统的下一步安装向导版。适合希望自动生成**桌面快捷方式 + 开始菜单图标**，或者使用的是较早期老版 Win10（安装包会自动检测并帮你补齐微软官方 WebView2 组件）的同学。 |

---

### 🛡️ 首次双击弹出蓝色框「Windows 已保护你的电脑」怎么办？

**别慌！这不是病毒，也绝对安全，只需点两下就能正常打开（仅首次运行会出现）：**

#### ❓ 为什么会弹这个蓝色提示框？
微软 Windows Defender SmartScreen 有一个机制：任何刚发布不久的 `.exe` 程序，如果开发者**没有每年花几千块钱人民币去购买企业级商业 EV 代码签名证书**，Windows 就会统一弹窗提示“未知发布者”。
**SlideSnap 是一个 100% 免费、无盈利、无广告的个人开源工具**，我们把钱省下来坚持永久免费开源，因此没有购买昂贵的商业签名证书。

#### 👆 两步放行图文拆解（3 秒搞定）：

```text
┌──────────────────────────────────────────────────────────┐
│  Windows 已保护你的电脑                                    │
│                                                          │
│  Microsoft Defender SmartScreen 已阻止启动无法识别的应用。 │
│  运行此应用可能会导致你的电脑存在风险。                     │
│  ① 请先点击这四个带下划线的小字 👉  [ 更多信息 ]            │
│                                                          │
│  ──────────────────────────────────────────────────────  │
│  点击「更多信息」后，右下角就会出现放行按钮：               │
│                                                          │
│  ② 再点击这个按钮即可秒开软件 👉  [ 仍要运行 ]   [ 不运行 ] │
└──────────────────────────────────────────────────────────┘
```

1. 在蓝色弹窗左侧，点击带下划线的文字 **「更多信息」（More info）**。
2. 弹窗底部会立刻多出一个 **「仍要运行」（Run anyway）** 按钮，点击它即可进入 **SlideSnap · 咔嚓讲义**！（以后再双击就不会再弹啦）

> 🔒 **给所有用户的最高级别安全透明背书**：
> **“本软件由 GitHub Actions 官方服务器从公开源码 100% 透明自动编译，附 SHA256 校验码，绝无任何联网后门与广告”**
>
> - 本仓库每一行 Rust 与前端代码完全公开可审计，你可以随时打开编译脚本 [`.github/workflows/release.yml`](./.github/workflows/release.yml) 查看打包全过程。
> - 如果你是安全极客，可以下载同目录下的 `SHA256SUMS.txt`，在 Windows PowerShell 中运行以下命令比对官方哈希指纹，确保文件分毫不差：
>   ```powershell
>   Get-FileHash .\SlideSnap_Windows_x64_Portable.exe -Algorithm SHA256
>   ```

---

## 🚀 3 步极速上手指南

1. **① 框选网课画面**：打开你的网课网页（B 站 / 中国大学 MOOC / 学习通）或会议软件（腾讯会议 / 飞书 / Zoom），在 SlideSnap 点击 **「框选网课画面」**，像平时截图一样拉框圈住 PPT 播放区域（支持一键选 `16:9 标准网课区`），按下 `Enter` 确认。
2. **② 静默听课 & 随手记重点**：点击 **「开始自动抓课」**。你可以把软件缩在一旁专心听讲；每当老师翻到新 PPT，左侧胶片栏会自动“咔嚓”滑入新卡片并提取好标题。听到老师说“这道题期末必考”，按 **`S`** 键打星或点一下快捷标签 **`🔥 必考重点`** 敲两行笔记，自动实时保存；遇到关键板书也可随时点 **「立即咔嚓一页」** 手动补拍。
3. **③ 下课 1 秒直出讲义**：课程结束按 **`E`** 键（或点击右上角 **「导出讲义」**），可自由切换导出 **「全部抓图」** 或浓缩干货 **「⭐ 考前重点」**，任选 **Word 可编辑双栏讲义 (`.docx`)**、**高清打印/转 PDF 讲义 (`.html`)** 或 **Notion / Obsidian 笔记包 (`.md`)**，一份整整齐齐的复习宝典立刻躺进你的文档目录！

---

## 🧬 AI 听劝自动进化机制（你许愿，AI 写代码，软件自动进化！）

从 **`v0.2.x`** 起，SlideSnap 接入了完整的 **「听劝自进化闭环」** —— 让一个免费开源小工具拥有源源不断的生命力：

1. **💡 软件内一键许愿 / 提反馈**：点击软件顶部栏的 **`💡 许愿`** 按钮（或直接提交 [💡 许愿新功能表单](https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?template=feature_request.yml) / [🐛 问题反馈表单](https://github.com/SWJTU-daiyihui/SlideSnap/issues/new?template=bug_report.yml)），即可把你想要的新功能投递进 GitHub `ai-evolve` 进化池。
2. **🤖 AI 每日巡检开发 + Windows 云端真机预编译**：AI 进化流水线每日巡检高优许愿，自动编写 Rust / 前端代码并提交 Pull Request；GitHub Actions `windows-latest` 自动对每个 PR 跑通全部单元测试与 Windows `.exe` 预编译验证。
3. **📱 手机一键合并自动发版 + 老用户在线更新提醒**：维护者在手机上看到 PR 亮起绿色 ✅ 后轻点 `Merge`，CI 即自动检测版本号升级、自动打 Tag 并发布最新官方 `.exe` 到 Releases；已下载的老用户打开软件就会收到 **「✨ 发现新版本 · 一键下载升级」** 提示（也可随时点顶部 `v0.2.2 · 检查更新`）！

> 🌌 **同作者纯净 Windows 效率小神器第 2 弹推荐**：**[🧲 ShakeShelf · 摇摇匣](https://github.com/SWJTU-daiyihui/ShakeShelf)** —— 普通 Windows 也能用的摇一摇悬浮超级中转站（跨 10 个文件夹收素材、抹除照片 GPS 隐私、多图拼长图、切微信一键 `Ctrl+V` 全发出）！

---

## 🛠️ 开发者构建与架构说明

欢迎各位 Rust / Tauri 开发者参与贡献或基于源码自行编译！SlideSnap 追求极致克制的二进制体积与零冗余依赖：

### 技术栈架构
- **桌面内核**：[Tauri v2](https://v2.tauri.app/) + **Rust (Edition 2021)** —— 复用系统原生 Edge WebView2 渲染层，告别百兆 Electron 内存怪兽。
- **跨平台屏幕采集与视觉算法 (`src-tauri/src/`)**：
  - `capture.rs`：基于 `xcap` 实现多显示器枚举与高精度区域帧截取，内置纯 Rust `DemoSlideGenerator` 合成演示帧生成器。
  - `detector.rs`：9×8 灰度 `64-bit dHash` 感知差分哈希 + `8×8` 分块亮度变化检测（角落摄像头人影过滤 + 过渡帧稳像防抖 + 全局汉明距离去重）。
  - `ocr.rs`：Windows 平台通过 `windows-rs` (`0.58`) 原生绑定 WinRT `Windows::Media::Ocr::OcrEngine`，零外部模型文件实现本地硬件加速文字提取。
  - `exporter.rs`：基于 `zip` crate 纯手写标准 OOXML Word `.docx` 生成器（零第三方重型 Office SDK 依赖）+ 内嵌 Base64 印刷级 A4 `.html` + `.md` 导出器。
- **前端工作台 (`src/`, `index.html`, `picker.html`)**：Vite 多页面构建 + 纯净 Vanilla ES Modules + 手工打磨的 Vanilla CSS 设计系统（支持 Tauri 原生 IPC 与浏览器独立 Canvas 演示双模式自动切换）。

### 本地开发与编译命令

**环境前置要求**：Node.js `>= 20`（推荐 `22`）、Rust `stable` 工具链（Windows 需带 MSVC Build Tools 与 WebView2；Ubuntu 24.04 Linux 开发环境需安装 `libwebkit2gtk-4.1-dev` 等 Tauri v2 系统依赖）。

```bash
# 0. 克隆官方开源仓库
git clone https://github.com/SWJTU-daiyihui/SlideSnap.git
cd SlideSnap

# 1. 安装前端依赖
npm install

# 2. 构建前端多页面静态产物 (dist/index.html & dist/picker.html)
npm run build

# 3. 运行 Rust 核心算法与导出器单元测试
cargo test --manifest-path src-tauri/Cargo.toml

# 4. 启动 Tauri v2 本地热重载桌面开发模式
npx @tauri-apps/cli@2 dev

# 5. 编译正式版 Windows 单文件可执行程序与 NSIS 安装包
npx @tauri-apps/cli@2 build --bundles nsis
```

编译完成后：
- 绿色单文件版位于：`src-tauri/target/release/slidesnap.exe`
- NSIS 安装向导包位于：`src-tauri/target/release/bundle/nsis/`

---

## 📜 开源协议

本项目基于 [MIT License](./LICENSE) 开源发布。永久免费，欢迎自由使用、修改与分享。

<div align="center">

**如果 SlideSnap 帮你省下了哪怕一节课整理 PPT 的时间，请不吝点亮右上角的 ⭐ Star！**  
*你的每一颗小星星，都是开源作者继续爆肝迭代的最大动力 ❤️*

</div>
