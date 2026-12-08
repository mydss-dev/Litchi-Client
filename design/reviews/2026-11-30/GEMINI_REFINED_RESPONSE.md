1. Litchi 的“优雅、美观”定义与方案对比

Litchi 视觉美学内核：

主次与留白节奏：在信息密度极高的网络工具中，“优雅”意味着克制边框与卡片嵌套。画面不靠密布的描边方块分割，而是通过 1 处绝对视觉锚点（连接主控与点阵轨迹舞台） + 大面积留白呼吸感（卡片外边距 20px、段间距 24px+） 建立阅读韵律，让视线自然落在状态、节点与核心行动点上。

中文排版与字阶张力：摒弃全篇 12px 均匀小字，采用大字阶跨度——页面大标题（28–31px 字重 800，紧凑字距 -0.8px）、套餐与计时核心数字（28–38px 等宽对齐 tabular-nums）与辅助说明（12px）形成强烈对比，中文正文行高锁定 1.5 以上，兼顾 1.5× 系统大字体放大不折断。

色彩克制与高对比墨字：品牌主色荔枝珊瑚（Light #F25E48 / Dark #FF8A72）严格收敛于品牌徽标、激活态指示与主行动按钮，珊瑚填充上统一搭配深墨字（#17191E / #121417，对比度 > 5.4:1），彻底解决白字发虚问题；其余大面积底色回归暖纸白（#FFFEFD）与石墨阶梯深灰（#0E1014 → #171A21），主行动按钮在套餐/账户页引入沉稳炭黑（#232429）压住画面重心，避免满屏粉红漂浮。

材质与图标协同：融合 app_icon.webp 的四向交织圆弧结（Litchi 品牌图腾）作为连接舞台与侧边轨的视觉基因；移动端保留现有 58dp 高、29dp 圆角、实心珊瑚激活胶囊的 V3BottomDock 基准；图标统一 1.75px 线性 Lucide 风格，账户服务图标去彩色化（统一暖灰底座），靠字形与位置建立秩序。   
app_icon.webp
+ 1

三套设计方向对比：

对比维度	网页端现有 iOS 蓝	第一稿珊瑚设置面板	本轮精修方向（推荐）
品牌识别	

通用系统蓝（#007AFF），缺乏品牌记忆 
LITCHI_GEMINI_COMBINED_CONTEXT.md

	有珊瑚色，但缺乏品牌图腾与主次重心	融入四弧交织品牌标，暖纸白 + 荔枝珊瑚 + 炭黑压重
版面呼吸感	列表平铺，偏表单后台感	卡片套卡片、均匀圆角方块，像设置页	顶部点阵地图舞台 + 悬浮大圆角主面板，减少冗余内框
文字与对比度	常规系统字阶	字号偏小，珊瑚底白字对比度不足（3.25:1）	31px 大标题 + 38px 价格字阶，珊瑚底配 #17191E 深墨字（5.42:1）
工程可落地性	需推翻客户端现有 Token 与已确认模板	漏掉直连/桌面网络模式，dock 尺寸偏移	

100% 保留路由/内核语义、三路由模式、桌面双模式及现有 Dock 规格 
LITCHI_GEMINI_REQUESTED_REFERENCES.md

2. 相对第一稿的 5 处核心视觉与交互改动

连接页（Dashboard）重构为“品牌点阵轨迹舞台 + 主控视觉中心”：

改动：取消第一稿中堆叠的多个小方块，还原并升华 v3_dashboard_page.dart 的点阵世界地图与节点脉冲光标；手机端顶部呈现点阵地图与浮动公告条，下方抬升 28dp 圆角主卡片，内置独创四弧交织连接核心控件与全宽胶囊主按钮（支持“未连接 / 连接中 / 已连接 / 失败 / 无套餐”五态切换），完整保留 规则 / 全局 / 直连 三段式路由切换；桌面端左侧呈现大尺寸品牌连接球 + 实时计时 + 轨迹舞台，右侧毛玻璃面板同时提供 代理模式（系统代理 / TUN） 与 路由模式（规则 / 全局 / 直连）。   
LITCHI_GEMINI_REQUESTED_REFERENCES.md
+ 2

严格对齐既有 V3BottomDock 基准，消除底部遮挡：

改动：将手机端底部导航修正为源码实际的 58dp 高度、29dp 圆角、14dp 左右边距、选中态实心珊瑚胶囊 + 深墨色图标文字（与 v3_bottom_dock.dart 完全一致），滚动容器底部预留充足安全净空，确保套餐页最底部购买按钮完整露出不被遮挡。   
LITCHI_GEMINI_REQUESTED_REFERENCES.md

节点页（Nodes）去框化精排与真实交互可用性：

改动：将 div 替换为可键盘聚焦的语义化 <button>（min-height: 54dp，focus-visible 清晰外环），支持实时关键词搜索与地区标签过滤；“自动选择（延迟最低）”作为独立首行卡片置顶，其余节点采用更舒展的横排间距与右对齐等宽延迟数字，消除双重边框嵌套。

套餐页（Shop）忠实对齐已确认 V15 架构并修复隐患：

改动：对齐 plans.html 已确认版式——卡片标题与规格芯片居左，放大价格（36px）固定锁定在右侧同一垂直基准线；“推荐”角标默认关闭（因后台规则未确认），评审工具栏提供开关供预览且开启时固定在卡片右上角内侧、绝不与价格重叠；周期套餐切换月/季/年付实时同步价格，一次性套餐仅保留单一底部购买按钮，且移除所有工程提示文案。   
LITCHI_GEMINI_REQUESTED_REFERENCES.md
+ 1

我的页（Account）对齐已确认 V3 暖珊瑚版式与桌面全量导航：

改动：还原 account.html 的呼吸感布局——顶部 31px 大标题 + 轻量账户身份卡 + 低饱和暖珊瑚渐变订阅主卡（带同心圆弧暗纹与炭黑续费胶囊按钮）+ 6 项专属线性图标（钱包/订单/流量/工单/邀请/设置） 单色暖灰底座分组列表；桌面端左侧 68dp 图标轨完整呈现全部 8 个主导航与底部个人中心入口。   
LITCHI_GEMINI_REQUESTED_REFERENCES.md
+ 2

3. 完整单文件交互原型（无远程 CDN 依赖）

将以下代码保存为 litchi_elegant_prototype.html 并在浏览器中打开即可审阅。顶部评审工具栏支持切换：浅色/深色、手机四页（连接/节点/套餐/我的）、桌面 900×700 / 1280×800、连接五态（含无套餐）、内容宽度（360px / 390px）、字体缩放（1.0× / 1.5×） 以及 推荐角标预览开关。

