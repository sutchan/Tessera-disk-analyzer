# Tessera UI/UX 优化分析报告

> 分析对象：Tessera v0.4.4（Rust + egui 跨平台磁盘空间分析器）
> 覆盖范围：桌面 GUI（`src/app/`、`src/ui/`）与静态官网（`site/`）
> 分析方法：UI 设计全栈专家团三阶段串行评审 —— 视觉方向 → 体验规范 → 工程落地与性能
> 结论性质：只读分析，未修改任何源码；所有问题均标注文件/行号，可逐条验证

---

## 〇、执行摘要

**总体判断**：Tessera 的功能完成度与状态覆盖相当扎实（扫描 8 种状态文案齐备、长操作可中断、双语一致、官网语义化良好）。问题集中在三类——**可访问性硬伤**（浅色主题对比度失效）、**交互模型冲突**（磁盘卷三套行为、单击即全盘扫描）、**设计标尺缺失**（字号 10 档、圆角 10+ 档、断点两套）。

**最高优先级（本轮必做）**：
1. **P0** 官网长文页浅色主题强调色未覆盖 → 链接/代码/焦点对比度 1.2–1.5:1（WCAG AA 要求 4.5:1）；且修复时若只补 token 会引入新 P0（按钮/跳转链接变近黑字，2.67:1）。
2. **P0** 磁盘卷侧栏单击即触发全盘扫描，与顶栏"单击选/双击扫"、文档描述三者冲突，属高成本误触。

**工程侧关键洞察**：预览刷新的真正瓶颈不在 260ms 频率，而在每次 `scanner.preview()` 持锁做 O(N) 全量遍历（100 万节点约 56 MB 分配/次）；但预览节点 ID 天然稳定，一个条件分支即可同时消除"点击目标漂移"与部分 O(N) 重算，是本轮**性价比最高**的改动。

**风格一致性立场**：所有方案均基于现有品牌资产做收敛与补齐，**不推翻重来**。Logo 三色（蓝 `#4F8CFF` / 青 `#2FB3A6` / 琥珀 `#FFC24B`）在 Rust、SVG、官网四处完全一致，是唯一品牌真源；优化方向是让字体、字号、圆角、断点、状态色向它对齐。

---

## 一、优先级总览表

