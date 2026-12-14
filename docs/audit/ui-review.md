# Tessera GUI/UX 审查报告

> 基线：v0.4.4（`84156ee`），审查范围：`src/app/`、`src/ui/`、`src/treemap/`、`src/fonts.rs`、`src/main.rs`，以及 `docs/functional-spec.md`、`README.md`、`docs/README.en.md`。
> 审查方式：逐文件通读 + 与功能规格/README 承诺交叉核对。
> 环境限制：本机没有 `cargo` / `rustc`，**所有代码改动均未编译验证**；只落地可人工核对正确性的小改动，风险稍高的改动仅列为建议。未执行任何 `edgeone` CLI 命令。
> 行号说明：以下 `文件:行号` 均指本轮改动前的基线版本；已落地改动的新行号在对应条目中另行说明。
> 后续状态（2026-12-12 收口，提交 `e4122cd` 等）：本报告是 `84156ee` 基线的审查快照，表格里的“**未落地**”只描述审查当时。收口提交已补齐两项主要遗留：Esc 现按顺序关闭 Settings / 标签编辑器 / 导出对话框（原 `src/app/actions.rs:50-62` 的 `if typing { return; }` 提前返回问题一并处理）；过滤隐藏全部子项时树图画布改画“无匹配项”提示（`src/ui/panes/pane.rs`）。窄屏负间距钳制、导出失败文案共享、详情悬停文案修正也已落地。这些改动已通过 `cargo test --all-targets`（91 项）、严格 Clippy、`cargo fmt --all --check` 与两种特性的 `--all-targets` 构建验证，因此上述“均未编译验证”只描述审查当时的环境，不代表最终交付状态。
> 仍需排期的高级项以 [P3 遗留任务](../tasks.md) 为准：预览 generation 导致的缓存抖动、扫描结束同步写快照可能阻塞 UI、`reveal` 二义与 `Option<bool>` 命名收敛、工具栏/侧栏魔法数字常量化、树图瓦片的键盘与读屏语义（对应功能规格 NFR-06 既有缺口）。最终交付内容见 [CHANGELOG `[Unreleased]`](../../CHANGELOG.md) 与 [tasks-done.md 2026-12-12 条目](../tasks-done.md)。

## 1. 审查发现清单

### 1.1 交互一致性与文档承诺

| 级别 | 发现 | 证据 | 影响 |
| --- | --- | --- | --- |
| 中 | README 承诺裸数字键 `1`/`2`/`4` 切换视图，实现要求 Ctrl/⌘ 修饰键 | `README.md:119`、`docs/README.en.md:119` 写 `1`/`2`/`4`；`src/app/actions.rs:37-45` 在 `input.modifiers.command` 分支才处理 `Num1/Num2/Num4`；应用内帮助 `src/app/help.rs:52-57` 与关于页 `src/ui/dialogs/settings/sections/about.rs:92-95` 写的是 `Ctrl+1/2/4` | 按 README 操作无响应；三处文案互相矛盾。**已修复文档** |
| 中 | 功能规格承诺“文件可双击打开”，实现只做树图内定位/选中 | `docs/functional-spec.md:160`（原）；`shell::open` 仅在 `src/shell.rs:28` 定义、全仓无调用；`src/app/nav.rs:81-93` 的 `file_manager` 只调用 `shell::reveal` / `shell::open_container`；树图双击文件走 `src/ui/panes/pane.rs:139-148` 的 `clicked()` 选中分支；详情列表双击文件走 `src/ui/panels/details/mod.rs:81-91` → `nav.rs:61-77` 定位父目录并选中 | 用户期望调用系统默认程序打开文件，实际不会。**已修复文档** |
| 中 | 详情列表悬停提示 “Double-click to open” 与实际行为不符 | `src/ui/panels/details/rows.rs:60-63`（原）被两处复用：`children.rs:44-63`（双击=放大/定位）与 `files.rs:21-39`（只有 `.clicked()`，无双击动作）。全链路没有“打开”动作 | 误导性提示。**已修复文案** |
| 中 | 过滤后所有子项被隐藏时，树图画布空白且无任何说明 | `src/ui/panes/pane.rs:59-67` 只在目录**真的没有子项**时画 “Nothing here”；若子项存在但全部被过滤，`src/ui/treemap_view/layout.rs:99-101` 的 `items.is_empty()` 直接返回，`omitted_nodes` 仍为 0，因此 `pane.rs:94-107` 的“未绘制”提示也不触发。详情栏 `src/ui/panels/details/children.rs:65-77` 反而有 “Empty, or everything is filtered out.” | 同一状态在两处面板反馈不一致，用户可能误判为渲染故障。建议：当 `layout_stats.drawn == 0 && view.filter_active()` 时在画布中央画“无匹配项，试试清空过滤”。**未落地**（涉及绘制分支，需编译验证） |
| 中 | Esc 关闭对话框的行为不完整，且输入框聚焦时 Esc 完全失效 | `src/app/actions.rs:50-62`：`if typing { return; }` 位于 Esc 处理**之前**；Esc 分支只处理 `picker_open`/`help_open`、扫描中停止、否则 `go_up()`。`settings_open`、`export`、`tag_dialog` 三种对话框没有 Esc 关闭路径 | 用户只能用 Close/Cancel/窗口 X；与“Esc 关闭弹窗”的通用预期不一致。建议将 Esc 处理提前并把三个对话框状态纳入。**未落地**（行为变更） |

