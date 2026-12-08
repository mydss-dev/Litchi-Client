1. 路线选择与跨端统一边界

明确推荐：路线 B（以 Litchi 珊瑚色为统一品牌内核，客户端建立优雅新设计，网页端后续逐步对齐）。

品牌一致性与辨识度：当前网页端（xboard-user）直接采用系统级 iOS 蓝（#007AFF / #0A84FF），在同类面板产品中完全没有品牌记忆点；而客户端的 V3Palette 已经确立了荔枝珊瑚（#F25E48 / #FF8A72）与暖白中性阶梯，且 2026-11-25 已确认的 account.html / plans.html 也基于暖白 + 浅珊瑚。以珊瑚色为单一品牌主色，才能让 Litchi 形成独立识别。

使用体验与交互分工：路线 B 允许客户端针对网络代理工具的高频操作（连接开关、节点延迟测速、分段模式切换）采用桌面工作台与移动底部导航（Crystal Dock）的专属架构，同时彻底厘清“品牌色（珊瑚）= 焦点/品牌主动作”与“功能绿（#16A75F / #3FD68C）= 仅限已连接/在线状态”的语义边界。

迁移成本与历史兼容：客户端底层 V3Palette、V3Radius、V3Motion 已具备完整的 Token 骨架，无需推翻重来；只需在现有架构上修正组件层级与已确认模板的对齐偏差。相比路线 A（客户端退回平庸 iOS 蓝，作废已确认的珊瑚色账户/套餐稿，迁移成本最高）和路线 C（两端割裂，维护双套设计资产），路线 B 综合成本最低、收益最高。

跨端统一 vs 平台专属边界：

必须跨端统一：品牌主色（荔枝珊瑚）、语义色板（连接绿/警告琥珀/危险红）、中性色明度阶梯、4 级圆角比例体系、数字等宽对齐（tabular-nums）、Lucide 线性图标族（统一 1.75px 描边）、以及克制的动效时长（180ms / 320ms）。

保持平台专属：导航结构（手机底部 4 Tab 悬浮 Dock vs 桌面左侧 68dp 图标轨 + 独立连接工作台）、网页端采用平铺多栏数据网格（ios-stat-grid）、移动端采用单列卡片流与二级页顶部返回栏。

2. 客户端现状最值得改的 5 个具体问题（按优先级排序）

[P0] 套餐页（light/02_shop & dark/02_shop）价格与推荐标签布局偏离已确认的 V15 基准

现状位置：合图第 1、2 行第 3 列 shop 页面卡片顶部。当前价格（¥12.80）被放在卡片标题下方左侧，且周期选择胶囊横跨整行，导致不同套餐标题换行或权益行数不同时，价格基准线上下浮动；同时右上角状态标签混用了绿色背景。

新提案/修正：严格恢复已确认的 plans.html 规范——卡片标题与副标题居左，放大价格固定锁定在卡片右上角同一水平坐标；若存在“推荐”标识，置于卡片内右上角独立徽章位，不挤压标题与价格；周期胶囊仅渲染后台实际配置的周期，切换后同步刷新右上角价格。

[P0] 语义色混用：绿色与珊瑚色职责边界模糊（dashboard / nodes / shop）

现状位置：light/00_dashboard 底部主按钮为实心绿色（✓ 已连接），同时顶部状态胶囊、测速图标也大量使用绿色；light/02_shop 卡片右上角徽章使用绿色，而底部购买按钮为珊瑚色；light/01_nodes 选中节点的边框与背景同时叠加了浅绿与浅珊瑚。

新提案：绿色严格收窄为“客观网络连通/在线指标”（如 已连接 指示灯、低延迟 42ms 文本）；所有用户主动操作与选中态（如“立即购买”按钮、未连接时的主控按钮、当前选中节点高亮边框、当前 Tab 激活态）统一归属 lychee 珊瑚色或中性高亮。

[P1] 连接页（light/00_dashboard & dark/00_dashboard）首屏信息过载且主控按钮视觉重心下沉

现状位置：合图第 1 列。首屏从上到下堆叠了：公告横幅 → 连接状态卡（含模式切换胶囊）→ 实时上下行速率双卡 → 当前节点选择器 → 巨大的绿色主按钮 → 底部流量/到期双栏，共 6 个独立视觉区块，导致 360×780 视口下主按钮被挤到屏幕下方 70% 处，且卡片间距与内边距过于局促。

新提案：合并“连接主控 + 模式切换”为顶部核心状态卡（主控按钮置于首屏视觉黄金区 35%~45% 高度处），将实时速率与剩余流量整合为紧凑的 2×2 指标网格，减少冗余嵌套卡片边框。

[P1] 我的页（light/03_account & dark/03_account）信息层级与已确认 account.html 存在偏移

现状位置：合图第 4 列。当前顶部用户信息卡下方直接插了一张独立的“邀请好友”推广卡片，把核心的“账户服务列表（订单/流量/工单/设置）”挤到了屏幕下半部分，且缺少已确认模板中的“我的钱包/余额”显性入口与服务排序。

新提案（需与用户确认后对齐）：按 account.html 基准重构为三段式垂直结构：① 用户身份卡（头像、邮箱、账户管理入口）→ ② 当前订阅概览卡（套餐名、到期时间、续费/购买快捷按钮）→ ③ 分组服务列表（严格按：我的钱包 → 订单记录 → 流量用量 → 工单支持 → 邀请好友 → 应用设置 排序）。

[P2] 深色模式卡片边框与对比度层次发闷（dark/00_dashboard ~ dark/04_settings）

现状位置：合图第 2 行与第 4 行所有深色页面。深色模式下 surface（#14181F）与 canvas（#0B0E11）明度差仅为 5%，且 hairline（0x0DFFFFFF，5% 透明度白线）在普通显示器上几乎不可见，导致多卡片页面（如 dark/04_settings 设置页）各个分组融成一片黑块，缺乏边界锚点。

新提案：保持阶梯式深色背景不纯黑的原则，将深色 surface 微调提升至 #161B22，surfaceRaised 提升至 #1F2630，并将卡片描边 line 提升至 #2B323D（或 12% 白线），确保非文字控件边界对比度稳定达标。