| 编号 | 维度 | 主要问题 | 改进方案（摘要） | 预期体验提升 | 优先级 | 成本 |
|---|---|---|---|---|---|---|
| V-1 | 可访问性 | 长文页浅色主题 lime/mint/amber 未覆盖，对比度 1.2–1.5:1 | 补齐 light token **并同步翻转 btn/skip 文字**；抄首页已验证色值 | 浅色模式从"不可用"→ 过 WCAG AA（≥4.5:1） | **P0** | 低 |
| X-1 | 导航/安全 | 磁盘卷单击即全盘扫描，三套交互模型冲突 | 统一"单击选中/双击扫描"，新增 `selected_volume` 状态 | 误触发全盘扫描归零，符合文档承诺 | **P0** | 中 |
| V-2 | 视觉层级 | 桌面蓝 vs 官网 lime 双强调色轴断裂 | 品牌名统一蓝；蓝=交互、lime=营销 CTA、琥珀=选中/警示分工 | 官网→应用过渡主色不跳变 | P1 | 低 |
| X-2 | 交互反馈 | 无明确完成态，成功消息 8s 变暗且被统计覆盖 | 常驻"✓ 扫描完成·用时 X"徽标 + 状态分级图标 | 结果可信度提升，不再反复确认是否扫完 | P1 | 中 |
| X-3 | 交互反馈 | 260ms 预览刷新重建 focus/hovered，点击目标漂移 | 预览 ID 稳定时跳过 remap（条件分支） | 扫描中交互从"易错"→"稳定"；兼得性能收益 | P1 | 中 |
| X-4 | 表单流程 | 过滤 DSL 弱错误通道，未知 token 致 `matches()` 恒 false | 新增 `parse_with_errors` + 行内红字 + 一键清空 | 隐性失败归零，首次输入成功率提升 | P1 | 低-中 |
| V-3 | 视觉层级 | 字号 10 档、圆角 10+ 档、按钮两套、断点两套 | 建立 named scale：字号 7 档、圆角 3 档、断点统一 | 跨页无"换了产品"的错位感 | P1 | 低 |
| V-4 | 视觉层级 | treemap 9 色满铺视觉权重压过右栏列表 | 分类色降饱和、焦点描边语义统一、列表行高 21→24 | 动线从"先看色块"→"色块定位+读数值" | P1 | 低 |
| X-5 | 导航路径 | Esc 承载 6 种语义，扫描中 Esc=停止无确认 | 收敛为"关浮层/返回"两级，停止只保留显式按钮 | 按键可预测，误停扫描归零 | P1 | 低-中 |
| X-6 | 表单流程 | 导出口径不提示（CSV 全量/HTML 应用过滤/JSON 继承 min_size） | 导出对话框动态口径说明 | 减少"导错了"的返工 | P1 | 低 |
| X-7 | 响应式 | 工具栏固定 450px、4 视图窄窗每格 40px | 按 `available_width()` 分档降级 | 小窗/分屏从"拥挤溢出"→可用 | P1 | 中 |
| A-1 | 可访问性 | 首页 skip link 有样式无节点；主题控件语义两页不一致 | 补 `<a class="skip-link">`；统一 `role="switch"` | 键盘用户到达主内容从数十次 Tab→1 次 | P1 | 低 |
| A-2 | 可访问性 | egui 无障碍未启用（accesskit 被 `default-features=false` 关闭） | 加一个 `"accesskit"` feature；保键盘等价路径 | 读屏支持从"无"→"可接入" | P1 | 低（验证成本高） |
| V-5 | 视觉层级 | 品牌字体 Space Grotesk 资产 0 引用 | 官网 `@font-face` 接入；桌面设 Proportional 首选 | 首屏与标题栏获专属字形 | P1 | 中 |
| X-8 | 信息架构 | "找大文件"拆解到顶/左/中/右四区；缓存与快照概念重叠 | 两个列表加场景副标题、"最大文件"置顶；合并"历史扫描"分组 | 核心任务探索点从 4 处→1 处 | P1 | 低 |
| X-9 | 交互反馈 | 进度条恒为动画无阶段感知；标签命中预览无 debounce | 加阶段标签+用时；标签重算 500ms debounce | 长操作可预期；大目录不卡顿 | P1/2 | 中 |
| P-1 | 性能 | `scanner.preview()` 每次 O(N) 遍历 + 8×N 分配 | 复用缓冲、标签命中合并遍历、generation 分离 | 预览刷新耗时与内存 churn 显著下降 | P2 | 高 |
| A-3 | 可访问性 | 输入态 F5/O/Ctrl+数字先于 `typing` 判断触发；桌面无 reduced-motion | 调整快捷键判断顺序；动画改静态填充 | 输入不被打断；前庭敏感用户友好 | P2 | 低/中 |

---

## 二、视觉层级优化（Phase 1）

### 2.1 【P0】官网长文页浅色主题失效 —— 含"修复反噬"陷阱

**问题**：`site/assets/pages.css:20-27` 的 light 块只覆盖中性色（`--ink/--panel/--text/--muted` 等），未覆盖强调色。受影响规则：`a{color:var(--mint)}`（:45）、`.step b{color:var(--lime)}`（:159）、`code{color:var(--mint)}`（:173）、`.faq summary::marker`（:195）、`:focus-visible outline`（:259）。

**实测对比度**（工程侧复核）：

| 组合 | 当前值 | 建议值 | 建议值对比度 |
|---|---|---|---|
| `#c5ff6a` on 白 | 1.17:1 ❌ | `#38640f` | 7.00:1 ✅ |
| `#63dfc2` on 白 | 1.63:1 ❌ | `#0d7460` | 5.70:1 ✅ |
| `#ffc24b` on `#eef3ea` | 1.43:1 ❌ | `#93600a`（首页同值） | 4.76:1 ✅ |

**关键陷阱**：仅补 token 会制造新 P0。`pages.css:219` `.btn-primary{background:var(--lime);color:#0d140e}` 与 `:54-56 .skip` 在浅色下变成深绿底+近黑字 = **2.67:1**。首页已用独立覆盖解决（`index.html:654-659`：bg `#2f5f0c` / color `#f6ffe9`），修复必须一并照抄。

**方案**：
```css
html[data-theme="light"] {
  --lime: #38640f;  --mint: #0d7460;  --amber: #93600a;  --code: #0d7460;
}
code { color: var(--code, var(--mint)); }
html[data-theme="light"] .btn-primary { background:#2f5f0c; color:#f6ffe9; border-color:#2f5f0c; }
html[data-theme="light"] .skip       { background:#2f5f0c; color:#f6ffe9; }
```
`prefers-contrast: more` 的 light 块（:254-257）追加 `--code:#0a4c3e`。`.brand em`、`.step`、`:focus-visible` 自动继承，无需逐个改。

**预期提升**：浅色长文页从不可用变为全项过 AA；这是本轮**零编译风险、最高收益**的改动。