### 1.2 状态管理

| 级别 | 发现 | 证据 | 影响 |
| --- | --- | --- | --- |
| 建议 | 预览刷新每 260ms 递增 `generation`，导致派生缓存整体失效 | `src/app/scan/live.rs:89` `generation += 1`；`src/app/nav.rs:129-144` `ensure_filtered` 以 `(generation, filter_text)` 为键重建过滤权重；`src/app/frame_cache.rs:35-43` `category_totals` 以 generation 为键；`src/ui/panes/pane.rs:77-92` 布局键也含 generation | 40 万节点规模下，扫描期间每 260ms 重算一次 `filtered_sizes` + `category_totals` + 全部可见视图布局。建议拆分“树内容版本”与“预览刷新版本”，只让前者失效详情统计缓存 |
| 建议 | 扫描完成后同步写默认快照，可能阻塞 UI 线程 | `src/app/scan/apply.rs:62-66` 调用 `save_snapshot()`；`src/app/session.rs:10-24` 内为同步 `tessera::cache::save` | 大目录扫描结束瞬间可能卡顿。建议异步化或分帧提交（架构改动，未落地） |
| 低 | 状态提示 8 秒变暗、10 秒清除 | `src/app/status.rs:31-36`（8s 改 `dim`）与 `src/app/mod.rs:106-113`（10s 置 `None`） | 看起来是有意的淡出效果，非缺陷；仅记录以便后续确认 |

### 1.3 可访问性、空状态、字体与响应式

| 级别 | 发现 | 证据 | 影响 |
| --- | --- | --- | --- |
| 建议 | 树图瓦片由 `Painter` 直接绘制，没有键盘焦点/屏幕阅读器语义 | `src/ui/panes/pane.rs:29-93`、`src/ui/treemap_view/paint.rs:12-36`；所有交互依赖 `hover_pos` 与鼠标点击。`docs/functional-spec.md:280-283`（NFR-06）已明确此为公开产品前的缺口 | 已知限制，非本轮回归。长期应补方向键导航与语义标签 |
| 低 | 极窄中心区下空状态按钮可能产生负间距 | `src/app/ui.rs:63` `ui.available_width() / 2.0 - 150.0`；窗口最小 880×560（`src/app/mod.rs:36-37`），左右面板可拖到 380+420，中心区可低至约 80px → 结果约 -110 | 窄屏 + 两侧面板拉宽时布局异常。建议 `.max(0.0)` 后传给 `add_space`。**未落地**（纯数值改动，风险低但收益有限） |
| 低 | `TESSERA_FONT_INDEX` 未在用户文档中出现 | `src/fonts.rs:33-42` 支持用 `TESSERA_FONT_INDEX` 指定 `.ttc` 字面索引；`README.md:188` 与 `docs/README.en.md:188` 只提 `TESSERA_FONT` | 多字面字体（如某些 `.ttc`）用户无法自行纠正回退字体。建议在两处限制说明补一句 |
| 低 | 多文件拖放只扫描第一个，且无提示 | `src/app/actions.rs:13-25` 取 `dropped.into_iter().next()` | 用户可能以为会扫描全部。建议状态栏提示“已取第一个路径”。**未落地** |

### 1.4 可维护性

