概念提案与方案选定

概念 A：温润荔枝 · 纸感仪表台（Lychee Tactile Editorial）
以微暖亚麻白与深焙炭黑为画布基底，搭配克制的赤霞荔枝红（仅用于核心连接状态与主行动点）与青瓷绿语义点缀，弱化传统工具软件的冰冷极客感。通过卡片嵌套、清晰的字阶对比与柔和微边框建立视觉呼吸感，将高频连接控制、节点测速、周期计费与账户治理划分为逻辑严密的模块。兼顾消费级应用的温润亲和力与专业网络工具的精确信息密度。   
NEW_DESIGN_FUNCTIONAL_BRIEF.md

概念 B：深空磁吸 · 航电座舱（Avionics Magnetic Grid）
采用冷峻深灰蓝单色调与高对比等宽数据排版，所有状态指示灯、速率曲线、路由策略以模块化磁吸矩阵平铺于首屏，消除层级切换。强调键盘快捷键驱动与毫秒级状态反馈，把网络客户端打造成精密监控终端。适合重度极客用户，但日常消费场景下略显压迫。   
NEW_DESIGN_FUNCTIONAL_BRIEF.md

选定方案：概念 A（温润荔枝 · 纸感仪表台）

为何整洁：建立严格的 8pt 间距体系与三层表面色彩阶梯（画布底色 → 卡片层 → 内嵌控件层），用结构分组与对齐替代繁杂装饰线；长节点名采用右侧固定延迟槽位设计，确保信息再多也不挤占操作区。

为何漂亮：打破代理客户端非黑即蓝的陈旧惯例，采用低饱和暖调中性色配合高质感荔枝红主色，浅色模式如温润纸张般通透，深色模式如哑光黑曜石般护眼，语义色精准克制。

为何实用：高频操作（一键连接、路由切换、桌面代理模式、节点切换）首屏一步直达；低频服务（工单、返利、礼品卡、内核诊断、认证状态）在账户服务矩阵中井然有序收纳，不隐藏任何业务入口。

NEW_DESIGN_FUNCTIONAL_BRIEF.md
完整单文件 HTML/CSS/JS 交互原型

以下为自包含单文件原型，可直接保存为 litchi-ui-prototype.html 在浏览器中打开评审。支持浅/深色切换、连接状态模拟（已连接/未连接/连接中/失败/已到期）、手机端（360px / 390px 四大标签页独立设计）与桌面端（900×700 / 1280×800 侧边导航+主副双栏工作区）完整交互、节点搜索与延迟测速、套餐周期联动计价、订单模拟以及全量服务抽屉详情。   
NEW_DESIGN_FUNCTIONAL_BRIEF.md