### 2.2 【P1】双强调色轴 —— 收敛而非统一

**问题**：桌面 accent 蓝 `#4F8CFF`（暗）/`#2563EB`（亮，`theme.rs:83,111`），官网主强调 lime `#C5FF6A`（`index.html:122-125`）。同一品牌官网内部也分裂：首页品牌名用 `--brand-blue:#4F8CFF`（:126），长文页 `.brand em{color:var(--lime)}`（`pages.css:89`）。

**方案（明确语义分工，不强行改首页营销轴）**：
- 品牌与交互 → 蓝；营销 CTA → lime；选中/警示 → 琥珀；辅助 → 青。
- `pages.css:89 .brand em` 改为 `var(--brand-blue, #4f8cff)`，`:root` 新增该 token，三处品牌名统一。
- 状态色跨端统一：`--success:#63dfc2 / #0d7460`、`--warning:#ffc24b / #8a5a08`、`--danger:#f06a6a / #c0392b`；桌面亮色 accent 建议改 `#1d56c9`（对比 6.51 vs 5.17）。
- 磁盘容量条（`volumes.rs:96-100`）：`<0.75` accent、`<0.9` warning、`≥0.9` danger 三段，与官网 amber 警示对齐。

**预期提升**：用户从官网下载→打开应用，主色不再跳变；状态色语义唯一。

### 2.3 【P1】字号/圆角/按钮/断点标尺缺失

**问题**：桌面字号出现 9.5/10/10.5/11/11.5/12/12.5/13/15/22 共 10 档（0.5px 差异属伪层级）；官网 mono 同样 9–12.5px 碎片化。圆角官网 7/8/9/10/11/12/13/14/18/24px 混用。按钮首页 46px/12px vs 长文页 40px/9px 两套。宽度 1180（首页 `.wrap`）vs 1040（`--max`）。断点首页 1020/900/760/420/340 vs 长文页 640/420。

**方案**：
- 字号 named scale（桌面/官网对齐）：`display 44–76 / h1 30–46 / title 15–16·26 / subhead 13·17 / body 12·16 / caption 11·13 / micro 10`。桌面收敛动作：9.5→10、10.5→11、12.5→13，11px 为 body 基准；官网 mono 收敛为 10/11/12。
- 圆角 3 档：小 8 / 中 12 / 大 18（7/9/10/11/13/14→12，24→18）。
- 按钮全站 `min-height:40; padding:0 16; radius:12`，首页 CTA 保留 46px 作为 large 变体；桌面 `small_button` 热区提到 ≥24px。
- 内容宽度区分语义：`--max-content:1040px`（长文）/ `--max-wide:1180px`（营销页），不再视为冲突。
- 间距 4px 基准：`--space-1..6`（4/8/12/16/24/32）；桌面 `add_space(3/5/6/7)` 归到 4/8，`GAP:7→8`、`HEADER:21→24`。

**预期提升**：字号 10→7 档、圆角 10+→3 档、按钮 2→1+1 变体；长时浏览疲劳下降，跨页一致。

### 2.4 【P1】treemap 与列表视觉权重失衡

**问题**：9 个高饱和分类色（`theme.rs:92-102`）满铺中央，右侧 272px 详情栏的"最大文件"用 8×9px swatch + 11px 字，精确数值沦为次要信息。`tag_strip` 仅 3px（`paint.rs:134-136`）。

**方案**：9 色统一降至 S≈45–55%/L≈55–65%（琥珀 `#C9A15A`、紫 `#8D79C6`、红 `#C77A80`）；焦点描边复用 `paint.rs:175-177 outline()`，并统一 selected 2.0px / hover 1.5px 的语义（工程侧确认 selected 描边**已存在**，属语义统一而非新增）；`tag_strip` 3→4px；列表行高 21→24、标题 12.5→13px。

**性能注**：降饱和零每帧成本；真正每帧热点是每 tile 调 `fit()`（`paint.rs:60,99`，6000 tile/帧上万个 String 分配），建议缓存 fitted 文本到 `DrawnTile`，收益远大于描边优化。

### 2.5 【P1】品牌字体闲置

**问题**：`assets/brand/fonts/SpaceGrotesk.ttf`（136,676 B）全仓 0 引用；官网 `--sans` 无 `@font-face`，桌面 `fonts.rs:16-30` 只装 egui 默认 + 系统 CJK fallback。

**方案**：官网加 `@font-face` 并把 `--sans` 前置 Space Grotesk（中文仍走下位字体）；桌面设为 Proportional 首选。注意两个工程陷阱：① CJK fallback 只 push 到 Proportional，**不要进 Monospace**（`fonts.rs:24-29` 当前两个 family 都 push，会破坏等宽对齐）；② `FontTweak.scale` 是纯视觉缩放，"does not affect text layout"（epaint 源码），若用它对齐西文会与 `text.rs` 手算宽度打架，应统一度量来源。

