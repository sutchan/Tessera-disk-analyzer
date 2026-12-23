# Tessera 技术架构

> 状态：已实现架构说明（不是规划稿）。基线：`0.4.5`（审查起点 `9163bc0`），更新于 2026-12-08。
> 功能边界与验收见[功能规格](functional-spec.md)，工程约束见[项目规范](project-standard.md)，结论与风险见[可行性分析](feasibility.md)。

## 1. 架构目标

Tessera 是单机、只读的磁盘空间分析器。架构围绕四个目标取舍：

1. **扫描不阻塞界面**：磁盘遍历在独立线程和 rayon 线程池中执行，UI 只读共享快照。
2. **大目录保持线性**：用扁平 arena 代替递归拥有的树，避免每个文件一次全局聚合或父子指针遍历。
3. **核心与前端解耦**：`tessera` 库不依赖 egui，GUI、CLI 和未来的其他前端复用同一套扫描、过滤、标签、快照与导出能力。
4. **依赖克制**：运行时没有 serde、数据库或 Web 框架；快照、设置、标签和导出格式均为项目自有实现。

明确不做的事：删除/清理文件、数据恢复、磁盘健康检测、内容搜索、重复文件识别、云盘或网络扫描。

## 2. 运行时组成

```
tessera.exe (GUI, Windows Subsystem 2)
└─ src/main.rs
   ├─ src/cli/            参数解析与无界面 scan 子命令
   ├─ src/app/            GUI 状态、扫描生命周期、设置、会话缓存
   ├─ src/ui/             egui 面板、树图绘制、品牌徽标、对话框、主题
   ├─ src/fonts/          品牌字体嵌入 + 系统 CJK 字体回退
   ├─ build.rs            Windows 图标资源（纯 Rust 生成 .res，经 cvtres 转 COFF）
   └─ tessera 核心库

tessera-cli.exe (Console, Windows Subsystem 3)
└─ src/bin/tessera-cli.rs
   └─ #[path = "../cli/mod.rs"] 复用同一套 CLI 解析与运行逻辑

tessera 核心库 (src/lib.rs)
├─ model/      arena 树、类别、聚合、路径查找、最大文件
├─ scanner/    并行遍历、取消、错误计数、实时预览
├─ treemap/    squarified 几何布局（与 egui 无关）
├─ filter/     查询解析、匹配、过滤后权重
├─ tags/       颜色标签规则、色标位掩码、配置目录
├─ cache/      TSC1 二进制快照（读写与原子替换拆分）
├─ export/     JSON / CSV / HTML / 终端报告
├─ persist.rs  同目录临时文件 + rename 原子写
├─ ads.rs      NTFS 备用数据流（Windows FFI）
├─ shell.rs    平台文件管理器联动
├─ i18n.rs     中英文文案选择
└─ format/     大小、数量、时长、时间格式化
```

模块树只列顶层目录。2026-12-23 的源码拆分把 17 个超过 200 行的文件按职责拆为子模块（当前 158 个 `.rs`，最大 200 行），例如 `ui/panels/toolbar/`（绘制 / 菜单 / 视图切换 / 测试）、`app/status/`（绘制 / 测试）、`app/scan/live/`（测试）、`fonts/`（候选路径 / 测试）、`cli/run/`（进度绘制）与 `cache/tests/`（畸形输入）。`pub` 接口与既有测试名不变，只改变模块路径。GUI 的 egui 控件 ID 统一为 kebab-case 语义名（`toolbar-view-layout-single`、`settings-tab-strip`、`treemap-view-pane`、`details-scroll` 等），不再把位置索引当主键；`Id::unique` 仍是固定种子哈希，对话框与弹层 ID 未改。

`gui` 是默认 Cargo feature，启用 `eframe` 与 `sysinfo`；关闭后核心库、`tessera-cli` 和 `tessera` 的扫描路径仍可构建，只是 `tessera` 不带窗口。`sysinfo` 只启用 `disk` feature，避免编译组件、GPU、网络、系统与用户采集器。`screenshot` 是开发专用 feature，只在生成 README 截图时引入 `image`。

Windows 构建用纯 Rust `build.rs` 解析 `assets/brand/tessera.ico`，生成 `RT_GROUP_ICON` + `RT_ICON` 的 `.res`，再调用随 MSVC 附带的 `cvtres` 转成 COFF `.obj` 交给链接器；不依赖 `rc.exe` 或 `winresource`。release profile 使用 fat LTO、单 codegen unit、`panic = "abort"` 与 `strip = true`，本机 GUI 二进制从 7,528,448 B 降到 5,898,240 B。