HTML
<!DOCTYPE html>
<html lang="zh-CN" data-theme="light">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Litchi 客户端 · 全新设计交互原型</title>
<style>
  :root {
    --font-sans: -apple-system, BlinkMacSystemFont, "SF Pro Text", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif;
    --font-mono: ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, monospace;

    /* 概念 A：温润荔枝 · 浅色模式 */
    --bg-canvas: #F6F5F2;
    --bg-surface: #FFFFFF;
    --bg-subtle: #EFECE6;
    --bg-hover: #E6E2DA;
    --border-hairline: rgba(28, 25, 23, 0.08);
    --border-strong: rgba(28, 25, 23, 0.16);

    --text-primary: #1C1917;
    --text-secondary: #57534E;
    --text-tertiary: #78716C;
    --text-inverse: #FFFFFF;

    /* 品牌与语义色 (高对比度保证 >= 4.5:1) */
    --brand-primary: #C82838;
    --brand-hover: #A81E2C;
    --brand-soft: rgba(200, 40, 56, 0.10);
    --brand-border: rgba(200, 40, 56, 0.25);

    --status-ok: #15803D;
    --status-ok-bg: rgba(21, 128, 61, 0.10);
    --status-warn: #B45309;
    --status-warn-bg: rgba(180, 83, 9, 0.10);
    --status-err: #B91C1C;
    --status-err-bg: rgba(185, 28, 28, 0.10);

    --shadow-card: 0 2px 8px rgba(28, 25, 23, 0.04), 0 1px 2px rgba(28, 25, 23, 0.03);
    --shadow-float: 0 12px 32px rgba(28, 25, 23, 0.12);
    --radius-sm: 8px;
    --radius-md: 12px;
    --radius-lg: 18px;
    --radius-pill: 999px;
  }

  [data-theme="dark"] {
    --bg-canvas: #121110;
    --bg-surface: #1C1A18;
    --bg-subtle: #262320;
    --bg-hover: #302C28;
    --border-hairline: rgba(245, 243, 239, 0.08);
    --border-strong: rgba(245, 243, 239, 0.16);

    --text-primary: #F5F3EF;
    --text-secondary: #A8A29E;
    --text-tertiary: #78716C;
    --text-inverse: #FFFFFF;

    --brand-primary: #E54858;
    --brand-hover: #F05D6C;
    --brand-soft: rgba(229, 72, 88, 0.16);
    --brand-border: rgba(229, 72, 88, 0.35);

    --status-ok: #4ADE80;
    --status-ok-bg: rgba(74, 222, 128, 0.14);
    --status-warn: #FBBF24;
    --status-warn-bg: rgba(251, 191, 36, 0.14);
    --status-err: #F87171;
    --status-err-bg: rgba(248, 113, 113, 0.14);

    --shadow-card: 0 2px 10px rgba(0, 0, 0, 0.25);
    --shadow-float: 0 16px 40px rgba(0, 0, 0, 0.5);
  }

  * {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    -webkit-tap-highlight-color: transparent;
  }

  body {
    font-family: var(--font-sans);
    background: #23211E;
    color: var(--text-primary);
    line-height: 1.5;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    overflow-x: hidden;
  }

  button, input, select {
    font-family: inherit;
    color: inherit;
    border: none;
    background: none;
    outline: none;
  }

  button:focus-visible, input:focus-visible, [tabindex]:focus-visible {
    outline: 2px solid var(--brand-primary);
    outline-offset: 2px;
  }

  /* 顶部评审控制台 (明确标识为原型工具栏) */
  .review-toolbar {
    background: #171614;
    color: #E7E5E4;
    border-bottom: 1px solid rgba(255,255,255,0.1);
    padding: 10px 20px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 12px;
    position: sticky;
    top: 0;
    z-index: 100;
  }

  .review-badge {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-weight: 600;
    color: #FAFAF9;
  }

  .review-badge span {
    background: #C82838;
    color: #fff;
    padding: 2px 7px;
    border-radius: 4px;
    font-size: 11px;
    letter-spacing: 0.02em;
  }

  .review-controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
  }

  .control-group {
    display: flex;
    align-items: center;
    gap: 4px;
    background: #262421;
    padding: 3px;
    border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.08);
  }

  .control-group label {
    padding: 0 8px;
    color: #A8A29E;
    font-size: 11px;
  }

  .rev-btn {
    padding: 5px 10px;
    border-radius: 6px;
    font-size: 12px;
    cursor: pointer;
    color: #D6D3D1;
    transition: all 0.15s ease;
    min-height: 28px;
  }

  .rev-btn:hover {
    background: rgba(255,255,255,0.08);
  }

  .rev-btn.active {
    background: #F5F3EF;
    color: #1C1917;
    font-weight: 600;
  }

  /* 舞台容器 */
  .stage-area {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 28px 16px 48px;
    overflow: auto;
  }

  /* 设备外框 */
  .device-frame {
    background: var(--bg-canvas);
    color: var(--text-primary);
    border-radius: 28px;
    box-shadow: 0 24px 64px rgba(0,0,0,0.45), 0 0 0 1px rgba(255,255,255,0.12);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    position: relative;
    transition: width 0.25s ease, height 0.25s ease;
  }

  .device-frame.mobile-360 { width: 360px; height: 760px; }
  .device-frame.mobile-390 { width: 390px; height: 812px; }
  .device-frame.desktop-900 { width: 900px; height: 700px; border-radius: 16px; }
  .device-frame.desktop-1280 { width: 1280px; height: 800px; border-radius: 16px; }

  /* 通用原子与基础组件 */
  .card {
    background: var(--bg-surface);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-md);
    padding: 14px 16px;
    box-shadow: var(--shadow-card);
  }

  .card-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-secondary);
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 10px;
  }

  .pill-tag {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    border-radius: var(--radius-pill);
    font-size: 11px;
    font-weight: 500;
    background: var(--bg-subtle);
    color: var(--text-secondary);
  }

  .pill-tag.ok { background: var(--status-ok-bg); color: var(--status-ok); }
  .pill-tag.warn { background: var(--status-warn-bg); color: var(--status-warn); }
  .pill-tag.err { background: var(--status-err-bg); color: var(--status-err); }
  .pill-tag.brand { background: var(--brand-soft); color: var(--brand-primary); }

  .btn-primary {
    background: var(--brand-primary);
    color: var(--text-inverse);
    font-weight: 600;
    font-size: 14px;
    min-height: 44px;
    padding: 0 18px;
    border-radius: var(--radius-sm);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    transition: background 0.15s ease, transform 0.1s ease;
  }

  .btn-primary:hover { background: var(--brand-hover); }
  .btn-primary:active { transform: scale(0.99); }

  .btn-secondary {
    background: var(--bg-subtle);
    color: var(--text-primary);
    font-weight: 500;
    font-size: 13px;
    min-height: 44px;
    padding: 0 14px;
    border-radius: var(--radius-sm);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 1px solid var(--border-hairline);
    transition: background 0.15s ease;
  }

  .btn-secondary:hover { background: var(--bg-hover); }

  .btn-icon {
    min-width: 44px;
    min-height: 44px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    color: var(--text-secondary);
    transition: background 0.15s ease, color 0.15s ease;
  }

  .btn-icon:hover { background: var(--bg-subtle); color: var(--text-primary); }

  .seg-control {
    display: grid;
    background: var(--bg-subtle);
    padding: 3px;
    border-radius: 10px;
    border: 1px solid var(--border-hairline);
  }

  .seg-control.cols-3 { grid-template-columns: repeat(3, 1fr); }
  .seg-control.cols-2 { grid-template-columns: repeat(2, 1fr); }

  .seg-btn {
    min-height: 38px;
    font-size: 13px;
    font-weight: 500;
    color: var(--text-secondary);
    border-radius: 7px;
    cursor: pointer;
    transition: all 0.15s ease;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
  }

  .seg-btn.active {
    background: var(--bg-surface);
    color: var(--text-primary);
    font-weight: 600;
    box-shadow: 0 1px 3px rgba(0,0,0,0.08);
  }

  /* 滚动区 */
  .scroll-body {
    flex: 1;
    overflow-y: auto;
    padding: 12px 16px 24px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .scroll-body::-webkit-scrollbar { width: 5px; }
  .scroll-body::-webkit-scrollbar-thumb { background: var(--border-strong); border-radius: 4px; }

  /* 顶部栏 */
  .mobile-topbar {
    padding: 12px 16px 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-canvas);
  }

  .brand-mark {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 700;
    font-size: 17px;
    letter-spacing: -0.01em;
  }

  .brand-dot {
    width: 22px;
    height: 22px;
    border-radius: 7px;
    background: var(--brand-primary);
    display: flex;
    align-items: center;
    justify-content: center;
    color: #fff;
  }

  /* 底部导航 (手机端) */
  .mobile-tabbar {
    background: var(--bg-surface);
    border-top: 1px solid var(--border-hairline);
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    padding: 4px 8px 8px;
  }

  .tab-item {
    min-height: 48px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-tertiary);
    cursor: pointer;
    border-radius: 8px;
  }

  .tab-item.active {
    color: var(--brand-primary);
    font-weight: 600;
  }

  /* 连接主控卡片 */
  .connect-hero {
    background: var(--bg-surface);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-lg);
    padding: 18px 16px;
    box-shadow: var(--shadow-card);
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .hero-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .status-indicator {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .pulse-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--text-tertiary);
  }
  .pulse-dot.connected { background: var(--status-ok); box-shadow: 0 0 0 4px var(--status-ok-bg); }
  .pulse-dot.connecting { background: var(--status-warn); box-shadow: 0 0 0 4px var(--status-warn-bg); }
  .pulse-dot.failed, .pulse-dot.expired { background: var(--status-err); box-shadow: 0 0 0 4px var(--status-err-bg); }

  .hero-status-text {
    font-size: 18px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }

  .hero-sub-meta {
    font-size: 12px;
    color: var(--text-secondary);
    font-family: var(--font-mono);
  }

  .power-toggle-btn {
    min-height: 48px;
    padding: 0 20px;
    border-radius: var(--radius-pill);
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    transition: all 0.2s ease;
  }

  .power-toggle-btn.state-disconnected {
    background: var(--brand-primary);
    color: #fff;
  }
  .power-toggle-btn.state-connected {
    background: var(--status-ok-bg);
    color: var(--status-ok);
    border: 1px solid rgba(21, 128, 61, 0.25);
  }
  .power-toggle-btn.state-connecting {
    background: var(--status-warn-bg);
    color: var(--status-warn);
  }
  .power-toggle-btn.state-failed, .power-toggle-btn.state-expired {
    background: var(--status-err-bg);
    color: var(--status-err);
  }

  /* 当前节点条 (防长文本溢出设计) */
  .active-node-selector {
    background: var(--bg-subtle);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-md);
    padding: 10px 12px;
    min-height: 52px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    cursor: pointer;
    text-align: left;
    width: 100%;
  }

  .active-node-selector:hover { background: var(--bg-hover); }

  .node-info-trunc {
    flex: 1;
    min-width: 0;
  }

  .node-name-line {
    font-size: 14px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .node-meta-line {
    font-size: 12px;
    color: var(--text-secondary);
    margin-top: 2px;
  }

  .node-right-fixed {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  /* 实时速率与流量网格 */
  .metrics-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 10px;
  }

  .metric-box {
    background: var(--bg-subtle);
    border-radius: var(--radius-sm);
    padding: 10px 12px;
  }

  .metric-label {
    font-size: 11px;
    color: var(--text-secondary);
    margin-bottom: 4px;
  }

  .metric-val {
    font-family: var(--font-mono);
    font-size: 15px;
    font-weight: 600;
  }

  /* 进度条 */
  .progress-track {
    height: 6px;
    background: var(--bg-subtle);
    border-radius: 99px;
    overflow: hidden;
    margin: 8px 0 6px;
  }

  .progress-fill {
    height: 100%;
    background: var(--brand-primary);
    border-radius: 99px;
    transition: width 0.3s ease;
  }

  /* 节点列表项 */
  .node-row {
    background: var(--bg-surface);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-md);
    padding: 10px 12px;
    min-height: 56px;
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
    transition: border-color 0.15s ease, background 0.15s ease;
  }

  .node-row:hover { border-color: var(--border-strong); }
  .node-row.selected {
    border-color: var(--brand-primary);
    background: var(--brand-soft);
  }

  .star-btn {
    min-width: 36px;
    min-height: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-tertiary);
    cursor: pointer;
    border-radius: 6px;
    flex-shrink: 0;
  }
  .star-btn.fav { color: #D97706; }

  .latency-badge {
    font-family: var(--font-mono);
    font-size: 12px;
    font-weight: 600;
    padding: 3px 8px;
    border-radius: 6px;
    flex-shrink: 0;
    min-width: 62px;
    text-align: right;
  }
  .lat-fast { color: var(--status-ok); background: var(--status-ok-bg); }
  .lat-mid { color: var(--status-warn); background: var(--status-warn-bg); }
  .lat-err { color: var(--status-err); background: var(--status-err-bg); }
  .lat-idle { color: var(--text-secondary); background: var(--bg-subtle); }

  /* 搜索框与横向筛选条 */
  .search-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    padding: 0 12px;
    min-height: 44px;
  }

  .search-bar input {
    flex: 1;
    font-size: 13px;
    min-width: 0;
  }

  .chip-scroll {
    display: flex;
    gap: 6px;
    overflow-x: auto;
    padding-bottom: 2px;
  }
  .chip-scroll::-webkit-scrollbar { display: none; }

  .filter-chip {
    min-height: 34px;
    padding: 0 12px;
    border-radius: var(--radius-pill);
    font-size: 12px;
    font-weight: 500;
    background: var(--bg-surface);
    border: 1px solid var(--border-hairline);
    color: var(--text-secondary);
    white-space: nowrap;
    cursor: pointer;
  }

  .filter-chip.active {
    background: var(--text-primary);
    color: var(--bg-surface);
    border-color: var(--text-primary);
  }

  /* 套餐卡片 */
  .plan-card {
    background: var(--bg-surface);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-md);
    padding: 16px;
    box-shadow: var(--shadow-card);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .plan-price-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }

  .plan-price {
    font-family: var(--font-mono);
    font-size: 24px;
    font-weight: 700;
    color: var(--text-primary);
  }

  .plan-price small {
    font-size: 12px;
    font-weight: 400;
    color: var(--text-secondary);
  }

  .plan-specs {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
    background: var(--bg-subtle);
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    font-size: 12px;
  }

  /* 服务入口网格 */
  .service-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
  }

  .service-item {
    background: var(--bg-surface);
    border: 1px solid var(--border-hairline);
    border-radius: var(--radius-md);
    padding: 12px;
    min-height: 56px;
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
    text-align: left;
    transition: background 0.15s ease;
  }

  .service-item:hover { background: var(--bg-subtle); }

  .service-icon {
    width: 32px;
    height: 32px;
    border-radius: 8px;
    background: var(--bg-subtle);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-primary);
    flex-shrink: 0;
  }

  .service-label {
    font-size: 13px;
    font-weight: 600;
  }

  .service-sub {
    font-size: 11px;
    color: var(--text-secondary);
  }

  /* 桌面工作区布局 */
  .desktop-shell {
    display: flex;
    height: 100%;
    width: 100%;
  }

  .desktop-sidebar {
    width: 224px;
    background: var(--bg-surface);
    border-right: 1px solid var(--border-hairline);
    display: flex;
    flex-direction: column;
    padding: 18px 12px;
    flex-shrink: 0;
  }

  .desk-nav-group {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 20px;
  }

  .desk-nav-item {
    min-height: 44px;
    padding: 0 12px;
    border-radius: 10px;
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 14px;
    font-weight: 500;
    color: var(--text-secondary);
    cursor: pointer;
    text-align: left;
  }

  .desk-nav-item:hover { background: var(--bg-subtle); color: var(--text-primary); }
  .desk-nav-item.active {
    background: var(--brand-soft);
    color: var(--brand-primary);
    font-weight: 600;
  }

  .desktop-main {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
  }

  .desktop-header {
    height: 60px;
    padding: 0 24px;
    border-bottom: 1px solid var(--border-hairline);
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-canvas);
    flex-shrink: 0;
  }

  .desktop-workspace {
    flex: 1;
    overflow-y: auto;
    padding: 20px 24px;
    display: grid;
    grid-template-columns: 1.15fr 0.85fr;
    gap: 20px;
    align-items: start;
  }

  .desktop-workspace.single-col {
    grid-template-columns: 1fr;
  }

  /* 抽屉详情层 (用于模拟服务详情、公告、订单确认、认证等) */
  .modal-backdrop {
    position: absolute;
    inset: 0;
    background: rgba(18, 17, 16, 0.55);
    display: flex;
    align-items: flex-end;
    justify-content: center;
    z-index: 50;
    padding: 12px;
  }

  .device-frame.desktop-900 .modal-backdrop,
  .device-frame.desktop-1280 .modal-backdrop {
    align-items: center;
  }

  .modal-sheet {
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: 20px;
    width: 100%;
    max-width: 480px;
    max-height: 86%;
    display: flex;
    flex-direction: column;
    box-shadow: var(--shadow-float);
    overflow: hidden;
  }

  .modal-head {
    padding: 14px 18px;
    border-bottom: 1px solid var(--border-hairline);
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-weight: 700;
    font-size: 15px;
  }

  .modal-body {
    padding: 16px 18px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
    font-size: 13px;
  }

  /* 声明横幅 */
  .notice-banner {
    background: var(--bg-surface);
    border: 1px solid var(--border-hairline);
    border-left: 3px solid var(--brand-primary);
    border-radius: var(--radius-sm);
    padding: 10px 12px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    cursor: pointer;
    font-size: 12px;
  }

  .alert-box {
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    font-size: 12px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .alert-box.err { background: var(--status-err-bg); color: var(--status-err); border: 1px solid rgba(185,28,28,0.2); }
  .alert-box.warn { background: var(--status-warn-bg); color: var(--status-warn); border: 1px solid rgba(180,83,9,0.2); }

  .divider { height: 1px; background: var(--border-hairline); margin: 4px 0; }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 44px;
    padding: 6px 0;
    gap: 12px;
  }

  .switch-pill {
    width: 44px;
    height: 26px;
    border-radius: 99px;
    background: var(--bg-hover);
    padding: 3px;
    cursor: pointer;
    transition: background 0.2s;
    flex-shrink: 0;
  }
  .switch-pill.on { background: var(--brand-primary); }
  .switch-knob {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.2s;
  }
  .switch-pill.on .switch-knob { transform: translateX(18px); }

  @media (prefers-reduced-motion: reduce) {
    * { transition: none !important; animation: none !important; }
  }