| 级别 | 发现 | 证据 | 影响 |
| --- | --- | --- | --- |
| 低 | 导出写入失败文案重复三份 | `src/app/actions.rs:103-108`、`118-123`、`140-147`（原）三段几乎相同的 `map_err` 中英文匹配 | 文案易漂移。**已修复**（提取 `export_write_error`） |
| 低 | `reveal` 一词二义 | `src/app/nav.rs:61` `App::reveal(id)` = 树图内定位；`src/app/nav.rs:81` `file_manager(id, reveal: bool)` 的 `reveal` = 在系统文件管理器中选中；`src/ui/panels/details/mod.rs:48-50,78-80` 用 `Option<bool>` 表达该意图 | 阅读与后续维护易混淆。建议改为 `reveal_in_tree` / `reveal_in_file_manager`，并把 `Option<bool>` 换成小枚举。**未落地**（跨文件重命名，无编译器不宜做） |
| 低 | 布局/尺寸魔法数字分散 | `src/ui/panels/toolbar.rs:65-66`（`buttons_width = 450.0`、`clamp(112.0, 720.0)`）、`src/app/ui.rs:113-137`（`330.0` / `310.0`）、`src/ui/panels/bars.rs:108`（`(available_width - 250.0).clamp(180.0, 520.0)`） | 响应式调参需多处同步。建议提取具名常量 |
| 低 | 文件行数接近 NFR-05 上限 | `docs/functional-spec.md:276` 要求所有 Rust 源文件 ≤200 行；当前最大为 `src/app/core.rs` 197 行 | 目前全部达标；后续新增逻辑应继续拆模块 |
| 建议 | 成功导出的中英文文案仍各写一遍 | `src/app/actions.rs:89-149` 中 JSON/CSV/HTML 的 `map` 分支各自 `match lang` | 可进一步用 `ExportOutcome` 辅助结构收敛，但涉及返回类型细节，本轮不动 |

### 1.5 正向观察（无缺陷）

- 所有主要控件的 egui ID 均稳定：`push_id` / `id_salt` / `Id::unique` 用法一致；`Id::unique(source)` 在 egui 0.37 中是按 source 哈希得到的确定性 ID（`egui-0.37.0/src/id.rs:91-98`），不会随帧序漂移。
- 扫描启动/取消顺序正确：`src/app/scan.rs:29-41` 先启动新扫描再取消旧扫描，失败时恢复旧 scanner；`src/app/session.rs:26-37` 保证取消的预览树不缓存、不写快照。
- 焦点重映射在预览与完整树两条路径都有实现且带越界保护（`src/app/scan/live.rs:13-22,62-94`、`src/app/scan/apply.rs:114-165`）。
- CJK 字体回退覆盖三平台且支持 `TESSERA_FONT` 覆盖（`src/fonts.rs`）；缺字体时静默降级，不阻塞启动。
- 详情/侧栏通过 `FrameCache` 按 generation 缓存，颜色逐帧叠加，标签与主题编辑可即时生效（`src/app/frame_cache.rs`、`src/ui/panels/details/data.rs`）。

## 2. 已落地的设计改进（4 项）

> 共同原则：只做文档更正、提示文案更正与等价结构提取；不改变控制流、数据类型或功能语义。因无 Rust 工具链，以下“验证方式”均为人工核对步骤。

### 改进 1：修正 README 视图快捷键承诺

- **文件**：`README.md:119`、`docs/README.en.md:119`
- **改动**：`1`/`2`/`4` → `Ctrl+1`/`Ctrl+2`/`Ctrl+4`（macOS 为 ⌘ / ⌘ on macOS）
- **为什么安全**：纯文档字符串修改，不触及任何代码。
- **如何人工验证**：`grep -n "Ctrl+1" README.md docs/README.en.md` 与 `src/app/help.rs:52-57`、`src/ui/dialogs/settings/sections/about.rs:92-95` 对照，四处一致；`src/app/actions.rs:37-45` 的 `input.modifiers.command` 在 macOS 上即 ⌘。

### 改进 2：修正功能规格中“双击打开文件”的失实描述，并删除重复条款

- **文件**：`docs/functional-spec.md:160`、`:202-205`
- **改动**：
  1. FR-10 中的“文件可双击打开”改为“树图或详情列表双击目录可放大，双击文件只定位并选中，不调用系统默认程序打开文件”。
  2. 删除 FR-14 中与上一条完全重复的“语言/主题修改即时生效并落盘；扫描选项下一次扫描生效；启动恢复下一次启动生效。”（保留含默认深度与面板开关的完整版本）。
- **为什么安全**：纯文档修改；新描述与代码路径一一对应。
- **如何人工验证**：`grep -rn "shell::open" src/` 只有 `src/shell.rs:28` 的定义、无调用点；`src/app/nav.rs:81-93` 仅调用 `reveal` / `open_container`；`src/ui/panes/pane.rs:139-148` 与 `src/ui/panels/details/mod.rs:81-91` 均只做定位/选中。`docs/functional-spec.md` 中“语言/主题修改即时生效”现仅出现一次。

### 改进 3：修正详情列表的悬停提示

