# Tessera 项目规范

> 状态：现行工程规范，基线 `0.4.5`（审查起点 `9163bc0`），更新于 2026-12-08。
> 本文件规定“项目应该怎样协作、提交、测试和发布”；功能行为以[功能规格](functional-spec.md)为准，结构事实以[技术架构](architecture.md)为准。

## 1. 效力与适用范围

- 适用于项目仓库根内的源码、文档、CI、发布产物和项目展示页。本机检出目录为 `E:\Github\Tessera`；项目名、crate、GitHub 仓库与构建产物统一使用 `tessera`。
- 规范与代码冲突时，不默认“代码就是对的”，也不默认“文档就是对的”：先记录差异，再决定改代码或改规格；未解决前不得发 Release。
- 规范可以演进，但变更必须通过任务板和 CHANGELOG 留痕，不能只改口头约定。

## 2. 文档体系与唯一事实源

| 文档 | 角色 | 唯一事实源（SSOT）范围 |
|------|------|--------------------------|
| [README](../README.md) | 产品入口、快速开始、已知限制 | 面向用户的功能概览和获取方式 |
| [English README](README.en.md) | 英文镜像 | 英文产品说明；结构细节以中文架构文档为准 |
| [技术架构](architecture.md) | 已实现结构、数据流、格式、不变量 | 模块边界、数据模型、运行时行为 |
| [功能规格](functional-spec.md) | 功能需求、验收、非功能需求 | 产品行为与验收口径 |
| [项目规范](project-standard.md) | 工程流程、质量门禁、发布规则 | 本文件自身 |
| [可行性分析](feasibility.md) | 决策、性能证据、风险登记 | 可行性结论、基准数据、风险清单 |
| [任务清单](tasks.md) | **唯一任务来源** | 所有未完成任务 |
| [已完成任务](tasks-done.md) | 完成归档 | 已完成任务的历史记录 |
| [CHANGELOG](../CHANGELOG.md) | 版本变更 | 面向用户的增删改 |
| [展示页说明](../site/README.md) | 静态站点构建 | `site/` 的部署方式 |

规则：

1. 新任务只写 `docs/tasks.md`；完成后移入 `docs/tasks-done.md`，不在两处重复保留。
2. 每个影响用户可见行为的提交都必须更新 `CHANGELOG.md` 的 `[Unreleased]`。
3. 架构变化必须更新 `architecture.md`；行为/验收变化必须更新 `functional-spec.md`；流程变化必须更新本文件。
4. README 只放摘要，不复制完整架构表；详细内容链接到本目录文档，避免多处漂移。
5. 文档使用相对链接；新增文档必须在 README 或 `docs/README.md` 的索引中可达。

## 3. 任务与变更流程

### 3.1 任务生命周期

1. **登记**：在 `tasks.md` 写清目标、范围、验收标准和优先级；不要只写“优化一下”。
2. **执行**：把任务标为进行中；涉及代码时先确认工作树干净，避免覆盖用户或其他任务的改动。
3. **验证**：按第 8 节门禁执行；UI/CLI 行为需要实际冒烟，不能只靠编译。
4. **文档**：同步 README/架构/功能/CHANGELOG/tasks。
5. **归档**：移入 `tasks-done.md`，保留提交号、测试结果和遗留限制；更新 `tasks.md` 时间戳。
6. **提交**：一个提交解决一个主题；信息用 `type(scope): summary`，例如 `feat(ui): ...`、`docs(project): ...`、`fix(scanner): ...`。

### 3.2 变更分级

- **产品行为变更**：新增/删除功能、改变默认值、改变导出或过滤口径。必须更新功能规格和 CHANGELOG。
- **架构变更**：模块拆分、数据格式、线程模型、依赖替换。必须更新架构、可行性风险和任务板。
- **工程变更**：CI、脚本、格式化、测试。必须更新本文件或相应说明。
- **纯文档变更**：不 bump 版本，写 `CHANGELOG [Unreleased] Docs`，不触发 Release。

## 4. 版本与发布

### 4.1 版本规则