</style>
</head>
<body>

  <!-- 顶部设计评审控制器 -->
  <header class="review-toolbar" aria-label="设计评审控制栏">
    <div class="review-badge">
      <span>原型演示</span>
      Litchi 客户端重构 · 概念 A（温润荔枝 · 纸感仪表台）
    </div>

    <div class="review-controls">
      <div class="control-group">
        <label>视口尺寸</label>
        <button class="rev-btn" data-size="mobile-360">手机 360</button>
        <button class="rev-btn active" data-size="mobile-390">手机 390</button>
        <button class="rev-btn" data-size="desktop-900">桌面 900×700</button>
        <button class="rev-btn" data-size="desktop-1280">桌面 1280×800</button>
      </div>

      <div class="control-group">
        <label>外观主题</label>
        <button class="rev-btn active" data-theme-btn="light">浅色</button>
        <button class="rev-btn" data-theme-btn="dark">深色</button>
      </div>

      <div class="control-group">
        <label>连接状态模拟</label>
        <button class="rev-btn active" data-conn="connected">已连接</button>
        <button class="rev-btn" data-conn="disconnected">未连接</button>
        <button class="rev-btn" data-conn="connecting">连接中</button>
        <button class="rev-btn" data-conn="failed">连接失败</button>
        <button class="rev-btn" data-conn="expired">无套餐/到期</button>
      </div>
    </div>
  </header>

  <!-- 居中展示舞台 -->
  <main class="stage-area">
    <div id="app-frame" class="device-frame mobile-390">
      <!-- 动态渲染区域 -->
    </div>
  </main>

