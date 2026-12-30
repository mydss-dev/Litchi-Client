# Litchi Windows UI · V2 统一交付规范（2026-12-30）

设计入口：[Ardot 整套设计稿](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=58%3A1)。本次仅修改设计稿，不改变客户端业务代码、接口或部署。

## 1. 视觉基线

- 960×680 设计基准；72px 侧栏，44px 标题栏。顶部、侧栏、页面边线保持一致。首页 F 保留用户确认的连接按钮、地图、可展开的连接信息，不再新增套餐卡或流量卡。
- 页面容器 28px 边距；卡片间距按 12/16/24px 的既定层级，卡内 16/20/24px；同一行卡片等高、边线对齐。内容超出时区域滚动，不能压扁控件；固定操作不能遮住最后一项。
- 主操作和表单输入框 44px；工具栏及紧凑操作 36–42px（同区域统一）；图标点击区域至少 40px；开关 42×24；状态标签高度 28px，文字自适应宽度，不拉伸；国旗统一 48×36，白边旗帜加 1px 细轮廓。
- 卡片圆角 16px；模态 20px；输入和操作 12px；避免多层卡片嵌套和廉价高饱和渐变。
- Noto Sans SC / Windows 系统中文字体回退。页面标题 24/SemiBold，区块 17–18/SemiBold，正文 14–15，辅助 13，状态标签 12–13；弹窗标题 22/SemiBold。相同语义不出现不同字号/颜色。
- 统一左对齐文本、右对齐金额/数值、居中图标和按钮。只保留能帮助用户操作的描述。

## 2. 跨端共享主题

2026-12-30 用户确认：采用手机端 `V3Palette` 与 `V3Radius` 的语义层级，Windows 保留 F 的布局，禁止新增动效。唯一实现来源为 `src/theme.css`；所有普通组件引用共享颜色、圆角和间距变量，禁止写入色值、圆角或间距数值。

|角色|Light|Dark|
|---|---|---|
|画布|#F7F8FA|#0B0E11|
|卡片|#FFFFFF|#14181F|
|次级表面|#F3F4F7|#1C222B|
|分段底|#EDEFF3|#1C222B|
|品牌强调|#F25E48|#FF8A72|
|品牌选中淡底|#FFE8E2|#33231F|
|文字/次级文字|#17191E / #5D6470|#F0F1F3 / #A6ACB6|
|普通主按钮|#1F2024|#F0F1F3|
|连接状态绿|#137E4B|#3FD68C|
|细描边|#E9EAEF|#272C34|

浅色连接按钮通过同色相加深保证白字对比度。浅色与深色继承同一组圆角层级（12/16/22/28px、pill、glyph、半圆拉手）。F 地图弱化为静态中性点阵，不添加定位动画；纯白圆角卡片、细描边与轻薄阴影。72px 侧栏使用轻微底色差和极淡细分隔线、1.5px 线性图标，整组纵向居中，设置前一条短分隔线；选中态 12px 圆角。顶部通知 720px 宽/38px 高（内容长时自然增高）中性底，强调色限图标及必要操作。

F 展开态：底部 840px 横向单卡，左列节点、中列两行分段控件、右列上行/下行/本次流量/剩余流量；窄窗口按内容自然换行，不挤压主按钮。折叠态仅保留圆角拉手；拉手与窗口下边缘保持 20px 间距，展开态两组模式间 12px。断开时不渲染无意义 IP、实时速率或本次流量空占位，仅保留轻提示及有效剩余流量。剩余套餐流量来自真实后端账户字段；速度和本次流量来自本地核心实测，非计费流量，错误保持可见，不用假值。

## 3. 通用状态（同一组件统一实现）