3. 设计系统规范与 Flutter 映射
3.1 色彩 Token（HEX 映射至 V3Palette）
语义角色	V3Palette 字段	Light HEX	Dark HEX	对比度与使用约束
页面画布底层	canvas	#F7F8FA	#0B0E11	页面最底层背景（L0）
标准卡片底色	surface	#FFFFFF	#161B22	L1 卡片容器，移动端不透明
抬升控件/输入框	surfaceRaised	#F2F4F7	#1F2630	L2 分段滑轨底槽、搜索框
工作台 Hero 底色	hero	#ECEFF4	#080A0D	桌面端主连接工作台底板
主文字	ink	#17191E	#F0F2F5	对比度 ≥ 13:1
次要说明文字	inkMuted	#5B626E	#9EA6B2	对比度 ≥ 5.2:1（满足 AA 4.5:1）
常规分割线/描边	line	#E4E7EC	#2B323D	卡片 1px 外描边与列表分割线
品牌主色（珊瑚）	lychee	#F25E48	#FF8A72	主操作按钮填充、激活指示器
珊瑚浅底	lycheeSoft	#FFF0ED	#36201C	选中行底色、推荐徽章底色
珊瑚文字安全色	lycheeInk	#B83521	#FF9B87	浅底上的珊瑚文字（对比度 ≥ 4.8:1）
连接/在线成功色	success	#16A75F	#3FD68C	仅限已连接状态、节点在线延迟
成功文字安全色	successInk	#0A6E3B	#3FD68C	状态标签文字（对比度 ≥ 5.5:1）
警告色	warning	#C27815	#F1BD59	即将到期、流量 ≥ 85% 预警
危险/断开/错误	danger	#D93025	#F2555A	连接失败、订单取消、退出登录
珊瑚按钮上文字	onLychee	#FFFFFF	#121417	Light 配纯白（需加粗），Dark 配深炭黑（对比度 7.8:1）

工程映射说明：V3Palette.light 与 V3Palette.dark 现有字段名完全保留，仅需更新上述 6 个微调后的 HEX 常量（surface、surfaceRaised、line、lycheeInk、onLychee），无需修改任何 Widget 的引用签名。

3.2 文字层级、间距、圆角、描边与动效

文字层级（V3Theme.textTheme）：

页面大标题（headlineLarge）：24px / 行高 32px / 字重 700 / 字距 -0.02em

卡片主标题（titleLarge）：16px / 行高 22px / 字重 700

列表主标题（titleMedium）：14px / 行高 20px / 字重 600

正文与说明（bodyMedium / bodySmall）：13px（行高 18px）/ 12px（行高 16px），字重 400

核心数字/价格（displayMedium）：28px~32px / 行高 1.1 / 字重 800，强制启用 FontFeature.tabularFigures()（CSS font-variant-numeric: tabular-nums）。

间距栅格（4dp 基准）：页面外边距 16dp（手机）/ 24dp（桌面）；卡片内边距 16dp（常规）/ 20dp（大卡片）；卡片垂直间距 12dp（手机）/ 16dp（桌面）；主控按钮与触控行最小高度 48dp（次要图标按钮不小于 44×44dp）。

圆角映射（V3Radius）：

V3Radius.glyph = 4（延迟信号条、微标）

V3Radius.control = 12（状态徽章、筛选标签、小图标底框）

V3Radius.field = 16（主按钮、输入框、分段控制器滑块）

V3Radius.card = 22（所有标准信息卡片、节点行、套餐卡）

V3Radius.panel = 28（底部弹窗 Sheet、对话框、桌面玻璃侧边轨）

底部悬浮 Crystal Dock 保持既有 32dp 全胶囊圆角（不重做）。

描边与阴影：所有卡片统一使用 1px solid V3Palette.line；Light 模式卡片叠加轻量双层阴影 0 1px 2px rgba(23,25,30,0.04), 0 6px 16px -4px rgba(23,25,30,0.06)；Dark 模式禁用大面积扩散阴影（避免脏灰光晕），仅保留 1px solid #2B323D 清晰边界。

图标与动效（V3Motion）：全端统一使用 Lucide 线性图标（主内容区 20×20dp，底部 Dock 与桌面轨 22×22dp，线宽 1.75px）。过渡遵循 V3Motion.fast（180ms，悬停/选中变色）与 V3Motion.medium（320ms，滑块/弹层），并监听 MediaQuery.maybeDisableAnimationsOf(context) 在系统开启减少动效时直接归零。

4. 核心页面布局与桌面端适配逻辑
4.1 移动端四主屏布局（基准视口 360×800dp ~ 390×844dp）

连接页（Dashboard）：

顶部栏：左侧品牌标识 Litchi + 轻量公告条（单行截断，点击展开）。

核心连接卡（首屏焦点）：顶部连接状态徽章（未连接灰 / 连接中珊瑚脉冲 / 已连接绿）+ 代理模式分段器（规则 / 全局）；中部当前选中节点胶囊（国旗 + 节点名 + 实时延迟，点击直达节点页或弹出选择器）；底部 52dp 全宽主控按钮（未连接为珊瑚底白字“一键连接”，已连接为浅绿描边或深绿确认态“已连接 · 点击断开”）。

订阅与速率双列卡：左侧显示剩余流量与进度条，右侧显示实时下行/上行速率。

节点页（Nodes）：

顶部固定区：页面标题“选择节点” + 右侧一键测速图标按钮（44×44dp）；下方搜索框（44dp 高）+ 区域/分组横向筛选胶囊（全部 / 自动选择 / 香港 / 日本 / 新加坡等）。

节点列表：顶部置顶“自动选择（延迟最低）”独立卡片；下方分组列表每行高度 58dp，左侧国旗+名称+协议标签，右侧延迟数值（<80ms 绿色、80~180ms 琥珀色、超时红色），当前选中行使用 lycheeSoft 底色 + 1.5px solid lychee 边框 + 珊瑚勾选图标。

套餐页（Shop，对齐 V15 已确认稿）：

顶部筛选器：全宽分段滑轨「全部 / 周期性 / 一次性」。

套餐卡片：右上角内嵌“推荐”标签（仅当后台字段明确为推荐时显示，不自造算法）；主行左侧为套餐名称与核心规格胶囊（流量、设备数），右侧固定对齐放大价格（28px）与周期单位；周期套餐渲染后台实际配置的周期切换胶囊；下方为真实权益列表；底部全宽珊瑚主按钮（周期套餐显示“立即订阅”，一次性套餐仅保留唯一“立即购买”按钮）。

我的页（Account，对齐 account.html 已确认稿）：

身份信息卡：左侧 48dp 圆形头像 + 账号邮箱/昵称，右侧“管理账户”箭头按钮。

当前订阅卡：显示当前套餐名、到期日期与剩余流量进度条；若无套餐则显示引导购买按钮。

账户服务分组列表（单行 54dp）：严格按 我的钱包（余额） → 订单记录 → 流量用量 → 工单支持 → 邀请好友 → 应用设置 顺序排列（按后端功能开关动态显隐）。

底部悬浮 Crystal Dock（4 Tab：连接 / 节点 / 套餐 / 我的）；进入上述二级页面时隐藏底部 Dock，顶部显示原生返回栏。

4.2 Windows 桌面端适配逻辑（未实机验证的响应式设计规范）

注：以下为面向 Windows 窗口尺寸的布局设计规范，需在实施后进行真机高 DPI 与键鼠焦点验收。

导航骨架：左侧固定 68dp 垂直图标轨（V3NavPlacement.desktopRail），顶部品牌标，中部 8 个核心入口（连接、节点、套餐、订单、流量、邀请、工单、设置）带 180ms 悬停 Tooltip，底部固定个人头像入口；右侧为独立内容工作区，禁止将手机底部 Tab 栏直接拉宽。

