# Tessera 核心库审查报告

> 基线：v0.4.4（`84156ee`），审查范围：`src/lib.rs`、`src/model/`、`src/scanner/`、`src/cache/`、`src/filter/`、`src/export/`、`src/tags/`、`src/persist.rs`、`src/ads.rs`、`src/shell.rs`、`src/i18n.rs`、`src/format/`、`src/cli/`，以及 `docs/architecture.md`。
> 审查方式：逐文件通读 + 与架构文档第 13 节“当前结构债务”逐条对账 + 调用链交叉核对。
> 环境限制：本机没有 `cargo` / `rustc`，**所有代码改动均未编译验证**；只落地可人工逐行核对正确性的小改动，风险稍高的改动仅列为建议。未执行任何 `edgeone` CLI 命令。
> 行号说明：以下“证据”列中的 `文件:行号` 均指**本轮改动前的基线**；已落地改动的新行号在“已落地改动”章节中给出。
> 后续状态（2026-12-12 收口，提交 `e4122cd` 等）：本报告是 `84156ee` 基线的审查快照，上面的“本轮处理 / 建议”只描述审查当时的落地范围。收口提交已补齐其中多项：聚合、过滤合计、HTML 报告计数、扫描错误计数与 `depth + 1` 统一饱和运算；快照预分配上界改为按实际根路径长度扣减，保存时拒绝超过 `u32::MAX` 节点的树；标签位掩码忽略越界槽位；畸形树的祖先/路径遍历加节点数上限；扫描策略常量提取到 `src/scanner/consts.rs`，缓存 codec 改为复用模型 `category_index`。这些改动已通过 `cargo test --all-targets`（91 项）、`cargo clippy --no-default-features --all-targets -- -D warnings`、`cargo fmt --all --check` 与两种特性的 `--all-targets` 构建验证，因此上述“均未编译验证”只描述审查当时的环境，不代表最终交付状态。
> 仍未处理的行为变更类项以 [P3 遗留任务](../tasks.md) 为准（含退出条件）：CLI Ctrl-C 优雅取消、原子写备份-回滚、JSON 导出深度兜底、TagSet 封装、预览缓存抖动与快照写阻塞、命名与魔法数字收敛。最终交付内容见 [CHANGELOG `[Unreleased]`](../../CHANGELOG.md) 与 [tasks-done.md 2026-12-12 条目](../tasks-done.md)。导出口径不一致（债务③）经核对实现与文档一致，属已披露的已知限制，不是待修缺陷。

## 1. 审查发现清单

### 1.1 架构文档第 13 节债务的真实现状

| 债务 | 真实现状与证据 | 本轮处理 |
| --- | --- | --- |
| ① `finalize` 克隆子列表 | 属实且比文档描述更重：`src/model/tree.rs:100` 与 `:125` **两次**克隆每个目录的 `children`——压栈一次、聚合一次 | **已修复**：两处都改为按共享引用遍历，零分配 |
| ② 预览全量遍历 + 持锁 | 部分属实：`src/scanner/preview.rs:25` 在持 `Mutex<Vec<Node>>` 的情况下构建；`:57-106` 遍历全部已发现节点；`:46-47` 分配 `ids`/`owners` 两个按节点数增长的数组；`:125` 再逐节点克隆子列表。输出节点上限 12,000（`:22`），**输入无上限** | **部分修复**：只去掉 `:125` 的逐节点克隆；输入遍历和持锁时间未变，仍是主要瓶颈 |
| ③ 导出过滤语义不一致 | 属实：`src/app/actions.rs:93-97` 的 JSON 只取 `filter.min_size`；`:113` 的 CSV 固定传 `(None, 0)` 即完整树；`:125-126` 的 HTML 传完整 `filtered` 数组。`docs/architecture.md:166` 与 `docs/functional-spec.md:194`（FR-13「当前口径」）均已明示这是已知产品差距，README 亦有限制条目 | **未改**：实现与文档一致，属于已披露限制；是否统一口径是产品决策且会改变导出结果，不属低风险结构改动（与 frontend-specialist 口径一致） |
| ④ 无自动化 UI 交互测试 | 属实（UI 侧，由 frontend-specialist 负责） | 不在本审查职责范围 |
| ⑤ CLI Ctrl-C 直接终止 | 属实：`src/cli/run.rs:24-156` 的 `run()` 全程没有信号注册；`src/scanner/mod.rs:145-147` 已提供 `cancel()`，但 CLI 从未调用；进程被 SIGINT 终止时 `Scanner` 的 `Drop`（`:170-175`）直接 detach 工作线程，不会写出部分结果 | **未改**：需引入信号钩子并把取消结果落盘，属行为变更，只列建议 |