## 3. 模块边界

| 模块 | 职责 | 关键约束 |
|------|------|----------|
| `model/` | `Node`、`NodeId`、`Tree`、`Category`、`NodeKind`、聚合、路径重建、Top-N | 不依赖 UI；节点只通过 arena 索引访问 |
| `scanner/` | 启动扫描线程、目录遍历、rayon 并行、进度、取消、错误、预览 | 不直接持有 egui 状态；`Scanner` 析构不自动取消 |
| `treemap/` | 输入节点权重与矩形，输出 squarified 方块 | 纯几何，可单测；不负责颜色和文字 |
| `filter/` | 解析 `>10mb`、`*.mp4`、`type:`、`name:`、`dir`/`file` 等查询 | 未知 token 不能静默匹配全部 |
| `tags/` | 标签规则、颜色、最多 8 个标签、子树命中位掩码 | 标签文件损坏时按可解析行降级，不阻断启动 |
| `cache/` | 快照读写、版本校验、根/父节点不变量、节点上限、临时文件替换 | 只信任通过头部、根唯一性和长度检查的数据 |
| `persist.rs` | 设置、标签与快照共用的原子写 | 先写同目录临时文件，flush 后 rename；失败保留旧文件 |
| `export/` | 流式 JSON/CSV、单文件 HTML/SVG、终端文本 | 输出不复制整棵树；名称必须转义 |
| `ads.rs` | 枚举 NTFS 命名流并单独统计字节 | 非 Windows 返回 0；失败按尽力而为处理 |
| `shell.rs` | Windows `explorer`、macOS `open`、Linux `xdg-open` | 只传路径参数，不经过 shell 拼接 |
| `app/`、`ui/` | GUI 状态机、视图、布局缓存、主题、对话框 | 只存在于 GUI 二进制，不属于核心库 |
| `cli/` | 参数契约、无窗口扫描、进度和退出码 | 终端输出固定英文，不跟随 GUI 语言 |

## 4. 数据模型

### 4.1 扁平 arena

`Tree` 持有一个 `Vec<Node>`，`NodeId = u32` 是数组下标。每个 `Node` 记录：

- `parent: Option<NodeId>`、`children: Vec<NodeId>`
- `name: String`、`kind: Dir | File`、`category`
- `size`（含子树）、`own_size`（节点自身直接字节）
- `files`、`dirs`、`errors`
- `streams`、`stream_bytes`（ADS，单独统计）
- `depth: u16`

正式树在扫描结束后由 `Tree::finalize` 用显式栈自底向上聚合：目录的 `size = own_size + 子节点 size`，文件计数、错误、ADS 同步上卷；随后 `sort` 按 size 降序、名称升序打破平局。`largest_files` 用 `BinaryHeap` 只保留 Top-N，文件类型合计线性遍历。

这个模型避免了递归拥有的树、父子循环引用和每文件全局聚合，适合几十万到百万节点。代价是节点字段较宽，且 `finalize` 需要两次经过每个目录（一次压栈、一次聚合）；聚合时直接以共享引用遍历子列表，不再为每个目录克隆一份 `Vec<NodeId>`。

### 4.2 不变量

以下条件被测试或代码路径依赖：

1. 根节点 `parent = None`，其余节点的 `parent` 必须指向有效祖先。
2. `children` 只包含有效 `NodeId`，正式树中每个子节点的 `parent` 指回父节点。
3. 正式树的目录 `size` 不小于其子节点 `size` 之和；文件 `size` 为元数据逻辑长度。
4. 预览树是独立构造的浅层 `Tree`，不复用正式树的 `children`，也不进入会话缓存或快照。
5. `NodeId` 只在下标有效期内使用；安装新树后，旧视图焦点必须通过 `Tree::find_path` 重新映射。
6. ADS 字节不进入 `size`，因此不参与树图面积和普通总占用。

## 5. 扫描流水线