- 版本唯一权威源是仓库根目录的 `VERSION`；格式、关联面、变更流程与校验规则见[版本号管理规范](versioning.md)。`Cargo.toml`、`Cargo.lock`、README、展示页与现行规范中的当前版本均为派生面，不得手工维护。
- `VERSION` 为单行稳定 SemVer `X.Y.Z`；Git 标签为 `vX.Y.Z`，两者必须完全对应。
- 遵循 SemVer；`0.x` 阶段破坏性变更提升 minor（例如 `0.4` → `0.5`），功能和修复按 minor/patch 递增；进入 `1.0` 必须由产品决策，不因单次重构自动切换。
- 纯文档、测试补充、CI 调整不切版本、不打 tag。
- README 与展示页的下载入口随发布准备提交更新；对应 tag 必须在同一发布窗口推送，禁止长期指向未发布版本。
- 版本一致性由 CI 的 `version consistency` 作业与 Release 的 tag guard 阻断；不一致时不得合并、不得打 tag。

### 4.2 发布门槛

发布前必须全部满足：

1. 工作树干净，`main` 与 `origin/main` 一致；没有未归档任务。
2. `README`、`architecture.md`、`functional-spec.md`、`versioning.md`、`CHANGELOG.md`、`tasks.md`、`tasks-done.md` 已同步。
3. 本地门禁通过（见第 8 节），包括 release 双 bin。
4. Windows PE 子系统符合预期：`tessera.exe` = GUI (2)，`tessera-cli.exe` = Console (3)。
5. GUI 启动冒烟：窗口出现、标题正常、进程响应、无控制台黑框；CLI `--version`、`--help`、`scan` 正常。
6. GitHub Actions 版本一致性 + 三平台 + MSRV 全绿；公开仓库托管 Runner 在 push/PR 上自动触发，打 tag 前确认 `main` 最新 run 成功并保存链接。
7. Release 资产包含 `tessera`、`tessera-cli`、README、LICENSE、CHANGELOG、`VERSION`、SHA256。
8. 版本号、tag、Release 标题一致；未验证的功能不得写进发布说明。

**当前状态**：`0.4.5` 待发布（tag `v0.4.5` 尚未创建；本轮为修复与源码拆分，VERSION 已提升但发布窗口未开启，README 与展示页下载入口已指向该待发布 tag，必须在同一发布窗口推 `v0.4.5` 后由 Release workflow 构建三平台产物）；`0.4.4` 为最近已发布版本；`0.4.3` 为前一发布版本；`0.4.2` 为未单独发布的开发基线。仓库已公开，CI 由 GitHub 托管 Runner 在 push/PR 上自动执行版本一致性、三平台与 MSRV 门禁。

## 5. 代码与模块规范

### 5.1 基本约束

- Edition 2021，MSRV 1.95；不使用 nightly-only 特性。
- 所有 Rust 源文件不超过 200 行；达到上限必须拆模块，不允许靠压缩空行规避。
- 核心库 `src/lib.rs` 不依赖 egui/eframe；GUI 代码只在 `src/app/`、`src/ui/`、`src/fonts.rs` 和 GUI 入口。
- 新功能优先在核心库实现，用 CLI/单测验证，再接入 GUI。
- 生产代码不得出现 `todo!()`、`unimplemented!()`、无守卫的 `unwrap()`；`expect()` 只能用于紧邻前置检查后的不变量，并写明原因。
- `unsafe` 仅允许在确有必要的平台 FFI 中使用；当前唯一位置是 `src/ads.rs`。新增 `unsafe` 必须写安全说明并单独审查。

### 5.2 依赖与数据格式

- 生产依赖保持克制：当前运行时依赖只有 `rayon`、可选 `eframe`、可选 `sysinfo`；`sysinfo` 只启用 `disk`，`image` 仅用于 `screenshot` 开发 feature。
- Windows 图标资源由 `build.rs` 从 `assets/brand/tessera.ico` 生成，经 MSVC 自带 `cvtres` 转成 COFF；不得重新引入 `winresource` 或要求 `rc.exe`。
- 品牌视觉以 `docs/brand.md` 为唯一事实源；新增图标/字标必须同时提供 SVG 与所需位图尺寸，并保持同一套 64×64 几何。
- 不引入 serde 作为运行时依赖；快照、设置、标签、导出继续使用自有格式，除非有明确设计决策。
- 新依赖必须说明用途、维护状态、许可证和替代方案，并更新本文件/CHANGELOG。
- 数据格式变更必须版本化：快照改字段就提升 `TSC1` 的 version；不得静默重新解释旧文件。
- 快照继续保留节点数/名称长度上限；新增字段必须考虑畸形输入的总长度和内存开销。

