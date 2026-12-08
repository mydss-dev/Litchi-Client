# Android 范围修正单

2026-12-07 · 承接 `APPLE_HIG_AUDIT.md`，只处理 Android。iOS 目录不存在，桌面（macOS / Windows / Linux）本轮不动。

## 生效范围

| 层 | 本轮 |
|---|---|
| Android（`lib/v3/ui/v3_mobile_*`、`v3_html_phone_*`、`v3_bottom_dock`、`android/`） | 改 |
| 桌面 rail、菜单栏、⌘, 设置窗口、SF Symbols | 不改（macOS 专属） |
| `settings_service.dart` 外观默认值 | 改了 —— 唯一跨平台的一行，理由见下 |

## 已改（9 处）

### 1　深色冷启动闪白 + 状态栏图标极性

`android/app/src/main/res/values-night/styles.xml`（新增）、`values-night/colors.xml`（新增）、`values/colors.xml`、`drawable/launch_background.xml`

改前：`LaunchTheme` 是 `Theme.Light.NoTitleBar`，`launch_background` 写死 `@android:color/white`，且**没有 `values-night` 目录**。深色模式用户每次冷启动都先闪一张白纸，再切到 `#0B0E11` 的画布。`NormalTheme` 的 `windowLightStatusBar` 也写死 `true`，深色画布上状态栏图标是黑的，等于消失。

改后：启动背景走 `@color/litchi_launch_background`，`values/` 为 `#F7F8FA`（对齐 `V3Palette.light.canvas`），`values-night/` 为 `#0B0E11`（对齐 `V3Palette.dark.canvas`）；`NormalTheme` 增加夜间版本，`windowLightStatusBar=false`。

### 2　运行期状态栏 / 手势条样式

`lib/v3/app/v3_shell.dart` · compact 分支的 `PopScope` 下

XML 只在启动那一帧生效。Android 15+ 强制 edge-to-edge，页面画到状态栏下面之后，图标极性必须在运行期跟着 `Theme.brightness` 走。新增 `AnnotatedRegion<SystemUiOverlayStyle>`：深色画布用 `SystemUiOverlayStyle.light`（浅色图标），浅色画布用 `.dark`；两条系统栏全透明，`systemNavigationBarContrastEnforced: false` 去掉手势条后面的系统灰衬。

### 3　首启外观跟随系统

`lib/shared/services/settings_service.dart` · `themeMode` 解析

改前 `p.getString('theme_mode') ?? 'light'`，未设置过就锁死浅色。Android 用户在系统里开了深色模式，打开 App 仍是白的。改后缺省 `system`，`_ => ThemeMode.system`；用户在设置页显式选过 `light` / `dark` 仍然写死保存，无需迁移。

这行是共享代码，桌面首次启动也会跟着系统走 —— 这本来就是 H2 期望的行为，没有为安卓单独开分支的必要。

### 4　dock 大字号溢出

`lib/v3/ui/v3_bottom_dock.dart`

dock 固定 58dp，内高 48dp，内容 = 图标 20 + 间隔 3 + 10px 标签（`height: 1.1` → 11）。系统字号 200% 时列高 45dp（剩 3dp），250% 时 50.5dp → `RenderFlex overflow`，小米/三星这类能上 2.5–3.0× 的机器直接爆。加 `MediaQuery.withClampedTextScaling(maxScaleFactor: 1.3)`：标签最高 13px，列高 37.3dp，永久留 10dp 余量。胶囊几何不变，标签不会被裁。

替代方案「让 dock 长高」被否掉了：`V3BottomDock.footprint` / `clearance()` 是 `static const`，被 6 个页面当作滚动内边距基准，长高会连带改 shell 的渐隐层高度。

### 5　卡片副标题 10 → 11

`lib/v3/ui/v3_mobile_components.dart:183`（`V3MobileHubTile` 的 subtitle）

Android 字阶下限 11sp。该 `Text` 本身带 `maxLines: 1 + ellipsis`，涨 1sp 不破布局。