1. `Scanner::start` 用 `symlink_metadata` 校验根路径是目录或普通文件，并显式拒绝根符号链接；Unix 下读取根设备号，确定线程数：用户设置优先，`0` 表示逻辑 CPU 数，最终封顶 64。
2. 创建共享状态：`Mutex<Vec<Node>>`、字节/文件/目录/错误/符号链接原子计数、取消标志、完成标志、当前目录、首批错误、结果槽、起始时间。
3. 启动命名工作线程 `tessera-scan`，内部建立 rayon 线程池；扫描主体包裹在 `catch_unwind` 中，panic 会转为失败结果而不是卡死 UI。
4. `scan_dir` 一次 `read_dir`，把可读子目录和文件批量追加到共享 arena，减少锁次数；对目录项读取元数据，符号链接只计数不跟随。工作线程在遍历前会再次复核根符号链接，缩小 start 与 worker 之间的 TOCTOU 窗口。
5. 当兄弟目录数不少于 4 且深度不超过 8 时，用 `rayon::join` 二分递归；更深的少量目录顺序扫描，避免任务开销。
6. 取消标志在每个目录和遍历循环中检查；权限错误累加计数并记录首批错误；锁中毒通过 `into_inner` 恢复。
7. 扫描结束取出 arena，构造 `Tree`，执行 `finalize` 并返回 `ScanResult`；取消时仍返回部分树，`cancelled = true`。

线程模型的重点不是“每个文件一个任务”，而是“按目录分块并行”，因此锁竞争主要发生在目录级批量 append，而不是每个文件一次。

### 5.1 生命周期注意事项

`Scanner` 的 `Drop` 不停止后台线程。GUI 在开始新扫描前显式 `cancel()` 旧扫描；库调用方也必须显式取消或等待 `join()`，否则后台任务可能继续读盘。

## 6. 扫描中的实时预览

`src/scanner/preview.rs` 在扫描进行时从同一份共享 arena 构造浅层树：

- 目录最多 3 层，文件最多 4 层，总节点最多 12,000。
- 深层文件字节、文件数、目录数、错误、ADS 流和流字节折叠到最近的可见祖先。
- 预览构建在持有共享节点锁的情况下遍历当前全部已发现节点，分配 `ids` 与 `owners` 两个按节点数增长的临时数组，然后反向聚合；聚合直接读取输出节点的子列表，不再逐节点克隆。
- UI 首帧每 16ms 尝试安装预览，之后每 120ms repaint，但预览重建节流为 260ms；扫描完成后安装完整树。

这一设计让用户在选定磁盘后立即看到方块增长，而不需要重扫磁盘。代价是预览成本随已发现节点数线性增长，且在百万节点或慢盘上会与扫描线程争用同一把节点锁；这是当前最需要继续压测的性能点。

## 7. GUI 状态与视图

`App` 持有当前树、预览标志、会话缓存（最多 4 份完整树）、视图数组、当前活动视图、扫描代次、设置、标签、状态消息和对话框状态。

- `start_scan`：取消旧扫描，等待 `Scanner::start` 成功后才缓存当前完整树、清空显示树并进入预览态；启动失败保留原视图。
- `install_preview`：根路径不变时按路径重映射当前视图焦点、历史与选中；根变化时按新根重建视图。
- `install_tree`：按旧树路径调用 `find_path` 重映射每个视图焦点、历史与选中，保留过滤文本、`Filter` 对象和深度；同一根下尽量保持用户位置。
- `remember_current`：只缓存完整树，不缓存预览或已取消的树；最多 4 份，按最近使用淘汰最旧。
- 当前树与会话缓存都以 `Arc<Tree>` 共享：快照写入线程只拿 `Arc::clone`，不在 UI 线程深拷贝整棵树；取消的树和预览树不写快照。
- `View` 独立保存焦点、选中、历史、过滤文本、过滤结果权重、布局缓存、悬停项和深度。最多 4 个视图共享同一个 `Tree`，但各自有过滤权重数组（每节点 8 字节）。
- 树图布局缓存以 `generation/focus/depth/area/filter` 为 key；悬停和选中只重绘，不重排。

### 7.1 关键操作

- 双击目录下钻，`Backspace`/`Esc` 返回上级，`F5` 重扫，`Ctrl+O` 打开目录选择器。
- 工具栏 `1`/`2`/`4` 或 `Ctrl+1`/`Ctrl+2`/`Ctrl+4` 切换布局；点击面板激活，再独立过滤和缩放。
- 左上角磁盘卷按钮显示当前卷：单击弹出卷列表（含可用空间），双击它或 `Tessera` 名称直接扫描下一个卷；路径归属按大小写不敏感的最长挂载前缀匹配。
- 状态栏语言按钮即时切换 `Lang` 并写入 `settings.txt`；右上角放大的设置按钮打开四标签设置窗口，修改语言和主题即时应用。
- 设置窗口用 `Align2::CENTER_CENTER` 锚定，避免主窗口靠左时被屏幕裁切；窗口带四标签和垂直滚动。

## 8. 功能子系统