### 1.2 错误处理、边界条件与资源

| 级别 | 发现 | 证据 | 影响 / 建议 |
| --- | --- | --- | --- |
| 中 | CLI 无优雅取消，Ctrl-C 丢失部分结果 | `src/cli/run.rs:51-64` 轮询循环只检查 `finished`；`src/scanner/mod.rs:145-147` 有 `cancel()` 但 CLI 未用；`src/scanner/mod.rs:170-175` 的 `Drop` detach 线程 | 长扫描被中断后无报告、无快照。建议：注册 SIGINT 钩子置原子标志，循环内检测后调用 `scanner.cancel()`，仍走现有“cancelled 树”导出路径（`src/cli/run.rs:75-79` 已有提示文案） |
| 中 | 原子写在 rename 失败后删除旧文件，二次失败会同时丢失新旧文件 | `src/persist.rs:23-30`、`src/cache/write.rs:18-27`：首次 `rename` 失败即 `remove_file(path)` 再重试，若第二次 `rename` 也失败，旧文件已不可恢复（缓存写入路径的 `tmp` 还残留） | 建议：改为 `rename` 到带唯一后缀的备份、成功后删备份，失败时回滚；或至少在第二次失败时把错误明确标注“旧文件可能已丢失” |
| 低 | 原子写只 `flush()` 未 `sync_all()` | `src/persist.rs:19-21`、`src/cache/write.rs:42-70`（`BufWriter::flush`） | 崩溃/断电时可能出现空目标文件。属于 durability 而非 atomicity；若要修需评估慢盘写入开销 |
| 低 | 快照长度上界按“空根路径”的 53 字节固定头计算 | `src/cache/mod.rs:68-72`：`file_len.saturating_sub(53) / 60`，但头实际为 `53 + root_path.len()`（`src/cache/codec.rs:28-37` 的 `write_string` 用 u32 长度前缀） | 根路径非空时上界偏松 `N/60` 个节点；因 `:79` 的 `with_capacity` 封顶 100 万且后续 `read_exact` 会 EOF，不会造成巨量分配或错误数据，仅属校验不严谨。建议按实际头长扣减 |
| 低 | 聚合求和未统一饱和 | `src/filter/sizes.rs:14-17` 用 `.sum::<u64>()`；`src/export/html/summary.rs:22-24` 用 `+=`；`src/scanner/walk.rs:131` 用 `+=`。对比 `src/model/tree.rs:109-114` 全部用 `saturating_add` | 极端计数下 debug 构建 panic / release 回绕。实际不可达（需 2^64 字节或 2^32 错误），建议统一为 `saturating_add` / `fold` |
| 低 | `depth + 1` 未饱和 | `src/scanner/walk.rs:141`（`scan_children(..., depth + 1, ...)`），同文件 `:79`、`:116`、`:122` 均用 `saturating_add` | 理论 u16 溢出；真实文件系统路径深度远小于 65535。建议统一 |
| 低 | 临时文件名仅含 PID，同进程并发写同一路径会互相覆盖 | `src/persist.rs:17`：`path.with_extension(format!("tmp-{}", std::process::id()))` | GUI 当前串行调用，暂无触发路径。建议加原子自增序号或线程 ID |
| 低 | `path_of` / `ancestors` 遇到恶意 parent 链会死循环 | `src/model/tree.rs:58-76`、`:84-92`：只按 `parent` 逐级回溯，没有访问集或深度上限 | 快照加载已强制 `parent < index`（`src/cache/mod.rs:81-91`），扫描器也保证父先于子，因此正常路径不可达；但 `Tree.nodes` 是 `pub`，库调用方可手工构造环。建议加访问集或用节点数作上限 |
| 低 | 预览构建在持锁期间分配两个按节点数增长的数组 | `src/scanner/preview.rs:25`、`:46-47`、`:57-106` | 百万节点下每 260ms 两次 12 万～400 万元素的分配 + 持锁遍历，与扫描线程争用同一把锁。建议增量维护预览或把输入快照裁剪放到锁外 |
| 低 | 快照对 `nodes.len() as u32` 直接截断 | `src/cache/write.rs:52`；`src/scanner/run.rs:89` 同样把 `nodes.len() as NodeId` | 超过 u32::MAX 节点会写错节点数；实际受内存限制不可达。建议写入前显式检查 |
| 低 | ADS FFI 错误与 `FindClose` 返回值被忽略 | `src/ads.rs:46-70`：`FindFirstStreamW` 失败返回 `Err`，但 `FindNextStreamW` 的非特定错误与 `FindClose` 结果都丢弃 | 与“尽力而为”设计一致（架构文档第 12 节），无需修改，仅记录 |
| 低 | `shell::reveal` / `open` 只 `spawn()` 不 `wait()` | `src/shell.rs:11-41` | 子进程可能短暂成为僵尸进程直至父进程退出；对 GUI 生命周期无实际影响 |