### 6　「当前使用」金属标签 10 → 11

`lib/v3/ui/v3_html_phone_nodes.dart:458`

同上。胶囊宽度由内容撑开，不涉及固定槽位。

### 7　「自动」徽标 10 → 11

`lib/v3/pages/v3_dashboard_page.dart:1282`（`_MobileNodeCard`）

只改手机版。桌面那处同名徽标（`:369`，`_NodeSection`，桌面玻璃面板内）保持 10 —— macOS 的字阶下限就是 10pt，够用。

### 8　标签溢出计数 10 → 11

`lib/v3/ui/v3_node_tags.dart:74`

`+2` 这个计数在节点卡里没有固定槽位，涨 1sp 不会挤到标签主体。

### 9　触屏翻页按钮 44 → 48

`lib/v3/ui/v3_notice_bar.dart`

- `:362` / `:371` 公告条上下条：`_isTouchNavPlatform ? 48 : 32`（原 44 : 32）
- `:574` / `:586` 公告阅读弹窗箭头：`size: 48`（原 44）

44 是 iOS 的触控尺寸。这个 App 没有 iOS 构建，Material 的触控下限是 48dp，所以取 48。公告条的两个按钮只在宽度 ≥520dp 时才渲染（手机竖屏根本不出现），所以受影响的其实是平板/折叠屏；阅读弹窗的箭头才是手机用户真正会点的。

固定宽度合计：公告条 8+28+10+[10+48+42+48] ≈ 194dp，520dp 画布下正文仍有 ~284dp，不挤；阅读弹窗底部行 48+46+48+按钮 ≈ 242dp，360dp 屏放得下。

**其余 10px 保留，都有理由：**

| 位置 | 内容 | 保留理由 |
|---|---|---|
| `v3_traffic_page.dart:904` / `:938` | 柱状图日期与数值 | 柱宽是固定槽位，涨 1sp 会挤掉相邻柱间距 |
| `v3_bottom_dock.dart:158` | dock 标签 | Android 底部导航标签惯例就是 10–12sp，且已 clamp |
| `v3_dashboard_page.dart:369` | 桌面版「自动」徽标 | macOS 下限 10pt，合规 |
| `app_text_styles.dart:121` | 通用 10px token | 由各调用点决定，不在此轮范围 |

## 已改（10 处）

### 10　底部四项恒常驻，套餐关闭时页面自己说明

`lib/v3/app/v3_nav.dart`、`lib/v3/ui/v3_nav_island.dart`、`lib/v3/pages/v3_shop_page.dart`、`lib/app/app_controller.dart`

原来 `enabledNavItems(kMobilePrimary)` 把「套餐」绑到 `panelFeatures.shop`，同一份安装包在关商城的面板上只剩三个 tab，服务端配置一变 tab 会中途消失或长出来。

现在：

- `kMobilePrimary` 四项不再过滤（`v3_nav_island.dart` 直接传常量，`selectedPrimaryIndex` 也按全集算）
- `V3ShopPage` 在 `isPageEnabled(AppPage.shop) == false` 时渲染 `V3EmptyState`：「套餐暂未开放 / 当前服务面板没有开启套餐订阅。连接和节点不受影响，需要购买请联系客服。」
- `app_controller.goToPage` 对 shop 放行 —— **这条是隐藏的死锁**：原来 `if (!isPageEnabled(page)) return;`，tab 常驻但点了不动，等于一块死按钮
- `app_controller._onRemoteConfigChanged` 不再把停在套餐页的用户弹回连接页（其余受限页仍然弹回）

评级依据：`tab-bars.md › Best practices`（不得随内容可用性增删 tab）与 `sidebars.md` 的稳定 IA 要求。桌面 rail 保持过滤不变 —— 那八项没有常驻义务，且桌面不在本轮范围。

`enabledNavItems` 仍供桌面 rail 与「我的」hub 使用，语义改为「仅用于可增删列表」。

## 明确撤出：这些在 Android 上不成立