- 加载中：保持原布局等高骨架，禁止加载完成上下跳动。
- 空结果：区分无记录和筛选无匹配；后者有清空筛选动作。不把请求失败当成空列表。
- 错误：就地说明原因、重试；连接错误保留可恢复入口，不遮掉唯一断开操作。
- 表单：错误贴字段；禁用与提交中区分；禁止重复提交，失败保留用户已填写数据。
- Toast：顶部单条轻量提示，成功/失败颜色按语义，不叠加；不要用 Toast 代替必须处理的错误。
- 对不可逆或需要明确确认的业务（取消订单、关闭工单、退出登录、佣金转入余额、提现）共用确认弹窗；取消和确认区分主次，真实后端成功后再反馈。
- 键盘：可聚焦、Tab 顺序合理、Enter 触发明确主操作、Esc 仅关闭可安全关闭的弹窗；Modal 焦点约束；控件交互不得依赖颜色或悬停才能理解。
- 动效：展开/收起 150–220ms，节点切换与连接反馈仅在适当位置动；减少动画设置生效。

## 4. 功能合同（以 Rust-Xboard 后端及旧版真实入口为准）

- 首页连接和节点选择：真实在线、失败、连接中、断开中、可用节点、IP/归属地均来自实际状态；地图不伪造节点地理位置。不重新引入套餐/流量卡。流量与套餐分别放现有页面。
- 节点：国旗与中文名称+英文副标题同高，标签独占一行；延迟胶囊紧凑；批量测速不改变所选节点，失败和超时可区分。
- 账户：账户偏好包含到期提醒、流量提醒、自动续费；修改密码包含当前、新、确认，按原 API 规则校验；不要做空壳开关。
- 钱包：充值按真实金额/支付渠道；提现方式由渠道配置，按实际可提现金额和后端最小金额校验；佣金转入支持全部并明确确认；任何数值不得取设计稿示例。
- 订单：列表和详情状态一致；优惠/余额抵扣等按返回字段显示；只有待支付订单可继续支付/取消。点击发起支付后，才出现确认支付完成入口；最终支付状态必须查询后台，不能本地假成功。
- 工单：新建、历史会话、回复、关闭；关闭后的工单不显示可编辑回复行为。
- 登录、注册、找回密码、登录入口按后端实际功能开关及验证规则，不增加无效字段或预期外的第三方登录。
- 邀请、流量明细、礼品卡、Telegram 绑定及设置保留现有业务功能，显示由后端配置决定。

## 5. 真实客户端实施验收（尚未进行）

- 采用共享设计 token 和真正共用组件，禁止按页面重复硬编码样式。先落实 F 首页，再按导航和交易链路逐项替换。
- 100%、125%、150% Windows DPI；最小窗口、长节点名/超长邮箱、0/1/大量节点和订单/工单；不同字体大小和深色模式。
- 登录、订阅、实际连接、断开、TUN/系统代理、商城/钱包/订单、工单、设置；真实成功及关键失败。
- 无需动 API、网络核心、计费、真实订单或生产部署。若有接口差异，列明证据再处理，不通过 mock 掩盖。


## 6. 画板索引

- [Windows 首页 F · 连接信息收起](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=58%3A1)
- [Windows 首页 F · 连接信息展开](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=61%3A1)
- [Windows 节点 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=73%3A1)
- [Windows 节点 · 批量测速 · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=103%3A1)
- [Windows 套餐 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=76%3A1)
- [Windows 账户 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=76%3A27)
- [Windows 设置 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=76%3A37)
- [Windows 流量明细 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=78%3A52)
- [Windows 订单 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=79%3A1)
- [Windows 工单 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=79%3A11)
- [Windows 邀请 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=79%3A21)
- [Windows Telegram 通知 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=79%3A41)
- [Windows 礼品卡兑换 · 弹窗 · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=85%3A1)
- [Windows 套餐结算 · 弹窗 · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=86%3A1)
- [Windows 支付 · 弹窗 · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=96%3A1)
- [Windows 新建工单 · 弹窗 · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=97%3A1)
- [Windows 登录 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=91%3A1)
- [Windows 注册 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=92%3A3)
- [Windows 找回密码 · Light · 960×680](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=92%3A8)