- **文件**：`src/ui/panels/details/rows.rs:60-67`（改动前为 60-63）
- **改动**：`"Double-click to open" / "双击打开"` → `"Click to select · double-click a folder to zoom in" / "单击选中 · 双击文件夹放大"`，并补一行说明性注释。
- **为什么安全**：只替换传给 `egui::Response::on_hover_text` 的 `lang.t(en, zh)` 两个字符串字面量。`Lang::t` 的签名要求 `&'static str`（`src/i18n.rs:40`），改动前后都是字面量；函数参数、调用点、控制流完全不变。
- **如何人工验证**：`grep -rn "row(" src/ui/panels/details/` 确认只有 `children.rs:47` 与 `files.rs:24` 两个调用点；逐一对照其点击处理（`children.rs:59-63` 双击放大/单击选中，`files.rs:36` 单击定位），新文案与二者均相符；中英文切换后悬停提示应分别显示两句新文案。

### 改进 4：收敛导出写入失败文案（提取辅助函数）

- **文件**：`src/app/actions.rs:10-18`（新增 `export_write_error`）、`:112`、`:122`、`:139`（替换三处调用）
- **改动**：把 JSON/CSV/HTML 三个分支中重复的 `map_err(|err| match lang { ... })` 提取为文件级函数 `export_write_error(path: &Path, err: &std::io::Error, lang: tessera::i18n::Lang) -> String`，三处改为 `.map_err(|err| export_write_error(path, &err, lang))`。
- **为什么安全**：
  - 三个写出函数的错误类型都是 `std::io::Error`（`export/json.rs:11` → `io::Result<u64>`、`export/csv.rs:8-13` → `io::Result<usize>`、`export/html.rs:17-22` → `io::Result<u64>`），故 `&err` 满足 `&std::io::Error`。
  - 格式串逐字保持原样（`Could not write {}: {err}` / `无法写入 {}：{err}`），`path.display()` 与 `lang` 的传递方式不变；`Lang` 是 `Copy`（`src/i18n.rs:7`），可被多个闭包捕获。
  - `Path` 已在文件顶部 `use std::path::Path` 导入；`std::io::Error` 用全路径，无需新增 import。控制流与返回值类型不变。
- **如何人工验证**：`grep -n "Could not write" src/app/actions.rs` 应只出现 1 次（辅助函数内）；确认三个 `ExportKind` 分支仍各有一个 `map_err` 且最终 `outcome` 仍为 `Result<String, String>`；中英文各触发一次导出到不可写路径（如 `/proc/x.json`），状态栏文案应与改动前完全一致。

## 3. 文档一致性核对结果

| 文档 | 核对结论 |
| --- | --- |
| `docs/functional-spec.md` | 功能描述与 GUI 代码整体一致（视图、过滤、标签、预览、缓存、快照、设置、导出口径均有对应实现）。发现并修正 2 处问题（见改进 2）。FR-14 的设置路径与 `src/tags/config.rs:6-27` 的 `app_dir()` 一致。NFR-05 的 200 行上限目前全部满足。 |
| `README.md` | 功能列表、安装、CLI 选项、已知限制与实现一致；发现并修正 1 处快捷键描述（见改进 1）。GUI 导出口径说明（“HTML 应用完整过滤、JSON 只继承大小下限、CSV 完整树”）与 `src/app/actions.rs:84-148` 一致。 |
| `docs/README.en.md` | 与中文 README 同步修正同一处快捷键描述；其余内容与实现一致。 |

## 4. 遗留风险与后续建议

1. **编译风险**：本轮 4 项改动中 2 项为纯文档，2 项为字符串字面量/等价函数提取；理论上编译风险很低，但**未经 `cargo check` 验证**。主理人部署前请以 Rust 1.95+ 执行 `cargo fmt --check`、`cargo clippy --all-targets` 与 `cargo test`。
2. **未落地但值得排期**：
   - 过滤全隐藏时树图画布无提示（本报告 §1.1 M4）；
   - Esc 关闭设置/导出/标签对话框与输入框聚焦时的 Esc（§1.1 M5）；
   - 预览期间 generation 频繁递增造成的缓存抖动（§1.2 S1）；
   - 快照同步写阻塞 UI（§1.2 S2）；
   - `reveal` 命名二义与魔法数字常量化（§1.4）。
3. **无障碍**：树图交互仍完全依赖鼠标，`docs/functional-spec.md:280-283` 已将其标记为已知缺口；本轮未做结构性改动。
4. **文档补漏建议**：在 `README.md:188` / `docs/README.en.md:188` 的字体限制说明中补充 `TESSERA_FONT_INDEX`（见 §1.3 A3）。
