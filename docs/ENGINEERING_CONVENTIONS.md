# 工程约定（Engineering Conventions）

本文件是这个仓库的工程约定。改代码前先读它。

> **为什么叫这个名字，不在仓库根目录叫 `AGENTS.md`：** `test/v3_clean_boundary_test.dart` 里有一条断言，要求根目录**不得存在** `AGENTS.md` —— 上一版那个文件要求"推倒重做视觉、直接改 main"，与已批准的 `docs/LITCHI_DESIGN_SYSTEM_V1.md` 冲突，是被刻意删掉的。本文件是那条决定之后的重建版，内容与 V1 一致：不做推倒重来的改版，不绕过流程。

这里的规则不是个人偏好，是从现有 49,388 行 Dart 代码里**实测**出来的：每条都标注了当前的真实数字。数字变了就更新这一条，不要让它变成过时教条。

---

## 1. 项目边界

Flutter 客户端，包名 `litchi_client`，Dart SDK `^3.12.1`。

构建目标是 `android` / `windows` / `macos` / `linux`。**仓库里没有 `ios/` 目录**。

这条不是废话，它决定阈值：

- iOS 的 44pt 触控、17pt 正文、tab bar 五项上限 —— **不是本项目的约束**
- 触控目标取 Material 的 48dp；字号下限 Android 侧 11sp、macOS 侧 10pt
- 提到"苹果规范"时只能约束 macOS 那一个产物，不要套到 Android

---

## 2. 目录职责

| 目录 | 职责 | 不该出现 |
|---|---|---|
| `lib/app/` | 状态层：`*_controller.dart` + 组合根（`app.dart`、`startup_bootstrap.dart`） | 任何 Widget 构建代码（组合根除外） |
| `lib/v3/` | 全部 UI。`app/`=shell·导航·窗口，`pages/`=页面，`ui/`=组件，`auth/`=登录，`theme/`=palette·motion | 业务请求、状态持久化 |
| `lib/shared/` | `models/` 数据模型、`services/` 网络与平台服务、`theme/` 图标表与窗口圆角 | 读 `AppController`、build Widget |
| `lib/config/` | 常量、身份、远程配置、启动参数 | 状态、UI |
| `lib/l10n/` | `.arb` 源文件、locale 偏好、`generated/` | 手写文案 |

`generated/` 是 `flutter gen-l10n` 产物，**永不手改**。

`lib/shared/utils/` 已在 2026-12-07 清空删除。纯函数不该在这里另起一层：要么属于某个模型（放 `models/` 里做方法），要么只在单个页面用（就在页面里做私有函数）。

---

## 3. 依赖方向

实测（`python tool/check_reachability.py --edges`），当前真实边数：

```
v3     -> shared 70   app 37   l10n 16   config 5
app    -> shared 52   v3 7      config 4  l10n 5
shared -> config 28   l10n 3
config -> shared 2
```

**允许：**

- `v3` → `app` / `shared` / `config` / `l10n`
- `app` → `shared` / `config` / `l10n`；→ `v3` **仅限组合根**
- `shared` → `config` / `l10n`
- `config` → `shared`，仅 `secure_logger` 与 `signed_payload_verifier` 两处

**禁止：**

- `shared` → `app` / `v3`（当前 0 处，保持为 0）
- `config` → `app` / `v3`（当前 0 处）
- `v3/pages` → `v3/app`（当前 0 处）。页面不认识 shell，只拿 `AppController`
- `v3/app` → `v3/pages` 的**反向**用法（页面反向 import shell 就成环了）

"组合根"是具体文件，不是目录：`lib/app/app.dart` 与 `lib/app/startup_bootstrap.dart` 可以 import `v3/app/v3_shell.dart`、`v3/app/v3_startup_view.dart`、`v3/theme/*`。新增的 `app/` 文件如果 import `v3/`，视为违规。

---

## 4. 命名

- 文件 `snake_case.dart`，一个文件一个主体类型
- **UI 层**：文件 `v3_*.dart`，公共类 `V3*`。当前 `lib/v3` 下 52 个文件、93 个公共标识符，**100% 符合，0 例外**。新增 UI 沿用，不要发明第二套前缀
- **状态层**：`lib/app/*_controller.dart`，类名 `<域>Controller`
- **服务**：`lib/shared/services/*_service.dart`；平台绑定服务带平台前缀（`windows_tun_service_manager.dart`、`android_core_manager.dart`）
- **Widget key**：`ValueKey('v3-<区域>-<对象>')`，如 `v3-dock-shop`、`v3-rail-account-card`。当前 66 处一致，测试靠它定位
- **私有成员**：`_` 前缀，文件内可见。跨文件同名私有函数（`_submit`、`_load`）是正常的，不用合并
- **测试**：`test/<主体>_test.dart`；涉及布局/配色的放 `test/visual/`

`V3` 前缀的含义是"当前这一代 UI"。它是唯一一代，所以确实冗余——但全库重命名要动 130+ 文件、110+ 测试，收益只有观感。**暂不改名**；哪天要做，单独一个提交、单独一次验证，不夹在其他改动里。