### 补齐的业务入口
- [订单详情](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=146%3A1)
- [工单会话](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=148%3A1)
- [账户偏好](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=149%3A1)
- [修改密码](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=151%3A1)
- [充值余额](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=153%3A1)
- [申请提现](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=155%3A1)
- [佣金转余额](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=157%3A1)

- [设置深色模式参考](https://ardot.tencent.com/file/763245351516730?web_only=1&node_id=162%3A1)

本轮原有 19 个主要画板调色，新增 7 个业务弹窗和 1 个深色设置示例，共 27 个本轮覆盖画板。深色其它页面按上表颜色语义实现；共享状态不重复画成独立业务页面，按第 3 节统一实现和验收。

## Implementation trial (2026-12-30)
- Windows titlebar is 44px and included in the approved 960×680 frame; minimum 720×560. Native minimize/maximize/close and drag remain routed through Tauri window commands. The 72px rail and connection controls use the Ardot coordinates.
- The connection overview restores IPv4/IPv6/location as approved. Native probes use the active core loopback HTTP proxy only, not a direct or system-proxy fallback: ipify IPv4/IPv6 endpoints and IPinfo lookup for the validated response address. Disconnected state makes no probe; changes to the selected node, auto choice, routing or connection invalidate the result. Timeout/no IPv6 is represented explicitly, not as made-up data. Region filters/flags reflect node naming only. The visual fixture uses synthetic document addresses; real live egress needs device verification. Map derives from the same original 96×48 grid and dot spacing used in Ardot.
- Existing native commands and backend contracts are kept; payment/withdrawal/gift/other actions must go through existing confirmation and validation. The design fixture uses synthetic data only.
- Token values are exclusively in the CSS theme declaration (white/dark/default system). Static scanner may count these definitions as hardcoded colors; they are token definitions, not hardcoded component styling. Desktop shell deliberately keeps a fixed navigation rail and scrollable workspace; mobile browser viewport rules do not apply.

Reference: [ipify API](https://www.ipify.org/) and [IPinfo legacy lookup](https://support.ipinfo.io/hc/en-us/articles/34121895556242-Legacy-Free-API-vs-IPinfo-Lite).

## 7. 统一桌面页面骨架（11:58 用户校正）

- `PageHeader`：24px 标题+13px 数量/副标，右侧最多两个 32px 轻描边 ToolButton，窄宽自然换行。

- `ToolButton`：32px、12px 圆角，统一 1px 细描边，主操作按语义使用已有 action；普通按钮 44px，同一圆角体系。

- `CompactSelect`：32px，统一按钮圆角与分割线，用于筛选/排序。工具栏最多两行（批量选择态独立出现）。

- `ServiceRow` 与节点行：44px 或更高、细线图标 1.5px、淡分割线、选中时细描边而非整块高饱和填充。

- 金额保留真实精度；大流量单位自然进位，准确原始值可查，不把 999999 假定为不限。无数据、失败、未测速分别表达；账户和节点数据不替换为样例。套餐名字仅显示层去 Emoji，购买 ID 与后端名称不改。不擅自编造推荐字段，当前套餐以实际账户 plan_id 识别。

- 布局线框：节点=页头 / 搜索+协议+延迟 / 地区+排序+批量 / 列表；套餐=页头 / 分段筛选 / 等宽两列卡片；账户=页头 / 账号条 / 套餐与钱包双卡 / 带图标服务列表 / 低调退出。三页统一固定页边距、卡片间距与字号。

## 8. 12/30 下午：以原稿核对次级页面

- 原稿 78:52：流量总览、今日及本月计费统计、设备额度、7/15/30 日趋势；仅从实际账户与已返回的计费记录计算。在线设备数不是设备额度，后台未提供可靠在线设备数，不编造。记录上限 500 时明确提示。明细保留供核账。
- 原稿 79:1、79:11、79:21、79:41：订单与工单使用独立搜索及状态筛选，邀请采用四项指标、邀请码/链接、返佣表格，Telegram 单行机器人及状态；保留支付取消确认、单个未关闭工单约束、佣金真实数据。邀请链接由原有受权接口核验后获取。返佣明细接口未返回被邀请人或结算状态，不猜造。
- 原稿 76:1：960×680 使用三列等宽卡，标题与徽标、价格、参数和操作对齐；窄窗退化为少列。当前套餐依据真实 plan_id，不假设推荐。
- 对比验收以实际 React renderer 的 960×680 截图与 Ardot 截图做并排走查，另跑 4 个尺寸、浅深色、三语言；示例数据只存在隔离 fixture。功能测试不能代替视觉验收。原始 UX 未改支付、提现、连接权限或服务 API。部分弹窗、完整 Windows 原生展示与用户实机仍需验收，不能宣称所有画板逐像素完成。

## 9. 官方 MCP 图层对齐（12/30 14:00）

- 27 张 Ardot 图纸（文件 763245351516730）用 MCP batch_read 读取实际布局，不以截图猜测。保留用户最新移动配色、72px侧栏和三栏首页展开方式。核心图层尺寸固化于 qa/ardot_layout_contract.json。
- 86:1 购买专用 696px 双栏布局（周期48高、右栏摘要、优惠码同行、整行提交）；96:1 独立 560px 支付（真实渠道卡50高、需付金额和实际余额）；146:1 订单详情独立 560px，列表动作分别进入付款及取消确认。保持真实 checkout_order 报价、优惠复核、支付状态验证和取消确认；不设置虚构默认渠道，不显示假支付成功。
- 工单创建/会话、账户偏好、钱包、礼品卡、认证按图纸专用结构。关闭知识库页面及其加载请求，保留原有工单和公告；不修改后端知识库或 native API 兼容路径。提现只使用真实后端可提现金额及支持方式，不添加无后端支持的任意提现额度；登录会话保留折叠入口。
- 现有业务状态与必要字段优先于示例稿，长文与更多控件可滚动，不能削弱信息/付款安全。实测 960×680 购买宽高696×513（设计696×508），独立付款560×384（设计560×380）、工单会话648px、划转500×309（设计500×320），普通节点行56px，套餐卡348px。状态不同导致高度变化属真实业务差异，非逐像素完全还原。

## 10. 12/30 真机反馈：节点页和旧版成熟交互

- 节点页以 2 列等宽独立卡片替代单列表，自动选择独占一行；过窄时自动退为一列。国旗与中英文名对齐，真实标签独占下一行。删除协议、倍率、协议/延迟筛选及批量选择；保留地区、搜索、全部测速、延迟排序。每节点小闪电独立触发原有端到端测速命令，不切换节点。标签从 Rust-Xboard user/server/fetch 读取，唯一名称+协议匹配，缺失或歧义不伪造。
- 首页公告与更新共用 38px 单行通知区，新版本优先，公告约 8 秒轮换，鼠标悬停、键盘焦点、阅读或安装时暂停；待付订单和错误提醒仍独立，既有真实更新/安装授权流程不变。
- 全局顶部 Toast 仅用于操作结果，默认 2.5 秒，错误 4 秒，单条可关闭；交易结果、用户需处理的失败与重试仍保持明确状态。不会挤动布局。
- 登录后账户状态五分钟后台同步，一次请求供首页和账户页使用；失败保留当前会话的上次成功数据并标记/重试，切换账户丢弃旧请求。未移植离线连接缓存。
- 托盘图标随原生核心有效连接状态切换彩色/灰色；断网保护和错误不冒充连接成功。保持安全退出和原有图标主体。

## 11. 12/30 15:35 交互边界修复

- 状态轮询单请求串行，定时器不废弃未返回的结果；操作结束重新确认实际状态。
- 节点地区补齐旧版常见国家/地区与国旗，名称、英文、代码、真实标签均可搜索；长名称优先于缩写，多地区歧义不猜，不等同出口 IP。延迟颜色与信号按同一地区阈值；测速闪电仍是独立动作。
- 待支付提醒仅关闭当时可见的实际未支付订单，新订单或替换订单再次提示；轮询失败不清空旧数据。