900×700（紧凑桌面窗口）：

主连接页采用 左右双栏工作台（340px + 自适应剩余宽度，间距 16px）：左栏放置“连接主控面板 + 代理模式 + 当前节点快捷切换 + 订阅流量摘要”；右栏直接内嵌“快捷节点列表（支持搜索与一键测速切换）”，无需频繁跳转页面。

套餐页与节点页采用 2 列等宽网格（minmax(280px, 1fr)）。

1280×800（标准宽屏窗口）：

内容区最大宽度限制为 1160px 居中，避免超宽屏下视线跨度过大。

主连接页扩展为 三区工作台：左栏（360px）主控连接器与订阅概览；中栏（自适应）内嵌节点快速选择与分组筛选；右栏（300px）实时流量速率曲线与公告通知卡片。

套餐页自动扩展为 3 列网格，所有卡片底部购买按钮通过 Flex 布局自动底对齐。

5. 异常状态、边界处理与文案规范

连接生命周期状态：

连接中（Connecting）：主按钮禁用防连点，文案变为“正在连接…”，左侧显示 16dp 旋转指示器（减少动效模式下显示静态沙漏图标），状态胶囊变为珊瑚浅底。

已连接（Connected）：状态胶囊切换为 successSoft 浅绿底 + successInk 深绿字“已连接”，主控按钮切换为安全断开样式（清晰标注“断开连接”），并开始计时与速率跳动。

连接失败（Failed）：主控按钮恢复珊瑚色“重新连接”，按钮下方内嵌一行 danger 提示条（显示具体错误码或“节点握手超时，请尝试切换节点”），不弹出阻塞式模态框。

无套餐/已到期（No Plan / Expired）：连接主控按钮置灰并引导为“选购套餐以开始连接”，点击直接跳转套餐页。

节点列表边界：加载中显示 4 行骨架屏占位；空结果（搜索无匹配）显示居中图标与“未找到匹配节点”+“清空筛选”按钮；测速/拉取失败显示顶部轻量重试条，保留本地缓存节点可用。

套餐下单与待支付：点击购买后进入订单确认/支付弹层；若存在未支付订单，在套餐页顶部展示轻量状态条（“您有一笔待支付订单” +“去支付 / 取消”），避免重复下单冲突。

长名称与大字体（1.3× / 1.5× 系统缩放）：

节点名称、邮箱地址统一限制单行 TextOverflow.ellipsis（超出省略），但套餐页右侧价格与周期数字禁止缩放截断（maxLines: 1, softWrap: false），左侧标题自动折行（最多 2 行）避让。

1.5× 字体下，所有横向胶囊按钮组自动允许横向滚动或折行，取消固定高度约束（改用 minHeight: 48dp + 垂直内边距）。

文案红线：严禁出现“永远安全”“零日志”“全球最快”“100% 稳定”等无法实证的绝对化宣传词；统一使用“低延迟优选”“多区域线路”“连接已加密”等客观功能描述。

6. 资料缺口清单（如需进一步核对）

当前附件已足以支撑首轮视觉定调与核心原型评审；进入正式 Flutter 编码实施前，仅需按需补充以下 3 处具体文件（无需整个仓库）：

design/approved/2026-11-25/account.html 与 plans.html（共 2 个文件）：用于核对历史认可稿中的精确字段标签与交互细节，确保零无声偏离。

lib/v3/pages/v3_dashboard_page.dart 与 lib/v3/ui/v3_bottom_dock.dart（共 2 个文件）：用于确认现有连接状态机枚举名与 Crystal Dock 高度/安全区参数。

assets/images/app_icon.png（1 个文件）：用于桌面端侧边轨顶部与登录页品牌徽标的真实图形还原。

7. 可运行单文件交互原型（无远程 CDN 依赖）

保存下方代码为 litchi_ui_prototype.html 并在浏览器打开，即可直接切换 浅色/深色模式、手机四主屏（连接/节点/套餐/我的）、连接状态模拟（未连接/连接中/已连接/失败） 以及 Windows 桌面连接工作台（支持 900×700 与 1280×800 视口切换）。