### 8.1 过滤

过滤器解析为条件组合，多个条件按“与”匹配。目录通过其内部文件命中，过滤后目录权重为命中字节之和；树图、详情和 HTML 报告使用同一套过滤权重。过滤文本、深度和焦点属于当前视图，不共享。

### 8.2 标签

标签是“名称 + 颜色 + 过滤规则”，最多 8 个。扫描安装后为每个节点计算一个 `u16` 位掩码；文件按首个/全部命中标签着色，目录根据子树命中显示色条。`tags.txt` 使用 `label | RRGGBB | rule` 行格式，解析失败的行跳过。

### 8.3 快照与会话缓存

- 会话缓存是内存中的完整 `Tree`，不读盘，最多 4 份。
- 快照是跨进程的 `TSC1` 二进制文件，默认 `last-scan.shc`，保存根、时间、耗时、取消标志、错误计数、符号链接计数和逐节点字段。
- 读取时限制 20,000,000 个节点、名称 64KiB，并按文件长度拒绝畸形头；还要求节点数非零、根节点为 0 且无父节点、其余节点必须有父节点、父节点必须是目录。
- 保存先写同目录临时文件，再走 `persist::write_atomic` 替换；Windows 若首次 rename 失败，会删除旧文件后重试一次。取消树和预览树不写快照，写入失败会回传为扫描状态消息。

### 8.4 导出

- JSON：流式写整棵树，节点字段含名称、类型、字节、格式化大小、文件/目录数、可选 ADS、子节点；支持 `--depth` 和 `--min-size`。
- CSV：一行一个文件，最大优先，支持 `--csv-limit`；对以 `= + - @` 开头、或前置空白后才出现这些字符的字段做公式注入转义。
- HTML：单文件、内嵌 CSS 与 SVG，默认绘制深度 3、最多 3,500 个矩形；顶层子项先按预算裁剪再布局，无外链、无脚本，名称转义。
- 终端报告：Top-N 文本，CLI 使用。
- **导出语义不完全一致**：GUI 的 JSON 只继承当前过滤的大小下限，CSV 导出完整树，HTML 才应用完整过滤条件。这是已知产品差距，不是文档笔误。

### 8.5 设置与国际化

`settings.txt` 是 `key=value` 行格式，键为 `lang/theme/streams/skip_hidden/threads/restore_last/show_sidebar/show_details/default_depth`。默认中文、深色、ADS 关闭、不跳过点开头项、线程 0（自动）、启动不恢复、左右面板显示、默认深度 4。`default_depth` 限制 1–9，并同步应用到当前视图和之后的新视图；面板开关控制侧栏与详情栏是否绘制。设置与标签均通过 `persist::write_atomic` 保存；解析失败时使用默认值，保存失败会在状态栏或对话框中显示，不再静默吞掉。

国际化是 `Lang::{En, ZhCn}` 加 `lang.t(en, zh)` 静态双语文案，默认中文。本地化范围是 GUI；CLI 帮助/报告和 HTML 报告仍为固定英文/中文，不随 GUI 语言变化。

`skip_hidden` 的真实语义只是“跳过名称以点开头的条目”，不包含 Windows 隐藏属性。

## 9. 数据格式与兼容性

| 文件 | 位置 | 格式 | 兼容策略 |
|------|------|------|----------|
| `settings.txt` | `tags::config_dir()` | `key=value` 行 | 未知键忽略，非法值回退默认 |
| `tags.txt` | `tags::config_path()` | `label \| RRGGBB \| rule` | 最多 8 条，坏行跳过 |
| `last-scan.shc` | `tags::config_dir()` | `TSC1` + version 1 + little-endian | 版本不匹配拒绝载入；节点/名称有上限 |
| JSON/CSV/HTML | 用户指定 | 文本 | 不做跨版本承诺；JSON 含 `version` 字段 |

配置目录：Windows `%APPDATA%\Tessera`，macOS `~/Library/Application Support/Tessera`，Linux `$XDG_CONFIG_HOME/tessera` 或 `~/.config/tessera`。环境变量缺失时回退到当前目录 `.`。CJK 字体可用 `TESSERA_FONT` / `TESSERA_FONT_INDEX` 覆盖。

## 10. 性能设计

