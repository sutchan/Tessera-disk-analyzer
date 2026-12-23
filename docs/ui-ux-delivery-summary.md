# Tessera UI/UX 优化总交付报告

> 项目：Tessera v0.4.4（Rust + egui 跨平台磁盘空间分析器，桌面 GUI + 静态官网）
> 范围：视觉层级、信息架构、导航路径、交互反馈、表单流程、响应式适配、可访问性、性能
> 方法：UI 设计全栈专家团五轮协作（视觉 → 体验 → 工程落地与性能，逐阶段中转汇编）
> 基线：`f17122c` → HEAD `d14b2a0`；**63 文件，+4357 / −501 行**
> 最终验证：`cargo test` **184 passed / 0 failed**、`cargo fmt --check` 0 差异、SEO 审计 4 页 0 error

---

## 一、交付总览

| 轮次 | 主题 | 核心成果 |
|---|---|---|
| 0 | 分析与规划 | 三阶段专家评审，产出 `docs/ui-ux-optimization-report.md`（P0/P1/P2 清单、方案、优先级、预期收益、3 批路线图） |
| 1 | 批次1：官网 P0 + 标尺 | 修浅色主题对比度、补 token 单一真源、统一字号/圆角/断点/品牌色轴、启用品牌字体 |
| 2 | 批次2 交互 + 性能 + 真源 | 磁盘卷交互统一、Esc 收敛、过滤错误、导出口径、preview ID 稳定化、抽出 `tokens.css` |
| 3 | 批次3 状态 + 响应 + 分离 | 完成态徽标、标签防抖、窄窗降级、桌面字体嵌入、generation 分离 |
| 4 | 收尾 | 截图/文档同步、§5.3 设置确认、Error 持久化、accesskit、Palette success 收口 |
| 5 | 低优先项 | <700pt 抽屉折叠、Two→One 二级降级、文档措辞清零 |

**未提交前基线**：124 → 155 → 161 → 167 → 173 → **184 个测试**（净增 60 个，绝大多数为纯函数单测）。

---

## 二、Git 提交清单（7 组，按依赖顺序）

| Commit | 主题 | 规模 |
|---|---|---|
| `dc831f9` | `style(web): 修复浅色对比度并统一官网设计标尺` | 14 文件 +225/−109 |
| `3c0c2c3` | `feat(a11y): 启用 eframe accesskit 无障碍支持` | 2 文件 +696/−11 |
| `21b9652` | `style(desktop): 嵌入品牌字体并补齐 Palette 语义色` | 6 文件 +185/−37 |
| `731672e` | `feat(state): 完成态徽标、标签防抖与 generation 分离` | 12 文件 +1421/−81 |
| `7e0b8b9` | `feat(interaction): 统一卷交互并完善表单与导航反馈` | 12 文件 +658/−86 |
| `c494466` | `feat(layout): 窄窗工具栏分档、视图降级与抽屉折叠` | 8 文件 +1159/−164 |
| `d14b2a0` | `docs: 同步字体、窄窗行为说明并刷新界面截图` | 9 文件 +13/−13 |
| `c8239aa` | `fix(toolbar): 极窄窗溢出菜单消除行内重叠` | 3 文件 +447/−49 |

---

## 三、按评审维度汇总改进

### 1. 视觉层级
- **官网浅色主题 P0 修复**：`pages.css` 补齐 `--lime:#38640f / --mint:#0d7460 / --amber:#93600a / --code:#0d7460 / --brand-blue:#1d56c9`；**关键陷阱**：只补 token 会让 `.btn-primary`/`.skip`/`.skip-link` 变深绿底近黑字（2.67:1），同步翻转为 `#2f5f0c` 底 + `#f6ffe9` 字（7.38:1）。
- **设计标尺统一**：字号 10→7 档、圆角 10+→3 档（8/12/18）、按钮 2 套→1+1 large、断点统一 1024/768/480、`--max-content:1040` 与 `--max-wide:1180` 语义分离。
- **品牌色轴**：Logo 三色（蓝/青/琥珀）为唯一真源；品牌名统一蓝，蓝=交互、lime=营销 CTA、琥珀=选中/警示；琥珀漂移 `#ffc266`→`#ffc24b` 清零；状态色跨端统一。
- **桌面视觉**：treemap 9 色降饱和、焦点描边语义统一、列表行高 21→24；`Palette` 增 `success` 语义色（暗 `#4cc38a`/亮 `#117a43`）。