---

## 三、信息架构与导航路径（Phase 2）

### 3.1 【P0】磁盘卷交互三套模型冲突 + 误触全盘扫描

**问题**：
- 侧栏 `sidebar/volumes.rs:50-69`：**单击即 scan_request**（高成本不可逆操作，耗时数十秒，无确认）。
- 顶栏 chip `toolbar_actions.rs:41-46`：单击=开选择菜单、双击=扫描下一卷；弹层项 `:82-85→105-107` 单击=扫描。
- 品牌名双击也扫描下一卷（`toolbar.rs:29-59`）。
- guide（`site/guide/index.html:219`）描述的是顶栏模型，与侧栏实际行为矛盾；README 承诺"单击换卷/双击扫描"。

**方案**：统一"单击=选中/进入候选、双击=扫描"。
1. `core.rs` 新增 `pub selected_volume: Option<usize>`（因 `current_volume_index()` 是派生值，无法表达"选中未扫描"）；`SidebarActions` 新增 `select_volume`。
2. 抽纯函数便于单测：
```rust
enum VolumeIntent { Select(usize), Scan(usize), None }
fn volume_intent(clicked: bool, double_clicked: bool, index: usize) -> VolumeIntent {
    if double_clicked { VolumeIntent::Scan(index) }
    else if clicked { VolumeIntent::Select(index) }
    else { VolumeIntent::None }
}
```
3. `volumes.rs` 按 intent 分派；hover 文案改"单击：选中 / 双击：扫描"（中英各一）；选中态用 accent 描边，当前卷仍用 `●`；工具栏 chip 与 help 对话框同步说明。

**预期提升**：高危误触归零，交互模型与文档一致，侧栏/顶栏行为可预测。

### 3.2 【P1】信息架构：核心任务被拆散 + 概念重叠

**问题**：
- "找大文件"分散在顶部过滤栏、左侧扫描摘要、中央树图、右侧"内容列表+最大文件"四区；两个列表语义相近（当前目录子项 vs 全盘 Top-N）却无命名区分。
- "缓存扫描"（内存、多份、即时）与"快照"（磁盘、单份、可能过期）同屏并列（`sidebar/cache.rs:22-65`），用户无法判断点哪个。

**方案**：右栏两个列表加场景化副标题（"当前目录内 / 全盘 Top 18"）并将"最大文件"置顶；缓存与快照合并为"历史扫描"分组，用样式区分"本次会话（即时）"与"上次快照（带时间戳、可能过期）"，把 hover 文案（`cache.rs:58-61`）提升为常显副标题。侧栏四组（卷/摘要/缓存/标签）加可折叠 section 头，默认展开卷与摘要。

**预期提升**：核心任务首次完成路径从 4 处探索→1 处直达；快照过期误判下降。

### 3.3 【P1】Esc 多义 + Back/Up 重叠

**问题**：`actions.rs:62-77` 中 Esc 依次承载 picker/help→settings→tag→export→stop_scan→go_up 共 6 种语义；"扫描中 Esc=停止"会把耗时扫描变成部分结果，与"关闭对话框"共用键，易误操作。Back（`nav.rs:30-59` 用 `history.pop()`，记录焦点跳转序列）与 Up（父目录）多数场景结果相同。

**方案**：Esc 收敛为"关浮层/返回上一级"两级；停止扫描从 Esc 链移除，仅保留工具栏+浮层显式按钮。Back 文案强化为"上次查看位置"，Up 保持"父目录"；或合并为单一"返回"按钮 + 面包屑承担 Up。

**预期提升**：按键可预测，误停归零，返回路径唯一明确。

---

## 四、交互反馈（Phase 2）

### 4.1 【P1】缺少完成态

**问题**：`apply.rs:67-96` 扫描成功仅写一条 status 文本；`status.rs:31-41` 该消息 8s 后由 text 变 dim 且被树统计替代。侧栏有"实时预览·正在扫描"（`scan_summary.rs:33-42`），完成态却无对等标识。Phase 1 亦确认缺成功色。

