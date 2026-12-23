# 使用 Tessera

Tessera 有 GUI（`tessera`）和 CLI（`tessera-cli`）两个入口，共用同一套扫描核心。

## GUI

```bash
tessera                        # 打开 GUI，默认在用户主目录
tessera ~/Downloads            # 打开并扫描指定目录
tessera --views 4 ~/Pictures   # 一次扫描开四个视图
```

主要操作：

- 左侧磁盘卷或工具栏选择路径，开始扫描；
- 单击左上角磁盘卷按钮切换卷，双击直接扫描下一个卷；
- 扫描与停止合并为一个主按钮；
- `1` / `2` / `4` 切换视图数量；窗口太窄时视图会临时降级（4→2→1）、侧栏与详情栏收起为可唤出抽屉，拉宽窗口自动恢复，不改已保存的布局与面板设置；
- `导出 ▼` 菜单提供 HTML、JSON、CSV；
- 过滤框支持大小、扩展名、类型和名称条件；
- 设置页包含“通用 / 扫描 / 界面 / 关于”，可切换语言与主题、调整线程、ADS、启动恢复、面板显示和默认缩放深度。

## CLI

```bash
tessera-cli scan /var/log --json report.json --csv files.csv
tessera-cli scan C:\ --html report.html --min-size 10mb --threads 8
tessera-cli scan ~/Movies --snapshot movies.tsc --streams
```

常用参数：

| 参数 | 作用 |
| --- | --- |
| `--html <FILE>` | 导出单文件 HTML 树图报告，内嵌 SVG、图例和最大文件表 |
| `--json <FILE>` | 导出完整树为 JSON |
| `--csv <FILE>` | 导出文件清单，按大小降序 |
| `--snapshot <FILE>` | 保存可在 GUI 中载入的快照 |
| `--min-size <SIZE>` | 忽略小于阈值的条目，如 `500kb`、`10mb` |
| `--threads <N>` | 扫描线程数，默认逻辑 CPU 数 |
| `--streams` | 统计 NTFS 备用数据流（Windows） |

完整参数以 `tessera-cli scan --help` 为准。

## 过滤与颜色标签

过滤框和颜色规则使用同一套条件语法：

| 条件 | 示例 | 含义 |
| --- | --- | --- |
| 扩展名 | `*.dll` | 匹配 DLL 文件 |
| 类型 | `type:video` | 匹配视频类型 |
| 名称 | `name:cache` | 名称包含 cache |
| 大小 | `>500mb` | 大于 500 MB |

颜色规则命中的目录会在底部显示色条，便于在树图中定位同类内容。

## 导出格式

| 格式 | 内容 | 适用场景 |
| --- | --- | --- |
| HTML | 单文件，内嵌 SVG 树图、图例、最大文件表 | 发给同事、存档、离线查看 |
| JSON | 完整树数据 | 脚本处理、二次分析 |
| CSV | 每个文件一行，按大小降序 | 表格筛选、与其它清单合并 |
| Snapshot | Tessera 自有快照 | 下次启动快速恢复 |

注意：GUI 的 HTML 导出应用当前完整过滤，JSON 只继承大小下限，CSV 导出完整树；三份报告口径不同，对比时先确认过滤条件。

## 快照与缓存

- 同一会话可快速切回已扫描目录；
- 上次扫描可保存为快照，下次启动一键恢复，并提示可能过期；
- 快照只保存树数据，不保存标签和界面状态；
- 目录内容变化后请重新扫描，不要用旧快照做精确判断。

## 已知限制

- 大小是逻辑文件长度，不是磁盘分配大小；压缩、稀疏、去重文件可能被高估，硬链接会重复计入。
- ADS 字节单独统计，不计入文件本体面积。
- 符号链接永不跟随，只计数。
- 非 UTF-8 文件名会被跳过并计错。
- CLI 帮助和终端报告固定英文，HTML 报告固定中文；品牌字体 Space Grotesk 随程序打包，CJK 字体从系统加载，可用 `TESSERA_FONT` / `TESSERA_FONT_INDEX` 覆盖。
- `tessera-cli` 未注册 Ctrl-C 优雅取消，长扫描中断按操作系统默认终止。

更多细节见 [FAQ](FAQ) 与 [功能规格](https://github.com/sutchan/tessera-disk-analyzer/blob/main/docs/functional-spec.md)。