HTML
<!DOCTYPE html>
<html lang="zh-CN" data-theme="light">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Litchi 客户端 UI/UX 路线 B 交互原型（演示数据）</title>
<style>
  :root {
    /* V3Palette.light 映射 */
    --canvas: #F7F8FA;
    --surface: #FFFFFF;
    --surface-raised: #F2F4F7;
    --hero: #ECEFF4;
    --ink: #17191E;
    --ink-muted: #5B626E;
    --line: #E4E7EC;
    --lychee: #F25E48;
    --lychee-hover: #E04D37;
    --lychee-soft: #FFF0ED;
    --lychee-ink: #B83521;
    --on-lychee: #FFFFFF;
    --success: #16A75F;
    --success-soft: #E8F8F0;
    --success-ink: #0A6E3B;
    --warning: #C27815;
    --warning-soft: #FEF5E7;
    --warning-ink: #8A5000;
    --danger: #D93025;
    --danger-soft: #FDECEA;
    --danger-ink: #A82219;
    --shadow-card: 0 1px 2px rgba(23,25,30,0.04), 0 6px 16px -4px rgba(23,25,30,0.06);
    --shadow-float: 0 12px 32px -6px rgba(23,25,30,0.14);

    /* V3Radius */
    --r-glyph: 4px;
    --r-control: 12px;
    --r-field: 16px;
    --r-card: 22px;
    --r-panel: 28px;
    --r-dock: 32px;

    /* V3Motion */
    --t-fast: 180ms;
    --t-med: 320ms;
    --ease: cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  html[data-theme="dark"] {
    /* V3Palette.dark 映射 */
    --canvas: #0B0E11;
    --surface: #161B22;
    --surface-raised: #1F2630;
    --hero: #080A0D;
    --ink: #F0F2F5;
    --ink-muted: #9EA6B2;
    --line: #2B323D;
    --lychee: #FF8A72;
    --lychee-hover: #FF9C87;
    --lychee-soft: #36201C;
    --lychee-ink: #FF9B87;
    --on-lychee: #121417;
    --success: #3FD68C;
    --success-soft: #133124;
    --success-ink: #3FD68C;
    --warning: #F1BD59;
    --warning-soft: #332712;
    --warning-ink: #F1BD59;
    --danger: #F2555A;
    --danger-soft: #361719;
    --danger-ink: #FF8A8E;
    --shadow-card: none;
    --shadow-float: 0 12px 32px rgba(0,0,0,0.65);
  }

  * { box-sizing: border-box; margin: 0; padding: 0; -webkit-tap-highlight-color: transparent; }
  body {
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI Variable", "PingFang SC", "Microsoft YaHei UI", sans-serif;
    background: #1E2229;
    color: var(--ink);
    font-variant-numeric: tabular-nums;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }

  /* 顶部评审控制台 */
  .review-bar {
    background: #12151A;
    color: #F0F2F5;
    padding: 12px 20px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    border-bottom: 1px solid #2B323D;
    position: sticky;
    top: 0;
    z-index: 100;
  }
  .review-title { display: flex; align-items: center; gap: 10px; font-size: 14px; font-weight: 700; }
  .review-badge {
    font-size: 11px; padding: 2px 8px; border-radius: 6px;
    background: rgba(242,94,72,0.2); color: #FF8A72; font-weight: 600;
  }
  .review-controls { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .ctrl-group {
    display: inline-flex; background: #1D222B; padding: 3px; border-radius: 10px; border: 1px solid #2E3643;
  }
  .ctrl-btn {
    border: none; background: transparent; color: #9EA6B2; font-size: 12px; font-weight: 600;
    padding: 6px 12px; border-radius: 7px; cursor: pointer; transition: all var(--t-fast) var(--ease);
  }
  .ctrl-btn.active { background: #F25E48; color: #FFFFFF; }
  .ctrl-btn:hover:not(.active) { color: #FFFFFF; }

  /* 预览舞台 */
  .stage {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px 16px 40px;
    overflow: auto;
  }

  /* 通用组件样式 */
  .card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-card);
    box-shadow: var(--shadow-card);
    padding: 16px;
    transition: background var(--t-fast) var(--ease), border-color var(--t-fast) var(--ease);
  }
  .pill {
    display: inline-flex; align-items: center; gap: 6px;
    padding: 4px 10px; border-radius: 99px; font-size: 12px; font-weight: 700;
  }
  .pill-neutral { background: var(--surface-raised); color: var(--ink-muted); }
  .pill-lychee { background: var(--lychee-soft); color: var(--lychee-ink); }
  .pill-success { background: var(--success-soft); color: var(--success-ink); }
  .pill-warning { background: var(--warning-soft); color: var(--warning-ink); }
  .pill-danger { background: var(--danger-soft); color: var(--danger-ink); }

  .dot { width: 7px; height: 7px; border-radius: 50%; background: currentColor; }
  .dot.pulse { animation: pulse 1.4s infinite; }
  @keyframes pulse { 0%,100% { opacity: 1; transform: scale(1); } 50% { opacity: 0.4; transform: scale(0.8); } }

  .seg-track {
    display: flex; background: var(--surface-raised); padding: 3px;
    border-radius: var(--r-field); border: 1px solid var(--line);
  }
  .seg-item {
    flex: 1; border: none; background: transparent; color: var(--ink-muted);
    font-size: 12px; font-weight: 700; padding: 8px 10px; border-radius: 13px;
    cursor: pointer; transition: all var(--t-fast) var(--ease);
  }
  .seg-item.active {
    background: var(--surface); color: var(--ink);
    box-shadow: 0 1px 3px rgba(0,0,0,0.08);
  }

  .btn-primary {
    width: 100%; min-height: 48px; border: none; border-radius: var(--r-field);
    background: var(--lychee); color: var(--on-lychee);
    font-size: 15px; font-weight: 700; cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center; gap: 8px;
    transition: all var(--t-fast) var(--ease);
  }
  .btn-primary:hover { background: var(--lychee-hover); }
  .btn-primary:active { transform: scale(0.985); }
  .btn-primary.is-connected {
    background: var(--success-soft); color: var(--success-ink);
    border: 1.5px solid var(--success);
  }
  .btn-primary.is-connecting { opacity: 0.78; cursor: wait; }

  .btn-secondary {
    min-height: 44px; padding: 0 14px; border-radius: var(--r-field);
    background: var(--surface-raised); color: var(--ink);
    border: 1px solid var(--line); font-size: 13px; font-weight: 600;
    cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: 6px;
  }

  .icon-btn {
    width: 44px; height: 44px; border-radius: var(--r-control);
    background: var(--surface-raised); border: 1px solid var(--line);
    color: var(--ink); display: inline-flex; align-items: center; justify-content: center;
    cursor: pointer; flex-shrink: 0;
  }

  /* ================= 手机端外框 (375x812) ================= */
  .phone-frame {
    width: 375px;
    height: 812px;
    background: var(--canvas);
    border-radius: 42px;
    border: 8px solid #2C313A;
    box-shadow: 0 24px 60px rgba(0,0,0,0.45);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    position: relative;
  }
  .phone-statusbar {
    height: 36px; padding: 10px 22px 0;
    display: flex; justify-content: space-between; align-items: center;
    font-size: 12px; font-weight: 700; color: var(--ink); flex-shrink: 0;
  }
  .phone-scroll {
    flex: 1; overflow-y: auto; padding: 12px 16px 96px;
    display: flex; flex-direction: column; gap: 12px;
  }
  .phone-scroll::-webkit-scrollbar { width: 0; }

  .page-header {
    display: flex; align-items: center; justify-content: space-between; min-height: 40px;
  }
  .page-title { font-size: 22px; font-weight: 800; letter-spacing: -0.02em; }

  /* Crystal Dock 底部悬浮导航 */
  .crystal-dock-wrap {
    position: absolute; bottom: 14px; left: 16px; right: 16px; z-index: 20;
  }
  .crystal-dock {
    height: 62px; border-radius: var(--r-dock);
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--shadow-float);
    display: flex; align-items: center; justify-content: space-around; padding: 0 8px;
  }
  .dock-tab {
    flex: 1; height: 48px; border: none; background: transparent;
    border-radius: 24px; color: var(--ink-muted);
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 3px;
    font-size: 10px; font-weight: 700; cursor: pointer;
    transition: all var(--t-fast) var(--ease);
  }
  .dock-tab.active {
    background: var(--lychee-soft); color: var(--lychee-ink);
  }

  /* 节点行 */
  .node-row {
    display: flex; align-items: center; justify-content: space-between; gap: 12px;
    padding: 13px 14px; border-radius: var(--r-card);
    background: var(--surface); border: 1px solid var(--line);
    cursor: pointer; transition: all var(--t-fast) var(--ease);
  }
  .node-row.selected {
    background: var(--lychee-soft);
    border: 1.5px solid var(--lychee);
  }
  .node-left { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .flag-box {
    width: 34px; height: 34px; border-radius: var(--r-control);
    background: var(--surface-raised); display: flex; align-items: center; justify-content: center;
    font-size: 16px; flex-shrink: 0;
  }
  .node-name { font-size: 14px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .node-sub { font-size: 11px; color: var(--ink-muted); margin-top: 2px; }
  .latency { font-size: 12px; font-weight: 700; flex-shrink: 0; }
  .lat-good { color: var(--success-ink); }
  .lat-warn { color: var(--warning-ink); }

  /* 套餐卡片 (严格对齐 V15 右侧固定大价格) */
  .plan-card { position: relative; display: flex; flex-direction: column; gap: 12px; }
  .plan-badge-rec {
    position: absolute; top: 0; right: 18px;
    background: var(--lychee); color: var(--on-lychee);
    font-size: 10px; font-weight: 800; padding: 3px 10px;
    border-radius: 0 0 8px 8px;
  }
  .plan-top {
    display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; padding-top: 4px;
  }
  .plan-title-area { min-width: 0; flex: 1; }
  .plan-name { font-size: 17px; font-weight: 800; line-height: 1.25; }
  .plan-meta { font-size: 12px; color: var(--ink-muted); margin-top: 4px; }
  .plan-price-box { text-align: right; flex-shrink: 0; }
  .plan-price { font-size: 28px; font-weight: 800; line-height: 1; color: var(--ink); }
  .plan-price small { font-size: 13px; font-weight: 700; margin-right: 1px; }
  .plan-cycle-unit { font-size: 11px; color: var(--ink-muted); margin-top: 3px; }
  .plan-features {
    list-style: none; display: flex; flex-direction: column; gap: 6px;
    font-size: 12px; color: var(--ink-muted); padding-top: 4px; border-top: 1px solid var(--line);
  }
  .plan-features li { display: flex; align-items: center; gap: 6px; }

  /* 我的页服务列表 */
  .service-list {
    background: var(--surface); border: 1px solid var(--line);
    border-radius: var(--r-card); overflow: hidden; box-shadow: var(--shadow-card);
  }
  .service-row {
    min-height: 54px; padding: 0 16px;
    display: flex; align-items: center; justify-content: space-between;
    border-bottom: 1px solid var(--line); cursor: pointer;
    font-size: 14px; font-weight: 600;
  }
  .service-row:last-child { border-bottom: none; }
  .service-row-left { display: flex; align-items: center; gap: 12px; }
  .service-icon {
    width: 30px; height: 30px; border-radius: 9px;
    background: var(--surface-raised); color: var(--ink);
    display: flex; align-items: center; justify-content: center;
  }

  /* ================= Windows 桌面端工作台 ================= */
  .desktop-frame {
    background: var(--canvas);
    border-radius: 16px;
    border: 1px solid #384152;
    box-shadow: 0 24px 64px rgba(0,0,0,0.5);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    transition: width var(--t-med) var(--ease), height var(--t-med) var(--ease);
  }
  .win-titlebar {
    height: 38px; background: var(--hero); border-bottom: 1px solid var(--line);
    padding: 0 14px; display: flex; align-items: center; justify-content: space-between;
    font-size: 12px; font-weight: 700; color: var(--ink-muted); flex-shrink: 0;
  }
  .win-body { flex: 1; display: flex; min-height: 0; }
  .desktop-rail {
    width: 68px; background: var(--surface); border-right: 1px solid var(--line);
    padding: 14px 0; display: flex; flex-direction: column; align-items: center; gap: 8px; flex-shrink: 0;
  }
  .rail-logo {
    width: 38px; height: 38px; border-radius: 12px; background: var(--lychee);
    color: var(--on-lychee); font-weight: 900; font-size: 16px;
    display: flex; align-items: center; justify-content: center; margin-bottom: 10px;
  }
  .rail-item {
    width: 44px; height: 44px; border-radius: 14px; border: none; background: transparent;
    color: var(--ink-muted); display: flex; align-items: center; justify-content: center;
    cursor: pointer; position: relative; transition: all var(--t-fast) var(--ease);
  }
  .rail-item.active { background: var(--lychee-soft); color: var(--lychee-ink); }
  .rail-item:hover:not(.active) { background: var(--surface-raised); color: var(--ink); }

  .desktop-workspace {
    flex: 1; padding: 20px; overflow-y: auto;
    display: grid; gap: 16px; min-width: 0;
  }
  /* 900x700 双栏工作台 */
  .desktop-workspace.w-900 { grid-template-columns: 330px minmax(0, 1fr); }
  /* 1280x800 三栏工作台 */
  .desktop-workspace.w-1280 { grid-template-columns: 350px minmax(0, 1fr) 290px; }

  .col-stack { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
  .metric-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .metric-box {
    background: var(--surface-raised); border-radius: var(--r-field); padding: 12px;
  }
  .metric-label { font-size: 11px; color: var(--ink-muted); }
  .metric-val { font-size: 17px; font-weight: 800; margin-top: 4px; }

  .progress-bar {
    height: 6px; background: var(--surface-raised); border-radius: 99px; overflow: hidden; margin-top: 8px;
  }
  .progress-fill { height: 100%; background: var(--lychee); border-radius: 99px; }

  .demo-watermark {
    font-size: 11px; color: var(--ink-muted); text-align: center; padding: 6px 0 2px;
  }
</style>
</head>
<body>

  <!-- 顶部评审控制条 -->
  <div class="review-bar">
    <div class="review-title">
      <span>Litchi UI/UX 路线 B 交互规范预览</span>
      <span class="review-badge">仅含演示数据</span>
    </div>
    <div class="review-controls">
      <div class="ctrl-group" id="device-switch">
        <button class="ctrl-btn active" onclick="setViewport('mobile')">手机端 (375×812)</button>
        <button class="ctrl-btn" onclick="setViewport('win900')">Windows 900×700</button>
        <button class="ctrl-btn" onclick="setViewport('win1280')">Windows 1280×800</button>
      </div>
      <div class="ctrl-group" id="state-switch">
        <button class="ctrl-btn active" onclick="setConnState('disconnected')">未连接</button>
        <button class="ctrl-btn" onclick="setConnState('connecting')">连接中</button>
        <button class="ctrl-btn" onclick="setConnState('connected')">已连接</button>
        <button class="ctrl-btn" onclick="setConnState('failed')">失败态</button>
      </div>
      <div class="ctrl-group" id="theme-switch">
        <button class="ctrl-btn active" onclick="setTheme('light')">浅色暖白</button>
        <button class="ctrl-btn" onclick="setTheme('dark')">深色阶梯</button>
      </div>
    </div>
  </div>

  <!-- 主预览舞台 -->
  <div class="stage" id="stage"></div>

<script>
  const state = {
    viewport: 'mobile', // mobile | win900 | win1280
    mobileTab: 'dashboard', // dashboard | nodes | shop | account
    connState: 'disconnected', // disconnected | connecting | connected | failed
    proxyMode: 'rule', // rule | global
    selectedNodeId: 'jp-01',
    planFilter: 'all', // all | recurring | onetime
    selectedCycle: { 'ultra': 'month', 'prime': 'quarter' },
    theme: 'light'
  };

  // 演示数据（明确标注，不代表后台真实商业规则）
  const NODES = [
    { id: 'auto', flag: '⚡', name: '自动选择（延迟最低）', sub: '演示策略 · 智能测速', latency: '38 ms', level: 'good', group: '自动' },
    { id: 'jp-01', flag: '🇯🇵', name: '日本 东京 · 演示线路 01', sub: 'Trojan · 倍率 1.0x', latency: '42 ms', level: 'good', group: '日本' },
    { id: 'hk-01', flag: '🇭🇰', name: '香港 · 演示线路 02', sub: 'VLESS · 倍率 1.0x', latency: '29 ms', level: 'good', group: '香港' },
    { id: 'sg-01', flag: '🇸🇬', name: '新加坡 · 演示线路 03', sub: 'Shadowsocks · 倍率 1.0x', latency: '68 ms', level: 'good', group: '新加坡' },
    { id: 'us-01', flag: '🇺🇸', name: '美国 圣何塞 · 演示线路 04', sub: 'Trojan · 倍率 0.5x', latency: '156 ms', level: 'warn', group: '美国' }
  ];

  const PLANS = [
    {
      id: 'ultra',
      type: 'recurring',
      recommended: true,
      name: '演示套餐 A · 512G',
      meta: '每月 512 GB 流量 · 支持 5 台设备同时在线',
      cycles: [
        { key: 'month', label: '月付', price: '12.80', unit: '/ 月' },
        { key: 'quarter', label: '季付', price: '34.80', unit: '/ 季' },
        { key: 'year', label: '年付', price: '128.00', unit: '/ 年' }
      ],
      features: ['后台配置的真实流量重置周期', '支持主流多平台客户端订阅', '工单系统技术支持（演示条目）']
    },
    {
      id: 'prime',
      type: 'recurring',
      recommended: false,
      name: '演示套餐 B · 1024G',
      meta: '每月 1024 GB 流量 · 支持 8 台设备同时在线',
      cycles: [
        { key: 'month', label: '月付', price: '22.80', unit: '/ 月' },
        { key: 'quarter', label: '季付', price: '62.80', unit: '/ 季' }
      ],
      features: ['更大月度可用流量配额', '支持多终端并发接入', '包含全部基础线路访问权限']
    },
    {
      id: 'lite-once',
      type: 'onetime',
      recommended: false,
      name: '演示流量包 · 200G（一次性）',
      meta: '一次性 200 GB · 流量用尽为止，不自动续费',
      price: '19.90',
      unit: '一次性买断',
      features: ['无固定到期日限制（按后台实际配置）', '适合低频备用场景', '仅保留单一购买操作按钮']
    }
  ];

  // Lucide 线性图标 SVG 集合 (1.75px stroke)
  const ICONS = {
    power: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/></svg>`,
    radar: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M19.07 4.93A10 10 0 0 0 6.99 3.34"/><path d="M4 6h.01"/><path d="M2.29 9.62A10 10 0 1 0 21.31 8.35"/><path d="M16.24 7.76A6 6 0 1 0 8.23 16.67"/><path d="M12 18h.01"/><path d="M17.99 11.66A6 6 0 0 1 15.77 16.67"/><circle cx="12" cy="12" r="2"/><path d="m13.41 10.59 5.66-5.66"/></svg>`,
    globe: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>`,
    bag: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z"/><path d="M3 6h18"/><path d="M16 10a4 4 0 0 1-8 0"/></svg>`,
    user: `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8" r="5"/><path d="M20 21a8 8 0 0 0-16 0"/></svg>`,
    gauge: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/></svg>`,
    check: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>`,
    chevron: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"/></svg>`,
    bell: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/></svg>`
  };

  function getSelectedNode() {
    return NODES.find(n => n.id === state.selectedNodeId) || NODES[1];
  }

  function toggleConnect() {
    if (state.connState === 'connected') {
      state.connState = 'disconnected';
    } else if (state.connState === 'disconnected' || state.connState === 'failed') {
      state.connState = 'connecting';
      syncControlButtons();
      render();
      setTimeout(() => {
        if (state.connState === 'connecting') {
          state.connState = 'connected';
          syncControlButtons();
          render();
        }
      }, 700);
      return;
    }
    syncControlButtons();
    render();
  }

  function renderConnectPanel() {
    const node = getSelectedNode();
    let statusBadge = `<span class="pill pill-neutral"><span class="dot"></span>未连接</span>`;
    let btnClass = 'btn-primary';
    let btnText = `${ICONS.power} 一键连接`;
    let speedDown = '0.0 KB/s';
    let speedUp = '0.0 KB/s';

    if (state.connState === 'connecting') {
      statusBadge = `<span class="pill pill-lychee"><span class="dot pulse"></span>正在建立连接…</span>`;
      btnClass = 'btn-primary is-connecting';
      btnText = `正在握手…`;
    } else if (state.connState === 'connected') {
      statusBadge = `<span class="pill pill-success"><span class="dot"></span>已连接 · 00:18:42</span>`;
      btnClass = 'btn-primary is-connected';
      btnText = `${ICONS.check} 已连接 · 点击断开`;
      speedDown = '14.6 MB/s';
      speedUp = '1.8 MB/s';
    } else if (state.connState === 'failed') {
      statusBadge = `<span class="pill pill-danger"><span class="dot"></span>连接失败</span>`;
      btnText = `${ICONS.power} 重新连接`;
    }

    return `
      <div class="card" style="display:flex;flex-direction:column;gap:14px;">
        <div style="display:flex;align-items:center;justify-content:space-between;">
          ${statusBadge}
          <span style="font-size:11px;color:var(--ink-muted);">演示内核 · TUN</span>
        </div>

        <div class="seg-track">
          <button class="seg-item ${state.proxyMode==='rule'?'active':''}" onclick="state.proxyMode='rule';render()">规则分流</button>
          <button class="seg-item ${state.proxyMode==='global'?'active':''}" onclick="state.proxyMode='global';render()">全局代理</button>
        </div>

        <div class="node-row" style="padding:11px 12px;background:var(--surface-raised);" onclick="if(state.viewport==='mobile'){state.mobileTab='nodes';render()}">
          <div class="node-left">
            <div class="flag-box" style="background:var(--surface);">${node.flag}</div>
            <div style="min-width:0;">
              <div class="node-name">${node.name}</div>
              <div class="node-sub">${node.sub}</div>
            </div>
          </div>
          <div style="display:flex;align-items:center;gap:6px;">
            <span class="latency ${node.level==='good'?'lat-good':'lat-warn'}">${node.latency}</span>
            ${state.viewport==='mobile' ? ICONS.chevron : ''}
          </div>
        </div>

        <button class="${btnClass}" onclick="toggleConnect()">${btnText}</button>

        ${state.connState === 'failed' ? `
          <div style="padding:10px 12px;border-radius:12px;background:var(--danger-soft);color:var(--danger-ink);font-size:12px;line-height:1.4;">
            节点握手超时（演示错误态），请尝试切换其他可用线路或检查本地网络。
          </div>
        ` : ''}
      </div>

      <div class="card" style="display:flex;flex-direction:column;gap:12px;">
        <div class="metric-grid">
          <div class="metric-box">
            <div class="metric-label">下行实时速率</div>
            <div class="metric-val">${speedDown}</div>
          </div>
          <div class="metric-box">
            <div class="metric-label">上行实时速率</div>
            <div class="metric-val">${speedUp}</div>
          </div>
        </div>
        <div>
          <div style="display:flex;justify-content:space-between;font-size:12px;">
            <span style="color:var(--ink-muted);">演示订阅 · 剩余流量</span>
            <strong>383.6 GB / 512 GB</strong>
          </div>
          <div class="progress-bar"><div class="progress-fill" style="width:75%;"></div></div>
          <div style="font-size:11px;color:var(--ink-muted);margin-top:6px;">下次重置：2026-12-15（演示日期）</div>
        </div>
      </div>
    `;
  }

  function renderNodesContent() {
    return `
      <div style="display:flex;gap:8px;">
        <input type="text" placeholder="搜索节点名称或地区…" style="flex:1;height:44px;border-radius:var(--r-field);border:1px solid var(--line);background:var(--surface);padding:0 14px;font-size:13px;color:var(--ink);outline:none;" />
        <button class="icon-btn" title="延迟测速" onclick="alert('演示：触发并发延迟测速')">${ICONS.gauge}</button>
      </div>
      <div style="display:flex;flex-direction:column;gap:10px;">
        ${NODES.map(n => `
          <div class="node-row ${state.selectedNodeId===n.id?'selected':''}" onclick="state.selectedNodeId='${n.id}';render()">
            <div class="node-left">
              <div class="flag-box">${n.flag}</div>
              <div style="min-width:0;">
                <div class="node-name">${n.name}</div>
                <div class="node-sub">${n.sub}</div>
              </div>
            </div>
            <div style="display:flex;align-items:center;gap:8px;">
              <span class="latency ${n.level==='good'?'lat-good':'lat-warn'}">${n.latency}</span>
              ${state.selectedNodeId===n.id ? `<span style="color:var(--lychee-ink);display:flex;">${ICONS.check}</span>` : ''}
            </div>
          </div>
        `).join('')}
      </div>
    `;
  }

  function renderShopContent() {
    const filtered = PLANS.filter(p => state.planFilter === 'all' || p.type === state.planFilter);
    return `
      <div class="seg-track">
        <button class="seg-item ${state.planFilter==='all'?'active':''}" onclick="state.planFilter='all';render()">全部</button>
        <button class="seg-item ${state.planFilter==='recurring'?'active':''}" onclick="state.planFilter='recurring';render()">周期性</button>
        <button class="seg-item ${state.planFilter==='onetime'?'active':''}" onclick="state.planFilter='onetime';render()">一次性</button>
      </div>
      ${filtered.map(p => {
        let price = p.price;
        let unit = p.unit;
        let cycleHtml = '';
        if (p.type === 'recurring') {
          const curKey = state.selectedCycle[p.id] || p.cycles[0].key;
          const curObj = p.cycles.find(c => c.key === curKey) || p.cycles[0];
          price = curObj.price;
          unit = curObj.unit;
          cycleHtml = `
            <div style="display:flex;gap:6px;flex-wrap:wrap;">
              ${p.cycles.map(c => `
                <button onclick="state.selectedCycle['${p.id}']='${c.key}';render()"
                  style="padding:6px 12px;border-radius:12px;font-size:12px;font-weight:700;cursor:pointer;
                  border:1.5px solid ${curKey===c.key?'var(--lychee)':'var(--line)'};
                  background:${curKey===c.key?'var(--lychee-soft)':'var(--surface-raised)'};
                  color:${curKey===c.key?'var(--lychee-ink)':'var(--ink-muted)'};">
                  ${c.label} ¥${c.price}
                </button>
              `).join('')}
            </div>
          `;
        }
        return `
          <div class="card plan-card">
            ${p.recommended ? `<div class="plan-badge-rec">推荐（仅当后台配置时显示）</div>` : ''}
            <div class="plan-top">
              <div class="plan-title-area">
                <div class="plan-name">${p.name}</div>
                <div class="plan-meta">${p.meta}</div>
              </div>
              <div class="plan-price-box">
                <div class="plan-price"><small>¥</small>${price}</div>
                <div class="plan-cycle-unit">${unit}</div>
              </div>
            </div>
            ${cycleHtml}
            <ul class="plan-features">
              ${p.features.map(f => `<li><span style="color:var(--lychee-ink);display:flex;">${ICONS.check}</span><span>${f}</span></li>`).join('')}
            </ul>
            <button class="btn-primary" onclick="alert('演示：进入「${p.name}」订单确认页')">
              ${p.type === 'onetime' ? '立即购买' : '立即订阅'}
            </button>
          </div>
        `;
      }).join('')}
    `;
  }

  function renderAccountContent() {
    const services = [
      { label: '我的钱包', tail: '¥ 16.80（演示）' },
      { label: '订单记录', tail: '2 笔' },
      { label: '流量用量', tail: '明细' },
      { label: '工单支持', tail: '' },
      { label: '邀请好友', tail: '返利记录' },
      { label: '应用设置', tail: '路由与内核' }
    ];
    return `
      <!-- 1. 用户信息卡 -->
      <div class="card" style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
        <div style="display:flex;align-items:center;gap:12px;min-width:0;">
          <div style="width:46px;height:46px;border-radius:50%;background:var(--lychee-soft);color:var(--lychee-ink);display:flex;align-items:center;justify-content:center;font-weight:800;font-size:16px;flex-shrink:0;">L</div>
          <div style="min-width:0;">
            <div style="font-size:15px;font-weight:800;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">litchi-user@example.com</div>
            <div style="font-size:12px;color:var(--ink-muted);margin-top:2px;">账号正常 · 演示资料</div>
          </div>
        </div>
        <button class="btn-secondary" style="min-height:36px;padding:0 10px;font-size:12px;">管理</button>
      </div>

      <!-- 2. 当前套餐卡 -->
      <div class="card" style="display:flex;flex-direction:column;gap:10px;">
        <div style="display:flex;justify-content:space-between;align-items:center;">
          <div>
            <div style="font-size:11px;color:var(--ink-muted);">当前订阅套餐</div>
            <div style="font-size:16px;font-weight:800;margin-top:2px;">演示套餐 A · 512G</div>
          </div>
          <span class="pill pill-lychee">剩余 31 天</span>
        </div>
        <div class="progress-bar" style="margin-top:2px;"><div class="progress-fill" style="width:75%;"></div></div>
        <div style="display:flex;justify-content:space-between;align-items:center;font-size:12px;color:var(--ink-muted);">
          <span>已用 128.4 GB / 512 GB</span>
          <button class="btn-secondary" style="min-height:34px;padding:0 12px;font-size:12px;color:var(--lychee-ink);border-color:var(--lychee);" onclick="state.mobileTab='shop';render()">续费 / 变更</button>
        </div>
      </div>

      <!-- 3. 账户服务分组列表（严格对齐已确认顺序） -->
      <div class="service-list">
        ${services.map(s => `
          <div class="service-row" onclick="alert('演示：打开二级页「${s.label}」（顶部带返回按钮，隐藏底部 Dock）')">
            <div class="service-row-left">
              <div class="service-icon">${ICONS.bag}</div>
              <span>${s.label}</span>
            </div>
            <div style="display:flex;align-items:center;gap:6px;color:var(--ink-muted);font-size:12px;">
              <span>${s.tail}</span>
              ${ICONS.chevron}
            </div>
          </div>
        `).join('')}
      </div>
    `;
  }

  function renderMobile() {
    const titles = { dashboard: 'Litchi', nodes: '选择节点', shop: '套餐订阅', account: '我的' };
    let bodyHtml = '';
    if (state.mobileTab === 'dashboard') {
      bodyHtml = `
        <div class="card" style="padding:10px 14px;display:flex;align-items:center;justify-content:space-between;gap:8px;border-radius:var(--r-field);">
          <div style="display:flex;align-items:center;gap:8px;font-size:12px;min-width:0;">
            <span style="color:var(--lychee-ink);display:flex;">${ICONS.bell}</span>
            <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">站点公告：节点维护通知（演示文案）</span>
          </div>
          ${ICONS.chevron}
        </div>
        ${renderConnectPanel()}
      `;
    } else if (state.mobileTab === 'nodes') {
      bodyHtml = renderNodesContent();
    } else if (state.mobileTab === 'shop') {
      bodyHtml = renderShopContent();
    } else {
      bodyHtml = renderAccountContent();
    }

    return `
      <div class="phone-frame">
        <div class="phone-statusbar">
          <span>09:41</span>
          <span>5G · 100%</span>
        </div>
        <div class="phone-scroll">
          <div class="page-header">
            <h1 class="page-title">${titles[state.mobileTab]}</h1>
            ${state.mobileTab==='nodes' ? `<span class="pill pill-neutral">5 条线路</span>` : ''}
          </div>
          ${bodyHtml}
          <div class="demo-watermark">原型演示 · 非实机截图</div>
        </div>

        <!-- Crystal Dock 底部悬浮导航 -->
        <div class="crystal-dock-wrap">
          <nav class="crystal-dock">
            <button class="dock-tab ${state.mobileTab==='dashboard'?'active':''}" onclick="state.mobileTab='dashboard';render()">
              ${ICONS.radar}<span>连接</span>
            </button>
            <button class="dock-tab ${state.mobileTab==='nodes'?'active':''}" onclick="state.mobileTab='nodes';render()">
              ${ICONS.globe}<span>节点</span>
            </button>
            <button class="dock-tab ${state.mobileTab==='shop'?'active':''}" onclick="state.mobileTab='shop';render()">
              ${ICONS.bag}<span>套餐</span>
            </button>
            <button class="dock-tab ${state.mobileTab==='account'?'active':''}" onclick="state.mobileTab='account';render()">
              ${ICONS.user}<span>我的</span>
            </button>
          </nav>
        </div>
      </div>
    `;
  }

  function renderDesktop() {
    const is1280 = state.viewport === 'win1280';
    const w = is1280 ? 1280 : 900;
    const h = is1280 ? 800 : 700;

    return `
      <div class="desktop-frame" style="width:${w}px;height:${h}px;">
        <div class="win-titlebar">
          <span>Litchi Desktop · Windows 独立导航工作台预览（${w}×${h} 建议布局）</span>
          <span>演示数据 · 键盘焦点与减少动效兼容</span>
        </div>
        <div class="win-body">
          <!-- 68dp 桌面图标轨 -->
          <aside class="desktop-rail">
            <div class="rail-logo">L</div>
            <button class="rail-item active" title="连接工作台">${ICONS.radar}</button>
            <button class="rail-item" title="节点管理">${ICONS.globe}</button>
            <button class="rail-item" title="套餐订阅">${ICONS.bag}</button>
            <div style="flex:1;"></div>
            <button class="rail-item" title="我的账户">${ICONS.user}</button>
          </aside>

          <!-- 工作台主网格 -->
          <main class="desktop-workspace ${is1280 ? 'w-1280' : 'w-900'}">
            <!-- 左列：连接核心控制区 -->
            <div class="col-stack">
              <h2 style="font-size:18px;font-weight:800;">连接工作台</h2>
              ${renderConnectPanel()}
            </div>

            <!-- 中列：内嵌节点快捷切换 -->
            <div class="col-stack">
              <div style="display:flex;align-items:center;justify-content:space-between;">
                <h2 style="font-size:18px;font-weight:800;">快捷节点切换</h2>
                <span class="pill pill-neutral">点击即切换</span>
              </div>
              ${renderNodesContent()}
            </div>

            <!-- 右列（仅 1280×800 三栏展开） -->
            ${is1280 ? `
              <div class="col-stack">
                <h2 style="font-size:18px;font-weight:800;">订阅与状态摘要</h2>
                <div class="card" style="display:flex;flex-direction:column;gap:12px;">
                  <div style="font-size:13px;font-weight:700;">演示套餐 A · 512G</div>
                  <div style="font-size:12px;color:var(--ink-muted);line-height:1.6;">
                    账户状态：正常<br/>
                    有效期限：2026-12-31（演示）<br/>
                    在线设备：2 / 5 台
                  </div>
                  <button class="btn-secondary">管理订阅与订单</button>
                </div>
                <div class="card" style="display:flex;flex-direction:column;gap:8px;">
                  <div style="font-size:13px;font-weight:700;">最新通知</div>
                  <div style="font-size:12px;color:var(--ink-muted);line-height:1.6;">
                    1. 桌面工作台采用 68dp 图标轨 + 多栏工作区，避免拉伸手机布局。<br/>
                    2. 品牌珊瑚色用于主动作与选中态，绿色仅用于连通状态。
                  </div>
                </div>
              </div>
            ` : ''}
          </main>
        </div>
      </div>
    `;
  }

  function syncControlButtons() {
    document.querySelectorAll('#device-switch .ctrl-btn').forEach((b, i) => {
      const map = ['mobile', 'win900', 'win1280'];
      b.classList.toggle('active', map[i] === state.viewport);
    });
    document.querySelectorAll('#state-switch .ctrl-btn').forEach((b, i) => {
      const map = ['disconnected', 'connecting', 'connected', 'failed'];
      b.classList.toggle('active', map[i] === state.connState);
    });
    document.querySelectorAll('#theme-switch .ctrl-btn').forEach((b, i) => {
      const map = ['light', 'dark'];
      b.classList.toggle('active', map[i] === state.theme);
    });
  }

  function setViewport(v) { state.viewport = v; syncControlButtons(); render(); }
  function setConnState(s) { state.connState = s; syncControlButtons(); render(); }
  function setTheme(t) {
    state.theme = t;
    document.documentElement.setAttribute('data-theme', t);
    syncControlButtons();
  }

  function render() {
    const stage = document.getElementById('stage');
    stage.innerHTML = state.viewport === 'mobile' ? renderMobile() : renderDesktop();
  }

  render();
</script>
</body>
</html>