**方案**：`core.rs:64` 的 `status: Option<(String, Instant)>` 升级为带 kind 的结构：
```rust
pub enum StatusKind { Info, Success, Error }
pub struct StatusMessage { pub kind: StatusKind, pub text: String, pub at: Instant }
pub status: Option<StatusMessage>,
pub completion: Option<CompletionBadge>, // 常驻，不进 mod.rs:106-113 的清理
```
`apply.rs` 成功路径写 `completion`（label + `human_duration`）；`status.rs:31-41` 先画"✓ 扫描完成·用时 X"徽标（success 语义色、不淡出）再画瞬时消息。14 处 status 赋值由编译器兜底，需一次改完。`status.rs:38` 硬编码 `720.0` 改 `ui.available_width() - reserved`。

**预期提升**：结果可信度提升，用户不再反复确认"扫完了吗/这是预览还是最终"。

### 4.2 【P1】进度无阶段感知

**问题**：`ui.rs:133-138` 动画进度条（注释明确"总量未知，避免恒为 0% 误导"），但用户不知处于枚举哪个阶段、还要多久；FAQ 基线（40 万文件/146 秒，`guide/index.html:101`）界面内不可用。

**方案**：保留动画条，叠加阶段标签（`ui.rs:140-156` overlay 内快速版）：
```rust
let phase = if progress.files == 0 && progress.dirs <= 1 { lang.t("Traversing…","遍历中…") }
  else if progress.current_dir.is_empty() { lang.t("Finalizing…","汇总中…") }
  else { lang.t("Walking folders","正在遍历文件夹") };
ui.label(RichText::new(phase).small().color(palette.accent));
```
严谨版给 `Progress`（`scanner/mod.rs:122-133`）加 `phase: ScanPhase` 由 worker 设置，避免 UI 猜语义（注意该字段不得进入快照，当前 snapshot 只存 Tree）。

### 4.3 【P1】260ms 预览刷新导致交互漂移（兼性能）

**问题**：`live.rs:33-38` 每 260ms `install_preview`；`:76-88` 重建 focus/history/selected/hovered（hovered 每次置 None），`scan.rs:44-48` 清空 top_files/tag_hits → 用户在预览阶段点击/下钻时目标漂移、hover 消失、选中丢失。

**工程侧关键洞察**：预览节点 ID 是 append-only arena 的位置索引（`preview.rs:72,173`），父子 appending 单调、root 恒定 → **同一 root 的 preview→preview 之间 NodeId 天然稳定**，路径 remap 对预览完全不必要：
```rust
let stable_preview = self.tree_is_preview && same_root;
if stable_preview {
    // 只做边界检查，保留 focus/selected/hovered/history 原样
} else { /* 现有 remap */ }
```
注意：完成扫描→预览、换 root 时仍需 remap。`tag_hits` 须走独立通道，不能随 generation 冻结（`frame_cache.rs:3-4` 要求标签编辑即时生效）。

**预期提升**：一个条件分支同时解决交互漂移与每视图 4 类路径查找，是本轮**性价比最高**改动。

### 4.4 【P2】空状态与消息持久性

`details/files.rs:8-10` 在 `top_files.is_empty()` 时直接 `return None`，整块消失（内容列表有明确空态 `children.rs:65-78`）——应补"没有匹配的文件/该范围无文件"。`status.rs:32-36` 所有消息 8s 后统一变暗，错误/取消类应常驻或加"!"图标直到下次扫描，权限错误给可点击详情入口。

---

## 五、表单流程（Phase 2）

### 5.1 【P1】过滤 DSL 弱错误通道

**问题**：`bars.rs:113` hint 直接写 `>10mb *.mp4 type:video name:cache`；`Filter::parse` 无 `Result`。工程侧校正：错误通道并非完全不存在——`Filter.unknown` 已存在（`filter/mod.rs:30`、`builder.rs:24-89`），`describe_for` 会输出"未识别"（`filter/mod.rs:120-126`，显示在 `bars.rs:155-166`）；但未知 token 会让 `matches()` 恒 false（`filter/mod.rs:46-48`），用户看到的是"没有匹配项"而非语法错。

**方案**：保留 lib 层 `Filter::parse` 兼容，新增：
```rust
impl Filter {
    pub fn parse_with_errors(raw: &str) -> (Self, Vec<String>) {
        let filter = Self::parse(raw);
        let errors = filter.unknown.iter()
            .map(|t| format!("Unrecognized token: {t}")).collect();
        (filter, errors)
    }
}
```
`View`（`state.rs:118-131`）增 `filter_errors`，`nav.rs:114-121 apply_filter` 改用新方法；`bars.rs` 在过滤行下方加红字行内提示，并复用已存在的"一键清空"（`bars.rs:119-127` + `nav.rs:123-127`）。错误文案含动态 token，`Lang::t`（`i18n.rs:40` 只收 `&'static str`）不适用，需 `match lang + format!`。决策：错误时保留过滤应用（恒 false 会显式显示"无匹配"），只加红字不静默回退。