- 扫描按目录并行，兄弟目录递归二分，线程上限 64；不是每文件任务。
- arena 追加按目录批量加锁，减少锁次数；进度用原子计数。
- 正式树只在结束时聚合一次，Top-N 用堆，文件类型合计一次线性遍历。
- 预览限制输出节点，但输入遍历仍是当前全部节点。
- 树图几何与绘制分离，布局缓存只在关键输入变化时失效；UI 矩形上限 6,000。
- 导出流式写文件，不复制整棵树；JSON/CSV 内存主要受缓冲区影响。
- 实测基线：`C:\Windows` 408,318 文件 / 116,891 目录 / 92.4 GB，命令总耗时 146.29s，峰值工作集 162.1MB；JSON 68.2MB、CSV 69.3MB、HTML 0.88MB。

详细测量条件和解释见[可行性分析](feasibility.md#5-实测性能)。

## 11. 平台与构建

| 平台 | 状态 | 说明 |
|------|------|------|
| Windows 10/11 x64 | 主要支持 | GUI 与 CLI 双二进制；GUI release 为 Subsystem 2，CLI 为 Subsystem 3 |
| macOS | 源码构建 / CI 覆盖 | 无签名、无 DMG；品牌字体随程序打包，CJK 字体从系统路径加载 |
| Linux | 源码构建 / CI 覆盖 | 需要 X11/Wayland 开发库；`one-file-system` 生效 |

Windows 的盘符天然形成文件系统边界，`one_file_system` 在非 Unix 上是空操作。符号链接在所有平台只计数不跟随；Windows junction 经抽查按 symlink 处理。非 UTF-8 文件名在扫描时被跳过并计入错误，根路径和导出路径使用 `to_string_lossy()`；这两点意味着 Unix 极端文件名可能被少计或显示替换字符。

品牌字体 Space Grotesk 随程序打包；CJK 字体仍从系统字体目录加载（可用 `TESSERA_FONT` / `TESSERA_FONT_INDEX` 覆盖）；找不到字体时中文可能显示为方框。

## 12. 可观测性与故障处理

没有日志框架、遥测或网络上报。可观测信息包括：

- GUI 状态栏消息、扫描浮层、侧栏摘要、首批权限错误。
- CLI 的 stderr 单行进度、stdout 文本报告、非零退出码。
- JSON 摘要中的 `permission_errors`、`skipped_symlinks`、`cancelled`、`elapsed_ms`。
- 快照中的同类摘要字段。

已知故障语义：权限错误不中断；符号链接不跟随；ADS 读取失败按 0 条处理；扫描线程 panic 转为失败结果；快照损坏返回 `io::Error`；设置/标签写入失败会保留旧文件并显示错误；CLI stdout/stderr 遇到 BrokenPipe 时静默退出，不 panic。

## 13. 当前结构债务

以下问题不影响当前可行性结论，但应在下一轮整治中处理：

1. ~~`finalize` 为每个目录克隆子列表~~ —— 已修正：聚合与压栈都改为按共享引用遍历，消除了逐目录的 `Vec<NodeId>` 临时分配（见 [核心库审查报告](audit/core-review.md)）。
2. 预览每次重建仍遍历全部已发现节点并持有节点锁，百万节点/慢盘下可能造成 UI 卡顿。本轮只去掉了逐节点子列表克隆，输入遍历与持锁时间仍是主要瓶颈，需继续压测。
3. GUI JSON/CSV 与 HTML 的过滤语义不一致，容易让用户误以为三份报告口径相同；属已披露的产品口径差距，是否统一需产品决策。
4. GUI 已补语义化 ID，但仍没有自动化 UI 交互测试，也没有屏幕阅读器专项验收。
5. CLI 的 Ctrl-C 通过 `src/cli/interrupt.rs` 的原子标志触发 `Scanner::cancel()`，复用 cancelled 树路径输出部分报告并落盘，不再直接终止丢失结果。
6. 原子写在 `rename` 失败后先删旧文件再重试；第二次 `rename` 仍失败时新旧文件都可能丢失。`persist` 与缓存写入路径均未实现备份-回滚。
7. JSON 导出按递归写节点，没有显式深度上限；极端深路径依赖调用栈兜底。
8. `TagSet.tags` 仍是 `pub`，库调用方可绕过 `MAX_TAGS=8`；本轮只在 `hits()` 对越界槽位做防护，字段封装与访问器尚未收敛。
9. 预览刷新每 260ms 递增 `generation`，派生缓存（过滤权重、类别合计、视图布局）随之整体失效；扫描完成后同步写默认快照，大目录结束瞬间可能阻塞 UI 线程。

本轮审查与改动的逐项证据见[核心库审查报告](audit/core-review.md)与 [GUI/UX 审查报告](audit/ui-review.md)。
