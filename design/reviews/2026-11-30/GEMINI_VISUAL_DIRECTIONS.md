三种全新美术方向提案

方向 A：白瓷编排 · Editorial Porcelain（最推荐）
摒弃卡片堆叠与灰底槽，以纯净高白画布配合大字阶、发丝级横线分割与留白建立刊物级阅读秩序，顶部以定制的荔枝棱面晶体几何纹章与胶囊滑轨构成唯一视觉重心。所有指标（延迟、速率、剩余流量）直接落于版面网格基线，克制且通透。

方向 B：黑曜精密 · Obsidian Telemetry
采用哑光深炭分层材质与微光内描边工艺，中央嵌入带有同心路由波纹与实时状态指示灯的精密旋控表盘，搭配冷翠绿高对比数据字阶。弱化多余装饰线，让状态反馈、分流策略与速率读数如同专业音频或航电硬件般沉稳可靠。

方向 C：晨雾雕塑 · Tactile Monolith
受高端消费电子实体按键启发，以温润暖沙色为基底，将核心连接控制与当前节点融合成一块具有柔和物理浮雕质感的整块操作面板，下方辅以悬浮药丸导航与无框数据列。触控热区明确，兼具亲和力与高级工艺感。

完整高完成度视觉样稿 HTML（并排对比 + 单稿放大评审）
HTML
<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Litchi 客户端 · 三套视觉美术方向对比评审</title>
<style>
  :root {
    --font-sans: -apple-system, BlinkMacSystemFont, "SF Pro Display", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif;
    --font-mono: ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, monospace;
  }

  * {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    -webkit-font-smoothing: antialiased;
  }

  body {
    font-family: var(--font-sans);
    background: #141416;
    color: #F4F4F6;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }

  /* 外围评审控制栏（独立于产品界面） */
  .review-bar {
    background: #1C1C1F;
    border-bottom: 1px solid rgba(255,255,255,0.08);
    padding: 14px 28px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    position: sticky;
    top: 0;
    z-index: 100;
  }

  .review-title {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .review-tag {
    background: #2C2C32;
    color: #A1A1AA;
    padding: 3px 8px;
    border-radius: 5px;
    font-size: 11px;
    font-weight: 500;
  }

  .review-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .view-btn {
    background: #27272A;
    color: #D4D4D8;
    border: 1px solid rgba(255,255,255,0.08);
    padding: 7px 14px;
    border-radius: 8px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .view-btn:hover { background: #323238; color: #FFF; }
  .view-btn.active {
    background: #F4F4F6;
    color: #141416;
    border-color: #F4F4F6;
    font-weight: 600;
  }

  /* 展示画廊舞台 */
  .gallery-stage {
    flex: 1;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    gap: 36px;
    padding: 36px 32px 60px;
    overflow-x: auto;
  }

  .gallery-stage.zoom-mode {
    align-items: center;
    padding: 28px 24px 48px;
  }

  .concept-column {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 16px;
    flex-shrink: 0;
    transition: transform 0.25s ease;
  }

  .concept-column.hidden { display: none; }

  .concept-column.zoomed .phone-shell {
    transform: scale(1.06);
    transform-origin: top center;
  }

  .concept-caption {
    width: 390px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .caption-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .caption-name {
    font-size: 15px;
    font-weight: 600;
    color: #FAFAFA;
  }

  .recommend-pill {
    background: rgba(217, 56, 72, 0.18);
    color: #FF7A85;
    border: 1px solid rgba(217, 56, 72, 0.35);
    padding: 2px 8px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 600;
  }

  .caption-desc {
    font-size: 13px;
    line-height: 1.55;
    color: #A1A1AA;
  }

  /* 统一手机画框尺寸 390×844 */
  .phone-shell {
    width: 390px;
    height: 844px;
    border-radius: 44px;
    overflow: hidden;
    position: relative;
    display: flex;
    flex-direction: column;
    box-shadow: 0 32px 80px rgba(0, 0, 0, 0.65), 0 0 0 1px rgba(255, 255, 255, 0.12);
    user-select: none;
  }

  button {
    font-family: inherit;
    border: none;
    background: none;
    color: inherit;
    cursor: pointer;
  }

  /* =====================================================================
     方向 A：白瓷编排 · Editorial Porcelain
     设计语言：无卡片网格、高白瓷感底色、大字阶排版、发丝分割线、荔枝晶体徽章
     ===================================================================== */
  .theme-a {
    background: #FCFCFA;
    color: #111113;
  }

  .theme-a .a-topbar {
    padding: 20px 24px 12px;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .theme-a .a-brand {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 17px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .theme-a .a-notice-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border-radius: 999px;
    border: 1px solid #E5E5E0;
    font-size: 12px;
    font-weight: 500;
    color: #3F3F46;
    background: #FFFFFF;
  }

  .theme-a .a-notice-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #D93848;
  }

  /* 主视觉英雄区：不套外框，直接用大留白与排版对比 */
  .theme-a .a-hero {
    padding: 18px 24px 24px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .theme-a .a-status-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .theme-a .a-big-state {
    font-size: 38px;
    font-weight: 700;
    letter-spacing: -0.035em;
    line-height: 1.08;
    color: #111113;
  }

  .theme-a .a-timer {
    font-family: var(--font-mono);
    font-size: 14px;
    color: #52525B;
    margin-top: 6px;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .theme-a .a-live-tag {
    color: #15803D;
    font-weight: 600;
    font-size: 13px;
    font-family: var(--font-sans);
  }

  /* 定制主控动作：右侧一体化垂直胶囊开关 + 定制晶体图腾 */
  .theme-a .a-action-orb {
    width: 76px;
    height: 76px;
    border-radius: 26px;
    background: #111113;
    color: #FFFFFF;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    box-shadow: 0 12px 24px rgba(17, 17, 19, 0.16);
    transition: transform 0.18s ease, background 0.2s ease;
    flex-shrink: 0;
  }

  .theme-a .a-action-orb.is-off {
    background: #D93848;
    box-shadow: 0 12px 24px rgba(217, 56, 72, 0.25);
  }

  .theme-a .a-action-orb:active { transform: scale(0.95); }

  .theme-a .a-action-label {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .theme-a .a-hairline {
    height: 1px;
    background: #ECECE6;
    margin: 0 24px;
  }

  /* 节点选择行：纯排版对齐，无多余外框 */
  .theme-a .a-node-strip {
    padding: 18px 24px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    text-align: left;
  }

  .theme-a .a-node-strip:hover { background: #F5F5F0; }

  .theme-a .a-eyebrow {
    font-size: 12px;
    font-weight: 500;
    color: #71717A;
    margin-bottom: 4px;
  }

  .theme-a .a-node-title {
    font-size: 17px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: #111113;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .theme-a .a-latency {
    font-family: var(--font-mono);
    font-size: 15px;
    font-weight: 600;
    color: #15803D;
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  /* 路由切换器：极简底线滑动标签 */
  .theme-a .a-route-section {
    padding: 16px 24px 18px;
  }

  .theme-a .a-route-tabs {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    border: 1px solid #E4E4DF;
    border-radius: 12px;
    padding: 3px;
    background: #F4F4F0;
    margin-top: 8px;
  }

  .theme-a .a-route-btn {
    height: 38px;
    border-radius: 9px;
    font-size: 14px;
    font-weight: 500;
    color: #52525B;
    transition: all 0.15s ease;
  }

  .theme-a .a-route-btn.active {
    background: #FFFFFF;
    color: #111113;
    font-weight: 600;
    box-shadow: 0 2px 6px rgba(0,0,0,0.06);
  }

  /* 速率与流量：精密双栏基线数据 */
  .theme-a .a-metrics {
    padding: 18px 24px;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 20px;
  }

  .theme-a .a-num-large {
    font-family: var(--font-mono);
    font-size: 22px;
    font-weight: 600;
    letter-spacing: -0.02em;
    color: #111113;
    margin-top: 2px;
  }

  .theme-a .a-num-unit {
    font-size: 13px;
    font-weight: 500;
    color: #71717A;
  }

  .theme-a .a-quota {
    padding: 16px 24px;
    margin-top: auto;
  }

  .theme-a .a-quota-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    font-size: 14px;
  }

  .theme-a .a-bar-track {
    height: 4px;
    background: #EAEAE4;
    border-radius: 99px;
    margin: 10px 0 8px;
    overflow: hidden;
  }

  .theme-a .a-bar-fill {
    height: 100%;
    width: 38%;
    background: #D93848;
    border-radius: 99px;
  }

  .theme-a .a-quota-foot {
    display: flex;
    justify-content: space-between;
    font-size: 13px;
    color: #71717A;
  }

  /* 底部极简线条导航 */
  .theme-a .a-nav {
    border-top: 1px solid #ECECE6;
    padding: 10px 16px 22px;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    background: #FCFCFA;
  }

  .theme-a .a-nav-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    font-weight: 500;
    color: #71717A;
    padding: 6px 0;
  }

  .theme-a .a-nav-item.active {
    color: #D93848;
    font-weight: 600;
  }

  /* =====================================================================
     方向 B：黑曜精密 · Obsidian Telemetry
     设计语言：暗色精密仪表盘、光学同心波纹主控、微光边缘层级、高对比冷翠绿
     ===================================================================== */
  .theme-b {
    background: #0D0E11;
    color: #F3F4F6;
  }

  .theme-b .b-topbar {
    padding: 20px 22px 10px;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .theme-b .b-brand {
    display: flex;
    align-items: center;
    gap: 9px;
    font-size: 16px;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .theme-b .b-notice-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: #16181D;
    border: 1px solid rgba(255,255,255,0.08);
    padding: 6px 11px;
    border-radius: 8px;
    font-size: 12px;
    color: #D1D5DB;
  }

  /* 中央同心精密仪表主控 */
  .theme-b .b-dial-stage {
    padding: 14px 22px 16px;
    display: flex;
    flex-direction: column;
    align-items: center;
    position: relative;
  }

  .theme-b .b-dial-btn {
    width: 176px;
    height: 176px;
    border-radius: 50%;
    background: radial-gradient(circle at 50% 35%, #1E222A 0%, #121418 72%);
    box-shadow:
      0 0 0 1px rgba(255, 255, 255, 0.09),
      0 0 0 10px rgba(255, 255, 255, 0.02),
      0 20px 44px rgba(0, 0, 0, 0.7),
      inset 0 1px 1px rgba(255, 255, 255, 0.14);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    position: relative;
    transition: transform 0.2s ease, box-shadow 0.25s ease;
  }

  .theme-b .b-dial-btn.connected {
    box-shadow:
      0 0 0 1px rgba(52, 211, 153, 0.45),
      0 0 0 12px rgba(52, 211, 153, 0.06),
      0 24px 48px rgba(0, 0, 0, 0.8),
      inset 0 1px 2px rgba(52, 211, 153, 0.35);
  }

  .theme-b .b-dial-btn:active { transform: scale(0.96); }

  .theme-b .b-dial-state {
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.01em;
    color: #FFFFFF;
  }

  .theme-b .b-dial-sub {
    font-family: var(--font-mono);
    font-size: 13px;
    color: #34D399;
  }

  .theme-b .b-dial-btn:not(.connected) .b-dial-sub {
    color: #9CA3AF;
  }

  /* 节点与路由：一体式微光暗层模块 */
  .theme-b .b-panel {
    margin: 4px 18px 0;
    background: #14161B;
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: 18px;
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .theme-b .b-node-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    text-align: left;
  }

  .theme-b .b-node-name {
    font-size: 15px;
    font-weight: 600;
    color: #F9FAFB;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .theme-b .b-node-meta {
    font-size: 13px;
    color: #9CA3AF;
    margin-top: 2px;
  }

  .theme-b .b-ping-pill {
    font-family: var(--font-mono);
    font-size: 13px;
    font-weight: 600;
    color: #34D399;
    background: rgba(52, 211, 153, 0.12);
    border: 1px solid rgba(52, 211, 153, 0.22);
    padding: 5px 10px;
    border-radius: 8px;
    flex-shrink: 0;
  }

  .theme-b .b-seg {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    background: #0D0E11;
    border-radius: 10px;
    padding: 3px;
    border: 1px solid rgba(255,255,255,0.05);
  }

  .theme-b .b-seg-btn {
    height: 36px;
    border-radius: 7px;
    font-size: 13px;
    font-weight: 500;
    color: #9CA3AF;
  }

  .theme-b .b-seg-btn.active {
    background: #22262F;
    color: #FFFFFF;
    font-weight: 600;
  }

  /* 速率与流量遥测条 */
  .theme-b .b-telemetry {
    margin: 12px 18px 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .theme-b .b-tel-cell {
    background: #14161B;
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 14px;
    padding: 12px 14px;
  }

  .theme-b .b-tel-label {
    font-size: 12px;
    color: #9CA3AF;
  }

  .theme-b .b-tel-val {
    font-family: var(--font-mono);
    font-size: 18px;
    font-weight: 600;
    color: #F3F4F6;
    margin-top: 4px;
  }

  .theme-b .b-quota-bar {
    margin: 12px 18px 0;
    background: #14161B;
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 14px;
    padding: 12px 14px;
  }

  .theme-b .b-track {
    height: 5px;
    background: #232730;
    border-radius: 99px;
    margin: 8px 0 6px;
    overflow: hidden;
  }

  .theme-b .b-fill {
    height: 100%;
    width: 38%;
    background: #34D399;
    border-radius: 99px;
  }

  .theme-b .b-nav {
    margin-top: auto;
    border-top: 1px solid rgba(255, 255, 255, 0.07);
    padding: 10px 16px 22px;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    background: #0D0E11;
  }

  .theme-b .b-nav-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    color: #71717A;
  }

  .theme-b .b-nav-item.active {
    color: #34D399;
    font-weight: 600;
  }

  /* =====================================================================
     方向 C：晨雾雕塑 · Tactile Monolith
     设计语言：温润暖沙基底、整块雕塑感主控面板、古铜琥珀重点色、悬浮药丸导航
     ===================================================================== */
  .theme-c {
    background: #EFECE6;
    color: #1F1D1A;
  }

  .theme-c .c-topbar {
    padding: 20px 22px 12px;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .theme-c .c-brand {
    font-size: 18px;
    font-weight: 700;
    letter-spacing: -0.02em;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .theme-c .c-bell-btn {
    width: 38px;
    height: 38px;
    border-radius: 12px;
    background: #F8F6F2;
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    box-shadow: 0 2px 6px rgba(31, 29, 26, 0.05);
  }

  .theme-c .c-bell-dot {
    position: absolute;
    top: 9px;
    right: 9px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #B85028;
  }

  /* 整块雕塑主控单晶（连接状态 + 主控开关 + 节点选择融为一体） */
  .theme-c .c-monolith {
    margin: 4px 18px 0;
    background: #FAF8F5;
    border-radius: 28px;
    padding: 22px 20px 20px;
    box-shadow:
      0 14px 30px rgba(31, 29, 26, 0.07),
      inset 0 1px 0 rgba(255, 255, 255, 0.9);
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .theme-c .c-mono-top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
  }

  .theme-c .c-status-badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    font-weight: 600;
    color: #2E6F40;
    background: rgba(46, 111, 64, 0.10);
    padding: 4px 10px;
    border-radius: 999px;
  }

  .theme-c .c-status-badge.off {
    color: #6E6A63;
    background: rgba(110, 106, 99, 0.12);
  }

  .theme-c .c-hero-title {
    font-size: 28px;
    font-weight: 700;
    letter-spacing: -0.025em;
    margin-top: 10px;
  }

  .theme-c .c-hero-sub {
    font-family: var(--font-mono);
    font-size: 13px;
    color: #6E6A63;
    margin-top: 3px;
  }

  /* 实体拨动开关感主动作钮 */
  .theme-c .c-tactile-switch {
    width: 64px;
    height: 92px;
    border-radius: 22px;
    background: #EAE5DC;
    padding: 5px;
    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    box-shadow: inset 0 2px 5px rgba(31, 29, 26, 0.10);
    transition: background 0.2s ease;
    flex-shrink: 0;
  }

  .theme-c .c-tactile-switch.on {
    background: #B85028;
    justify-content: flex-end;
  }

  .theme-c .c-switch-cap {
    width: 54px;
    height: 46px;
    border-radius: 17px;
    background: #FFFFFF;
    box-shadow: 0 4px 10px rgba(0, 0, 0, 0.14);
    display: flex;
    align-items: center;
    justify-content: center;
    color: #1F1D1A;
  }

  /* 内部节点一体化槽位 */
  .theme-c .c-node-well {
    background: #F1EDE6;
    border-radius: 16px;
    padding: 13px 15px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    text-align: left;
  }

  .theme-c .c-node-label {
    font-size: 15px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .theme-c .c-lat-text {
    font-family: var(--font-mono);
    font-size: 14px;
    font-weight: 600;
    color: #2E6F40;
    flex-shrink: 0;
  }

  /* 路由分流：三枚独立触感按键 */
  .theme-c .c-route-row {
    margin: 16px 18px 0;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }

  .theme-c .c-pill-choice {
    height: 44px;
    border-radius: 14px;
    background: #F8F6F2;
    font-size: 14px;
    font-weight: 500;
    color: #5C5852;
    box-shadow: 0 2px 6px rgba(31, 29, 26, 0.04);
  }

  .theme-c .c-pill-choice.active {
    background: #1F1D1A;
    color: #FAF8F5;
    font-weight: 600;
  }

  /* 无边框排版数据区 */
  .theme-c .c-stats-area {
    margin: 20px 22px 0;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .theme-c .c-speed-pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
  }

  .theme-c .c-stat-caption {
    font-size: 13px;
    color: #6E6A63;
  }

  .theme-c .c-stat-figure {
    font-family: var(--font-mono);
    font-size: 20px;
    font-weight: 700;
    margin-top: 2px;
  }

  .theme-c .c-quota-track {
    height: 6px;
    background: #DFDBD2;
    border-radius: 99px;
    margin: 8px 0 6px;
    overflow: hidden;
  }

  .theme-c .c-quota-bar {
    height: 100%;
    width: 38%;
    background: #B85028;
    border-radius: 99px;
  }

  /* 悬浮药丸底座导航 */
  .theme-c .c-dock-wrap {
    margin-top: auto;
    padding: 12px 18px 22px;
  }

  .theme-c .c-floating-dock {
    background: #FAF8F5;
    border-radius: 22px;
    height: 62px;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    align-items: center;
    padding: 0 8px;
    box-shadow: 0 10px 28px rgba(31, 29, 26, 0.08);
  }

  .theme-c .c-dock-btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    font-size: 12px;
    font-weight: 500;
    color: #7A756D;
    height: 48px;
    border-radius: 16px;
  }

  .theme-c .c-dock-btn.active {
    color: #B85028;
    font-weight: 600;
    background: rgba(184, 80, 40, 0.08);
  }
</style>
</head>
<body>

  <!-- 评审控制栏（外围工具，不混入产品画面） -->
  <header class="review-bar">
    <div class="review-title">
      <span class="review-tag">美术方向评审</span>
      <span>Litchi 手机连接首页 · 三套独立视觉语言对比（点击画面内开关/路由可交互预览）</span>
    </div>
    <div class="review-actions">
      <button class="view-btn active" data-view="all">三稿并排对比</button>
      <button class="view-btn" data-view="a">放大查看 A（推荐）</button>
      <button class="view-btn" data-view="b">放大查看 B</button>
      <button class="view-btn" data-view="c">放大查看 C</button>
    </div>
  </header>

  <!-- 三稿并排画廊 -->
  <main class="gallery-stage" id="gallery">

    <!-- ==================== 方案 A：白瓷编排 ==================== -->
    <div class="concept-column" data-col="a">
      <div class="concept-caption">
        <div class="caption-head">
          <span class="caption-name">A · 白瓷编排（Editorial Porcelain）</span>
          <span class="recommend-pill">设计师推荐</span>
        </div>
        <p class="caption-desc">取消多层卡片框线，依靠高白画布、大字阶状态标题与发丝分割线确立呼吸感；右上角定制晶体动作块与底部轻量图标形成克制秩序。</p>
      </div>

      <section class="phone-shell theme-a" aria-label="方案A 白瓷编排">
        <div class="a-topbar">
          <div class="a-brand">
            <!-- 定制荔枝几何晶体品牌纹章 -->
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none">
              <path d="M12 2.5L19.5 7.2V16.8L12 21.5L4.5 16.8V7.2L12 2.5Z" fill="#D93848"/>
              <path d="M12 2.5L19.5 7.2L12 11.8L4.5 7.2L12 2.5Z" fill="#F06472"/>
              <path d="M12 11.8V21.5L4.5 16.8V7.2L12 11.8Z" fill="#B82534"/>
            </svg>
            <span>Litchi</span>
          </div>
          <button class="a-notice-pill" title="站点公告">
            <span class="a-notice-dot"></span>
            <span>香港专线扩容通知</span>
          </button>
        </div>

        <div class="a-hero">
          <div class="a-status-row">
            <div>
              <div class="a-big-state" id="a-state-text">已连接</div>
              <div class="a-timer">
                <span class="a-live-tag" id="a-badge-text">● 运行中</span>
                <span id="a-time-text">01:42:18</span>
              </div>
            </div>
            <!-- 定制连接动作晶体按钮 -->
            <button class="a-action-orb" id="a-power-btn" aria-label="切换连接状态">
              <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round">
                <path d="M12 3v8"/>
                <path d="M18.36 6.64a9 9 0 1 1-12.73 0"/>
              </svg>
              <span class="a-action-label" id="a-btn-label">断开</span>
            </button>
          </div>
        </div>

        <div class="a-hairline"></div>

        <button class="a-node-strip" aria-label="选择节点">
          <div style="min-width:0;flex:1;">
            <div class="a-eyebrow">当前线路 · 香港专线组</div>
            <div class="a-node-title">香港 · 葵涌 BGP 专线 01</div>
          </div>
          <div class="a-latency">
            <span>28 ms</span>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="2" stroke-linecap="round"><polyline points="9 18 15 12 9 6"/></svg>
          </div>
        </button>

        <div class="a-hairline"></div>

        <div class="a-route-section">
          <div class="a-eyebrow">流量路由策略</div>
          <div class="a-route-tabs" data-group="a-route">
            <button class="a-route-btn active">规则</button>
            <button class="a-route-btn">全局</button>
            <button class="a-route-btn">直连</button>
          </div>
        </div>

        <div class="a-hairline"></div>

        <div class="a-metrics">
          <div>
            <div class="a-eyebrow">下行速率</div>
            <div class="a-num-large" id="a-down">14.6 <span class="a-num-unit">MB/s</span></div>
          </div>
          <div>
            <div class="a-eyebrow">上行速率</div>
            <div class="a-num-large" id="a-up">1.84 <span class="a-num-unit">MB/s</span></div>
          </div>
        </div>

        <div class="a-quota">
          <div class="a-quota-head">
            <span style="font-weight:600;">剩余流量 218.4 GB</span>
            <span style="color:#71717A;font-size:13px;">共 350 GB</span>
          </div>
          <div class="a-bar-track"><div class="a-bar-fill"></div></div>
          <div class="a-quota-foot">
            <span>全场景标准版</span>
            <span>2027-02-28 到期</span>
          </div>
        </div>

        <nav class="a-nav" aria-label="主导航">
          <button class="a-nav-item active">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="2.5" fill="currentColor"/></svg>
            <span>连接</span>
          </button>
          <button class="a-nav-item">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/><path d="M11.5 3a17 17 0 0 0 0 18"/></svg>
            <span>节点</span>
          </button>
          <button class="a-nav-item">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><rect x="3" y="5" width="18" height="14" rx="3"/><path d="M3 10h18"/></svg>
            <span>套餐</span>
          </button>
          <button class="a-nav-item">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/></svg>
            <span>账户</span>
          </button>
        </nav>
      </section>
    </div>

    <!-- ==================== 方案 B：黑曜精密 ==================== -->
    <div class="concept-column" data-col="b">
      <div class="concept-caption">
        <div class="caption-head">
          <span class="caption-name">B · 黑曜精密（Obsidian Telemetry）</span>
        </div>
        <p class="caption-desc">深炭哑光层级配合中央光学精密旋钮表盘，以冷翠绿状态环与高对比等宽数据呈现专业网络仪表的沉稳质感。</p>
      </div>

      <section class="phone-shell theme-b" aria-label="方案B 黑曜精密">
        <div class="b-topbar">
          <div class="b-brand">
            <svg width="22" height="22" viewBox="0 0 24 24" fill="none">
              <circle cx="12" cy="12" r="9" stroke="#34D399" stroke-width="2"/>
              <circle cx="12" cy="12" r="4" fill="#34D399"/>
            </svg>
            <span>LITCHI</span>
          </div>
          <button class="b-notice-chip">
            <span style="width:6px;height:6px;border-radius:50%;background:#34D399;"></span>
            <span>公告 · 线路扩容</span>
          </button>
        </div>

        <div class="b-dial-stage">
          <button class="b-dial-btn connected" id="b-dial-btn" aria-label="切换连接">
            <!-- 精密刻度弧线 SVG -->
            <svg width="46" height="46" viewBox="0 0 48 48" fill="none">
              <circle cx="24" cy="24" r="19" stroke="rgba(255,255,255,0.12)" stroke-width="2" stroke-dasharray="3 4"/>
              <path d="M24 11v11" stroke="#34D399" stroke-width="2.6" stroke-linecap="round"/>
              <path d="M32.5 15.5a12 12 0 1 1-17 0" stroke="#34D399" stroke-width="2.6" stroke-linecap="round"/>
            </svg>
            <span class="b-dial-state" id="b-state-text">已连接</span>
            <span class="b-dial-sub" id="b-time-text">01:42:18</span>
          </button>
        </div>

        <div class="b-panel">
          <button class="b-node-row">
            <div style="min-width:0;flex:1;">
              <div class="b-node-name">香港 · 葵涌 BGP 专线 01</div>
              <div class="b-node-meta">点击切换节点 · 专线组</div>
            </div>
            <span class="b-ping-pill">28 ms</span>
          </button>

          <div class="b-seg" data-group="b-route">
            <button class="b-seg-btn active">规则</button>
            <button class="b-seg-btn">全局</button>
            <button class="b-seg-btn">直连</button>
          </div>
        </div>

        <div class="b-telemetry">
          <div class="b-tel-cell">
            <div class="b-tel-label">下行实时速率</div>
            <div class="b-tel-val" id="b-down">14.6 MB/s</div>
          </div>
          <div class="b-tel-cell">
            <div class="b-tel-label">上行实时速率</div>
            <div class="b-tel-val" id="b-up">1.84 MB/s</div>
          </div>
        </div>

        <div class="b-quota-bar">
          <div style="display:flex;justify-content:space-between;font-size:13px;">
            <span style="font-weight:600;">剩余 218.4 GB</span>
            <span style="color:#9CA3AF;">350 GB</span>
          </div>
          <div class="b-track"><div class="b-fill"></div></div>
          <div style="display:flex;justify-content:space-between;font-size:12px;color:#9CA3AF;">
            <span>全场景标准版</span>
            <span>2027-02-28 到期</span>
          </div>
        </div>

        <nav class="b-nav" aria-label="主导航">
          <button class="b-nav-item active">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>
            <span>连接</span>
          </button>
          <button class="b-nav-item">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/></svg>
            <span>节点</span>
          </button>
          <button class="b-nav-item">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><rect x="3" y="5" width="18" height="14" rx="3"/><path d="M3 10h18"/></svg>
            <span>套餐</span>
          </button>
          <button class="b-nav-item">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/></svg>
            <span>账户</span>
          </button>
        </nav>
      </section>
    </div>

    <!-- ==================== 方案 C：晨雾雕塑 ==================== -->
    <div class="concept-column" data-col="c">
      <div class="concept-caption">
        <div class="caption-head">
          <span class="caption-name">C · 晨雾雕塑（Tactile Monolith）</span>
        </div>
        <p class="caption-desc">温润暖沙基底上放置一块一体化雕塑主控面板，将实体拨动开关、状态标识与当前节点合而为一，搭配底部悬浮药丸导航。</p>
      </div>

      <section class="phone-shell theme-c" aria-label="方案C 晨雾雕塑">
        <div class="c-topbar">
          <div class="c-brand">
            <svg width="22" height="22" viewBox="0 0 24 24" fill="none">
              <rect x="3" y="3" width="18" height="18" rx="6" fill="#B85028"/>
              <circle cx="12" cy="12" r="4" fill="#FAF8F5"/>
            </svg>
            <span>Litchi</span>
          </div>
          <button class="c-bell-btn" aria-label="站点公告">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#1F1D1A" stroke-width="2" stroke-linecap="round"><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/></svg>
            <span class="c-bell-dot"></span>
          </button>
        </div>

        <!-- 一体化雕塑主控单晶 -->
        <div class="c-monolith">
          <div class="c-mono-top">
            <div>
              <span class="c-status-badge" id="c-badge">● 已建立连接</span>
              <div class="c-hero-title" id="c-state-text">已连接</div>
              <div class="c-hero-sub" id="c-time-text">持续时长 01:42:18</div>
            </div>
            <!-- 实体拨动开关 -->
            <button class="c-tactile-switch on" id="c-switch-btn" aria-label="切换连接">
              <div class="c-switch-cap">
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M12 3v8"/><path d="M18.36 6.64a9 9 0 1 1-12.73 0"/></svg>
              </div>
            </button>
          </div>

          <button class="c-node-well">
            <div style="min-width:0;flex:1;">
              <div style="font-size:12px;color:#6E6A63;margin-bottom:2px;">当前节点 · 点击切换</div>
              <div class="c-node-label">香港 · 葵涌 BGP 专线 01</div>
            </div>
            <span class="c-lat-text">28 ms ›</span>
          </button>
        </div>

        <!-- 三枚独立触感路由按键 -->
        <div class="c-route-row" data-group="c-route">
          <button class="c-pill-choice active">规则</button>
          <button class="c-pill-choice">全局</button>
          <button class="c-pill-choice">直连</button>
        </div>

        <!-- 无框排版数据区 -->
        <div class="c-stats-area">
          <div class="c-speed-pair">
            <div>
              <div class="c-stat-caption">下行实时速率</div>
              <div class="c-stat-figure" id="c-down">14.6 MB/s</div>
            </div>
            <div>
              <div class="c-stat-caption">上行实时速率</div>
              <div class="c-stat-figure" id="c-up">1.84 MB/s</div>
            </div>
          </div>

          <div>
            <div style="display:flex;justify-content:space-between;font-size:14px;">
              <span style="font-weight:600;">剩余流量 218.4 GB</span>
              <span style="color:#6E6A63;">350 GB</span>
            </div>
            <div class="c-quota-track"><div class="c-quota-bar"></div></div>
            <div style="display:flex;justify-content:space-between;font-size:12px;color:#6E6A63;">
              <span>全场景标准版</span>
              <span>有效期至 2027-02-28</span>
            </div>
          </div>
        </div>

        <!-- 悬浮药丸导航 -->
        <div class="c-dock-wrap">
          <nav class="c-floating-dock" aria-label="主导航">
            <button class="c-dock-btn active">
              <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="2.5" fill="currentColor"/></svg>
              <span>连接</span>
            </button>
            <button class="c-dock-btn">
              <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/></svg>
              <span>节点</span>
            </button>
            <button class="c-dock-btn">
              <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><rect x="3" y="5" width="18" height="14" rx="3"/><path d="M3 10h18"/></svg>
              <span>套餐</span>
            </button>
            <button class="c-dock-btn">
              <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/></svg>
              <span>账户</span>
            </button>
          </nav>
        </div>
      </section>
    </div>

  </main>

<script>
(function() {
  // 评审视角切换（并排 / 单稿放大）
  const viewBtns = document.querySelectorAll('.view-btn');
  const cols = document.querySelectorAll('.concept-column');
  const gallery = document.getElementById('gallery');

  viewBtns.forEach(btn => {
    btn.addEventListener('click', () => {
      viewBtns.forEach(b => b.classList.remove('active'));
      btn.classList.add('active');
      const v = btn.dataset.view;

      if (v === 'all') {
        gallery.classList.remove('zoom-mode');
        cols.forEach(c => { c.classList.remove('hidden', 'zoomed'); });
      } else {
        gallery.classList.add('zoom-mode');
        cols.forEach(c => {
          if (c.dataset.col === v) {
            c.classList.remove('hidden');
            c.classList.add('zoomed');
          } else {
            c.classList.add('hidden');
            c.classList.remove('zoomed');
          }
        });
      }
    });
  });

  // 路由分段控件轻量交互
  document.querySelectorAll('[data-group]').forEach(group => {
    group.addEventListener('click', e => {
      const btn = e.target.closest('button');
      if (!btn) return;
      group.querySelectorAll('button').forEach(b => b.classList.remove('active'));
      btn.classList.add('active');
    });
  });

  // 方案 A 开关演示
  let stateA = true;
  document.getElementById('a-power-btn').addEventListener('click', function() {
    stateA = !stateA;
    this.classList.toggle('is-off', !stateA);
    document.getElementById('a-state-text').textContent = stateA ? '已连接' : '未连接';
    document.getElementById('a-badge-text').textContent = stateA ? '● 运行中' : '○ 已断开';
    document.getElementById('a-badge-text').style.color = stateA ? '#15803D' : '#71717A';
    document.getElementById('a-time-text').textContent = stateA ? '01:42:18' : '点击右侧连接';
    document.getElementById('a-btn-label').textContent = stateA ? '断开' : '连接';
    document.getElementById('a-down').innerHTML = stateA ? '14.6 <span class="a-num-unit">MB/s</span>' : '0.00 <span class="a-num-unit">KB/s</span>';
    document.getElementById('a-up').innerHTML = stateA ? '1.84 <span class="a-num-unit">MB/s</span>' : '0.00 <span class="a-num-unit">KB/s</span>';
  });

  // 方案 B 旋钮表盘演示
  let stateB = true;
  document.getElementById('b-dial-btn').addEventListener('click', function() {
    stateB = !stateB;
    this.classList.toggle('connected', stateB);
    document.getElementById('b-state-text').textContent = stateB ? '已连接' : '未连接';
    document.getElementById('b-time-text').textContent = stateB ? '01:42:18' : '点击建立连接';
    document.getElementById('b-down').textContent = stateB ? '14.6 MB/s' : '0.00 KB/s';
    document.getElementById('b-up').textContent = stateB ? '1.84 MB/s' : '0.00 KB/s';
  });

  // 方案 C 实体拨动开关演示
  let stateC = true;
  document.getElementById('c-switch-btn').addEventListener('click', function() {
    stateC = !stateC;
    this.classList.toggle('on', stateC);
    const badge = document.getElementById('c-badge');
    badge.classList.toggle('off', !stateC);
    badge.textContent = stateC ? '● 已建立连接' : '○ 连接已断开';
    document.getElementById('c-state-text').textContent = stateC ? '已连接' : '未连接';
    document.getElementById('c-time-text').textContent = stateC ? '持续时长 01:42:18' : '拨动开关以连接';
    document.getElementById('c-down').textContent = stateC ? '14.6 MB/s' : '0.00 KB/s';
    document.getElementById('c-up').textContent = stateC ? '1.84 MB/s' : '0.00 KB/s';
  });
})();
</script>
</body>
</html>