### 5.3 错误处理

- I/O 错误返回 `Result`；用户可见错误必须显示路径和原因。
- 权限错误、单个 ADS 失败、单个符号链接等可降级错误不得中断整体扫描。
- 扫描线程必须保留 `catch_unwind`；锁中毒必须恢复而不是级联 panic。
- `Scanner` 析构不自动停止后台线程；调用方必须显式 `cancel()` 或 `join()`。
- 不得把“部分结果”伪装成完整结果：取消树必须带 `cancelled` 并在 UI/报告中标注。

## 6. 安全、隐私与只读原则

- **只读是产品硬约束**：不得新增删除、移动、清理、粉碎、权限修改或自动修复功能；分析工具不能变成高风险操作工具。
- 默认无网络、无遥测、无账号、无云上传；新增网络能力属于产品决策，不得作为普通重构夹带。
- 符号链接永不跟随；新增平台链接类型必须按同样策略处理或明确记录例外。
- 调起文件管理器必须使用参数数组，不经过 shell 字符串拼接；不得自动打开不可信路径。
- HTML/JSON 必须转义名称；CSV 必须防公式注入；快照必须限制节点数和名称长度。
- 不要求管理员权限；不读取文件内容，只读元数据（ADS 是明确的元数据扩展）。
- 设置/标签/快照写入失败必须可诊断；不得静默删除用户数据。

## 7. 国际化与文案

- GUI 所有用户可见文案必须走 `Lang::t(en, zh)`；核心类别/节点类型/过滤器描述使用 `label_for` / `describe_for`。
- 默认语言为简体中文；语言切换必须即时生效并写入 `settings.txt`。
- 新增 UI 文案必须同时提供英文和中文，不允许只写一种再“以后补”。
- 当前已知例外：CLI 帮助/报告固定英文；HTML 报告固定 `zh-CN` 中文；设置里的 `skip_hidden` 只表示“点开头”，不得翻译成“系统隐藏文件”。
- 新增第三种语言前，先评估是继续双字符串调用点，还是改成文案表；不得在没有迁移方案时零散硬编码。

## 8. 质量门禁与发布

### 8.1 本地门禁（每次提交前）

```powershell
python scripts/version.py check
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --lib --no-default-features
cargo check --no-default-features --all-targets
cargo test --all-targets
```

### 8.2 发布门禁（打 tag 前）

```powershell
python scripts/version.py check
cargo build --release --bin tessera --bin tessera-cli
```

并在 Windows 上检查：

- `tessera.exe` PE Subsystem = 2（Windows GUI）。
- `tessera-cli.exe` PE Subsystem = 3（Console）。
- `tessera.exe` 的 PE 资源目录含图标；可用 `ExtractAssociatedIcon` 导出 PNG 目视核对。
- release profile 必须保持 `opt-level = 3`、`lto = "fat"`、`codegen-units = 1`、`panic = "abort"`、`strip = true`；改动体积敏感配置需记录前后字节数。
- GUI 启动无控制台，窗口响应；CLI `--version`、`--help`、一次真实 `scan` 正常。

### 8.3 测试要求

- 新行为必须有单元测试或可复现的集成/冒烟证据；修 bug 先补回归测试。
- 核心库测试不得依赖网络、系统字体、GUI 或用户真实目录。
- 快照/设置/标签解析必须覆盖空文件、坏行、超长名称和版本不匹配。
- 导出必须覆盖空树、特殊名称、公式前缀和过滤口径。
- UI 布局几何必须有纯几何测试；交互无法自动化的部分，在任务归档中记录人工验收步骤。
- 当前没有覆盖率、fuzz 和百万节点固定基准；这些是待补能力，不是已满足项。

### 8.4 CI 要求