**预期提升**：隐性失败归零，首次输入成功率提升。

### 5.2 【P1】导出口径不提示

**问题**：JSON 继承 min_size（`actions.rs:99-103`）、HTML 应用当前过滤（`:129-133`）、CSV 始终全量（`export_to → write_csv(...,None,0)`）；官网 FAQ（`guide/index.html:110-112`）专门解释这点，应用内却零提示。

**方案**：`ExportDialog`（`export.rs:75-92`）加按 kind 显示的动态说明（"将应用当前过滤 / 导出完整列表"），复用 describe 文本风格。注意只改文案不改实际口径。

### 5.3 【P1】设置即时保存无说明 + Reset 无确认

`dialogs/settings.rs:117-136` draft 变化即刻写盘、`settings.rs:90-99` Reset 立即生效并跳回 General tab。用户以模态对话框心智预期"关闭=应用、取消=放弃"。**方案**：采用"即时生效"模型但在 General 常显"更改即时保存"（`:42-49` 已有类似说明），Reset 加二次确认，About 页隐藏 Reset。避免改为标准"应用/取消"（会推翻现有即时预览体验）。

### 5.4 【P2】其他表单问题

- 深度控制仅 -/+ 按钮（`bars.rs:134-154`），4→9 需 5 次点击：点击数字弹 DragValue 或滚轮调节。
- 路径选择器只列子文件夹且单击即进入（`picker/view.rs:96-120,132-134`），无法选单个文件：把"扫描当前目录"快捷入口上移常显，并说明路径框可直接填文件路径。
- 标签规则无命中预览（`dialogs/tags.rs:60-84`）：规则框下方实时显示"匹配 N 个文件 · X MB"，需配 debounce（见 6.3）。

---

## 六、响应式适配与可访问性

### 6.1 【P1】桌面窄窗无降级

- 工具栏 `toolbar.rs:65-66` 固定 `buttons_width=450`、input clamp[112,720]，同屏还有卷芯片 86px、视图切换 3 个、设置 92px，整行 `ui.horizontal` 不换行 → 窗口 <800px 挤压溢出。
- 4 视图 `panes/mod.rs:21-49` 简单对半、`.max(40.0)` 仅防负宽 → 窄窗每格极窄且会出重叠矩形。
- 两侧面板 min 210 + 228 = 438px 挤压中央。

**方案**：用 `ui.available_width()` 分三档：`<900` 隐藏品牌名/图标、`<760` 折叠视图切换为下拉、`<700` 自动收起侧栏/详情为抽屉并把 4 视图降为 2（提示"窗口太窄，已临时显示 2 视图"）；4 视图阈值建议每格 <220px 触发降级。

### 6.2 【P1】官网断点两套 + skip link 缺失

**问题**：首页断点 1020/900/760/420/340（`index.html:805-853`）vs 长文页 640/420（`pages.css:237-248`），同窗宽跨页布局跳变。首页 `index.html:136-141` 有 `.skip-link` 样式但全文无对应节点（工程侧校正：不是"完全没有"，是"有样式无节点"）；guide/cli 有真实节点（`guide:135`/`cli:94`，样式名 `.skip`）。主题控件首页用 `role="switch" aria-checked`（:949），长文页用普通 button + aria-label（`guide:154`/`cli:113`）。

**方案**：统一 1024/768/480 三档，长文页复用首页 token（已共享 `pages.css`，成本低）；首页 `<body>` 顶部补 `<a class="skip-link" href="#main">`；长文页主题按钮改 `role="switch" aria-checked` 并由 JS 同步（页脚 setTheme 扩展即可）；类名 `.skip-link`/`.skip` 择一。

### 6.3 【P1/P2】egui 无障碍与动态效果

**问题**：`Cargo.toml:35-40` 用 `default-features=false` 且 features 未含 accesskit（eframe 0.38 中 `accesskit` 本是默认 feature，registry `eframe-0.38.0/Cargo.toml:61-72`）→ 标准 widget 未接入平台无障碍树；treemap tile 全是 `Painter` 自绘（`paint.rs:41/92/96`），不会自动入树；Tab 按绘制序而非逻辑序。

**方案**：短期——加一个 `"accesskit"` feature 让标准 widget 入树；保证所有操作有键盘等价路径（当前大部分已有 Ctrl+O/F5/Ctrl+1/2/4/Esc/Backspace）；help 中声明自绘区域无障碍限制。长期——自绘 tile 语义化（高成本，本轮推迟）。

