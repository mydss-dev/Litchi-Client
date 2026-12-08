# 设计规范待还债清单

> 生成时间：**2026-12-08** ｜ 由 `uiux-guardian-kit` 的 `audit` 模式自动生成，**请勿手工编辑本文件**（重跑会覆盖）。
> 状态跟踪请回写 `design/design-baseline.md §8.2` 技术债表；本文件只做"这一轮还剩什么"的快照。
> 规范来源：`design/design-baseline.md`（Token 唯一处）、`design/design-system.md`（状态/组件/响应式）。

## 0. 概览

| 类别 | 数量 | 级别 |
|---|---|---|
| Emoji（图标位） | 0 | P1 阻断 |
| 无障碍问题 | 0 | P2 |
| `var()` fallback 与 Token 不一致 | 0 | P2 |
| 彩色硬编码色值 | 0 处 | P3 |
| 固定高度 + overflow:hidden 风险点 | 0 | P3 |
| 对比度未达标（品牌/语义色） | 0 项 | P2 |
| 未验证项 | 5 | 需人工 |

**门禁预算**：`{}` —— 当前各项须 ≤ 预算，超预算即阻断提交。

## 1. P1 · Emoji（图标位不得用 Emoji）

无。

## 2. P2 · 无障碍

无。

## 3. P2 · `var()` fallback 与 Token 不一致

fallback 永不生效（Token 已定义），但会误导后续维护者以为有兜底。零风险修复：删掉 fallback 或改成 Token 的值。

无。

## 4. P3 · 彩色硬编码色值

无。

## 5. P3 · 固定高度 + `overflow:hidden` 风险点

不一定是缺陷，但必须用"最长内容"验证一次；验证通过的可以从清单里划掉。

无。

## 6. 对比度（品牌/语义色）

无。

## 7. 未验证（静态扫描覆盖不到）

- [Token 纪律] 未从 C:/Users/Mydss/Desktop/Litchi-Client-main/docs/LITCHI_DESIGN_SYSTEM_V1.md 解析到 Token（文件缺失或无可解析的 Token 表）：`var()` fallback 一致性检查跳过，硬编码与 Emoji 照常。
- [Token 纪律] 已扫 0 个文件；布局裁切 / 溢出 / 极端内容未验证（需浏览器实测或人工走查）
- [无障碍] C:/Users/Mydss/Desktop/Litchi-Client-main/lib/v3 下没有可扫描的源码文件，无障碍检查未执行
- [对比度] C:/Users/Mydss/Desktop/Litchi-Client-main/docs/LITCHI_DESIGN_SYSTEM_V1.md 里没有可解析的 Token 表（期望 | `--color-x` | `#hex` | … |），对比度检查跳过
- [布局与响应式] 断点取值分布：未发现。实际渲染的溢出/裁切/挤压需浏览器实测，静态扫描无法覆盖

## 8. 建议批次

| 批次 | 内容 | 完成后预算变化 |
|---|---|---|
| 1 | 清空 Emoji（P1，用户可见） | `emoji → 0` |
| 2 | 修 `var()` fallback（零风险） | `fallbackMismatch → 0` |
| 3 | 补焦点态 + 图标按钮 aria-label | `a11y` 下调 |
| 4 | 按文件分批 Token 化 | `hardcodedColors` 逐批下调 |

每批完成后执行 `npm run design:budget`，预算只降不升。