HTML
<!DOCTYPE html>
<html lang="zh-CN" data-theme="light">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Litchi 客户端 UI/UX 精修原型</title>
<style>
  :root {
    /* V3Palette.light 精确映射 + 高对比深墨字 */
    --canvas: #F7F8FA;
    --paper: #FFFEFD;
    --surface: #FFFFFF;
    --surface-raised: #F2F4F7;
    --hero: #ECEFF4;
    --ink: #17191E;
    --ink-muted: #5B626E;
    --line: #E6E8EE;
    --hairline: rgba(23, 25, 30, 0.08);

    /* 品牌荔枝珊瑚 + 深墨前景色 (对比度 ~5.42:1, 满足 AA) */
    --lychee: #F25E48;
    --lychee-hover: #E34F39;
    --lychee-soft: #FFF0ED;
    --lychee-ink: #B53420;
    --on-lychee: #17191E;

    /* 沉稳炭黑主行动按钮 (对齐已确认 account.html / plans.html) */
    --cta: #232429;
    --cta-ink: #FFFFFF;

    /* 语义状态色 (绿色严格收敛于已连接/在线状态) */
    --success: #16A75F;
    --success-soft: #E8F8F0;
    --success-ink: #0A6E3B;
    --warning: #C27815;
    --warning-soft: #FEF5E7;
    --warning-ink: #8A5000;
    --danger: #D93025;
    --danger-soft: #FDECEA;
    --danger-ink: #A82219;
    --aqua: #58C7C4;
    --aqua-ink: #0B6F6C;

    /* 暖珊瑚订阅卡渐变 (对齐 V3 稳定版) */
    --peach-grad: linear-gradient(125deg, #FFF6F2 0%, #FFEDE8 56%, #FFE4DE 100%);
    --peach-border: #F5D7D0;

    --shadow-card: 0 2px 6px rgba(23, 25, 30, 0.03), 0 10px 26px -6px rgba(23, 25, 30, 0.05);
    --shadow-float: 0 12px 32px -4px rgba(23, 25, 30, 0.12), 0 2px 6px rgba(23, 25, 30, 0.04);
    --glass-bg: rgba(255, 255, 255, 0.82);

    /* V3Radius */
    --r-control: 12px;
    --r-field: 16px;
    --r-card: 22px;
    --r-panel: 28px;
    --r-dock: 29px;

    /* V3Motion */
    --t-fast: 180ms;
    --t-med: 320ms;
    --ease: cubic-bezier(0.2, 0.8, 0.2, 1);

    /* 评审控制变量 */
    --phone-w: 390px;
    --font-scale: 1;
  }

  html[data-theme="dark"] {
    --canvas: #0B0E11;
    --paper: #101318;
    --surface: #161B22;
    --surface-raised: #1E242E;
    --hero: #080A0D;
    --ink: #F2F4F7;
    --ink-muted: #9BA3B0;
    --line: #282F3B;
    --hairline: rgba(255, 255, 255, 0.09);

    --lychee: #FF8A72;
    --lychee-hover: #FF9C87;
    --lychee-soft: #36211E;
    --lychee-ink: #FFA08C;
    --on-lychee: #121417;

    --cta: #F3E5E2;
    --cta-ink: #1F1B1D;

    --success: #3FD68C;
    --success-soft: #133023;
    --success-ink: #3FD68C;
    --warning: #F1BD59;
    --warning-soft: #332712;
    --warning-ink: #F1BD59;
    --danger: #F2555A;
    --danger-soft: #361719;
    --danger-ink: #FF8A8E;
    --aqua: #79E0DC;
    --aqua-ink: #79E0DC;

    --peach-grad: linear-gradient(125deg, #3D2B30 0%, #32262B 58%, #2A2329 100%);
    --peach-border: #5E4246;

    --shadow-card: none;
    --shadow-float: 0 12px 32px rgba(0, 0, 0, 0.55);
    --glass-bg: rgba(22, 27, 34, 0.84);
  }

  * { box-sizing: border-box; margin: 0; padding: 0; -webkit-tap-highlight-color: transparent; }

  body {
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro Text", "Segoe UI Variable", "PingFang SC", "Microsoft YaHei UI", sans-serif;
    background: #1A1D24;
    color: var(--ink);
    font-variant-numeric: tabular-nums;
    -webkit-font-smoothing: antialiased;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }

  button, input { font: inherit; color: inherit; touch-action: manipulation; }
  button { cursor: pointer; background: none; border: none; }
  button:focus-visible, input:focus-visible {
    outline: 2.5px solid var(--lychee);
    outline-offset: 2px;
  }

  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after {
      animation-duration: 0.01ms !important;
      animation-iteration-count: 1 !important;
      transition-duration: 0.01ms !important;
    }
  }

  /* ================= 顶部评审控制台 (仅限原型预览) ================= */
  .review-bar {
    background: #12151B;
    color: #F0F2F5;
    padding: 10px 18px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    border-bottom: 1px solid #2A303C;
    position: sticky;
    top: 0;
    z-index: 100;
  }
  .review-brand { display: flex; align-items: center; gap: 10px; font-size: 13px; font-weight: 700; }
  .review-tag {
    font-size: 11px; padding: 2px 8px; border-radius: 6px;
    background: rgba(255, 138, 114, 0.16); color: #FF9B87; font-weight: 600;
  }
  .review-controls { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .ctrl-group {
    display: inline-flex; background: #1B2029; padding: 3px; border-radius: 9px; border: 1px solid #2D3442;
  }
  .ctrl-btn {
    color: #9BA3B0; font-size: 11.5px; font-weight: 600;
    padding: 5px 10px; border-radius: 6px; transition: all var(--t-fast) var(--ease);
  }
  .ctrl-btn.active { background: #F25E48; color: #17191E; font-weight: 700; }
  .ctrl-btn:hover:not(.active) { color: #FFFFFF; }

  /* 舞台区 */
  .stage {
    flex: 1; display: flex; align-items: center; justify-content: center;
    padding: 24px 16px 40px; overflow: auto;
  }

  /* ================= 移动端容器 ================= */
  .phone-shell {
    width: var(--phone-w);
    height: 812px;
    background: var(--paper);
    border-radius: 44px;
    border: 8px solid #282C35;
    box-shadow: 0 28px 70px rgba(0, 0, 0, 0.45);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    position: relative;
    transition: width var(--t-med) var(--ease);
    font-size: calc(14px * var(--font-scale));
  }
  .phone-status {
    height: 38px; padding: 10px 24px 0;
    display: flex; justify-content: space-between; align-items: center;
    font-size: 12px; font-weight: 750; color: var(--ink); flex-shrink: 0; z-index: 5;
  }
  .phone-scroll {
    flex: 1; overflow-y: auto; overscroll-behavior: contain;
    /* 底部留足 96px 净空，确保 58dp Dock 绝不遮挡最底部购买按钮 */
    padding: 8px 18px 98px;
    display: flex; flex-direction: column; gap: 16px;
  }
  .phone-scroll.is-dashboard { padding: 0 0 98px; gap: 0; }
  .phone-scroll::-webkit-scrollbar { width: 0; }

  /* ================= 现有 V3BottomDock 基准 (58dp高 / radius 29 / 左右14 / 实心珊瑚选中) ================= */
  .v3-dock-wrap {
    position: absolute; bottom: 8px; left: 14px; right: 14px; z-index: 20;
  }
  .v3-dock {
    height: 58px;
    padding: 5px;
    background: var(--surface);
    border-radius: var(--r-dock);
    border: 1px solid var(--line);
    box-shadow: var(--shadow-float);
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 2px;
  }
  .v3-dock-tab {
    height: 46px;
    border-radius: 24px;
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 3px;
    color: var(--ink-muted);
    font-size: 10px; font-weight: 600;
    transition: background var(--t-fast) var(--ease), color var(--t-fast) var(--ease);
  }
  .v3-dock-tab.active {
    background: var(--lychee);
    color: var(--on-lychee);
    font-weight: 750;
  }

  /* ================= 通用优雅排版与卡片 ================= */
  .page-head {
    display: flex; align-items: flex-start; justify-content: space-between; gap: 12px;
    padding-top: 6px;
  }
  .page-head h1 {
    font-size: calc(28px * var(--font-scale));
    font-weight: 800; letter-spacing: -0.03em; line-height: 1.15;
  }
  .page-head p {
    font-size: calc(12.5px * var(--font-scale));
    color: var(--ink-muted); margin-top: 5px; line-height: 1.45;
  }
  .round-icon-btn {
    width: 44px; height: 44px; border-radius: 50%;
    background: var(--surface); border: 1px solid var(--line);
    color: var(--ink); display: inline-flex; align-items: center; justify-content: center;
    flex-shrink: 0; transition: background var(--t-fast) var(--ease);
  }
  .round-icon-btn:hover { background: var(--surface-raised); }

  .card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-card);
    box-shadow: var(--shadow-card);
    padding: 18px;
  }

  /* 分段控制器 */
  .seg-track {
    display: flex; background: var(--surface-raised); padding: 4px;
    border-radius: var(--r-field); border: 1px solid var(--hairline);
  }
  .seg-btn {
    flex: 1; min-height: 40px; padding: 6px 8px; border-radius: var(--r-control);
    font-size: calc(12.5px * var(--font-scale)); font-weight: 650;
    color: var(--ink-muted);
    display: inline-flex; align-items: center; justify-content: center; gap: 5px;
    transition: all var(--t-fast) var(--ease);
  }
  .seg-btn.active {
    background: var(--surface); color: var(--ink); font-weight: 750;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.08);
  }

  /* ================= 连接页主视觉：点阵轨迹舞台 + 主卡片 ================= */
  .connect-stage {
    position: relative;
    height: 186px;
    background: var(--canvas);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: 8px 14px 26px;
  }
  .dot-map-svg {
    position: absolute; inset: 0; width: 100%; height: 100%;
    pointer-events: none; opacity: 0.85;
  }
  .notice-pill {
    position: relative; z-index: 2;
    min-height: 44px; padding: 0 14px;
    background: var(--glass-bg);
    backdrop-filter: blur(14px);
    border: 1px solid var(--line);
    border-radius: var(--r-field);
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    font-size: calc(12px * var(--font-scale)); color: var(--ink);
  }
  .connect-sheet {
    position: relative; z-index: 3;
    margin: -22px 14px 0;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-panel);
    box-shadow: var(--shadow-card);
    padding: 18px 16px;
    display: flex; flex-direction: column; gap: 14px;
  }

  /* 独创连接状态核心环 (融入品牌四弧交织图标) */
  .hero-status-band {
    display: flex; align-items: center; gap: 14px;
    padding: 12px 14px;
    border-radius: 18px;
    background: var(--surface-raised);
  }
  .hero-status-band.is-connected { background: var(--success-soft); }
  .hero-status-band.is-connecting { background: var(--lychee-soft); }
  .hero-status-band.is-failed { background: var(--danger-soft); }

  .emblem-ring {
    width: 48px; height: 48px; border-radius: 16px;
    background: var(--surface);
    border: 1px solid var(--line);
    display: flex; align-items: center; justify-content: center;
    flex-shrink: 0; position: relative;
  }
  .emblem-ring.spinning svg { animation: spinSlow 2.2s linear infinite; }
  @keyframes spinSlow { to { transform: rotate(360deg); } }

  /* 主控胶囊按钮 */
  .connect-capsule {
    width: 100%; min-height: 54px; padding: 10px 18px;
    border-radius: 27px;
    background: var(--lychee);
    color: var(--on-lychee);
    font-size: calc(16px * var(--font-scale));
    font-weight: 800;
    display: flex; align-items: center; justify-content: center; gap: 8px;
    box-shadow: 0 8px 20px -4px rgba(242, 94, 72, 0.35);
    transition: all var(--t-fast) var(--ease);
  }
  .connect-capsule:hover { background: var(--lychee-hover); }
  .connect-capsule.is-connected {
    background: var(--success);
    color: #0B1911;
    box-shadow: 0 8px 20px -4px rgba(22, 167, 95, 0.28);
  }
  .connect-capsule.is-connecting {
    background: var(--surface-raised);
    color: var(--ink);
    border: 1px solid var(--line);
    box-shadow: none;
  }

  /* 节点快选条 */
  .node-selector-btn {
    width: 100%; min-height: 58px; padding: 10px 14px;
    border-radius: var(--r-field);
    background: var(--surface);
    border: 1px solid var(--line);
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    text-align: left;
    transition: border-color var(--t-fast) var(--ease);
  }
  .node-selector-btn:hover { border-color: var(--lychee); }

  /* ================= 节点页 ================= */
  .search-bar {
    display: flex; gap: 8px; align-items: center;
  }
  .search-input-wrap {
    flex: 1; position: relative; display: flex; align-items: center;
  }
  .search-input {
    width: 100%; min-height: 46px; padding: 0 14px 0 38px;
    border-radius: var(--r-field);
    background: var(--surface);
    border: 1px solid var(--line);
    font-size: calc(13.5px * var(--font-scale));
    outline: none;
  }
  .search-input:focus { border-color: var(--lychee); }

  .node-item-btn {
    width: 100%; min-height: 62px; padding: 12px 16px;
    border-radius: var(--r-card);
    background: var(--surface);
    border: 1px solid var(--line);
    display: flex; align-items: center; justify-content: space-between; gap: 12px;
    text-align: left;
    transition: all var(--t-fast) var(--ease);
  }
  .node-item-btn.selected {
    background: var(--lychee-soft);
    border: 1.5px solid var(--lychee);
  }

  /* ================= 套餐页 (忠实对齐 V15 已确认布局) ================= */
  .plan-card {
    position: relative;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 24px;
    padding: 20px 18px 18px;
    box-shadow: var(--shadow-card);
    display: flex; flex-direction: column; gap: 14px;
  }
  .plan-card.is-featured {
    background: var(--peach-grad);
    border-color: var(--peach-border);
  }
  /* 推荐角标固定于卡片内部右上角，价格区预留顶部空间永不重叠 */
  .plan-rec-badge {
    position: absolute; top: 14px; right: 18px;
    padding: 4px 10px; border-radius: 99px;
    background: var(--surface); border: 1px solid var(--peach-border);
    color: var(--lychee-ink);
    font-size: 11px; font-weight: 800;
  }
  .plan-top-row {
    display: flex; align-items: flex-start; justify-content: space-between; gap: 12px;
  }
  .plan-title-col { flex: 1; min-width: 0; }
  .plan-title-col h3 {
    font-size: calc(19px * var(--font-scale)); font-weight: 800;
    letter-spacing: -0.02em; line-height: 1.25; overflow-wrap: anywhere;
  }
  .plan-title-col p {
    font-size: calc(12px * var(--font-scale)); color: var(--ink-muted);
    margin-top: 5px; line-height: 1.45;
  }
  .plan-price-col {
    flex-shrink: 0; text-align: right;
    padding-top: 26px; /* 为右上角推荐位保留固定垂直起点，确保多卡价格基线齐平 */
  }
  .plan-price-num {
    font-size: calc(34px * var(--font-scale));
    font-weight: 850; letter-spacing: -0.04em; line-height: 1;
  }
  .plan-price-num small { font-size: 15px; font-weight: 750; margin-right: 1px; }
  .plan-price-unit { font-size: 11.5px; color: var(--ink-muted); margin-top: 4px; font-weight: 600; }

  .spec-chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .spec-chip {
    display: inline-flex; align-items: center; gap: 5px;
    padding: 6px 10px; border-radius: 10px;
    background: var(--surface-raised); border: 1px solid var(--hairline);
    font-size: calc(11.5px * var(--font-scale)); font-weight: 650; color: var(--ink-muted);
  }
  .cycle-pills { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
  .cycle-pill {
    min-height: 44px; border-radius: 99px;
    background: var(--surface); border: 1px solid var(--line);
    font-size: calc(12px * var(--font-scale)); font-weight: 700; color: var(--ink-muted);
  }
  .cycle-pill.active {
    background: var(--cta); border-color: var(--cta); color: var(--cta-ink);
  }
  .plan-benefits {
    border-top: 1px solid var(--line); padding-top: 14px;
    display: flex; flex-direction: column; gap: 9px;
    font-size: calc(12.5px * var(--font-scale)); line-height: 1.5;
  }
  .plan-benefit-line { display: flex; align-items: flex-start; gap: 8px; }

  .cta-dark-btn {
    width: 100%; min-height: 48px; padding: 10px 16px;
    border-radius: var(--r-field);
    background: var(--cta); color: var(--cta-ink);
    font-size: calc(14px * var(--font-scale)); font-weight: 750;
    display: inline-flex; align-items: center; justify-content: center; gap: 8px;
    transition: opacity var(--t-fast) var(--ease);
  }
  .cta-dark-btn:hover { opacity: 0.92; }

  /* ================= 我的页 (对齐 account.html V3 稳定版) ================= */
  .identity-card {
    display: flex; align-items: center; gap: 12px;
    padding: 16px; border-radius: var(--r-card);
    background: var(--surface); border: 1px solid var(--line);
  }
  .avatar-tile {
    width: 48px; height: 48px; border-radius: 16px;
    background: var(--lychee-soft); color: var(--lychee-ink);
    font-size: 19px; font-weight: 800;
    display: grid; place-items: center; flex-shrink: 0; position: relative;
  }
  .avatar-tile::after {
    content: ""; width: 10px; height: 10px; border-radius: 50%;
    background: var(--success); border: 2px solid var(--surface);
    position: absolute; right: -2px; bottom: -2px;
  }
  .hero-plan-card {
    border-radius: 26px;
    background: var(--peach-grad);
    border: 1px solid var(--peach-border);
    padding: 20px;
    position: relative;
    overflow: hidden;
  }
  /* 轻量同心弧线装饰 */
  .hero-plan-card::before {
    content: ""; position: absolute; width: 200px; height: 200px;
    right: -70px; top: -90px; border-radius: 50%;
    border: 1px solid rgba(242, 94, 72, 0.16);
    pointer-events: none;
  }
  .service-group {
    background: var(--surface); border: 1px solid var(--line);
    border-radius: var(--r-card); overflow: hidden;
  }
  .service-item-btn {
    width: 100%; min-height: 58px; padding: 10px 16px;
    display: flex; align-items: center; gap: 12px; text-align: left;
    position: relative; transition: background var(--t-fast) var(--ease);
  }
  .service-item-btn:not(:last-child)::after {
    content: ""; position: absolute; left: 60px; right: 16px; bottom: 0;
    height: 1px; background: var(--line);
  }
  .service-item-btn:hover { background: var(--surface-raised); }
  .service-mono-icon {
    width: 34px; height: 34px; border-radius: 11px;
    background: var(--surface-raised); color: var(--ink-muted);
    display: grid; place-items: center; flex-shrink: 0;
  }

  /* ================= 桌面工作台 ================= */
  .desktop-shell {
    background: var(--canvas);
    border-radius: 18px;
    border: 1px solid #353C4B;
    box-shadow: 0 28px 70px rgba(0, 0, 0, 0.5);
    display: flex; flex-direction: column; overflow: hidden;
    transition: width var(--t-med) var(--ease), height var(--t-med) var(--ease);
  }
  .desktop-titlebar {
    height: 38px; background: var(--hero); border-bottom: 1px solid var(--line);
    padding: 0 16px; display: flex; align-items: center; justify-content: space-between;
    font-size: 12px; font-weight: 700; color: var(--ink-muted); flex-shrink: 0;
  }
  .desktop-body { flex: 1; display: flex; min-height: 0; }
  .desktop-rail {
    width: 68px; background: var(--surface); border-right: 1px solid var(--line);
    padding: 14px 0; display: flex; flex-direction: column; align-items: center; gap: 6px;
    flex-shrink: 0;
  }
  .rail-brand {
    width: 40px; height: 40px; border-radius: 13px;
    background: #232429; color: #FFFFFF;
    display: grid; place-items: center; margin-bottom: 10px;
  }
  .rail-nav-btn {
    width: 44px; height: 44px; border-radius: 14px;
    color: var(--ink-muted); display: grid; place-items: center;
    transition: all var(--t-fast) var(--ease);
  }
  .rail-nav-btn.active { background: var(--lychee); color: var(--on-lychee); }
  .rail-nav-btn:hover:not(.active) { background: var(--surface-raised); color: var(--ink); }

  .desktop-main {
    flex: 1; padding: 20px; display: grid; gap: 16px; min-height: 0; overflow-y: auto;
  }
  .desktop-main.is-900 { grid-template-columns: minmax(0, 1fr) 330px; }
  .desktop-main.is-1280 { grid-template-columns: minmax(0, 1.15fr) 340px 280px; }

  .desktop-stage-card {
    background: var(--surface); border: 1px solid var(--line); border-radius: var(--r-panel);
    position: relative; overflow: hidden; padding: 22px;
    display: flex; flex-direction: column; justify-content: space-between;
  }
  .orb-btn {
    width: 92px; height: 92px; border-radius: 50%;
    background: var(--lychee); color: var(--on-lychee);
    display: grid; place-items: center;
    box-shadow: 0 12px 28px -4px rgba(242, 94, 72, 0.42);
    transition: all var(--t-fast) var(--ease);
  }
  .orb-btn.is-connected {
    background: var(--success); color: #0B1911;
    box-shadow: 0 12px 28px -4px rgba(22, 167, 95, 0.36);
  }
  .orb-btn.is-connecting {
    background: var(--warning); color: #17191E;
  }
  .glass-panel {
    background: var(--glass-bg);
    backdrop-filter: blur(20px);
    border: 1px solid var(--line);
    border-radius: var(--r-panel);
    padding: 18px;
    display: flex; flex-direction: column; gap: 14px;
    overflow-y: auto;
  }
</style>
</head>
<body>

  <!-- 评审控制栏 -->
  <header class="review-bar">
    <div class="review-brand">
      <span>Litchi 视觉精修原型</span>
      <span class="review-tag">演示数据预览</span>
    </div>
    <div class="review-controls">
      <div class="ctrl-group" id="ctrl-viewport">
        <button class="ctrl-btn active" onclick="setViewport('mobile')">手机端</button>
        <button class="ctrl-btn" onclick="setViewport('win900')">桌面 900×700</button>
        <button class="ctrl-btn" onclick="setViewport('win1280')">桌面 1280×800</button>
      </div>
      <div class="ctrl-group" id="ctrl-width">
        <button class="ctrl-btn" onclick="setPhoneWidth('360px')">360dp</button>
        <button class="ctrl-btn active" onclick="setPhoneWidth('390px')">390dp</button>
      </div>
      <div class="ctrl-group" id="ctrl-font">
        <button class="ctrl-btn active" onclick="setFontScale(1)">1.0× 字号</button>
        <button class="ctrl-btn" onclick="setFontScale(1.5)">1.5× 大字</button>
      </div>
      <div class="ctrl-group" id="ctrl-conn">
        <button class="ctrl-btn active" onclick="setConn('disconnected')">未连接</button>
        <button class="ctrl-btn" onclick="setConn('connecting')">连接中</button>
        <button class="ctrl-btn" onclick="setConn('connected')">已连接</button>
        <button class="ctrl-btn" onclick="setConn('failed')">失败</button>
        <button class="ctrl-btn" onclick="setConn('noplan')">无套餐</button>
      </div>
      <div class="ctrl-group" id="ctrl-rec">
        <button class="ctrl-btn active" onclick="toggleRec(false)">推荐角标:关</button>
        <button class="ctrl-btn" onclick="toggleRec(true)">推荐角标:开</button>
      </div>
      <div class="ctrl-group" id="ctrl-theme">
        <button class="ctrl-btn active" onclick="setTheme('light')">浅色</button>
        <button class="ctrl-btn" onclick="setTheme('dark')">深色</button>
      </div>
    </div>
  </header>

  <main class="stage" id="stage"></main>

<script>
  const state = {
    viewport: 'mobile', // mobile | win900 | win1280
    tab: 'dashboard', // dashboard | nodes | shop | account
    conn: 'disconnected', // disconnected | connecting | connected | failed | noplan
    routeMode: 'rule', // rule | global | direct
    netMode: 'tun', // tun | proxy (桌面端可用)
    selectedNode: 'jp-1',
    nodeQuery: '',
    nodeRegion: '全部',
    planFilter: 'all', // all | recurring | once
    planCycle: { 'p1': 'month', 'p2': 'quarter' },
    showRecBadge: false, // 默认关闭（规则未确认）
    theme: 'light',
    phoneWidth: '390px',
    fontScale: 1
  };

  // 真实品牌四弧交织 SVG (还原 app_icon.webp 形态)
  function brandLogoSvg(size = 24) {
    return `
      <svg width="${size}" height="${size}" viewBox="0 0 64 64" fill="none" stroke="currentColor" stroke-width="5.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M27 30V15a5 5 0 0 1 10 0v5"/>
        <path d="M34 27h15a5 5 0 0 1 0 10h-5"/>
        <path d="M37 34v15a5 5 0 0 1-10 0v-5"/>
        <path d="M30 37H15a5 5 0 0 1 0-10h5"/>
      </svg>
    `;
  }

  // 轻量矢量点阵世界地图 SVG
  function dotMapSvg() {
    return `
      <svg class="dot-map-svg" viewBox="0 0 400 180" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
        <defs>
          <pattern id="litchi-dots" width="12" height="12" patternUnits="userSpaceOnUse">
            <circle cx="3" cy="3" r="1.35" fill="var(--ink-muted)" opacity="0.24"/>
          </pattern>
        </defs>
        <path d="M38,44 Q72,32 108,52 T148,88 Q120,118 85,108 T38,44 Z M182,36 Q235,24 292,42 T358,76 Q344,122 296,116 T214,98 Q176,74 182,36 Z M285,126 Q320,122 342,142 T312,164 Q276,156 285,126 Z" fill="url(#litchi-dots)"/>
        <path d="M108,74 Q195,28 298,66" fill="none" stroke="var(--lychee)" stroke-width="1.5" stroke-dasharray="4 4" opacity="0.65"/>
        <circle cx="298" cy="66" r="5" fill="var(--lychee)"/>
        <circle cx="298" cy="66" r="11" fill="var(--lychee)" opacity="0.22"/>
      </svg>
    `;
  }

  // Lucide 线性图标 (1.75px)
  const SVG = {
    radar: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M19.07 4.93A10 10 0 0 0 6.99 3.34"/><path d="M2.29 9.62A10 10 0 1 0 21.31 8.35"/><path d="M16.24 7.76A6 6 0 1 0 8.23 16.67"/><circle cx="12" cy="12" r="2"/><path d="m13.41 10.59 5.66-5.66"/></svg>`,
    globe: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>`,
    bag: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z"/><path d="M3 6h18"/><path d="M16 10a4 4 0 0 1-8 0"/></svg>`,
    user: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8" r="5"/><path d="M20 21a8 8 0 0 0-16 0"/></svg>`,
    power: `<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/></svg>`,
    check: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>`,
    chev: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"/></svg>`,
    search: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>`,
    zap: `<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>`,
    bell: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/></svg>`,
    wallet: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="6" width="18" height="14" rx="3"/><path d="M3 10h18"/><path d="M16 14h2"/></svg>`,
    receipt: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M4 2v20l2-1 2 1 2-1 2 1 2-1 2 1 2-1 2 1V2l-2 1-2-1-2 1-2-1-2 1-2-1-2 1Z"/><path d="M8 8h8"/><path d="M8 12h6"/></svg>`,
    chart: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M3 3v18h18"/><path d="m19 9-5 5-4-4-3 3"/></svg>`,
    chat: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>`,
    users: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>`,
    sliders: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><line x1="4" x2="4" y1="21" y2="14"/><line x1="4" x2="4" y1="10" y2="3"/><line x1="12" x2="12" y1="21" y2="12"/><line x1="12" x2="12" y1="8" y2="3"/><line x1="20" x2="20" y1="21" y2="16"/><line x1="20" x2="20" y1="12" y2="3"/><line x1="2" x2="6" y1="14" y2="14"/><line x1="10" x2="14" y1="8" y2="8"/><line x1="18" x2="22" y1="16" y2="16"/></svg>`,
    crown: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m2 8 5 4 5-7 5 7 5-4-2 11H4L2 8Z"/><path d="M4 22h16"/></svg>`,
    arrow: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>`,
    refresh: `<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"/><path d="M16 16h5v5"/></svg>`
  };

  const NODES = [
    { id: 'auto', flag: '⚡', name: '自动选择', region: '自动', sub: '按当前延迟自动择优', ms: 36 },
    { id: 'jp-1', flag: '🇯🇵', name: '日本 东京 · 01', region: '日本', sub: '标准倍率 1.0x', ms: 42 },
    { id: 'hk-1', flag: '🇭🇰', name: '香港 · 02', region: '香港', sub: '标准倍率 1.0x', ms: 28 },
    { id: 'sg-1', flag: '🇸🇬', name: '新加坡 · 03', region: '新加坡', sub: '标准倍率 1.0x', ms: 64 },
    { id: 'us-1', flag: '🇺🇸', name: '美国 圣何塞 · 04', region: '美国', sub: '低倍率 0.5x', ms: 158 }
  ];

  const PLANS = [
    {
      id: 'p1', kind: 'recurring', featured: true,
      name: '标准订阅方案 · 512G',
      desc: '适合日常多设备使用的月度流量套餐示例',
      quota: '512 GB / 月', devices: '5 台设备',
      cycles: [
        { key: 'month', label: '月付', price: '12.80', unit: '/ 月' },
        { key: 'quarter', label: '季付', price: '34.80', unit: '/ 季' },
        { key: 'year', label: '年付', price: '128.00', unit: '/ 年' }
      ],
      benefits: ['按月重置可用流量配额', '支持手机与桌面端同时登录', '权益以实际套餐为准']
    },
    {
      id: 'p2', kind: 'recurring', featured: false,
      name: '进阶订阅方案 · 1024G',
      desc: '大流量配额方案示例，满足高频传输需求',
      quota: '1024 GB / 月', devices: '8 台设备',
      cycles: [
        { key: 'month', label: '月付', price: '22.80', unit: '/ 月' },
        { key: 'quarter', label: '季付', price: '62.80', unit: '/ 季' },
        { key: 'year', label: '年付', price: '228.00', unit: '/ 年' }
      ],
      benefits: ['更高月度可用流量上限', '支持多终端设备并发连接', '权益以实际套餐为准']
    },
    {
      id: 'p3', kind: 'once', featured: false,
      name: '流量加油包 · 200G',
      desc: '一次性流量包示例，用尽为止不自动扣费',
      quota: '200 GB 一次性', devices: '5 台设备',
      price: '19.90', unit: '一次性',
      benefits: ['无固定月度重置限制', '适合作为备用流量补充', '权益以实际套餐为准']
    }
  ];

  function currentNode() {
    return NODES.find(n => n.id === state.selectedNode) || NODES[1];
  }

  function handleToggleConnect() {
    if (state.conn === 'noplan') {
      state.tab = 'shop';
      render();
      return;
    }
    if (state.conn === 'connected') {
      state.conn = 'disconnected';
      syncControls(); render();
      return;
    }
    if (state.conn === 'disconnected' || state.conn === 'failed') {
      state.conn = 'connecting';
      syncControls(); render();
      setTimeout(() => {
        if (state.conn === 'connecting') {
          state.conn = 'connected';
          syncControls(); render();
        }
      }, 650);
    }
  }

  /* ---------------- 手机端：连接页 ---------------- */
  function renderMobileDashboard() {
    if (state.conn === 'noplan') {
      return `
        <div style="padding:18px;">
          <div class="card" style="text-align:center;padding:34px 20px;display:flex;flex-direction:column;align-items:center;gap:12px;">
            <div style="width:52px;height:52px;border-radius:18px;background:var(--lychee-soft);color:var(--lychee-ink);display:grid;place-items:center;">
              ${brandLogoSvg(28)}
            </div>
            <h2 style="font-size:19px;font-weight:800;">当前没有可用套餐</h2>
            <p style="font-size:13px;color:var(--ink-muted);line-height:1.5;">选择适合的订阅方案后即可开始连接。</p>
            <button class="connect-capsule" style="margin-top:8px;" onclick="state.tab='shop';render()">
              ${SVG.bag}<span>选择套餐</span>
            </button>
          </div>
        </div>
      `;
    }

    const node = currentNode();
    let bandClass = 'hero-status-band';
    let statusTitle = '未连接';
    let statusSub = '当前代理通道尚未开启';
    let emblemColor = 'var(--ink-muted)';
    let spinning = '';
    let capClass = 'connect-capsule';
    let capLabel = `${SVG.power}<span>立即连接</span>`;
    let downRate = '未连接';
    let upRate = '未连接';
    let duration = '00:00:00';

    if (state.conn === 'connecting') {
      bandClass += ' is-connecting';
      statusTitle = '连接处理中…';
      statusSub = '正在与目标节点建立连接';
      emblemColor = 'var(--lychee)';
      spinning = 'spinning';
      capClass += ' is-connecting';
      capLabel = `<span>连接处理中…</span>`;
    } else if (state.conn === 'connected') {
      bandClass += ' is-connected';
      statusTitle = '已连接';
      statusSub = '当前网络代理已就绪';
      emblemColor = 'var(--success)';
      capClass += ' is-connected';
      capLabel = `${SVG.check}<span>已连接 · 点击断开</span>`;
      downRate = '14.2 MB/s';
      upRate = '1.8 MB/s';
      duration = '00:18:42';
    } else if (state.conn === 'failed') {
      bandClass += ' is-failed';
      statusTitle = '连接失败';
      statusSub = '节点响应超时，请尝试切换线路';
      emblemColor = 'var(--danger)';
      capLabel = `${SVG.power}<span>重新连接</span>`;
    }

    return `
      <!-- 顶部点阵世界地图轨迹舞台 -->
      <div class="connect-stage">
        ${dotMapSvg()}
        <button class="notice-pill" onclick="alert('演示：展开站点公告详情')">
          <span style="display:flex;align-items:center;gap:8px;min-width:0;">
            <span style="color:var(--lychee-ink);display:flex;">${SVG.bell}</span>
            <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-weight:600;">站点通知：节点线路例行维护说明</span>
          </span>
          ${SVG.chev}
        </button>
      </div>

      <!-- 主连接控制卡片 -->
      <div class="connect-sheet">
        <div class="${bandClass}">
          <div class="emblem-ring ${spinning}" style="color:${emblemColor};">
            ${brandLogoSvg(26)}
          </div>
          <div style="min-width:0;flex:1;">
            <div style="font-size:calc(16px * var(--font-scale));font-weight:800;">${statusTitle}</div>
            <div style="font-size:calc(12px * var(--font-scale));color:var(--ink-muted);margin-top:2px;">${statusSub}</div>
          </div>
          <span style="font-size:11px;font-weight:700;padding:4px 8px;border-radius:8px;background:var(--surface);color:var(--ink-muted);border:1px solid var(--line);">TUN</span>
        </div>

        <!-- 规则 / 全局 / 直连 三段式路由切换 -->
        <div class="seg-track" role="group" aria-label="路由模式">
          <button class="seg-btn ${state.routeMode==='rule'?'active':''}" aria-pressed="${state.routeMode==='rule'}" onclick="state.routeMode='rule';render()">规则</button>
          <button class="seg-btn ${state.routeMode==='global'?'active':''}" aria-pressed="${state.routeMode==='global'}" onclick="state.routeMode='global';render()">全局</button>
          <button class="seg-btn ${state.routeMode==='direct'?'active':''}" aria-pressed="${state.routeMode==='direct'}" onclick="state.routeMode='direct';render()">直连</button>
        </div>

        <!-- 实时速率双格 -->
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;">
          <div style="padding:11px 12px;border-radius:16px;background:var(--surface-raised);">
            <div style="font-size:11px;color:var(--ink-muted);font-weight:600;">下载速度</div>
            <div style="font-size:calc(14px * var(--font-scale));font-weight:800;margin-top:3px;color:${state.conn==='connected'?'var(--success-ink)':'var(--ink)'};">${downRate}</div>
          </div>
          <div style="padding:11px 12px;border-radius:16px;background:var(--surface-raised);">
            <div style="font-size:11px;color:var(--ink-muted);font-weight:600;">上传速度</div>
            <div style="font-size:calc(14px * var(--font-scale));font-weight:800;margin-top:3px;color:${state.conn==='connected'?'var(--aqua-ink)':'var(--ink)'};">${upRate}</div>
          </div>
        </div>

        <!-- 当前节点快选行 -->
        <button class="node-selector-btn" onclick="state.tab='nodes';render()">
          <div style="display:flex;align-items:center;gap:10px;min-width:0;">
            <span style="width:38px;height:38px;border-radius:50%;background:var(--surface-raised);display:grid;place-items:center;font-size:17px;flex-shrink:0;">${node.flag}</span>
            <div style="min-width:0;">
              <div style="font-size:calc(14.5px * var(--font-scale));font-weight:750;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${node.name}</div>
              <div style="font-size:11.5px;color:var(--ink-muted);margin-top:2px;">${node.sub}</div>
            </div>
          </div>
          <div style="display:flex;align-items:center;gap:6px;flex-shrink:0;">
            <span style="font-size:12px;font-weight:800;color:${node.ms<100?'var(--success-ink)':'var(--warning-ink)'};">${node.ms} ms</span>
            ${SVG.chev}
          </div>
        </button>

        <!-- 主控连接胶囊 -->
        <button class="${capClass}" onclick="handleToggleConnect()">${capLabel}</button>

        <!-- 连接时长与今日/剩余流量 -->
        <div style="display:flex;align-items:center;justify-content:space-between;padding-top:10px;border-top:1px solid var(--line);font-size:12px;">
          <div>
            <span style="color:var(--ink-muted);">连接时长 </span>
            <strong>${duration}</strong>
          </div>
          <div>
            <span style="color:var(--ink-muted);">剩余流量 </span>
            <strong>383.6 GB</strong>
          </div>
        </div>
      </div>
    `;
  }

  /* ---------------- 手机端：节点页 ---------------- */
  function renderMobileNodes() {
    const regions = ['全部', '自动', '香港', '日本', '新加坡', '美国'];
    const list = NODES.filter(n => {
      const matchReg = state.nodeRegion === '全部' || n.region === state.nodeRegion;
      const q = state.nodeQuery.trim().toLowerCase();
      const matchQ = !q || n.name.toLowerCase().includes(q) || n.region.toLowerCase().includes(q);
      return matchReg && matchQ;
    });

    return `
      <div class="page-head">
        <div>
          <h1>选择节点</h1>
          <p>点击切换当前代理线路</p>
        </div>
        <button class="round-icon-btn" aria-label="一键测速" title="一键测速" onclick="alert('演示：正在并发测试所有节点延迟')">
          ${SVG.zap}
        </button>
      </div>

      <div class="search-bar">
        <div class="search-input-wrap">
          <span style="position:absolute;left:13px;color:var(--ink-muted);display:flex;pointer-events:none;">${SVG.search}</span>
          <input class="search-input" type="search" value="${state.nodeQuery}" placeholder="搜索地区或节点名称…"
            oninput="state.nodeQuery=this.value;render()" />
        </div>
      </div>

      <div style="display:flex;gap:8px;overflow-x:auto;padding-bottom:2px;">
        ${regions.map(r => `
          <button onclick="state.nodeRegion='${r}';render()"
            style="min-height:40px;padding:0 14px;border-radius:99px;font-size:12px;font-weight:700;white-space:nowrap;flex-shrink:0;
            background:${state.nodeRegion===r?'var(--cta)':'var(--surface)'};
            color:${state.nodeRegion===r?'var(--cta-ink)':'var(--ink-muted)'};
            border:1px solid ${state.nodeRegion===r?'var(--cta)':'var(--line)'};">
            ${r}
          </button>
        `).join('')}
      </div>

      <div style="display:flex;flex-direction:column;gap:10px;">
        ${list.length === 0 ? `
          <div class="card" style="text-align:center;padding:32px 16px;color:var(--ink-muted);">
            <p>未找到匹配的节点</p>
            <button style="margin-top:12px;min-height:44px;padding:0 16px;border-radius:12px;background:var(--surface-raised);font-weight:700;"
              onclick="state.nodeQuery='';state.nodeRegion='全部';render()">清空筛选条件</button>
          </div>
        ` : list.map(n => `
          <button class="node-item-btn ${state.selectedNode===n.id?'selected':''}"
            aria-pressed="${state.selectedNode===n.id}"
            onclick="state.selectedNode='${n.id}';render()">
            <div style="display:flex;align-items:center;gap:12px;min-width:0;">
              <span style="width:40px;height:40px;border-radius:13px;background:var(--surface-raised);display:grid;place-items:center;font-size:18px;flex-shrink:0;">${n.flag}</span>
              <div style="min-width:0;">
                <div style="font-size:calc(14.5px * var(--font-scale));font-weight:750;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${n.name}</div>
                <div style="font-size:11.5px;color:var(--ink-muted);margin-top:2px;">${n.sub}</div>
              </div>
            </div>
            <div style="display:flex;align-items:center;gap:8px;flex-shrink:0;">
              <span style="font-size:12.5px;font-weight:800;color:${n.ms<100?'var(--success-ink)':'var(--warning-ink)'};">${n.ms} ms</span>
              ${state.selectedNode===n.id ? `<span style="color:var(--lychee-ink);display:flex;">${SVG.check}</span>` : ''}
            </div>
          </button>
        `).join('')}
      </div>
    `;
  }

  /* ---------------- 手机端：套餐页 (对齐 V15) ---------------- */
  function renderMobileShop() {
    const shown = PLANS.filter(p => state.planFilter === 'all' || p.kind === state.planFilter);
    return `
      <div class="page-head">
        <div>
          <h1>套餐订阅</h1>
          <p>选择适合你的连接与流量方案</p>
        </div>
      </div>

      <div class="seg-track" role="group" aria-label="套餐类型筛选">
        <button class="seg-btn ${state.planFilter==='all'?'active':''}" onclick="state.planFilter='all';render()">全部</button>
        <button class="seg-btn ${state.planFilter==='recurring'?'active':''}" onclick="state.planFilter='recurring';render()">周期性</button>
        <button class="seg-btn ${state.planFilter==='once'?'active':''}" onclick="state.planFilter='once';render()">一次性</button>
      </div>

      <div style="display:flex;flex-direction:column;gap:16px;">
        ${shown.map(p => {
          let price = p.price;
          let unit = p.unit;
          let cycleHtml = '';
          if (p.kind === 'recurring') {
            const activeKey = state.planCycle[p.id] || p.cycles[0].key;
            const cur = p.cycles.find(c => c.key === activeKey) || p.cycles[0];
            price = cur.price;
            unit = cur.unit;
            cycleHtml = `
              <div>
                <div style="font-size:11.5px;font-weight:700;color:var(--ink-muted);margin-bottom:8px;">购买周期</div>
                <div class="cycle-pills">
                  ${p.cycles.map(c => `
                    <button class="cycle-pill ${activeKey===c.key?'active':''}"
                      aria-pressed="${activeKey===c.key}"
                      onclick="state.planCycle['${p.id}']='${c.key}';render()">
                      ${c.label}
                    </button>
                  `).join('')}
                </div>
              </div>
            `;
          }
          const isHighlight = state.showRecBadge && p.featured;
          return `
            <article class="plan-card ${isHighlight?'is-featured':''}">
              ${isHighlight ? `<span class="plan-rec-badge">★ 推荐</span>` : ''}
              <div class="plan-top-row">
                <div class="plan-title-col">
                  <h3>${p.name}</h3>
                  <p>${p.desc}</p>
                </div>
                <div class="plan-price-col">
                  <div class="plan-price-num"><small>¥</small>${price}</div>
                  <div class="plan-price-unit">${unit}</div>
                </div>
              </div>

              <div class="spec-chips">
                <span class="spec-chip">流量 ${p.quota}</span>
                <span class="spec-chip">${p.devices}</span>
              </div>

              ${cycleHtml}

              <div class="plan-benefits">
                ${p.benefits.map(b => `
                  <div class="plan-benefit-line">
                    <span style="color:var(--lychee-ink);display:flex;margin-top:2px;">${SVG.check}</span>
                    <span>${b}</span>
                  </div>
                `).join('')}
              </div>

              <button class="cta-dark-btn" onclick="alert('演示：进入「${p.name}」确认下单')">
                <span>选择此套餐</span>${SVG.arrow}
              </button>
            </article>
          `;
        }).join('')}
      </div>
    `;
  }

  /* ---------------- 手机端：我的页 (对齐 account.html V3) ---------------- */
  function renderMobileAccount() {
    const services = [
      { name: '我的钱包', icon: SVG.wallet, tail: '¥ 16.80' },
      { name: '订单记录', icon: SVG.receipt, tail: '' },
      { name: '流量用量', icon: SVG.chart, tail: '' },
      { name: '工单支持', icon: SVG.chat, tail: '' },
      { name: '邀请好友', icon: SVG.users, tail: '' },
      { name: '应用设置', icon: SVG.sliders, tail: '' }
    ];

    return `
      <div class="page-head">
        <div>
          <h1>我的</h1>
          <p>账户与订阅管理</p>
        </div>
        <button class="round-icon-btn" aria-label="刷新账户信息" onclick="alert('演示：刷新账户数据')">
          ${SVG.refresh}
        </button>
      </div>

      <!-- 用户身份卡 -->
      <div class="identity-card">
        <div class="avatar-tile">L</div>
        <div style="min-width:0;flex:1;">
          <div style="font-size:11px;color:var(--ink-muted);font-weight:700;">已登录账户</div>
          <div style="font-size:calc(16px * var(--font-scale));font-weight:800;margin-top:2px;">1910•••639</div>
          <div style="font-size:12px;color:var(--ink-muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">account@example.com</div>
        </div>
        <button style="min-height:44px;padding:0 12px;border-radius:14px;border:1px solid var(--line);font-size:12px;font-weight:700;"
          onclick="alert('演示：进入账户管理二级页')">管理账户</button>
      </div>

      <!-- 当前订阅主卡 (低饱和暖珊瑚渐变) -->
      <section class="hero-plan-card">
        <div style="display:flex;align-items:center;justify-content:space-between;">
          <span style="display:inline-flex;align-items:center;gap:6px;font-size:12px;font-weight:750;color:var(--lychee-ink);">
            ${SVG.crown} 订阅计划
          </span>
          <span style="font-size:11px;font-weight:800;padding:4px 10px;border-radius:99px;background:var(--surface);color:var(--success-ink);">
            ● 有效中
          </span>
        </div>
        <div style="margin-top:18px;">
          <div style="font-size:calc(24px * var(--font-scale));font-weight:850;letter-spacing:-0.02em;">
            ${state.conn === 'noplan' ? '暂无有效套餐' : '标准订阅方案 · 512G'}
          </div>
          <div style="font-size:12px;color:var(--ink-muted);margin-top:4px;">
            ${state.conn === 'noplan' ? '选购套餐后即可开启代理服务' : '你的服务正在有效期内'}
          </div>
        </div>
        <div style="height:1px;background:var(--peach-border);margin:16px 0;"></div>
        <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
          <div style="display:flex;gap:18px;">
            <div>
              <div style="font-size:11px;color:var(--ink-muted);">到期日期</div>
              <strong style="font-size:13.5px;">${state.conn === 'noplan' ? '—' : '2027.10.31'}</strong>
            </div>
            <div style="border-left:1px solid var(--peach-border);padding-left:16px;">
              <div style="font-size:11px;color:var(--ink-muted);">剩余有效期</div>
              <strong style="font-size:13.5px;">${state.conn === 'noplan' ? '—' : '335 天'}</strong>
            </div>
          </div>
          <button style="min-height:44px;padding:0 16px;border-radius:22px;background:var(--cta);color:var(--cta-ink);font-size:12.5px;font-weight:750;display:inline-flex;align-items:center;gap:6px;flex-shrink:0;"
            onclick="state.tab='shop';render()">
            <span>${state.conn === 'noplan' ? '选购' : '续费'}</span>${SVG.arrow}
          </button>
        </div>
      </section>

      <!-- 账户服务列表 (6 项专属线性图标，去彩色化单色底座) -->
      <div>
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;padding:0 2px;">
          <h2 style="font-size:16px;font-weight:800;">账户服务</h2>
          <span style="font-size:11.5px;color:var(--ink-muted);">6 项功能</span>
        </div>
        <div class="service-group">
          ${services.map(s => `
            <button class="service-item-btn" onclick="alert('演示：进入「${s.name}」二级页（隐藏底部 Dock，显示顶部返回栏）')">
              <span class="service-mono-icon">${s.icon}</span>
              <span style="flex:1;font-size:calc(13.5px * var(--font-scale));font-weight:650;">${s.name}</span>
              ${s.tail ? `<span style="font-size:12px;color:var(--ink-muted);font-weight:600;">${s.tail}</span>` : ''}
              <span style="color:var(--ink-muted);display:flex;">${SVG.chev}</span>
            </button>
          `).join('')}
        </div>
      </div>
    `;
  }

  /* ---------------- 手机端总装 ---------------- */
  function renderMobile() {
    let content = '';
    if (state.tab === 'dashboard') content = renderMobileDashboard();
    else if (state.tab === 'nodes') content = renderMobileNodes();
    else if (state.tab === 'shop') content = renderMobileShop();
    else content = renderMobileAccount();

    return `
      <div class="phone-shell">
        <div class="phone-status">
          <span>9:41</span>
          <span>5G · 100%</span>
        </div>
        <div class="phone-scroll ${state.tab==='dashboard'?'is-dashboard':''}">
          ${content}
        </div>
        <div class="v3-dock-wrap">
          <nav class="v3-dock" aria-label="主导航">
            <button class="v3-dock-tab ${state.tab==='dashboard'?'active':''}" aria-current="${state.tab==='dashboard'?'page':'false'}" onclick="state.tab='dashboard';render()">
              ${SVG.radar}<span>连接</span>
            </button>
            <button class="v3-dock-tab ${state.tab==='nodes'?'active':''}" aria-current="${state.tab==='nodes'?'page':'false'}" onclick="state.tab='nodes';render()">
              ${SVG.globe}<span>节点</span>
            </button>
            <button class="v3-dock-tab ${state.tab==='shop'?'active':''}" aria-current="${state.tab==='shop'?'page':'false'}" onclick="state.tab='shop';render()">
              ${SVG.bag}<span>套餐</span>
            </button>
            <button class="v3-dock-tab ${state.tab==='account'?'active':''}" aria-current="${state.tab==='account'?'page':'false'}" onclick="state.tab='account';render()">
              ${SVG.user}<span>我的</span>
            </button>
          </nav>
        </div>
      </div>
    `;
  }

  /* ---------------- 桌面端工作台 (900x700 与 1280x800) ---------------- */
  function renderDesktop() {
    const is1280 = state.viewport === 'win1280';
    const w = is1280 ? 1280 : 900;
    const h = is1280 ? 800 : 700;
    const node = currentNode();

    const railItems = [
      { label: '连接', icon: SVG.radar, active: true },
      { label: '节点', icon: SVG.globe },
      { label: '套餐', icon: SVG.bag },
      { label: '订单', icon: SVG.receipt },
      { label: '流量', icon: SVG.chart },
      { label: '邀请', icon: SVG.users },
      { label: '工单', icon: SVG.chat },
      { label: '设置', icon: SVG.sliders }
    ];

    const orbClass = state.conn === 'connected' ? 'orb-btn is-connected' : state.conn === 'connecting' ? 'orb-btn is-connecting' : 'orb-btn';
    const orbLabel = state.conn === 'connected' ? '断开连接' : state.conn === 'connecting' ? '连接处理中' : state.conn === 'noplan' ? '选择套餐' : '点击开始连接';
    const timerText = state.conn === 'connected' ? '00:18:42' : '00:00:00';

    return `
      <div class="desktop-shell" style="width:${w}px;height:${h}px;">
        <div class="desktop-titlebar">
          <span>Litchi Desktop · ${w}×${h}</span>
          <span>${state.conn === 'connected' ? '● 已连接' : '○ 未连接'}</span>
        </div>
        <div class="desktop-body">
          <!-- 完整桌面侧边导航轨 -->
          <aside class="desktop-rail" aria-label="桌面导航">
            <div class="rail-brand">${brandLogoSvg(22)}</div>
            ${railItems.map(item => `
              <button class="rail-nav-btn ${item.active?'active':''}" title="${item.label}" aria-label="${item.label}"
                onclick="if(!${!!item.active}) alert('演示：切换至桌面端「${item.label}」视图')">
                ${item.icon}
              </button>
            `).join('')}
            <div style="flex:1;"></div>
            <button class="rail-nav-btn" title="我的账户" aria-label="我的账户" onclick="alert('演示：打开桌面端个人账户抽屉')">
              ${SVG.user}
            </button>
          </aside>

          <main class="desktop-main ${is1280 ? 'is-1280' : 'is-900'}">
            <!-- 主连接轨迹舞台 -->
            <section class="desktop-stage-card">
              ${dotMapSvg()}
              <div style="position:relative;z-index:2;display:flex;justify-content:space-between;align-items:center;">
                <span style="font-size:15px;font-weight:800;">连接状态</span>
                <span style="font-size:12px;font-weight:750;padding:5px 12px;border-radius:99px;
                  background:${state.conn==='connected'?'var(--success-soft)':'var(--surface-raised)'};
                  color:${state.conn==='connected'?'var(--success-ink)':'var(--ink-muted)'};">
                  ${state.conn==='connected'?'● 通道已就绪':'○ 待连接'}
                </span>
              </div>

              <div style="position:relative;z-index:2;display:flex;flex-direction:column;align-items:center;gap:12px;margin:auto 0;">
                <button class="${orbClass}" aria-label="${orbLabel}" onclick="handleToggleConnect()">
                  ${state.conn === 'connected' ? SVG.check : SVG.power}
                </button>
                <div style="font-size:32px;font-weight:800;letter-spacing:-0.02em;">${timerText}</div>
                <div style="font-size:12px;color:var(--ink-muted);font-weight:600;">${orbLabel}</div>
              </div>

              <div style="position:relative;z-index:2;display:grid;grid-template-columns:repeat(4,1fr);gap:10px;padding-top:14px;border-top:1px solid var(--line);text-align:center;">
                <div><div style="font-size:11px;color:var(--ink-muted);">本次流量</div><strong style="font-size:16px;">${state.conn==='connected'?'248 MB':'0 MB'}</strong></div>
                <div><div style="font-size:11px;color:var(--ink-muted);">活动连接</div><strong style="font-size:16px;">${state.conn==='connected'?'14':'0'}</strong></div>
                <div><div style="font-size:11px;color:var(--ink-muted);">下载速度</div><strong style="font-size:16px;color:var(--success-ink);">${state.conn==='connected'?'14.2 MB/s':'0 B/s'}</strong></div>
                <div><div style="font-size:11px;color:var(--ink-muted);">上传速度</div><strong style="font-size:16px;color:var(--aqua-ink);">${state.conn==='connected'?'1.8 MB/s':'0 B/s'}</strong></div>
              </div>
            </section>

            <!-- 右侧毛玻璃控制面板 (含桌面双模式) -->
            <aside class="glass-panel">
              <div>
                <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;">
                  <strong style="font-size:14px;">当前节点</strong>
                  <span style="font-size:12px;font-weight:800;color:var(--success-ink);">${node.ms} ms</span>
                </div>
                <button class="node-selector-btn" onclick="alert('演示：打开桌面端节点选择弹窗')">
                  <div style="display:flex;align-items:center;gap:10px;min-width:0;">
                    <span style="font-size:18px;">${node.flag}</span>
                    <div style="min-width:0;">
                      <div style="font-size:14px;font-weight:750;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${node.name}</div>
                      <div style="font-size:11px;color:var(--ink-muted);">${node.sub}</div>
                    </div>
                  </div>
                  ${SVG.chev}
                </button>
              </div>

              <div style="height:1px;background:var(--line);"></div>

              <!-- 桌面专属：代理模式 (系统代理 / TUN) -->
              <div>
                <div style="font-size:12px;font-weight:800;margin-bottom:8px;">代理模式</div>
                <div class="seg-track">
                  <button class="seg-btn ${state.netMode==='proxy'?'active':''}" onclick="state.netMode='proxy';render()">系统代理</button>
                  <button class="seg-btn ${state.netMode==='tun'?'active':''}" onclick="state.netMode='tun';render()">TUN 模式</button>
                </div>
              </div>

              <!-- 路由模式 (规则 / 全局 / 直连) -->
              <div>
                <div style="font-size:12px;font-weight:800;margin-bottom:8px;">路由模式</div>
                <div class="seg-track">
                  <button class="seg-btn ${state.routeMode==='rule'?'active':''}" onclick="state.routeMode='rule';render()">规则</button>
                  <button class="seg-btn ${state.routeMode==='global'?'active':''}" onclick="state.routeMode='global';render()">全局</button>
                  <button class="seg-btn ${state.routeMode==='direct'?'active':''}" onclick="state.routeMode='direct';render()">直连</button>
                </div>
              </div>

              <div style="height:1px;background:var(--line);"></div>

              <!-- 套餐摘要 -->
              <div>
                <div style="display:flex;justify-content:space-between;font-size:13px;font-weight:750;">
                  <span>我的套餐</span>
                  <span style="color:var(--success-ink);font-size:11.5px;">剩余 335 天</span>
                </div>
                <div style="font-size:15px;font-weight:800;margin-top:6px;">标准订阅方案 · 512G</div>
                <div style="height:7px;background:var(--surface-raised);border-radius:99px;overflow:hidden;margin:10px 0 6px;">
                  <div style="width:75%;height:100%;background:var(--success);border-radius:99px;"></div>
                </div>
                <div style="display:flex;justify-content:space-between;font-size:11.5px;color:var(--ink-muted);">
                  <span>已用 128.4 GB</span>
                  <span>剩余 383.6 GB</span>
                </div>
              </div>
            </aside>

            <!-- 1280x800 宽屏扩展栏：快速线路列表 -->
            ${is1280 ? `
              <section class="glass-panel">
                <div style="display:flex;justify-content:space-between;align-items:center;">
                  <strong style="font-size:14px;">快速切换线路</strong>
                  <span style="font-size:11px;color:var(--ink-muted);">点击即选</span>
                </div>
                <div style="display:flex;flex-direction:column;gap:8px;">
                  ${NODES.map(n => `
                    <button class="node-item-btn ${state.selectedNode===n.id?'selected':''}" style="min-height:52px;padding:10px 12px;"
                      onclick="state.selectedNode='${n.id}';render()">
                      <div style="display:flex;align-items:center;gap:8px;min-width:0;">
                        <span>${n.flag}</span>
                        <span style="font-size:13px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${n.name}</span>
                      </div>
                      <span style="font-size:11.5px;font-weight:800;color:${n.ms<100?'var(--success-ink)':'var(--warning-ink)'};">${n.ms} ms</span>
                    </button>
                  `).join('')}
                </div>
              </section>
            ` : ''}
          </main>
        </div>
      </div>
    `;
  }

  function syncControls() {
    const sync = (id, vals, cur) => {
      document.querySelectorAll(`#${id} .ctrl-btn`).forEach((b, i) => b.classList.toggle('active', vals[i] === cur));
    };
    sync('ctrl-viewport', ['mobile', 'win900', 'win1280'], state.viewport);
    sync('ctrl-width', ['360px', '390px'], state.phoneWidth);
    sync('ctrl-font', [1, 1.5], state.fontScale);
    sync('ctrl-conn', ['disconnected', 'connecting', 'connected', 'failed', 'noplan'], state.conn);
    sync('ctrl-rec', [false, true], state.showRecBadge);
    sync('ctrl-theme', ['light', 'dark'], state.theme);
  }

  function setViewport(v) { state.viewport = v; syncControls(); render(); }
  function setPhoneWidth(w) { state.phoneWidth = w; document.documentElement.style.setProperty('--phone-w', w); syncControls(); }
  function setFontScale(s) { state.fontScale = s; document.documentElement.style.setProperty('--font-scale', s); syncControls(); }
  function setConn(c) { state.conn = c; syncControls(); render(); }
  function toggleRec(flag) { state.showRecBadge = flag; syncControls(); render(); }
  function setTheme(t) { state.theme = t; document.documentElement.setAttribute('data-theme', t); syncControls(); }

  function render() {
    document.getElementById('stage').innerHTML = state.viewport === 'mobile' ? renderMobile() : renderDesktop();
  }

  render();
</script>
</body>
</html>
