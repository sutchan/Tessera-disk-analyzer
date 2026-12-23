# Tessera 无障碍验收记录

> 状态：自动核查已完成，**屏幕阅读器与键盘全流程尚未人工验收**。对应 [功能规格](functional-spec.md) NFR-06 的既有缺口；本文件不宣称该缺口已关闭。最后更新：2026-12-23。

## 1. 可自动核查的证据

| 项 | 证据 | 结论 |
|---|---|---|
| 无障碍后端 | `Cargo.toml` 的 `eframe` 显式启用 `accesskit`（`default-features = false` 下逐项列出） | 已接入，标准控件经 accesskit 暴露 |
| 语义化 ID | 全仓 72 处 `Id::unique(...)` / `push_id(...)`，均为 kebab-case domain-purpose；覆盖工具栏、对话框、状态栏、侧栏、面包屑、过滤栏、详情头、卷弹层、抽屉、面板容器 | 关键控件稳定可定位；`Id::unique` 为固定种子哈希，逐帧稳定 |
| 键盘输入保护 | `src/app/actions.rs:82` 用 `ctx.egui_wants_keyboard_input()` 抑制快捷键；`src/app/actions/tests.rs` 有 `typing_in_a_text_field_suppresses_keyboard_shortcuts` 与 `shortcuts_work_when_no_widget_owns_the_keyboard` | 文本框聚焦时不误触发 F5 / Ctrl+O / Ctrl+1..4 |
| 减弱动态效果 | `src/ui/motion.rs` 读系统偏好 + `TESSERA_REDUCE_MOTION=1\|0` 覆盖；`reduced_motion_swaps_spinner_for_static_dot` 等单测 | WCAG 2.3.3 已落地，见 NFR-06 |
| 静态文案双语 | 所有用户可见文案走 `Lang::t(en, zh)` | GUI 文案可随语言切换 |

自动核查命令：

```bash
grep -rno 'Id::unique("[^"]*")\|push_id("[^"]*"' src --include='*.rs' | wc -l
cargo test --bin tessera ui::motion
python scripts/version.py check
```

## 2. 待人工验收步骤（本环境无法代办）

以下需在带桌面、可交互的 Windows / macOS / Linux 机器上逐项执行并记录结论：

1. **GUI 启动**：`tessera` 启动后窗口出现、标题正常、进程响应、无控制台黑框；`tessera-cli --version` / `--help` / 一次真实 `scan` 正常。
2. **屏幕阅读器**（Windows Narrator / NVDA，macOS VoiceOver）：逐一朗读工具栏主按钮、`导出 ▼` 菜单、设置四标签、过滤框、面包屑、磁盘卷列表、详情栏；确认控件名称、角色、状态可读，且没有无标签按钮。
3. **键盘全流程**：仅用 Tab / Shift+Tab / 方向键 / Enter / Esc 完成「选路径 → 扫描 → 下钻 → 过滤 → 导出 → 设置改语言与主题 → 关闭对话框」；确认焦点可见、Esc 层级关闭对话框、无键盘陷阱。
4. **字体降级**：删除或屏蔽系统 CJK 字体后启动，确认中文不崩溃、有可读降级；`TESSERA_FONT` / `TESSERA_FONT_INDEX` 指定字体可生效。
5. **多窗口尺寸**：540×360 至宽屏逐档确认工具栏不重叠、抽屉唤出/收起、视图 4→2→1 降级与恢复。
6. **减弱动态效果**：分别用系统开关与 `TESSERA_REDUCE_MOTION=1` 启动，确认扫描浮层为静态指示点、进度条静止、弹层无淡入。

## 3. 已知缺口与本环境限制

- **自绘 treemap 瓦片不入无障碍树**：egui `Painter` 自绘的框架限制；标准控件已通过 accesskit 暴露，所有操作保留键盘等价路径。
- 没有 egui 交互自动化，也没有屏幕阅读器专项验收；`cargo test` 只能覆盖纯几何与状态逻辑。
- 本机 2026-12-23 尝试 `cargo run --features screenshot --bin tessera -- --shot ...` 渲染一帧，180 秒超时、未产出 PNG，判定为无交互桌面环境限制，**不作为 GUI 启动失败的证据**。
- 100 万节点合成树冷扫描已压测（2026-12-23，见 `docs/tasks-done.md`），但慢盘、四视图过滤与 GUI 侧大树的无障碍表现仍未验收；与本报告相关的是 GUI 交互仍缺屏幕阅读器自动化。

## 4. 结论

自动可核查部分（accesskit 接线、语义化 ID、键盘抑制、reduced-motion、双语文案）均已落地并有测试证据。NFR-06 的「屏幕阅读器 / 键盘全流程验收」与「egui 交互自动化」仍是**未满足项**，需按第 2 节人工验收后才能在任务板标记完成。