### 1.3 可维护性与重复代码

| 级别 | 发现 | 证据 | 本轮处理 |
| --- | --- | --- | --- |
| 低 | `category_index` 在导出层重复实现，与模型层逐臂相同 | 基线 `src/export/shared.rs:3-15` 与 `src/model/helpers.rs:5-17` 的 9 个 match 臂完全一致 | **已修复**：改为 `pub(super) use crate::model::category_index` |
| 低 | 快照 codec 又实现了一份类别映射（线性查找版） | `src/cache/codec.rs:6-11` 用 `Category::ALL.iter().position(...)`，与 `category_index` 等价 | 未改（涉及磁盘格式写入，虽等价但属行为面）；建议改为 `crate::model::category_index(category) as u8` |
| 低 | `human_size` / `compact_size` 的单位换算循环重复 | `src/format/mod.rs:8-21` 与 `:25-39` 的 `while value >= 1024.0 && unit + 1 < UNITS.len()` 完全相同，仅输出格式不同 | 未改（格式化函数被 UI 广泛调用，属行为面）；建议抽取 `fn scaled(bytes: u64) -> (f64, usize)` |
| 低 | 首批错误上限 `12` 是魔法数字 | `src/scanner/state.rs:35`：`if list.len() < 12` | 未改；建议提取 `const MAX_RECORDED_ERRORS: usize = 12` |
| 低 | `available_parallelism` 失败的回退值 `4` 是魔法数字 | `src/scanner/mod.rs:73` | 未改；建议提取具名常量 |
| 低 | 扫描锁恢复策略不统一 | 基线 `src/scanner/walk.rs:136` 用 `if let Ok(...)` 静默忽略中毒锁；其余路径统一走 `src/scanner/mod.rs:18-24` 的 `lock()` 恢复 | **已修复**：改为使用 `lock()` 辅助函数 |
| 低 | `Scanner::Drop` 不取消后台线程 | `src/scanner/mod.rs:170-175`，架构文档第 5.1 节已明示 | 属设计契约，不改；建议库调用方文档中加入 `join()` 示例 |
| 建议 | JSON 导出递归写节点，无 `max_depth` 时依赖文件系统路径深度兜底 | `src/export/json.rs:42-105`；`src/cli/run.rs:88` 默认 `export_depth = None` | 极端深路径可能栈溢出；建议改显式栈迭代或默认深度上限 |
| 建议 | `TagSet.tags` 为 `pub`，调用方可绕过 `MAX_TAGS=8` | `src/tags/mod.rs:54`、`src/tags/mod.rs:108-112` 的 `1 << index` | 超过 8 个标签时 u16 掩码溢出/串位；建议 `hits()` 内对 `index` 做 `min(MAX_TAGS-1)` 或改私有字段 + 构造器 |

### 1.4 文档一致性核对结论

`docs/architecture.md` 的主体描述与代码一致，本轮发现并修正了 3 处过时/不准确表述（见第 3 节）。其余抽查结论：

