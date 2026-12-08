# Design review: Litchi Client（V3 Elegant）

审计日期 2026-12-07。依据 apple-design skill 的 123 页 Apple HIG 原文（同步至 2026-10-28）。
本次审计读取的规范页：`design-principles`、`accessibility`、`typography`、`color`、`layout`、`designing-for-macos`、`tab-bars`、`sidebars`、`the-menu-bar`、`settings`、`dark-mode`、`materials`、`liquid-glass`、`sf-symbols`、`writing`、`feedback`。

## 审计范围与限制

- **目标平台只有 macOS 是 Apple 平台。** 仓库没有 `ios/` 目录，实际构建目标是 `android/`、`macos/`、`windows/`、`linux/`。因此 iOS 的平台约定（tab bar 的 44pt、17pt 字号、safe area 手势条）只作为**原则**参考，不作为硬性验收项；Android 的 Material 约定不在本次范围内。
- 审计对象是源码，不是截图。对比度按 `lib/v3/theme/v3_palette.dart` 的十六进制值实际计算，不是目测。布局问题只能看到约束数值，看不到真机渲染。
- 没有运行 app，因此下列结论不含"实际渲染错位"类断言；有运行后才能确认的部分会写明。

## Summary

**评级：Critical issues（有 1 项 Critical）。** 但底子很扎实——这不是一个需要重做的设计。

设计论点非常清楚：**静默中性画布承担内容，珊瑚只表示品牌与焦点，绿色只表示"已连接"**。这条语义边界在 `V3Palette` 的注释、`ColorScheme` 的槽位填充、`SegmentedButtonThemeData` 里被反复执行，全项目没有一处破例。签名元素是连接页的全屏点阵世界地图 + 中心连接球，以及桌面端的玻璃竖轨 + 单一滑动药丸——这两处把它和任何一个模板区分开了。

真正的问题集中在**平台约定**和**系统偏好响应**，不在视觉。

---

## Critical

### C1　「套餐」标签会被服务端开关移除

- **What**：`lib/app/app_controller.dart:48` 的 `isPageEnabled` 把 `AppPage.shop` 绑定到 `AppConfig.panelFeatures.shop`，`lib/v3/app/v3_nav.dart:247` 的 `enabledNavItems` 直接过滤掉不可用项。同一份安装包在不同面板上可能显示 4 个标签或 3 个标签。
- **Why**：`tab-bars.md › Best practices`：「Don't disable or hide tab bar buttons, even when their content is unavailable. Having tab bar buttons available in some cases but not others makes your app's interface appear unstable and unpredictable. If a section is empty, explain why its content is unavailable.」
- **Fix**：`kMobilePrimary` 恒为四项，不从 `enabledNavItems` 过滤；`V3ShopPage` 内部判断 `panelFeatures.shop == false` 时渲染现有的 `V3EmptyState`，文案说明"当前服务未开放套餐购买"。桌面 rail 同理，`kDesktopRail` 保持八项。
- 同样的处理适用于 rail 的 orders / traffic / invite / tickets / giftCard —— 目前这些也会整项消失。

---

## Improvements

### H1　macOS 没有任何菜单栏命令

- **What**：全项目没有 `PlatformMenuBar`。macOS 上应用菜单只有 Flutter 默认的 App / Edit / Window / Help，八个导航目的地、连接开关、刷新、设置都没有菜单项。
- **Why**：`designing-for-macos.md`：「Use the menu bar to give people easy access to all the commands they need to do things in your app.」
- **Fix**：加 `PlatformMenuBar`，最小集合：App 菜单（关于、设置 ⌘,、退出 ⌘Q）、连接（连接/断开 ⌘R、切换节点）、前往（八个 rail 目的地，⌘1–⌘8）、窗口（最小化、缩放、置前）、帮助。

### H2　首次启动固定浅色，无视系统外观

- **What**：`lib/shared/services/settings_service.dart:65` 的默认值是 `'light'`（`p.getString(_key('theme_mode')) ?? 'light'`），`lib/app/settings_controller.dart:27` 字段初值也是 `ThemeMode.light`。系统处于深色时首次启动仍是浅色；用户在设置里能找到"跟随系统"，但默认不跟随。
- **Why**：`dark-mode.md › Best practices`：「Worse, they may think your app is broken because it doesn't respond to their systemwide appearance choice.」
- **Fix**：两处默认值改为 `ThemeMode.system`。首次启动跟随系统，用户之后手动选择才固化。

### H3　减弱透明度 / 增强对比度完全没有响应