### 2. 信息架构
- 右栏两个列表加场景化副标题（"当前目录内 / 全盘 Top 18"），"最大文件"置顶。
- "缓存扫描"与"快照"概念整理为"历史扫描"分组，过期提示常显。
- 侧栏四组加可折叠 section 头。

### 3. 导航路径
- **磁盘卷 P0**：新增 `selected_volume` 与 `volume_intent` 纯函数，统一"单击选中 / 双击扫描"，消除误触全盘扫描。
- **Esc 收敛**：`escape_action` 从 6 种语义收敛为"关浮层 / 返回上一级"，停止扫描仅保留显式按钮；抽屉打开时 Esc 优先收抽屉且不被 `go_up` 同帧触发。
- Back/Up 语义区分，hover 补快捷键提示。

### 4. 交互反馈
- **完成态**：`StatusKind{Info,Success,Error}` + `StatusMessage` + 常驻 `CompletionBadge`（"✓ 扫描完成 · 用时 X"，不淡出）；侧栏同步徽标；`completion_companion()` 去重状态栏成功消息。
- **Error 持久化**：Error 不因 10s TTL 过期，直到下次操作清空；Info/Success 仍按 TTL 清理。
- **进度感知**：动画条叠加阶段标签与用时；预览期 NodeId 稳定化（同 root 预览跳过 remap），消除点击目标漂移。

### 5. 表单流程
- **过滤**：`Filter::parse_with_errors` + 行内红字 + 一键清空（语义化 id `filter-error-row`/`filter-error-clear`），消除未知 token 静默恒 false。
- **导出**：`export_scope_note` 按 JSON/CSV/HTML 显示动态口径说明（仅改文案不改口径）。
- **设置**：常显"更改即时保存"说明（`settings-save-note`）；Reset 改二次确认（纯状态机 + egui id `settings-reset-confirm`）；About 页隐藏 Reset。
- **标签**：预览期 500ms debounce（`mark_tags_dirty`/`flush_preview_tags`），手动编辑仍即时生效；命中预览、路径选择器等保持原有流程。

### 6. 响应式适配
- **工具栏四档**：1040 / 900 / 760 / 700（<760 视图切换折叠为下拉，<700 路径框下限 84px + 悬停全文，Scan/Stop 永不被挤出）。
- **视图降级**：Quad→Two→One 单步临时降级（每格 <220px 触发），不改 `app.layout`、拉宽自动还原，中英提示 + `panes-narrow-hint`。
- **侧栏/详情抽屉**：<700pt 自动收起为覆盖式抽屉（`egui::Modal`），工具栏 `›`/`‹` 唤出（`toolbar-sidebar-drawer`/`toolbar-details-drawer`），背板/Esc/× 收起；**全程不改写 `show_sidebar/show_details` 持久化设置**。

### 7. 可访问性
- 官网浅色对比度全项过 WCAG AA（实测 ≥4.5:1）；主题控件语义统一 `role="switch" aria-checked`；首页补 skip link；`prefers-contrast: more` 补齐。
- 启用 `accesskit` feature（`cargo tree` 确认链路 egui-winit → accesskit_winit → accesskit_windows）。
- 所有新增 UI 容器带语义化 id（`status-completion-badge`、`filter-error-row`、`settings-save-note`、`sidebar-drawer`、`panes-narrow-hint` 等）。
- 中文用户名路径改 proportional，避免 CJK 移出 Monospace 后 tofu。

### 8. 性能
- **preview ID 稳定化**：同 root preview→preview 跳过 4 类 `find_path` 路径查找（4 视图≈16 次/次）。
- **generation 分离**：O(1) `content_fingerprint = (nodes.len, total_size, root.children.len)` 驱动 `content_version` 与 `LayoutKey`；内容不变的 260ms 预览跳过 treemap layout 与 `largest_files(18)` O(N)+堆。
- **标签防抖**：预览期 O(N×T) 重算从每 260ms 降至每 ~500–620ms 一次；手动编辑保持即时。
- **文本宽度**：按 Space Grotesk hmtx 实测更新系数（小写 .555 / 大写 .63 / 数字 .64 / 空格 .26）。

---

## 四、验证矩阵