其他：`actions.rs:36-61` 把 F5/O/Ctrl+数字移到 `typing` 判断之后（与 Backspace/Esc 一致，需产品确认输入框内是否屏蔽 Ctrl+O）；桌面 `ui.rs:115` spinner 与 `:135-138` animate 无 reduced-motion 处理（egui 0.38 仍无该 API，需自加设置项或 winit 层，本轮推迟）；视图切换 hover 补快捷键（`toolbar.rs:138` 仅有布局描述）；`cli/index.html:356` 主题按钮 aria-label 只写中文，切到 en 仍读中文（既有双语缺陷）。

---

## 七、性能深潜（Phase 3）

### 7.1 预览刷新的真实热点

单次预览链路（`live.rs:33-38 → install_preview:62-94`）：

1. **`scanner.preview()` 最贵**：`scanner/preview.rs:24-184` 持锁遍历 worker 全量 node arena，每次分配 8 个 `Vec<nodes.len()>`（约 56 B/节点）→ 100 万节点约 **56 MB/次分配**，260ms 一次约 224 MB/s churn，且全程持锁阻塞 worker。输出有 `MAX_PREVIEW_NODES=12_000` 上限，但**输入遍历无上限**。
2. `remap_node` 逐视图 `Tree::find_path`（`live.rs:75-88`）——见 4.3，预览期间可跳过。
3. `generation += 1`（`live.rs:89`）让 `frame_cache.rs:35-56` totals/children 同时失效 → sidebar `category_totals()` O(N)、details 重建排序、top_files `largest_files(18)` O(N)+堆（`tree.rs:160-185`）、`recompute_tags()` O(N×T)（`live.rs:93`）、每视图 `filtered_sizes` O(N)+新分配、每视图重跑 treemap layout（≤6000 rects）。

**单次预览 ≈ 6–8 次全树遍历 + 多份 O(N) 分配；4 视图时后两步各 ×4。**

**高价值低风险**：4.3 的 preview ID 稳定化（条件分支）。
**generation 分离**（中高风险）：`tree_generation`（内容真变化才递增，驱动 frame_cache/layout/filtered）与 `interaction_generation` 分开，用轻量指纹（`nodes.len + total_size + root.children.len`）判定；注意 `tag_hits` 独立通道。
**更大收益但可推迟**：复用 `preview::build` 的 ids/owners 缓冲（改 `&mut Shared` 传入）避免 8×N 分配，标签命中合并进同次遍历；`poll_scanner` 每帧 clone `current_dir: String`（`scanner/mod.rs:129`）可降频。

### 7.2 标签命中预览 debounce

`TagSet::hits`（`tags/mod.rs:90-122`）无标签时早退（仅 O(N) Vec 分配），有标签时 O(N×T)：8 标签 × 100 万节点 ≈ 800 万次 `matches` + 16MB 分配，每 260ms 一次 → 主线程卡顿。**方案**：`install_preview` 里的 `recompute_tags`（`live.rs:93`）改为置 `tag_dirty` + 500ms 窗口；用户手动改标签路径（`tag_actions.rs:56,66`）保持同步 recompute，不影响"即时生效"。

### 7.3 文本宽度估算

`text.rs:25-40` 把 CJK 一律按 1.0×、ASCII 小写 0.53× 估算，长文件名偏早省略。**不推荐**在 tile 层用 `Galley`（`paint()` 签名是 `&Painter`，改 `&Ui` + 每 tile layout 会在 6000 tile/帧成新热点）。**推荐折中**：启动时采样 ASCII + 常用 CJK advance 生成一次性宽度查找表（`OnceLock<Vec<f32>>`），`fit()` 查表代替手算系数；少量长文本（状态栏/面包屑）单独用 Galley 精确截断。

---

## 八、落地路线图（3 批次）

### 批次 1 · 低风险高收益（立即做）
**清单**：§2.1 全部（token + btn/skip 翻转 + prefers-contrast）；§2.3 Web token 抽取 + `theme.rs scale` 常量化；§2.5 官网 `@font-face`；§2.2 品牌色轴统一。
**验证**：`cargo test`（当前 85 测试）；axe DevTools / Lighthouse 跑 guide+cli × light/dark × prefers-contrast；对比度校验：mint on white ≥4.5、btn 文字 ≥4.5、code ≥4.5；手动核对 `.brand em/.step/.faq marker/:focus-visible`。
**回归重点**：**必须逐项检查 `.btn-primary` 与 `.skip` 浅色文字**（漏改即新 P0）；官网首页内联 CSS 与 pages.css 色值同步。