| 原编号 | 条目 | 撤出理由 |
|---|---|---|
| H1 | 没有菜单栏 | macOS 专属。Windows/Linux 无此义务 |
| H4 | 标题栏外观按钮与设置页重复 | 应用内主题开关在 Windows/Linux/Android 是常态，不是缺陷 |
| M1 | 设置塞在 rail 里 | 桌面 IA 问题 |
| M2 | 68dp 纯图标轨 | 桌面 IA 问题 |
| M3 | Lucide 而非 SF Symbols | macOS 专属判断 |

顺带纠正一条之前的误判：`v3_html_phone_notice:69`、`v3_dashboard_page:1129` 的 30×30 不是触摸目标，是装饰性图标底座，不构成 48dp 违规。

## 待定：无

A1 已按「保留套餐入口」落地，见「已改 10」。三条待定（A1/A2/A3）全部关闭。

## 验证状态

| 检查 | 结果 |
|---|---|
| `flutter analyze` | 0 error / 0 warning；仅 2 条既有 info（`app.dart:74`、`test/_audit` 多余 import） |
| `test/v3_compact_ia_gating_test.dart`（新增） | 5/5 通过：关商城时 dock 仍四项、tab 可点击、受限次级页仍拒绝跳转、套餐页显示未开放、开关打开时页面不变 |
| `flutter test test/v3_safe_area_test.dart` | 15/15 通过（Android 状态栏、手势条 inset） |
| 通知栏相关（carousel / announcements / localization / copy feedback / safe area） | 29 通过 / 3 失败，逐条查过原因，见下 |
| 全量 `flutter test` | **578 通过 / 45 失败** —— 通过数较改动前 +5（本轮新增用例），失败数不变 |
| `gradlew :app:processDebugResources` | 通过，新增 XML 资源可编译 |

那 45 条失败至少两种原因，都与本轮改动无关：

1. `material_ui` 缺 zh / zh_TW 的 `MaterialLocalizations` delegate，凡是用中文 locale 挂载的用例全挂（占绝大多数）。
2. `v3_announcements_test.dart:194` 按旧结构断言 `V3NoticeBar`，但代码在有更新时改渲染 `V3NoticeCarousel` —— 断言与实现已经不一致，属既有测试债。

旁证：撤掉本轮改动重跑，`test/visual` 仍有 36 条失败。

**未验证 —— 需要真机：** ① 深色冷启动是否还闪白 ② 深色下状态栏图标是否可见 ③ 字号拉到 200% / 250% 时 dock 是否不溢出 ④ 手势条后是否还留灰衬条 ⑤ 平板 ≥520dp 时公告条 48dp 按钮加宽后是否仍不挤 ⑥ 关商城的面板上点「套餐」后，空状态是否居中且不被 dock 遮（测试只验证了文案与不溢出，居中留白靠肉眼）。

## 一个操作说明

为了对齐缩进，对 5 个改动文件跑了 `dart format`（CI 不检查格式）。其中 4 个因此产生大量纯空白 diff —— `v3_html_phone_nodes.dart` 903 行、`v3_mobile_components.dart` 310 行、`v3_shell.dart` 91 行、`v3_bottom_dock.dart` 88 行。

语义没变，但**看 diff 请用 `git diff -w`**。工作区里原有的未提交改动（dock 64→58、`buttonLabel`、移除悬浮连接按钮等）我一行没删，只是被重排了缩进。

## 好消息，不用改

- Android 端**零 `BackdropFilter`**：`_GlassPanel`、rail peek、`V3RailPeek` 全在桌面分支。主界面不会滚动掉帧。
- 返回手势已就绪：`AndroidManifest` 有 `enableOnBackInvokedCallback="true"`，`v3_shell.dart` 的 `PopScope` 覆盖所有二级页。
- dock 四项热区 100% 覆盖：`Expanded` + `HitTestBehavior.opaque`，没有死区。
- 对比度是算过的（珊瑚 5.42:1 / 8.51:1、白卡 5.96:1），Android 深色不用再调。