- 线程数 `0 → 逻辑 CPU → 封顶 64` 与 `src/scanner/mod.rs:67-75` 一致。
- 快照 `TSC1`、版本 1、2000 万节点、64 KiB 名称与 `src/cache/mod.rs:18-26` 一致。
- 设置 9 个键及默认值与 `src/app/settings.rs:66-75`、`:86-96` 一致（该文件只读核对，未修改）。
- 会话缓存最多 4 份与 `src/app/scan/apply.rs:110-111` 的 `truncate(4)` 一致；视图最多 4 个与 `src/app/state.rs:72-91` 一致。
- GUI 导出三种口径的差异描述与 `src/app/actions.rs:93-126` 一致。

## 2. 已落地的低风险改动

共 4 项，全部为纯结构/一致性改动，不改变任何输出值与控制流。

### 改动 1：消除 `Tree::finalize` 的逐目录子列表克隆

- 文件：`src/model/tree.rs`（基线 `:100`、`:125`；改动后 `:106-109`、`:127`）
- 做法：两处 `let children = self.node(id).children.clone()` 删除，改为 `for &child in &self.node(id).children`。
- **为什么安全**：
  1. 两处循环体都**只读**子节点（压栈只把 `child` 推入独立 `stack`；聚合只读 `c.size/files/dirs/errors/streams/stream_bytes`），循环内没有任何对 `self.nodes` 的写操作；原来的 `clone()` 只是把同一份只读数据复制一份，不存在“需要快照以避免迭代中修改”的情形。
  2. `for` 循环头上的共享借用随循环语句结束而释放，后面的 `let node = &mut self.nodes[id as usize]` 才取可变借用，NLL 下两个借用区间不重叠。
  3. 自旋顺序、栈标记 `(id, true/false)`、饱和加法与随后的 `self.sort()` 全部未动。
- **人工验证方式**：对照 `git diff src/model/tree.rs` 确认仅删除 `.clone()` 并把 `for child in children` 换成 `for &child in &...`；现有单测 `src/model/tests.rs:30-44` 已覆盖聚合值（`total_size=450`、`total_files=3`、`total_dirs=2`）和排序顺序，在有 Rust 的机器上 `cargo test --lib model::tests` 即可回归。

### 改动 2：消除预览聚合的逐节点子列表克隆

- 文件：`src/scanner/preview.rs`（基线 `:125`；改动后 `:141-143`）
- 做法：删除 `let children = out[index].children.clone()`，改为 `for &child in &out[index].children`。
- **为什么安全**：
  1. 循环体只读 `out[child]` 的聚合字段，不修改 `out[index].children`；子节点索引本身在循环前由 `parents` 数组写入完毕。
  2. `out[index].children` 在紧随其后的 `:160-170` 还会被 `std::mem::take` 取出、按 size 重排后写回；因此聚合阶段持有共享引用不会影响最终子列表内容。
  3. 反向聚合顺序、折叠字段、饱和加法、根节点选择全部未动。
- **人工验证方式**：对照 diff 确认无其他语句移动；现有 `src/scanner/preview/tests.rs:4-40` 覆盖“仅根节点”和“深层折叠”两条路径（`total_size=100`、`total_files=2`、`total_dirs=5`），在有 Rust 的机器上 `cargo test --lib scanner::preview::tests` 回归。

### 改动 3：导出层复用模型层的 `category_index`

- 文件：`src/export/shared.rs`（基线 `:3-15`；改动后 `:1-3`）
- 做法：删除本地 9 臂 `match`，改为 `pub(super) use crate::model::category_index;`。
- **为什么安全**：
  1. 两份实现逐臂完全一致（Image=0 … Other=8），且与 `Category::ALL`（`src/model/kinds.rs:47-57`）顺序一致，替换后索引值不变。
  2. 使用 `pub(super) use` 而非私有 `use`，使 `src/export/html.rs:9` 现有的 `super::shared::category_index` 导入路径继续有效，调用方零改动。
  3. `category_hex`、`html_escape`、`relative_name` 未受影响。
- **人工验证方式**：把删除的 match 臂与 `src/model/helpers.rs:5-17` 逐行比对；确认 `git diff` 中 `src/export/html.rs` 无变化；有 Rust 时 `cargo test --lib export::tests` 覆盖 HTML 导出。