- 矩阵：Ubuntu、macOS、Windows；另设 Rust 1.95 MSRV job 与独立的 `version consistency` job。
- CI 至少执行 fmt、Clippy（`--all-targets --all-features`）、无 GUI 核心测试、headless `cargo check --no-default-features --all-targets`、全量测试、release 构建，以及版本一致性检查。
- CI 在 push/PR 上自动触发，由 GitHub 托管 Runner 执行；发布前必须确认 `main` 最新 run 版本一致性、三平台与 MSRV 全绿。
- 修改 Clippy feature 覆盖时必须同时考虑 Linux 的 eframe/image 依赖，避免新失败。
- 本机只跑轻量门禁也可，但三平台与 MSRV 的最终结论以 CI 为准。

## 9. 跨平台规范

- Windows 10/11 x64 是主要支持平台；macOS/Linux 当前是源码构建与 CI 覆盖。
- 所有平台特定代码必须用 `cfg` 隔离，并提供非目标平台的可编译空实现；不得让非 Windows 构建因 ADS/资源管理器代码失败。
- Unix `one-file-system` 必须保持语义；Windows 不得伪造“跨盘扫描”。
- 品牌字体 Space Grotesk 随程序打包；CJK 字体仍从系统加载，不打包；新增字体路径必须考虑缺失时的降级。
- 非 UTF-8 文件名、硬链接、逻辑大小与分配大小差异必须写入功能规格和 README 的已知限制。
- 在 macOS/Linux 宣称“桌面可用”前，至少完成一次真实 GUI 启动、字体、拖拽和文件管理器联动验收。

## 10. 仓库与提交卫生

- 仓库当前为 Public；任何再次切换可见性的动作必须由用户明确决定，不能在发布脚本里自动切换。
- `Cargo.lock` 必须入库；`target/`、导出报告、临时文件、IDE 目录不得入库。
- IDE 配置目录（`.vscode/`、`.idea/`、`.codebuddy/`、`.workbuddy/`、`.claude/`、`.cursor/`）继续忽略。
- `tessera.code-workspace` 是用户工作区配置，不得删除、移动或“整理”掉；清理前必须确认可回滚。
- 不提交二进制产物、签名证书、token、cookie、真实用户路径或截图中的敏感信息。
- 不在未确认的情况下改包名、仓库名、配置目录或产品品牌。

## 11. 文档写作规范

- 中文文档为主，英文 README 为镜像；英文镜像可以链接到中文详细文档，但必须注明语言。
- 标题层级从 `#` 开始，单篇不堆超过三级的无意义嵌套；能用表格就用表格。
- 所有结论必须能追溯到代码、测试、基准或明确的产品决策；不写“应该”“大概”作为事实。
- 性能数据必须写日期、机器/平台、命令、目标和是否包含导出；不要把单次冷扫描当成通用 benchmark。
- 已知限制必须写“影响 + 当前替代”，不能只写“暂不支持”。
- 文档中的文件路径、模块名、命令必须与当前仓库一致；改名后全仓搜索旧名。
- 新增截图必须来自实际界面，且不泄露用户路径；示意图必须标注“示意图”。

## 12. 完成定义（DoD）

一个任务只有同时满足以下条件才算完成：

- [ ] 目标、范围和验收标准已在 `tasks.md` 写清。
- [ ] 代码/文档改动已完成，未越界修改无关文件。
- [ ] 新行为有测试或明确的人工验收记录；回归测试通过。
- [ ] fmt、Clippy、核心测试、全量测试通过；需要时 release 构建通过。
- [ ] README/架构/功能规格/CHANGELOG 按影响范围更新。
- [ ] 已知限制和风险已记录，没有把未验证项写成保证。
- [ ] `tasks.md` 移入 `tasks-done.md`，时间戳更新。
- [ ] 提交信息清晰；需要发布时按第 4.2 节执行。

## 13. 例外处理

- 无法当场修复的偏差，必须在 `tasks.md` 建一条带“退出条件”的任务，不得只留口头 TODO。
- 文档与代码冲突时，先在任务中记录冲突点和影响，再决定修哪一边；修复前不得发 Release。
- 紧急修复可以跳过完整文档，但必须在同一轮或紧随其后的任务中补齐；不得永久豁免。
- 任何绕过只读、隐私、符号链接或转义约束的“临时方案”都不允许；这些是产品安全边界，不是可调参数。