| 项目 | 结果 |
|---|---|
| `cargo test`（HEAD 全量） | **184 passed / 0 failed**（lib 69 + bin 104 + cli 11） |
| `cargo fmt --check` | 0 差异 |
| `cargo clippy --all-targets` | 仅 1 条既有警告（`live.rs` `get_first`），无本轮新增 |
| `python scripts/site_seo_audit.py --strict` | 4 页 0 error / 0 warning |
| 官网对比度（浅色） | mint 5.70、btn 文字 7.38、code 5.28、brand-blue 6.51，全 ≥4.5:1 |
| 变量自洽 | 两页链路未定义 `var(--*)` = 0；token 抽取前后生效值差异 = 0 |
| `accesskit` 链路 | `cargo tree -e features -i accesskit` 确认生效 |
| 截图目视 | 单视图/四视图/窄窗抽屉/宽窗恢复 4 张全部通过，中英混排无 tofu、工具栏无重叠 |

**构建环境要点**：本机默认 `cargo` 链接失败（缺 SDK10 `kernel32.lib`），须先加载 `C:/Users/Admin/toolchains/rust-env.ps1` 的 `LIB`/`PATH`；已记入工作日志。

---

## 五、截图与目视验收

- `docs/preview.png`、`site/assets/preview.png`：单视图 1280×820，新品牌字体、中英文件名、完成徽标
- `docs/preview-views.png`、`site/assets/preview-views.png`：四视图 1280×820
- `target/narrow-closed.png` / `narrow-sidebar-drawer.png` / `narrow-details-drawer.png` / `wide-check.png`：窄窗抽屉与宽窗恢复实测（gitignored）
- `docs/report.png`：HTML 报告截图（浏览器渲染、走 CSS 字体，与桌面字体无关，保持原图）

---

## 六、遗留项（框架限制 / 低优先）

1. **reduced-motion 降级**：已接入 `src/ui/motion.rs`——Windows `SPI_GETCLIENTAREAANIMATION`、macOS `reduceMotion`、Unix 环境变量 / GNOME `enable-animations`，并支持 `TESSERA_REDUCE_MOTION=1|0` 覆盖；开启后扫描浮层用静态指示点与静止条，egui `animation_time` 归零。
2. **`fit()` 字体度量采样表**：已接入 Space Grotesk `cmap`+`hmtx` 实测 ASCII / Latin-1 / 常用符号步进表（`src/ui/text.rs`），并消除「未超宽也预留省略号」的保守截断；CJK 仍按系统回退 ~1 em 估算。
3. **自绘 treemap tile 不入无障碍树**：egui `Painter` 自绘的框架限制，标准控件已通过 accesskit 暴露，所有操作保留键盘等价路径。
4. **~538pt 以下工具栏不再保证不重叠**：`c8239aa` 已把「打开…/导出▼」收进 `···` 溢出菜单，实测硬下限约 538pt；窗口最小尺寸同步放宽至 540×360（`src/app/mod.rs`），真机可达全部窄窗档位。
5. **覆盖式 Modal 抽屉**（非侧推式）：刻意选择，避免挤压中央树图；抽屉高会压暗状态栏 28px，但抽屉内自带完成徽标。
6. **侧栏 `SidebarData.success`** 仍走 `success_color()` 代理（颜色已与 `Palette.success` 一致），可后续直接读 `app.palette.success`。
7. `target/shot-fixture` 等临时测试产物在 gitignored 的 `target/` 下，不影响仓库。

---

## 七、设计风格一致性原则（全程遵守）

1. Logo 三色为唯一品牌真源；蓝=交互、lime=营销、琥珀=选中/警示、青=辅助。
2. 双主题 token 全覆盖，且检查 token 使用处的文字对比度（防止翻转反噬）。
3. 一个标尺：间距 4px 基准、字号 7 档、圆角 3 档、断点 1024/768/480。
4. 高饱和只给数据（treemap/swatch），不用于 chrome 文本。
5. 状态色语义唯一，跨端同值、各有明确 UI 位置。
6. 所有改动基于现有体系收敛，未推翻重来；新增容器带语义化 id。

---

*本报告由 UI 设计全栈专家团五轮协作产出并汇编；原始分析见 `docs/ui-ux-optimization-report.md`，逐轮细节见 `.workbuddy/memory/2026-12-21.md` 与 `2026-12-22.md`。*