### 改动 4：扫描进度锁统一走中毒恢复辅助函数

- 文件：`src/scanner/walk.rs`（基线 `:135-139`；改动后 `:135-142`）
- 做法：`if let Ok(mut current) = shared.current.lock() { ... }` 改为 `let mut current = lock(&shared.current); *current = ...`。
- **为什么安全**：
  1. `lock()`（`src/scanner/mod.rs:18-24`）已在 arena、错误列表、结果槽等所有共享状态上使用，是本项目既定策略；注释也说明“恢复中毒锁优于级联 panic”。
  2. 只有 `depth <= 3` 的写入条件和写入值 `path.display().to_string()` 保持不变；正常（未中毒）路径行为完全相同。
  3. 唯一行为差异出现在 `current` 锁被毒化时：原实现静默冻结进度文本，新实现恢复并继续更新——属于错误恢复一致性改进。
- **人工验证方式**：确认 `super::lock` 已在 `src/scanner/walk.rs:10` 导入（改动前已导入，未新增依赖）；有 Rust 时 `cargo test --lib scanner::tests` 回归。

### 未落地的改动及原因

以下候选因涉及行为变化或编译风险，在本机无 Rust 工具链的前提下**只列建议、不落地**：

- CLI Ctrl-C 优雅取消（需信号钩子 + 生命周期改动）。
- 原子写备份回滚（需改动文件删除顺序）。
- `.sum()` / `+=` 全面改饱和加法（虽不可达，但会改变极端输入行为）。
- 快照头长按实际根路径长度扣减（涉及磁盘格式校验边界）。
- `human_size` / `compact_size` 抽取公共换算函数（格式化函数被 UI 大量调用）。
- 过滤语义统一（产品决策）。

## 3. 文档更新

文件：`docs/architecture.md`

| 位置 | 更新内容 | 原因 |
| --- | --- | --- |
| 第 2 节模块树 | `format.rs` → `format/` | 实际路径为 `src/format/mod.rs`，原写法指向不存在的文件 |
| 第 4.1 节末段 | 删除“`finalize` 会为每个目录临时克隆子列表”，改为说明两次遍历 + 共享引用读取 | 与改动 1 后的代码一致 |
| 第 6 节预览段落 | 补充“聚合直接读取输出节点的子列表，不再逐节点克隆” | 与改动 2 后的代码一致 |
| 第 13 节债务 ①② | ①标注已修正；②保留输入遍历/持锁瓶颈，说明本次只去掉克隆 | 如实反映债务状态，避免文档声称问题已全部解决 |
| 第 13 节末尾 | 新增指向本报告 `docs/audit/core-review.md` 的链接 | 便于后续维护者查阅证据 |

## 4. 遗留风险与交接事项

1. **未编译验证**：本机无 `cargo`/`rustc`。4 项改动均经人工逐行核对，强烈建议主理人在有工具链的 CI/本机执行 `cargo test --lib` 与 `cargo clippy --all-targets` 后再合并。
2. **预览性能瓶颈仍在**：`src/scanner/preview.rs:25,57-106` 的“持锁 + 全量输入遍历”未改，百万节点/慢盘下仍需压测。这是架构文档第 13 节保留的债务 ②。
3. **导出口径不一致未改**：GUI JSON / CSV / HTML 三份报告过滤语义不同，但 `docs/architecture.md:166` 与 `docs/functional-spec.md:194`（FR-13）及 README 均已如实披露，属“已披露的已知限制”而非文档缺陷；是否统一口径是产品决策且会改变导出结果。frontend-specialist 已确认同一结论，无需修正文档。
4. **CLI 取消未改**：`src/cli/run.rs` 无 SIGINT 处理；`Scanner::cancel()` 已就绪，后续实现只需在循环里加信号标志并复用现有 cancelled 导出路径。
5. **原子写回滚风险未改**：`src/persist.rs:23-30` 与 `src/cache/write.rs:18-27` 的二次 rename 失败会丢失旧文件；如需修，建议先补充“rename 失败不删旧文件”的测试用例。
6. **跨模块提示**：`src/app/actions.rs` 的导出口径、`src/app/settings.rs` 的键集合属于 frontend-specialist 职责范围，本报告仅作只读核对与证据引用，未修改这些文件。