**Token 只有一套来源：** 圆角、颜色、动效一律用 `V3Radius` / `V3Palette` / `V3Motion`（`lib/v3/theme/`）。`lib/shared/theme/app_radius.dart` 里现在只剩 `AppRadius.window`，那是桌面窗口外框，刻意独立于 V3 的 UI 圆角阶梯。**不要往它里面加控件、卡片、按钮的圆角** —— 它曾经带过一套 `xs/sm/md/lg/xl`，数值与 `V3Radius` 同名不同值，是这个仓库最容易写错的一处。圆角数值的权威定义在 `docs/LITCHI_DESIGN_SYSTEM_V1.md`。

---

## 5. 注释

当前密度 11.2%（5,531 / 49,388 行），其中 72% 是 `///`；**0 个 TODO/FIXME，0 段被注释掉的代码**。这个状态要保持。

- `///` 写**契约与决策**：公共 API 的行为、为什么这么选
- `//` 写**实现内的因果**：这一步为何必要
- 写"为什么"，不写"是什么"。`// set state` 这类零信息注释一条都不要
- 引用依据时给可查的东西：`materials.md › Liquid Glass`、lint 名、`§13.3`、HIG 页面 slug
- 故意吞掉异常必须写 `// intentional: <原因>`，否则 review 会当漏掉错误处理
- `// ── 分节 ──` 在超过 400 行的文件里是导航结构，保留；不要为了"干净"删掉

删注释前先判断它是不是决策记录。`app.dart` 里那段 Localizations delegate 的说明、`app_controller.goToPage` 里 shop 为何例外、`v3_nav.dart` 里四项为何不受 feature gate —— 删掉这些，下一个改代码的人会把踩过的坑重新踩一遍。

---

## 6. 测试

跑 `flutter test`，当前基线 **610 通过 / 0 失败**。任何改动后这个数不能降。

数字从 660 降到 610 是 2026-12-07 清理遗留层的结果：删掉的 13 个测试文件，测的全是从入口不可达的死代码。**不要为了把数字做大而恢复它们** —— 那测的是没人调用的实现。

**硬规则：测试里挂 `MaterialApp` 必须显式给 delegate。**

```dart
localizationsDelegates: const [
  AppLocalizations.delegate,
  ...GlobalMaterialLocalizations.delegates,
],
```

`material_ui` 自带一套 `MaterialLocalizations`，其 `isSupported` 只认 `'en'`。只挂 `AppLocalizations.localizationsDelegates` 时，中文 locale 会抛 `No MaterialLocalizations found`。曾有 13 个测试因此全红，而产品代码是对的。

其他：

- 断言**导航结果**要用真实 `AppController`。`VisualV3Controller` 把 `page` getter 钉成了 `visualPage`，在 shell 层看不到跳转 —— 用它会写出永远为真的假断言
- golden 失败先看图再决定更新。`--update-goldens` 一把梭会把真实布局回归一起盖掉
- `test/_audit/` 是截图工具，产物 `failures/*.png` 只用于人工比对，不是断言
- 桌面 900×700、手机 390×844、折叠 360×800 三档尺寸是既有约定，新视觉测试沿用

---

## 7. 变更纪律

- **不要对没改过的文件跑 `dart format`。** 当前有 115 个文件与 formatter 输出不一致，项目也未在 CI 强制格式。整仓格式化会产生上千行纯空白 diff，把真实改动埋掉。只格式化你正在写的那个文件，且必须在提交说明里点明
- 删文件前先跑 `python tool/check_reachability.py`。零引用不等于死代码 —— 要看到它从 `lib/main.dart` 不可达。同名文件还会让 grep 误判
- `flutter analyze --no-pub` 必须 `No issues found`。`analysis_options.yaml` 已把 `dead_code`、`unused_import`、`missing_return` 提为 error
- 提交要能说清"这个版本包含什么"。一个提交一件事，不要把重构、格式化、功能混在一起
- 异步 fire-and-forget 用 `unawaited()` 显式标注，不要留裸 Future

---

## 8. 已知债务（写在这里，免得下一个人重新发现）

1. ~~16 个文件从入口不可达~~ —— **2026-12-07 已清理**：删掉 15 个遗留文件、778 行，连同 12 个只测它们的测试文件；4 个混合测试改成只留活着的部分（`data_services_test` → `plan_data_service_test`）。现在只剩 `lib/l10n/l10n.dart` 这个 10 行 barrel 在生产代码里不可达，但有 18 个测试文件 import 它，保留
2. **12 个文件超过 800 行**：`v3_dashboard_page` 2696、`v3_account_page` 2037、`v3_invite_page` 1580、`app_controller` 1407、`core_controller` 1361、`v3_traffic_page` 1226、`v3_components` 1209、`v3_auth_view` 1139、`v3_shell` 1116、`api_models` 1069、`v3_orders_page` 1066、`v3_shop_page` 891。拆分是独立议题，不要顺手做
3. **格式漂移 115 个文件**（见 §7）
4. `lib/v3/pages/v3_shop_page.dart` 顶部 `export` 了一个 dialog 的 key，是跨文件耦合，后续应挪到独立文件
5. `test/` 根目录 66 个文件平铺，未按域分组；`test/visual/` 已有 45 个，说明分组可行
6. `lib/shared/theme/app_icons.dart`（134 行）被 47 个文件引用，是唯一还挂在 `shared/` 下的设计 token。它和 `v3/theme/` 的 palette / motion 分居两处，属目录遗留；合并需要动 47 处 import，留作单独一次提交

---

## 9. 一句话

改动要能回答三个问题：**谁调用它、坏了哪个测试会红、删掉会丢什么**。答不上来就先别改。
