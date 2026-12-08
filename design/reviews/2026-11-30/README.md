# 2026-11-30 设计讨论记录

## 当前有效方向

用户最新要求为全新 UI 重构：新的视角、优雅、整洁、漂亮、实用。这里的“简洁”是界面感受，不是删减业务能力。

当前需求以 `NEW_DESIGN_FUNCTIONAL_BRIEF.md` 为准。全部旧配色、旧模板、旧导航和旧组件都不构成本次新设计的视觉约束；业务功能与状态必须完整保留。

## 历史讨论材料

`GEMINI_DESIGN_BRIEF.md`、`LITCHI_GEMINI_COMBINED_CONTEXT.md`、原始合图和 `LITCHI_GEMINI_DESIGN_PACK.zip` 是首次调研资料。

`gemini-prototype-original.html` 与 `litchi-elegant-review.html` 是前两轮沿旧设计语言的探索稿，方向已被用户后续指示替代，不是当前推荐方案或已批准的目标。

`GEMINI_DESIGN_RESPONSE.md`、`GEMINI_REFINED_RESPONSE.md` 与各轮 response JSON 是原始讨论记录，其中的断言不等于工程师验证或用户验收。旧会话第三轮最终仅返回无法理解问题的答复，未产生新的完整原型，故不能将第二轮代码作为第三轮结果。

后续已另开 Gemini 设计对话，仅提供合并功能清单，避免历史视觉锚定。

## 用户否决与当前工作

新账号回复生成的 `gemini-fresh-original.html` / `litchi-new-design.html` 已被用户否决：“很丑”“没有质感”。这份稿件仅保留讨论证据，不得作为重构实施目标。

已将反馈交回 Gemini：先设计三种有明显版式与材料差异的连接首页视觉稿，重点评审比例、字阶、空间、材质与图标细节，再扩展完整页面。功能清单仍有效，视觉样稿只覆盖首页不等于删减正式功能。

所有设计均处于评审阶段，尚未改动 Flutter UI 源码或生产网页。