<script>
(function() {
  // 固定演示数据集 (遵循实际业务语义，不虚构营销折扣或推荐角标)
  const STATE = {
    viewport: 'mobile-390', // mobile-360 | mobile-390 | desktop-900 | desktop-1280
    theme: 'light',
    activeTab: 'connect', // connect | nodes | plans | account
    connStatus: 'connected', // connected | disconnected | connecting | failed | expired
    routeMode: 'rule', // rule | global | direct
    deskNetMode: 'tun', // sysproxy | tun (仅桌面可选，手机固定 TUN)
    selectedNodeId: 'hk-01',
    nodeSearch: '',
    nodeRegion: '全部',
    nodeListState: 'normal', // normal | loading | empty | error | cached
    selectedCycle: 'quarter', // month | quarter | year
    planFilter: 'all', // all | recurring | onetime
    modal: null, // { title, type, payload }
    switches: {
      autostart: true,
      silent: false,
      autoupdate: true,
      killswitch: true,
      dnsCustom: true
    }
  };

  const NODES = [
    { id: 'hk-01', name: '香港 · 葵涌 BGP 专线 01（低负载）', region: '香港', group: '专线', latency: 28, status: 'ok', fav: true, tags: ['IPLC', '流媒体'] },
    { id: 'hk-02', name: '香港 · 荃湾金融传输节点 02 备用冗余线路', region: '香港', group: '专线', latency: 34, status: 'ok', fav: true, tags: ['IPLC'] },
    { id: 'jp-01', name: '日本 · 东京品川区软银直连节点 01', region: '日本', group: '标准', latency: 62, status: 'ok', fav: false, tags: ['直连'] },
    { id: 'sg-01', name: '新加坡 · 滨海湾数据中心低延迟节点 01', region: '新加坡', group: '专线', latency: 54, status: 'ok', fav: true, tags: ['专线'] },
    { id: 'us-01', name: '美国 · 圣何塞 CN2 GIA 精品回程节点 01', region: '美国', group: '标准', latency: 148, status: 'mid', fav: false, tags: ['GIA'] },
    { id: 'tw-01', name: '台湾 · 台北彰化动态家宽出口节点 01', region: '台湾', group: '标准', latency: null, status: 'idle', fav: false, tags: ['原生'] },
    { id: 'de-01', name: '德国 · 法兰克福欧洲骨干中继节点 01', region: '欧洲', group: '标准', latency: -1, status: 'timeout', fav: false, tags: ['中继'] }
  ];

  const PLANS = [
    {
      id: 'plan-lite',
      name: '轻量基础版',
      type: 'recurring',
      desc: '适合日常网页浏览、即时通讯与移动端轻度使用。',
      traffic: '120 GB / 月',
      devices: '3 台设备同时在线',
      features: ['接入标准线路组', '支持规则/全局/直连分流', '工单系统技术支持'],
      prices: { month: 18, quarter: 50, year: 188 }
    },
    {
      id: 'plan-pro',
      name: '全场景标准版',
      type: 'recurring',
      desc: '覆盖全区域专线与标准节点，满足多设备协同与高清媒体需求。',
      traffic: '350 GB / 月',
      devices: '6 台设备同时在线',
      features: ['接入全部专线与标准节点', '支持桌面 TUN 与系统代理', '每月自动重置流量配额'],
      prices: { month: 36, quarter: 98, year: 360 }
    },
    {
      id: 'plan-once',
      name: '不限时流量包 · 200GB',
      type: 'onetime',
      desc: '一次性购入永久有效流量，用完即止，无周期续费压力。',
      traffic: '200 GB 总额（不限时）',
      devices: '5 台设备同时在线',
      features: ['接入全部专线与标准节点', '无到期时间限制', '流量耗尽后可随时复购'],
      onetimePrice: 68
    }
  ];

  const ORDERS = [
    { id: 'ORD-20261128-9041', plan: '全场景标准版 · 季付', amount: '¥98.00', status: '已完成', statusKey: 'ok', time: '2026-11-28 14:20', method: '余额支付' },
    { id: 'ORD-20261130-1102', plan: '不限时流量包 · 200GB', amount: '¥68.00', status: '待支付', statusKey: 'warn', time: '2026-11-30 02:15', method: '支付宝' },
    { id: 'ORD-20261012-4418', plan: '轻量基础版 · 月付', amount: '¥18.00', status: '已取消', statusKey: 'idle', time: '2026-10-12 09:04', method: '微信支付' }
  ];

  // 简约内联 SVG 图标集
  const ICONS = {
    lychee: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><circle cx="12" cy="13" r="7"/><path d="M12 6c0-2.5 2-4 4-4"/><path d="M12 6c-1.5-1.5-3.5-1.5-4.5-1"/></svg>',
    power: '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/></svg>',
    connect: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/></svg>',
    nodes: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/><path d="M11.5 3a17 17 0 0 0 0 18M12.5 3a17 17 0 0 1 0 18"/></svg>',
    plans: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="5" width="18" height="14" rx="3"/><path d="M3 10h18"/></svg>',
    account: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/></svg>',
    bell: '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/></svg>',
    refresh: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M21 12a9 9 0 1 1-2.64-6.36L21 8"/><path d="M21 3v5h-5"/></svg>',
    bolt: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>',
    chevron: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polyline points="9 18 15 12 9 6"/></svg>',
    search: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>',
    close: '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>',
    star: '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>',
    starOutline: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>'
  };

  function isDesktop() {
    return STATE.viewport.startsWith('desktop');
  }

  function getSelectedNode() {
    return NODES.find(n => n.id === STATE.selectedNodeId) || NODES[0];
  }

  function formatLatency(n) {
    if (n.status === 'testing') return `<span class="latency-badge lat-idle">测速中…</span>`;
    if (n.latency === null || n.status === 'idle') return `<span class="latency-badge lat-idle">未测</span>`;
    if (n.latency < 0 || n.status === 'timeout') return `<span class="latency-badge lat-err">超时</span>`;
    const cls = n.latency <= 80 ? 'lat-fast' : 'lat-mid';
    return `<span class="latency-badge ${cls}">${n.latency} ms</span>`;
  }

  // ==========================================
  // 模块 1：连接与状态视图
  // ==========================================
  function renderConnectModule() {
    const node = getSelectedNode();
    const st = STATE.connStatus;
    const statusMap = {
      connected: { label: '已连接', sub: '已接入当前所选线路 · 01:42:18', btnText: '断开连接', dot: 'connected' },
      disconnected: { label: '未连接', sub: '准备就绪 · 点击右侧按钮建立连接', btnText: '一键连接', dot: 'disconnected' },
      connecting: { label: '连接中…', sub: '正在握手并配置虚拟网卡路由', btnText: '取消连接', dot: 'connecting' },
      failed: { label: '连接失败', sub: '节点握手超时，请重试或切换节点', btnText: '重新连接', dot: 'failed' },
      expired: { label: '套餐已到期', sub: '当前无可用有效订阅，请前往续费', btnText: '查看套餐', dot: 'expired' }
    };
    const info = statusMap[st];

    const upSpeed = st === 'connected' ? '1.84 MB/s' : '0.00 KB/s';
    const downSpeed = st === 'connected' ? '14.62 MB/s' : '0.00 KB/s';

    return `
      <!-- 站点公告横幅 -->
      <div class="notice-banner" role="button" tabindex="0" data-action="open-modal" data-modal="notice">
        <div style="display:flex;align-items:center;gap:8px;min-width:0;">
          <span class="pill-tag brand">公告</span>
          <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-weight:500;">香港与新加坡 BGP 专线已完成晚高峰容量扩容</span>
        </div>
        <span style="color:var(--text-tertiary);flex-shrink:0;">详情</span>
      </div>

      ${st === 'failed' ? `
        <div class="alert-box err">
          <span>端口握手无响应 (ERR_TIMEOUT)，建议切换节点或刷新订阅。</span>
          <button class="btn-secondary" style="min-height:32px;padding:0 10px;font-size:12px;" data-action="retry-connect">重试</button>
        </div>
      ` : ''}

      ${st === 'expired' ? `
        <div class="alert-box warn">
          <span>您的订阅已于 2026-11-29 到期，连接服务已暂停。</span>
          <button class="btn-primary" style="min-height:32px;padding:0 10px;font-size:12px;" data-action="goto-tab" data-tab="plans">去续费</button>
        </div>
      ` : ''}

      <!-- 主连接控制卡片 -->
      <section class="connect-hero" aria-label="连接控制台">
        <div class="hero-header">
          <div>
            <div class="status-indicator">
              <span class="pulse-dot ${info.dot}"></span>
              <span class="hero-status-text">${info.label}</span>
            </div>
            <div class="hero-sub-meta" style="margin-top:4px;">${info.sub}</div>
          </div>
          <button class="power-toggle-btn state-${st}" data-action="toggle-power">
            ${ICONS.power}
            <span>${info.btnText}</span>
          </button>
        </div>

        <!-- 当前节点快速入口 -->
        <button class="active-node-selector" data-action="goto-tab" data-tab="nodes" aria-label="切换节点">
          <div class="node-info-trunc">
            <div class="node-name-line">${node.name}</div>
            <div class="node-meta-line">${node.region} · ${node.group}组 · ${isDesktop() ? (STATE.deskNetMode === 'tun' ? 'TUN 虚拟网卡' : '系统代理模式') : 'TUN 模式运行'}</div>
          </div>
          <div class="node-right-fixed">
            ${formatLatency(node)}
            <span style="color:var(--text-tertiary);display:flex;">${ICONS.chevron}</span>
          </div>
        </button>

        <!-- 快捷动作栏：自动选优 & 刷新 -->
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;">
          <button class="btn-secondary" style="min-height:40px;" data-action="auto-select">
            ${ICONS.bolt} 自动选优
          </button>
          <button class="btn-secondary" style="min-height:40px;" data-action="refresh-sub">
            ${ICONS.refresh} 刷新订阅与状态
          </button>
        </div>

        <!-- 路由三模式 -->
        <div>
          <div class="card-title" style="margin-bottom:6px;">
            <span>流量路由策略</span>
            <span style="font-weight:400;font-size:12px;">${STATE.routeMode === 'rule' ? '按规则分流' : STATE.routeMode === 'global' ? '全部经由代理' : '全部直接连接'}</span>
          </div>
          <div class="seg-control cols-3" role="radiogroup" aria-label="路由模式">
            <button class="seg-btn ${STATE.routeMode === 'rule' ? 'active' : ''}" data-action="set-route" data-val="rule">规则</button>
            <button class="seg-btn ${STATE.routeMode === 'global' ? 'active' : ''}" data-action="set-route" data-val="global">全局</button>
            <button class="seg-btn ${STATE.routeMode === 'direct' ? 'active' : ''}" data-action="set-route" data-val="direct">直连</button>
          </div>
        </div>

        <!-- 桌面端专属网络接管模式 (手机默认固定TUN，不展示切换器) -->
        ${isDesktop() ? `
          <div>
            <div class="card-title" style="margin-bottom:6px;">
              <span>桌面网络模式</span>
              <span style="font-weight:400;font-size:12px;">${STATE.deskNetMode === 'tun' ? '接管全系统流量' : '仅接管浏览器与系统代理'}</span>
            </div>
            <div class="seg-control cols-2" role="radiogroup" aria-label="桌面网络模式">
              <button class="seg-btn ${STATE.deskNetMode === 'sysproxy' ? 'active' : ''}" data-action="set-desknet" data-val="sysproxy">系统代理</button>
              <button class="seg-btn ${STATE.deskNetMode === 'tun' ? 'active' : ''}" data-action="set-desknet" data-val="tun">TUN 模式</button>
            </div>
          </div>
        ` : ''}
      </section>

      <!-- 实时速率与套餐配额概览 -->
      <section class="card" aria-label="流量与速率统计">
        <div class="card-title">
          <span>实时传输与订阅配额</span>
          <button style="color:var(--brand-primary);font-size:12px;font-weight:600;cursor:pointer;" data-action="open-modal" data-modal="traffic-detail">用量明细</button>
        </div>

        <div class="metrics-grid">
          <div class="metric-box">
            <div class="metric-label">下行实时速率</div>
            <div class="metric-val">${downSpeed}</div>
          </div>
          <div class="metric-box">
            <div class="metric-label">上行实时速率</div>
            <div class="metric-val">${upSpeed}</div>
          </div>
        </div>

        <div style="margin-top:14px;">
          <div style="display:flex;justify-content:space-between;font-size:12px;">
            <span style="font-weight:600;">全场景标准版</span>
            <span style="color:var(--text-secondary);">剩余 218.4 GB / 350 GB</span>
          </div>
          <div class="progress-track">
            <div class="progress-fill" style="width: 37.6%;"></div>
          </div>
          <div style="display:flex;justify-content:space-between;font-size:11px;color:var(--text-tertiary);">
            <span>已用 131.6 GB (37.6%)</span>
            <span>有效期至 2027-02-28</span>
          </div>
        </div>
      </section>
    `;
  }

  // ==========================================
  // 模块 2：节点列表与测速管理
  // ==========================================
  function renderNodesModule() {
    const regions = ['全部', '收藏', '香港', '日本', '新加坡', '美国', '台湾', '欧洲'];
    let filtered = NODES.filter(n => {
      const matchSearch = n.name.toLowerCase().includes(STATE.nodeSearch.toLowerCase()) || n.region.includes(STATE.nodeSearch);
      if (!matchSearch) return false;
      if (STATE.nodeRegion === '全部') return true;
      if (STATE.nodeRegion === '收藏') return n.fav;
      return n.region === STATE.nodeRegion;
    });

    let listHtml = '';
    if (STATE.nodeListState === 'loading') {
      listHtml = `<div class="card" style="text-align:center;padding:32px 16px;color:var(--text-secondary);">正在从订阅源同步最新节点配置…</div>`;
    } else if (STATE.nodeListState === 'error') {
      listHtml = `
        <div class="card" style="text-align:center;padding:28px 16px;">
          <div style="font-weight:600;color:var(--status-err);margin-bottom:6px;">订阅节点拉取失败</div>
          <div style="font-size:12px;color:var(--text-secondary);margin-bottom:14px;">网络连接中断或订阅地址暂时不可达</div>
          <button class="btn-secondary" data-action="set-nodestate" data-val="normal">重新加载</button>
        </div>`;
    } else if (filtered.length === 0) {
      listHtml = `
        <div class="card" style="text-align:center;padding:28px 16px;">
          <div style="font-weight:600;margin-bottom:4px;">未找到匹配节点</div>
          <div style="font-size:12px;color:var(--text-secondary);margin-bottom:12px;">尝试清空搜索关键词或切换地区筛选条件</div>
          <button class="btn-secondary" data-action="reset-node-filter">重置筛选</button>
        </div>`;
    } else {
      listHtml = filtered.map(n => {
        const isSel = n.id === STATE.selectedNodeId;
        const tagsHtml = n.tags.map(t => `<span class="pill-tag" style="font-size:10px;padding:1px 6px;">${t}</span>`).join('');
        return `
          <div class="node-row ${isSel ? 'selected' : ''}" role="button" tabindex="0" data-action="select-node" data-id="${n.id}">
            <button class="star-btn ${n.fav ? 'fav' : ''}" data-action="toggle-fav" data-id="${n.id}" aria-label="收藏节点">
              ${n.fav ? ICONS.star : ICONS.starOutline}
            </button>
            <div class="node-info-trunc">
              <div class="node-name-line">${n.name}</div>
              <div style="display:flex;align-items:center;gap:6px;margin-top:3px;">
                <span style="font-size:11px;color:var(--text-secondary);">${n.region} · ${n.group}</span>
                ${tagsHtml}
              </div>
            </div>
            <div class="node-right-fixed">
              ${formatLatency(n)}
            </div>
          </div>
        `;
      }).join('');
    }

    return `
      ${STATE.nodeListState === 'cached' ? `
        <div class="alert-box warn">
          <span>远程更新失败，当前正在使用本地缓存列表（更新于 2 小时前）。</span>
          <button class="btn-secondary" style="min-height:30px;padding:0 8px;font-size:11px;" data-action="set-nodestate" data-val="normal">刷新</button>
        </div>
      ` : ''}

      <!-- 顶部工具栏：搜索 + 一键测速 + 刷新 -->
      <div style="display:flex;gap:8px;align-items:center;">
        <div class="search-bar" style="flex:1;">
          <span style="color:var(--text-tertiary);display:flex;">${ICONS.search}</span>
          <input type="text" id="node-search-input" placeholder="搜索节点名称、地区或分组…" value="${STATE.nodeSearch}" aria-label="搜索节点">
          ${STATE.nodeSearch ? `<button style="color:var(--text-tertiary);cursor:pointer;" data-action="clear-search">清除</button>` : ''}
        </div>
        <button class="btn-secondary" data-action="ping-all" title="一键测速">
          ${ICONS.bolt} 测速
        </button>
        <button class="btn-icon" style="background:var(--bg-surface);border:1px solid var(--border-hairline);" data-action="refresh-nodes" aria-label="刷新节点列表" title="刷新节点">
          ${ICONS.refresh}
        </button>
      </div>

      <!-- 地区与收藏筛选条 -->
      <div class="chip-scroll" role="tablist" aria-label="地区分组筛选">
        ${regions.map(r => `
          <button class="filter-chip ${STATE.nodeRegion === r ? 'active' : ''}" data-action="set-region" data-val="${r}">${r}</button>
        `).join('')}
      </div>

      <!-- 辅助操作行：自动选优 & 状态模拟微控件 -->
      <div style="display:flex;align-items:center;justify-content:space-between;font-size:12px;color:var(--text-secondary);">
        <span>共 ${filtered.length} 个可用节点</span>
        <div style="display:flex;gap:10px;align-items:center;">
          <button style="color:var(--brand-primary);font-weight:600;cursor:pointer;" data-action="auto-select">自动选优</button>
          <span style="color:var(--border-strong);">|</span>
          <button style="color:var(--text-tertiary);cursor:pointer;" data-action="cycle-nodestate">演示异常态</button>
        </div>
      </div>

      <div style="display:flex;flex-direction:column;gap:8px;">
        ${listHtml}
      </div>
    `;
  }

  // ==========================================
  // 模块 3：套餐、购买与订单
  // ==========================================
  function renderPlansModule() {
    const cycleLabels = { month: '月付', quarter: '季付', year: '年付' };
    const visiblePlans = PLANS.filter(p => STATE.planFilter === 'all' || p.type === STATE.planFilter);

    return `
      <!-- 账户余额与订单入口顶栏 -->
      <div class="card" style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
        <div>
          <div style="font-size:12px;color:var(--text-secondary);">当前账户钱包余额</div>
          <div style="font-family:var(--font-mono);font-size:20px;font-weight:700;margin-top:2px;">¥ 142.50</div>
        </div>
        <div style="display:flex;gap:8px;">
          <button class="btn-secondary" style="min-height:38px;padding:0 12px;" data-action="open-modal" data-modal="orders">我的订单 (3)</button>
          <button class="btn-primary" style="min-height:38px;padding:0 14px;" data-action="open-modal" data-modal="recharge">充值</button>
        </div>
      </div>

      <!-- 套餐类型筛选 + 周期切换器 -->
      <div style="display:flex;flex-direction:column;gap:8px;">
        <div class="seg-control cols-3">
          <button class="seg-btn ${STATE.planFilter === 'all' ? 'active' : ''}" data-action="set-planfilter" data-val="all">全部套餐</button>
          <button class="seg-btn ${STATE.planFilter === 'recurring' ? 'active' : ''}" data-action="set-planfilter" data-val="recurring">周期订阅</button>
          <button class="seg-btn ${STATE.planFilter === 'onetime' ? 'active' : ''}" data-action="set-planfilter" data-val="onetime">一次性流量</button>
        </div>

        ${STATE.planFilter !== 'onetime' ? `
          <div style="display:flex;align-items:center;justify-content:space-between;background:var(--bg-surface);padding:8px 12px;border-radius:var(--radius-sm);border:1px solid var(--border-hairline);">
            <span style="font-size:12px;color:var(--text-secondary);">周期计价切换</span>
            <div style="display:flex;gap:4px;">
              ${['month', 'quarter', 'year'].map(c => `
                <button class="filter-chip ${STATE.selectedCycle === c ? 'active' : ''}" style="min-height:30px;padding:0 10px;" data-action="set-cycle" data-val="${c}">${cycleLabels[c]}</button>
              `).join('')}
            </div>
          </div>
        ` : ''}
      </div>

      <!-- 套餐列表（无未授权推荐标识，仅展示实际配置价格） -->
      <div style="display:flex;flex-direction:column;gap:12px;">
        ${visiblePlans.map(p => {
          const isOnetime = p.type === 'onetime';
          const priceVal = isOnetime ? p.onetimePrice : p.prices[STATE.selectedCycle];
          const unitLabel = isOnetime ? '一次性买断' : `/ ${cycleLabels[STATE.selectedCycle]}`;

          return `
            <article class="plan-card">
              <div style="display:flex;justify-content:space-between;align-items:flex-start;gap:8px;">
                <div>
                  <h3 style="font-size:16px;font-weight:700;">${p.name}</h3>
                  <p style="font-size:12px;color:var(--text-secondary);margin-top:3px;">${p.desc}</p>
                </div>
                <span class="pill-tag">${isOnetime ? '一次性' : '周期'}</span>
              </div>

              <div class="plan-specs">
                <div><span style="color:var(--text-secondary);">可用流量：</span><strong>${p.traffic}</strong></div>
                <div><span style="color:var(--text-secondary);">在线设备：</span><strong>${p.devices}</strong></div>
              </div>

              <ul style="list-style:none;display:flex;flex-direction:column;gap:5px;font-size:12px;color:var(--text-secondary);">
                ${p.features.map(f => `<li>• ${f}</li>`).join('')}
              </ul>

              <div class="divider"></div>

              <div class="plan-price-row">
                <div class="plan-price">¥${priceVal} <small>${unitLabel}</small></div>
                <button class="btn-primary" style="min-height:42px;padding:0 20px;" data-action="buy-plan" data-id="${p.id}">
                  ${isOnetime ? '立即购买' : '订阅此套餐'}
                </button>
              </div>
            </article>
          `;
        }).join('')}
      </div>
    `;
  }

  // ==========================================
  // 模块 4：账户、全部服务入口与系统设置
  // ==========================================
  function renderAccountModule() {
    const services = [
      { id: 'traffic-detail', title: '流量明细与趋势', sub: '每日消耗记录' },
      { id: 'invite', title: '邀请与返利', sub: '邀请码 · 佣金记录' },
      { id: 'tickets', title: '工单支持', sub: '2 条处理记录' },
      { id: 'giftcard', title: '礼品卡兑换', sub: '兑换码充值/续期' },
      { id: 'orders', title: '订单记录', sub: '待支付与历史账单' },
      { id: 'notice', title: '站点公告', sub: '3 条最新通知' },
      { id: 'support-tg', title: '官方支持渠道', sub: 'Telegram 频道与客服' },
      { id: 'auth-states', title: '账号认证演示', sub: '登录/注册/会话过期' }
    ];

    return `
      <!-- 用户档案与当前订阅卡片 -->
      <section class="card">
        <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
          <div style="display:flex;align-items:center;gap:12px;min-width:0;">
            <div style="width:44px;height:44px;border-radius:50%;background:var(--brand-soft);color:var(--brand-primary);display:flex;align-items:center;justify-content:center;font-weight:700;font-size:16px;flex-shrink:0;">L</div>
            <div style="min-width:0;">
              <div style="font-size:15px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">lin.chen@litchi.example</div>
              <div style="font-size:12px;color:var(--text-secondary);">UID: 108492 · 账户状态正常</div>
            </div>
          </div>
          <button class="btn-secondary" style="min-height:36px;padding:0 12px;" data-action="open-modal" data-modal="account-mgr">管理</button>
        </div>

        <div class="divider" style="margin:12px 0;"></div>

        <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
          <div>
            <div style="font-size:12px;color:var(--text-secondary);">当前有效套餐</div>
            <div style="font-size:14px;font-weight:600;margin-top:2px;">全场景标准版 · 2027-02-28 到期</div>
          </div>
          <button class="btn-primary" style="min-height:38px;padding:0 14px;font-size:13px;" data-action="goto-tab" data-tab="plans">续费 / 变更</button>
        </div>
      </section>

      <!-- 全量服务入口矩阵 (无隐藏、全保留) -->
      <div>
        <div class="card-title" style="padding:0 2px;"><span>账户与服务入口</span></div>
        <div class="service-grid">
          ${services.map(s => `
            <button class="service-item" data-action="open-modal" data-modal="${s.id}">
              <div class="service-icon">${ICONS.plans}</div>
              <div style="min-width:0;">
                <div class="service-label" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${s.title}</div>
                <div class="service-sub" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${s.sub}</div>
              </div>
            </button>
          `).join('')}
        </div>
      </div>

      <!-- 客户端设置与诊断 -->
      <section class="card">
        <div class="card-title"><span>客户端与网络设置</span></div>

        ${isDesktop() ? `
          <div class="setting-row">
            <div>
              <div style="font-size:13px;font-weight:600;">开机自动启动</div>
              <div style="font-size:11px;color:var(--text-secondary);">登录系统后自动启动 Litchi 客户端</div>
            </div>
            <button class="switch-pill ${STATE.switches.autostart ? 'on' : ''}" data-action="toggle-switch" data-key="autostart" aria-label="开机自动启动"><div class="switch-knob"></div></button>
          </div>
          <div class="setting-row">
            <div>
              <div style="font-size:13px;font-weight:600;">静默启动至托盘</div>
              <div style="font-size:11px;color:var(--text-secondary);">启动时不主动弹出主窗口</div>
            </div>
            <button class="switch-pill ${STATE.switches.silent ? 'on' : ''}" data-action="toggle-switch" data-key="silent" aria-label="静默启动"><div class="switch-knob"></div></button>
          </div>
        ` : ''}

        <div class="setting-row">
          <div>
            <div style="font-size:13px;font-weight:600;">断网保护（Kill Switch）</div>
            <div style="font-size:11px;color:var(--text-secondary);">异常断开时阻断非预期直连流量</div>
          </div>
          <button class="switch-pill ${STATE.switches.killswitch ? 'on' : ''}" data-action="toggle-switch" data-key="killswitch" aria-label="断网保护"><div class="switch-knob"></div></button>
        </div>

        <div class="setting-row">
          <div>
            <div style="font-size:13px;font-weight:600;">自动检查版本更新</div>
            <div style="font-size:11px;color:var(--text-secondary);">当前版本 v2.4.0 · 内核 sing-box 1.11</div>
          </div>
          <button class="switch-pill ${STATE.switches.autoupdate ? 'on' : ''}" data-action="toggle-switch" data-key="autoupdate" aria-label="自动更新"><div class="switch-knob"></div></button>
        </div>

        <div class="divider"></div>

        <div class="setting-row">
          <span style="font-size:13px;font-weight:500;">外观主题与语言</span>
          <span style="font-size:12px;color:var(--text-secondary);">${STATE.theme === 'light' ? '浅色模式' : '深色模式'} · 简体中文</span>
        </div>

        <div class="setting-row">
          <span style="font-size:13px;font-weight:500;">加密 DNS 配置</span>
          <button style="color:var(--brand-primary);font-size:12px;font-weight:600;cursor:pointer;" data-action="open-modal" data-modal="dns-settings">DoH / Fake-IP 设置</button>
        </div>

        <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;margin-top:8px;">
          ${isDesktop() ? `<button class="btn-secondary" style="min-height:40px;" data-action="open-modal" data-modal="sys-repair">系统代理修复</button>` : ''}
          <button class="btn-secondary" style="min-height:40px;${!isDesktop() ? 'grid-column:span 2;' : ''}" data-action="open-modal" data-modal="diagnostics">版本与诊断信息</button>
        </div>

        <button class="btn-secondary" style="width:100%;margin-top:10px;color:var(--status-err);" data-action="open-modal" data-modal="logout-confirm">退出当前账号登录</button>
      </section>
    `;
  }

  // ==========================================
  // 抽屉 / 模态详情层 (演示各具体服务与交易流程)
  // ==========================================
  function renderModal() {
    if (!STATE.modal) return '';
    const { type, payload } = STATE.modal;
    let title = '服务详情';
    let body = '';

    if (type === 'notice') {
      title = '站点公告与通知';
      body = `
        <div class="card" style="box-shadow:none;">
          <div style="font-weight:700;margin-bottom:4px;">香港与新加坡 BGP 专线已完成晚高峰容量扩容</div>
          <div style="font-size:11px;color:var(--text-tertiary);margin-bottom:8px;">2026-11-29 18:00 · 运维通知</div>
          <p style="color:var(--text-secondary);line-height:1.6;">我们已为香港葵涌及新加坡滨海湾节点组新增 20Gbps 冗余带宽。客户端无需重新导入订阅，点击「刷新订阅」即可自动获取最新路由权重。</p>
        </div>
        <div class="card" style="box-shadow:none;">
          <div style="font-weight:700;margin-bottom:4px;">客户端 v2.4.0 版本发布说明</div>
          <div style="font-size:11px;color:var(--text-tertiary);margin-bottom:8px;">2026-11-20 10:30 · 版本日志</div>
          <p style="color:var(--text-secondary);line-height:1.6;">优化了 TUN 模式下的低功耗唤醒表现，修复部分长节点名称下的排版截断问题。</p>
        </div>
      `;
    } else if (type === 'buy-plan') {
      const plan = PLANS.find(p => p.id === payload.planId) || PLANS[1];
      const isOnetime = plan.type === 'onetime';
      const cycleLabels = { month: '月付', quarter: '季付', year: '年付' };
      const price = isOnetime ? plan.onetimePrice : plan.prices[STATE.selectedCycle];
      title = '订单确认与支付';
      body = `
        <div class="card" style="box-shadow:none;background:var(--bg-subtle);">
          <div style="display:flex;justify-content:space-between;margin-bottom:6px;">
            <span style="color:var(--text-secondary);">所选套餐</span>
            <strong>${plan.name}</strong>
          </div>
          <div style="display:flex;justify-content:space-between;margin-bottom:6px;">
            <span style="color:var(--text-secondary);">计费周期</span>
            <span>${isOnetime ? '一次性买断' : cycleLabels[STATE.selectedCycle]}</span>
          </div>
          <div style="display:flex;justify-content:space-between;">
            <span style="color:var(--text-secondary);">应付总额</span>
            <strong style="font-family:var(--font-mono);font-size:16px;color:var(--brand-primary);">¥ ${price}.00</strong>
          </div>
        </div>
        <div>
          <div style="font-weight:600;margin-bottom:6px;">选择支付方式（原型模拟）</div>
          <div style="display:flex;flex-direction:column;gap:6px;">
            <label class="card" style="box-shadow:none;display:flex;align-items:center;justify-content:space-between;cursor:pointer;">
              <span>账户余额抵扣 (可用 ¥142.50)</span>
              <input type="radio" name="pay" checked>
            </label>
            <label class="card" style="box-shadow:none;display:flex;align-items:center;justify-content:space-between;cursor:pointer;">
              <span>支付宝在线支付</span>
              <input type="radio" name="pay">
            </label>
          </div>
        </div>
        <button class="btn-primary" style="width:100%;" data-action="simulate-pay">确认下单并模拟支付</button>
      `;
    } else if (type === 'orders') {
      title = '我的订单记录';
      body = ORDERS.map(o => `
        <div class="card" style="box-shadow:none;">
          <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
            <span style="font-family:var(--font-mono);font-size:11px;color:var(--text-tertiary);">${o.id}</span>
            <span class="pill-tag ${o.statusKey}">${o.status}</span>
          </div>
          <div style="font-weight:700;margin-bottom:4px;">${o.plan}</div>
          <div style="display:flex;justify-content:space-between;font-size:12px;color:var(--text-secondary);">
            <span>${o.time} · ${o.method}</span>
            <strong style="font-family:var(--font-mono);color:var(--text-primary);">${o.amount}</strong>
          </div>
          ${o.status === '待支付' ? `
            <div style="display:flex;gap:8px;margin-top:10px;">
              <button class="btn-primary" style="flex:1;min-height:36px;font-size:12px;" data-action="simulate-pay">继续支付</button>
              <button class="btn-secondary" style="flex:1;min-height:36px;font-size:12px;" data-action="close-modal">取消订单</button>
            </div>
          ` : ''}
        </div>
      `).join('');
    } else if (type === 'traffic-detail') {
      title = '流量用量明细与趋势';
      body = `
        <div class="card" style="box-shadow:none;background:var(--bg-subtle);">
          <div style="font-size:12px;color:var(--text-secondary);">本计费周期累计已用</div>
          <div style="font-family:var(--font-mono);font-size:22px;font-weight:700;margin:4px 0;">131.60 GB</div>
          <div style="font-size:11px;color:var(--text-tertiary);">下次流量重置时间：2026-12-28 00:00</div>
        </div>
        <div style="font-weight:600;">近 5 日用量记录</div>
        ${[
          { d: '2026-11-30 (今日)', u: '0.42 GB', dl: '3.18 GB' },
          { d: '2026-11-29', u: '1.15 GB', dl: '12.40 GB' },
          { d: '2026-11-28', u: '0.88 GB', dl: '9.75 GB' },
          { d: '2026-11-27', u: '0.64 GB', dl: '6.12 GB' }
        ].map(row => `
          <div style="display:flex;justify-content:space-between;padding:8px 0;border-bottom:1px solid var(--border-hairline);">
            <span>${row.d}</span>
            <span style="font-family:var(--font-mono);font-size:12px;">↑ ${row.u} / ↓ ${row.dl}</span>
          </div>
        `).join('')}
      `;
    } else if (type === 'invite') {
      title = '邀请链接与返利记录';
      body = `
        <div class="card" style="box-shadow:none;background:var(--bg-subtle);">
          <div style="font-size:12px;color:var(--text-secondary);">我的专属邀请码</div>
          <div style="display:flex;align-items:center;justify-content:space-between;margin-top:6px;">
            <strong style="font-family:var(--font-mono);font-size:18px;">LITCHI-8829</strong>
            <button class="btn-secondary" style="min-height:34px;padding:0 12px;font-size:12px;" data-action="toast" data-msg="邀请链接已复制到剪贴板">复制链接</button>
          </div>
        </div>
        <div class="metrics-grid">
          <div class="metric-box"><div class="metric-label">累计邀请人数</div><div class="metric-val">14 人</div></div>
          <div class="metric-box"><div class="metric-label">可用返利余额</div><div class="metric-val">¥ 64.00</div></div>
        </div>
        <div style="font-weight:600;margin-top:4px;">最近返利明细</div>
        <div style="display:flex;justify-content:space-between;padding:8px 0;border-bottom:1px solid var(--border-hairline);">
          <span>受邀用户 u***3 订阅季付套餐</span>
          <span style="color:var(--status-ok);font-family:var(--font-mono);">+ ¥19.60</span>
        </div>
      `;
    } else if (type === 'tickets') {
      title = '工单支持列表';
      body = `
        <button class="btn-primary" style="width:100%;" data-action="toast" data-msg="演示模式：已打开新建工单表单">新建服务工单</button>
        <div class="card" style="box-shadow:none;">
          <div style="display:flex;justify-content:space-between;margin-bottom:4px;">
            <strong>#TK-4092 · 东京节点晚间延迟咨询</strong>
            <span class="pill-tag ok">已回复</span>
          </div>
          <p style="font-size:12px;color:var(--text-secondary);">技术支持回复：已为您刷新路由表，请尝试使用「日本 · 东京品川区软银直连节点 01」。</p>
        </div>
        <div class="card" style="box-shadow:none;">
          <div style="display:flex;justify-content:space-between;margin-bottom:4px;">
            <strong>#TK-3981 · 套餐周期变更咨询</strong>
            <span class="pill-tag">已关闭</span>
          </div>
          <p style="font-size:12px;color:var(--text-secondary);">已协助完成从月付升级至季付。</p>
        </div>
      `;
    } else if (type === 'giftcard') {
      title = '礼品卡兑换';
      body = `
        <p style="color:var(--text-secondary);">输入您持有的 16 位礼品卡兑换码，充值金额或套餐时长将实时计入当前账户。</p>
        <div class="search-bar">
          <input type="text" placeholder="例如：LITCHI-XXXX-XXXX-XXXX" aria-label="礼品卡兑换码">
        </div>
        <button class="btn-primary" style="width:100%;" data-action="toast" data-msg="演示模式：兑换校验已触发">立即兑换</button>
      `;
    } else if (type === 'auth-states') {
      title = '账号认证与会话状态入口';
      body = `
        <p style="color:var(--text-secondary);">原型已完整规划以下账户生命周期状态视图，可在此预览入口结构：</p>
        <div class="card" style="box-shadow:none;">
          <strong>1. 登录 / 注册 / 忘记密码</strong>
          <p style="font-size:12px;color:var(--text-secondary);margin-top:4px;">支持邮箱验证码登录、密码找回与新账号注册，表单内嵌实时校验提示。</p>
        </div>
        <div class="card" style="box-shadow:none;border-color:var(--status-warn);">
          <strong>2. 会话过期提示状态</strong>
          <p style="font-size:12px;color:var(--text-secondary);margin-top:4px;">当登录凭证失效时，顶部弹出非阻断横幅引导重新验证，不丢失本地节点配置。</p>
        </div>
      `;
    } else if (type === 'diagnostics' || type === 'sys-repair' || type === 'dns-settings' || type === 'support-tg' || type === 'recharge' || type === 'account-mgr' || type === 'logout-confirm') {
      const titles = {
        diagnostics: '应用与内核诊断信息',
        'sys-repair': '系统代理设置修复',
        'dns-settings': '加密 DNS 与分流解析',
        'support-tg': 'Telegram 与官方支持渠道',
        recharge: '账户钱包余额充值',
        'account-mgr': '账户安全与绑定管理',
        'logout-confirm': '确认退出登录'
      };
      title = titles[type];
      body = `
        <div class="card" style="box-shadow:none;background:var(--bg-subtle);font-family:var(--font-mono);font-size:12px;">
          <div>Client Version: Litchi v2.4.0 (Build 202611)</div>
          <div>Core Engine: sing-box 1.11.4</div>
          <div>Network Stack: ${isDesktop() ? (STATE.deskNetMode === 'tun' ? 'System TUN (gVisor)' : 'Local HTTP/SOCKS5 Proxy') : 'Android VpnService TUN'}</div>
          <div>DNS Resolver: tls://223.5.5.5 + https://1.1.1.1/dns-query</div>
        </div>
        <p style="color:var(--text-secondary);">此演示层展示了完整客户端后台能力及平台诊断入口，原型阶段不修改本机系统网络配置。</p>
        <button class="btn-primary" style="width:100%;" data-action="close-modal">完成并返回</button>
      `;
    }

    return `
      <div class="modal-backdrop" role="dialog" aria-modal="true" aria-label="${title}">
        <div class="modal-sheet">
          <div class="modal-head">
            <span>${title}</span>
            <button class="btn-icon" style="min-width:36px;min-height:36px;" data-action="close-modal" aria-label="关闭">${ICONS.close}</button>
          </div>
          <div class="modal-body">${body}</div>
        </div>
      </div>
    `;
  }

  // ==========================================
  // 主渲染引擎 (手机四标签 vs 桌面双栏工作区)
  // ==========================================
  function render() {
    const frame = document.getElementById('app-frame');
    frame.className = `device-frame ${STATE.viewport}`;
    document.documentElement.setAttribute('data-theme', STATE.theme);

    const navItems = [
      { id: 'connect', label: '连接', icon: ICONS.connect },
      { id: 'nodes', label: '节点', icon: ICONS.nodes },
      { id: 'plans', label: '套餐', icon: ICONS.plans },
      { id: 'account', label: '账户', icon: ICONS.account }
    ];

    if (!isDesktop()) {
      // 手机端架构：顶部简洁品牌栏 + 单栏滚动内容区 + 底部四宫格主导航
      let pageContent = '';
      if (STATE.activeTab === 'connect') pageContent = renderConnectModule();
      else if (STATE.activeTab === 'nodes') pageContent = renderNodesModule();
      else if (STATE.activeTab === 'plans') pageContent = renderPlansModule();
      else pageContent = renderAccountModule();

      const tabTitles = { connect: 'Litchi', nodes: '节点线路', plans: '订阅与钱包', account: '账户与服务' };

      frame.innerHTML = `
        <header class="mobile-topbar">
          <div class="brand-mark">
            <div class="brand-dot">${ICONS.lychee}</div>
            <span>${tabTitles[STATE.activeTab]}</span>
          </div>
          <div style="display:flex;align-items:center;gap:4px;">
            <button class="btn-icon" data-action="open-modal" data-modal="notice" aria-label="站点通知">
              ${ICONS.bell}
            </button>
          </div>
        </header>

        <div class="scroll-body">
          ${pageContent}
        </div>

        <nav class="mobile-tabbar" aria-label="主导航">
          ${navItems.map(t => `
            <button class="tab-item ${STATE.activeTab === t.id ? 'active' : ''}" data-action="goto-tab" data-tab="${t.id}">
              ${t.icon}
              <span>${t.label}</span>
            </button>
          `).join('')}
        </nav>

        ${renderModal()}
      `;
    } else {
      // 桌面端工作区架构：左侧固定导航栏 + 顶部状态栏 + 主/副双栏协同视图
      let workspaceHtml = '';
      if (STATE.activeTab === 'connect') {
        // 连接页采用主副双栏：左侧连接主控台，右侧常驻快捷节点面板与流量配额
        workspaceHtml = `
          <div class="desktop-workspace">
            <div style="display:flex;flex-direction:column;gap:14px;">
              ${renderConnectModule()}
            </div>
            <div style="display:flex;flex-direction:column;gap:12px;">
              <div class="card">
                <div class="card-title">
                  <span>常用收藏与低延迟节点</span>
                  <button style="color:var(--brand-primary);font-size:12px;font-weight:600;cursor:pointer;" data-action="goto-tab" data-tab="nodes">全部节点</button>
                </div>
                <div style="display:flex;flex-direction:column;gap:8px;">
                  ${NODES.slice(0, 4).map(n => `
                    <div class="node-row ${n.id === STATE.selectedNodeId ? 'selected' : ''}" data-action="select-node" data-id="${n.id}">
                      <div class="node-info-trunc">
                        <div class="node-name-line">${n.name}</div>
                        <div class="node-meta-line">${n.region} · ${n.group}</div>
                      </div>
                      ${formatLatency(n)}
                    </div>
                  `).join('')}
                </div>
              </div>
            </div>
          </div>
        `;
      } else if (STATE.activeTab === 'nodes') {
        workspaceHtml = `
          <div class="desktop-workspace single-col">
            <div style="max-width:860px;width:100%;margin:0 auto;display:flex;flex-direction:column;gap:12px;">
              ${renderNodesModule()}
            </div>
          </div>
        `;
      } else if (STATE.activeTab === 'plans') {
        workspaceHtml = `
          <div class="desktop-workspace single-col">
            <div style="max-width:860px;width:100%;margin:0 auto;display:flex;flex-direction:column;gap:14px;">
              ${renderPlansModule()}
            </div>
          </div>
        `;
      } else {
        workspaceHtml = `
          <div class="desktop-workspace single-col">
            <div style="max-width:860px;width:100%;margin:0 auto;display:flex;flex-direction:column;gap:14px;">
              ${renderAccountModule()}
            </div>
          </div>
        `;
      }

      const pageHeadings = { connect: '连接控制台', nodes: '节点与测速管理', plans: '套餐订阅与钱包', account: '账户服务与系统设置' };

      frame.innerHTML = `
        <div class="desktop-shell">
          <aside class="desktop-sidebar">
            <div class="brand-mark" style="padding:0 8px;">
              <div class="brand-dot">${ICONS.lychee}</div>
              <span>Litchi Desktop</span>
            </div>

            <nav class="desk-nav-group" aria-label="桌面主导航">
              ${navItems.map(t => `
                <button class="desk-nav-item ${STATE.activeTab === t.id ? 'active' : ''}" data-action="goto-tab" data-tab="${t.id}">
                  ${t.icon}
                  <span>${t.label}</span>
                </button>
              `).join('')}
            </nav>

            <div style="margin-top:auto;padding:12px;background:var(--bg-subtle);border-radius:12px;font-size:12px;">
              <div style="font-weight:600;">全场景标准版</div>
              <div style="color:var(--text-secondary);margin-top:2px;">剩余 218.4 GB</div>
              <div class="progress-track"><div class="progress-fill" style="width:37.6%;"></div></div>
              <div style="color:var(--text-tertiary);font-size:11px;">2027-02-28 到期</div>
            </div>
          </aside>

          <div class="desktop-main">
            <header class="desktop-header">
              <h1 style="font-size:16px;font-weight:700;">${pageHeadings[STATE.activeTab]}</h1>
              <div style="display:flex;align-items:center;gap:10px;">
                <span class="pill-tag ${STATE.connStatus === 'connected' ? 'ok' : 'warn'}">
                  ${STATE.connStatus === 'connected' ? '● 已连接' : '● 未连接'}
                </span>
                <button class="btn-icon" data-action="open-modal" data-modal="notice" aria-label="站点通知">
                  ${ICONS.bell}
                </button>
              </div>
            </header>
            ${workspaceHtml}
          </div>
        </div>

        ${renderModal()}
      `;
    }

    // 绑定搜索框输入事件
    const searchInput = document.getElementById('node-search-input');
    if (searchInput) {
      searchInput.addEventListener('input', (e) => {
        STATE.nodeSearch = e.target.value;
        render();
        const nextInput = document.getElementById('node-search-input');
        if (nextInput) {
          nextInput.focus();
          nextInput.setSelectionRange(nextInput.value.length, nextInput.value.length);
        }
      });
    }
  }

  // 全局事件委托
  document.addEventListener('click', (e) => {
    // 1. 评审工具栏事件
    const sizeBtn = e.target.closest('[data-size]');
    if (sizeBtn) {
      document.querySelectorAll('[data-size]').forEach(b => b.classList.remove('active'));
      sizeBtn.classList.add('active');
      STATE.viewport = sizeBtn.dataset.size;
      render();
      return;
    }

    const themeBtn = e.target.closest('[data-theme-btn]');
    if (themeBtn) {
      document.querySelectorAll('[data-theme-btn]').forEach(b => b.classList.remove('active'));
      themeBtn.classList.add('active');
      STATE.theme = themeBtn.dataset.themeBtn;
      render();
      return;
    }

    const connBtn = e.target.closest('[data-conn]');
    if (connBtn) {
      document.querySelectorAll('[data-conn]').forEach(b => b.classList.remove('active'));
      connBtn.classList.add('active');
      STATE.connStatus = connBtn.dataset.conn;
      render();
      return;
    }

    // 2. 应用内交互动作
    const actionEl = e.target.closest('[data-action]');
    if (!actionEl) return;

    const action = actionEl.dataset.action;
    if (action === 'goto-tab') {
      STATE.activeTab = actionEl.dataset.tab;
      render();
    } else if (action === 'toggle-power') {
      if (STATE.connStatus === 'expired') {
        STATE.activeTab = 'plans';
      } else if (STATE.connStatus === 'connected') {
        STATE.connStatus = 'disconnected';
      } else {
        STATE.connStatus = 'connecting';
        render();
        setTimeout(() => {
          STATE.connStatus = 'connected';
          syncReviewConnButtons();
          render();
        }, 650);
        return;
      }
      syncReviewConnButtons();
      render();
    } else if (action === 'retry-connect') {
      STATE.connStatus = 'connecting';
      render();
      setTimeout(() => {
        STATE.connStatus = 'connected';
        syncReviewConnButtons();
        render();
      }, 650);
    } else if (action === 'set-route') {
      STATE.routeMode = actionEl.dataset.val;
      render();
    } else if (action === 'set-desknet') {
      STATE.deskNetMode = actionEl.dataset.val;
      render();
    } else if (action === 'select-node') {
      if (e.target.closest('[data-action="toggle-fav"]')) return;
      STATE.selectedNodeId = actionEl.dataset.id;
      render();
    } else if (action === 'toggle-fav') {
      e.stopPropagation();
      const target = NODES.find(n => n.id === actionEl.dataset.id);
      if (target) target.fav = !target.fav;
      render();
    } else if (action === 'set-region') {
      STATE.nodeRegion = actionEl.dataset.val;
      render();
    } else if (action === 'clear-search' || action === 'reset-node-filter') {
      STATE.nodeSearch = '';
      STATE.nodeRegion = '全部';
      render();
    } else if (action === 'ping-all') {
      NODES.forEach(n => { n.status = 'testing'; });
      render();
      setTimeout(() => {
        NODES.forEach((n, idx) => {
          if (n.id === 'de-01') { n.latency = -1; n.status = 'timeout'; }
          else { n.latency = 24 + idx * 19; n.status = n.latency > 100 ? 'mid' : 'ok'; }
        });
        render();
      }, 550);
    } else if (action === 'auto-select') {
      const valid = NODES.filter(n => n.latency && n.latency > 0).sort((a, b) => a.latency - b.latency);
      if (valid.length) STATE.selectedNodeId = valid[0].id;
      render();
    } else if (action === 'refresh-nodes' || action === 'refresh-sub') {
      STATE.nodeListState = 'loading';
      render();
      setTimeout(() => {
        STATE.nodeListState = 'normal';
        render();
      }, 450);
    } else if (action === 'cycle-nodestate') {
      const order = ['normal', 'cached', 'error', 'loading'];
      const next = order[(order.indexOf(STATE.nodeListState) + 1) % order.length];
      STATE.nodeListState = next;
      render();
    } else if (action === 'set-nodestate') {
      STATE.nodeListState = actionEl.dataset.val;
      render();
    } else if (action === 'set-cycle') {
      STATE.selectedCycle = actionEl.dataset.val;
      render();
    } else if (action === 'set-planfilter') {
      STATE.planFilter = actionEl.dataset.val;
      render();
    } else if (action === 'buy-plan') {
      STATE.modal = { type: 'buy-plan', payload: { planId: actionEl.dataset.id } };
      render();
    } else if (action === 'simulate-pay') {
      STATE.modal = null;
      if (STATE.connStatus === 'expired') {
        STATE.connStatus = 'disconnected';
        syncReviewConnButtons();
      }
      render();
    } else if (action === 'open-modal') {
      STATE.modal = { type: actionEl.dataset.modal };
      render();
    } else if (action === 'close-modal') {
      STATE.modal = null;
      render();
    } else if (action === 'toggle-switch') {
      const k = actionEl.dataset.key;
      STATE.switches[k] = !STATE.switches[k];
      render();
    } else if (action === 'toast') {
      STATE.modal = null;
      render();
    }
  });

  function syncReviewConnButtons() {
    document.querySelectorAll('[data-conn]').forEach(b => {
      b.classList.toggle('active', b.dataset.conn === STATE.connStatus);
    });
  }

  // 初始渲染
  render();
})();
</script>
</body>
</html>