### 批次 2 · 交互逻辑（随迭代做，需配测试）
**清单**：§3.1 单击/双击统一；§3.3 Esc 收敛 + 快捷键顺序；§5.1 过滤错误；§5.2 导出口径；§5.3 设置说明与 Reset 确认；§6.2 skip link + 主题语义。
**验证**：`cargo test` + 新增单测（`volume_intent` 纯函数、`parse_with_errors`、快捷键顺序）；手动交互矩阵 ≥8 场景（侧栏单击/双击、chip 单击/双击、弹层、输入框内 F5/O/Ctrl+1、Esc 各层级）；中英双语逐条核对 `help.rs:52-57` 与所有 hover text。
**回归重点**：`app/volumes.rs` 既有 3 个测试（`path_belongs_to`）保持；`selected_volume` 与派生 `current_volume_index()` 的优先级需明确定义；导出文案变更不改实际口径；`cli/index.html:356` aria-label 双语修复。

### 批次 3 · 状态机 + 性能（谨慎排期）
**清单**：§4.1 完成态徽标（14 处 status 调用点）；§4.3 preview ID 稳定化（**先做**，一个分支见效）→ 再 generation 分离；§5.4/7.2 标签 debounce；§2.5 桌面字体嵌入 + CJK 移出 Monospace；§6.1 窄窗分档；§6.3 accesskit feature；§7.3 `fit()` 宽度查表；reduced-motion 设置项。
**验证**：`cargo test` + `cargo test --features screenshot`；用 ≥50 万文件目录做前后基准（帧率、单次 preview 耗时、常驻内存）；截图回归（`site/assets/preview.png` 等需刷新）；启用 accesskit 后各平台无障碍检查。
**回归重点**：`frame_cache.rs:3-4` "标签编辑即时生效"不得被 debounce 破坏；`TESSERA_FONT` 覆盖路径（`fonts.rs:34-42`）；快照恢复（`core.rs:163-165`）；预览→完成切换时 view focus/selected 不跳。

---

## 九、风险与注意事项

| 类别 | 事项 |
|---|---|
| egui 版本 | eframe 0.38；`FontTweak.scale` 不影响 layout；`ctx.set_fonts` 做完整 TTF 字节比较；无 reduced-motion API；自绘 tile 不进无障碍树 |
| i18n | `Lang::t(en,zh)` 只收 `&'static str`（`i18n.rs:40`）→ 动态错误文案需 `match lang + format!`；新增文案必须中英成对；首页（data-i18n+JS）与 guide/cli（双份文本+CSS）两套实现是维护隐患，长期应统一 |
| Web 双实现已漂移 | amber dark `#ffc266`(`index.html:125`) vs `#ffc24b`(`pages.css:14`)；skip 类名不同；断点两套；`--brand-blue` 仅首页有。建议抽 `site/assets/tokens.css` 为唯一真源；本轮不抽则双向注释指向同一色表 |
| 快照兼容 | 本轮不碰 `Tree` 序列化（`cache/codec.rs`）；严谨版给 `Progress` 加 `phase` 须确认不入快照（snapshot 只存 Tree，`apply.rs:65`） |
| 状态重构面 | `status` 类型变更涉及 14 处赋值 + 1 处读取，编译器可兜底但需一次改完 |
| 截图资源 | palette 变动后 README/site 截图与 `--features screenshot` 产出需刷新，否则文档与实现不一致 |
| 性能基准 | egui 自带 `profiling::function_scope!`（`set_fonts` 已用）可做火焰图；建议把"单次 preview 耗时"作为验收指标而非只看视觉流畅度 |

---

## 十、设计风格一致性原则（贯穿全部改动）

1. **Logo 三色是唯一品牌真源**：Blue/Teal/Amber 用于品牌识别与产品 UI；Lime/Mint 仅作官网营销强调轴，语义分工明确而非互相替代。
2. **双主题 token 全覆盖**：任何强调色 token 在 light 下必须有深色变体；同时检查使用 token 的组件文字对比度（防止 token 变深后文字近黑）。
3. **一个标尺**：间距 4px 基准；字号 7 档；圆角 3 档；断点统一 1024/768/480。
4. **高饱和只给数据**：分类色只出现在 treemap/swatch，不用于 chrome 文本。
5. **状态色语义唯一**：success/warning/danger 跨端同值、各有明确 UI 位置（完成态徽标、容量条三段、行内错误）。
6. **改动即收敛**：新增 token/常量时复用既有变量，禁止新增第四种圆角、第十一种字号或第三套断点。

---

*本报告由 UI 设计全栈专家团三阶段协作产出：视觉设计（frontend-design-architect）→ 体验设计（ux-ui-designer）→ 前端工程与性能（frontend-engineer），主理人汇编。所有结论基于实际源码阅读，未修改任何文件。*