- **What**：`lib/v3/app/v3_shell.dart:443` 和 `lib/v3/ui/v3_nav_island.dart:217` 无条件执行 `ImageFilter.blur(sigmaX: 20, sigmaY: 20)`，`V3Palette.glass` 是固定 alpha（浅色 `0xB8FFFFFF`、深色 `0xCC14181F`）。全项目没有任何地方读 `MediaQuery.highContrastOf` 或平台的无障碍设置。
- **Why**：`materials.md › Liquid Glass`：「The appearance of these variants can differ in response to certain system settings, like … turn on accessibility settings that reduce transparency or increase contrast in the interface.」
- **Fix**：包一层判断——高对比或减弱透明时，`glass` 换成不透明的 `surfaceRaised`，跳过 `BackdropFilter`，`glassBorder` 换成实色 `line`。Flutter 侧用 `MediaQuery.highContrastOf(context)` 覆盖 Windows/Android；macOS 的 Reduce Transparency 需要平台通道读 `NSWorkspace.shared.accessibilityDisplayShouldReduceTransparency`，拿不到就退让为不依赖模糊的实底。

### H4　桌面标题栏的外观按钮，是 HIG 明确劝阻的第二种外观入口

- **What**：`lib/v3/app/v3_shell.dart:862` 的 `_ThemeOverlayButton` 在标题栏常驻一个日/月按钮，点击直接把 `themeMode` 设成 `light` 或 `dark`；设置页 `v3_settings_page.dart:194` 已有"跟随系统 / 浅色 / 深色"三段选择。
- **Why**：`dark-mode.md › Best practices`：「Avoid offering an app-specific appearance setting. An app-specific appearance mode option creates more work for people because they have to adjust more than one setting to get the appearance they want.」
- **Fix**：删掉标题栏的日/月按钮，外观只在设置页一处。设置页本身保留三段选择是可接受的（它有"跟随系统"），但它是唯一入口。

### M1　设置是导航页，不是 ⌘, 的独立设置窗口

- **What**：设置是 rail 的第八个平级目的地，在主窗口里以整页渲染；标题栏也没有 ⌘, 快捷键。
- **Why**：`settings.md › Best practices`：「Include a settings item in the App menu. Avoid adding settings buttons to a window's toolbar.」以及「when a physical keyboard is connected, people often use the standard Command-Comma (,) keyboard shortcut to open an app's settings」。
- **Fix**：macOS 上把设置移出 rail 列表，做成独立窗口（App 菜单 + ⌘,）。如果短期只能有一个窗口，至少接上 ⌘, 并把它指向现有页。Windows/Linux 维持现状——这条只约束 macOS。

### M2　68dp 纯图标竖轨，文字标签只在首跑出现一次

- **What**：`v3_shell.dart:430` 的 rail 宽 68dp，44×44 图标，`v3_nav_island.dart:33` 的 `V3RailPeek` 在首跑约 700ms 后浮出标签、1.5s 后消失，且写入 `rail_peek_seen` 后永不再现。此后只有 hover tooltip。
- **Why**：`sidebars.md`：侧栏的行高、文字、字形随小/中/大三档变化，且「people can also change it by selecting a different sidebar icon size」——即文字标签属于侧栏的常规构成，不是可选装饰。这条属于判断，不是逐字引用：icon-only rail 是 Web 控制台的惯例，不是 macOS 的。
- **Fix**：macOS 上把 rail 换成真正的 sidebar（180–220dp，标签常驻，随窗口可折叠为 68dp 图标轨）；Windows/Linux 保留图标轨。三端共用一套 `V3NavItem` 数据，只是渲染不同。

### M3　图标语言用 Lucide，不是 SF Symbols（macOS）

- **What**：`lib/shared/theme/app_icons.dart` 统一走 `lucide_icons_flutter`。
- **Why**：`sf-symbols.md`：符号随字号自动缩放、随系统设置响应字重与渲染模式；`typography.md › Ensuring legibility` 也说「When you use SF Symbols, you get icons that scale automatically with Dynamic Type size changes」。这一条是判断标注：Lucide 的线性图标在 macOS 上不会看起来错，但不随系统字号缩放，也不响应 Bold Text。
- **Fix**：`AppIcons` 保留为跨平台入口，macOS 分支映射到同名 SF Symbols。

### M4　10px 元信息文字（macOS 过关，Android 偏小）

- **What**：11 处 `fontSize: 10`，其中手机端有实际正文用途：`v3_mobile_components.dart:183`（卡片的第二行副标题）、`v3_traffic_page.dart:904`（图表柱顶标题）、`v3_node_tags.dart:74`（"+2" 溢出计数）。
- **Why**：`typography.md › Ensuring legibility` 的表格：iOS/iPadOS 最小 11pt，**macOS 最小 10pt**。因为 iOS 不是目标平台，这一条在 macOS 上是合规的；问题在 Android 侧——Material 的字阶最小是 11sp（labelSmall），10sp 低于它。
- **Fix**：手机端这几处 10 → 11。dock 的 10px 标签保持不动：iOS 系统标签栏本身就是 10pt，改动反而偏离平台。

---

## Craft notes

**它有自己的观点。** 中性画布、珊瑚=品牌、绿=仅已连接，这条边界被执行到了 `ColorScheme.secondary`、`secondaryContainer`、`SegmentedButtonThemeData` 这种容易被忽略的槽位——`_build()` 里那段"Complete the M3 roles instead of letting missing slots fall back to the seed defaults"的注释说明作者知道自己在防什么。签名元素两个：连接页的全屏点阵地图 + 中心球，桌面玻璃竖轨 + 滑动药丸。这两处不会被误认成别的 app。

**不是模板。** 没有踩那三种当前最泛滥的生成式外观（暖奶油 + 高对比衬线 + 陶土色、近黑 + 酸性绿、细发丝线报纸栏）。动效也是自己定的三档 token 加一条手抄的 spring 曲线，不是随手 200ms ease。

**可以减一件。** 两处：一是标题栏的外观按钮（M4 已述）；二是 `V3RailPeek` 面板的玻璃常量与 rail 各自定义了一遍（同一组 blur 20 + `p.glass` + `p.glassBorder`），抽成一个 `V3Glass` 就能让"减弱透明度"的修复只写一次。

**一处克制的对。** `splashFactory: NoSplash` + 珊瑚 12% 按压色代替水波纹，是对的——Material 的扩散波纹放在这个静音画布上会是最响的那个声音。

---

## What works（保留，别在下一轮改掉）

- **对比度是算过的，不是猜的。** 实测：`onLychee #17191E` 压在珊瑚 `#F25E48` 上 = **5.42:1**（浅色）/ **8.51:1**（深色 `#FF8A72`）；`inkMuted #5D6470` 在白卡上 = **5.96:1**；`lycheeInk #B03A26` 压在 `lycheeSoft #FFE8E2` 上 = **5.14:1**。全部过 AA。用深墨压在珊瑚上而不是白字，是这个调色板最关键的一个决定——白字在 `#F25E48` 上只有 3.2:1，小字会挂。
- **减弱动效是真的全链路。** `v3ReducedMotion` 走 `MediaQuery.maybeDisableAnimationsOf`，dock 按压、页面入场、rail 药丸滑动、peek 显隐、进度环全部照办，不是只在某一处做样子。
- **导航的语义是完整的。** 纯图标 rail 每一项都有 `Semantics(button: true, selected: true, label: ...)`，`selected` 标志让读屏知道当前位置，颜色不是唯一的信息载体（`v3_shell.dart:693`）。dock 同样。
- **选中状态是单一滑动药丸**，不是每个 tab 各自闪烁。这是把"M3 的 indicator"做对了。
- **空状态统一且给下一步。** `V3EmptyState` 一个组件服务所有空列表，"说明空、说明出路、给一步"。
- **退出登录是合格的危险操作确认**：Cancel 在前、确认键 danger 底 + `onDanger` 前景、`barrierDismissible: true` 但默认不确认。
- **内容从 dock 下面穿过，用画布渐隐代替不透明底栏**（`v3_shell.dart:223`）。这是 scroll edge effect 的正确方向，比糊一条实色底栏好得多。
- **圆角、动效、间距都是分档 token**（`V3Radius` 五档、`V3Motion` 三档），全项目没有随手写的魔数曲线。

---

## Platform notes

- **macOS 是唯一 Apple 目标。** 上面 H1、M1、M3 只在 macOS 生效。Android 走原则不套 iOS 约定；Windows 的自绘窗口按钮（右上 46×44）属于 Windows 惯例，不构成问题。
- **无 iOS 目标，所以以下不适用**：iPhone Duo 双屏、safe area 手势条、44pt 触控下限的强制验收、iOS tab bar 的 5 项上限。移动端 dock 的 44dp 触控高度（58dp 减去 2×5dp 内边距后的 48dp 可用，单 tab 宽度在 390dp 屏上约 88dp）在 Android 上是合规的。
- **dock 的固定 58dp 有一处余量隐患**：内容为 20dp 图标 + 3dp 间距 + 10dp 文字（行高 1.1），Android 最大字级 2.0× 时约为 20 + 3 + 22 = 45dp，可用高 48dp，只剩 **3dp**。部分 OEM（小米、三星）可到 2.5×–3.0×，届时会 `RenderFlex overflow`。改法：`MediaQuery.withClampedTextScaling(maxScaleFactor: 2.0)` 包住 dock，或把 `height: 58` 改成受 `IntrinsicHeight` 约束的最小高度。这条列在 Low，因为当前余量为正，但建议现在就加钳制。
- 三条命令复核建议（我未运行 app，无法确认渲染）：
  1. 系统切深色首次启动，确认是否为浅色（预期复现 H2）。
  2. macOS 键盘只走 Tab/Enter 能否到达 rail 每一项并激活（`InkWell` 保留，预期可以，但 rail 外层 `Semantics(container: true)` 可能产生嵌套节点，读屏顺序需实机确认）。
  3. Android 字级调到最大后打开连接页，看 dock 与卡片副标题是否溢出。
