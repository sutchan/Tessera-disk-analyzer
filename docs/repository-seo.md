# Tessera 仓库 SEO / GEO 规范

> 适用范围：GitHub 仓库页、README、Wiki、Release、社交预览，以及 `https://tessera.appti.cn` 展示页。
> 目标：让搜索引擎和生成式引擎都能准确回答“Tessera 是什么、能做什么、怎么安装、和同类工具有什么不同”，并让读者在一个页面内完成从理解到下载的闭环。
> 审计入口：`python scripts/repo_seo_audit.py --baseline docs/repository-seo-baseline.json --json-out docs/repository-seo-audit.json`。
> 最后更新：2026-12-07（Asia/Shanghai）。

## 1. 目标与边界

Tessera 的检索意图不是“又一个叫 Tessera 的项目”，而是五类具体需求：

1. 找一个跨平台的磁盘空间分析器；
2. 用树图看清目录和文件占用；
3. 在 Windows、macOS、Linux 上用同一套工具；
4. 导出可转发的 HTML/JSON/CSV 报告；
5. 找一个 Rust 编写、完全本地运行的开源实现。

SEO 负责让爬虫抓到正确标题、描述、链接和结构化数据；GEO 负责让生成式引擎能直接抽取事实、区分产品、引用 canonical 来源。两者共用同一套事实，不允许为了关键词堆砌而写出项目并不具备的能力。

明确不做：

- 不把 Tessera 描述成 Windows 专用的 MFT 扫描器；
- 不宣称能精确统计压缩、稀疏、去重文件的实际占用；
- 不承诺“最快”“第一”或没有基准数据的性能结论；
- 不为搜索排名购买链接、制造虚假仓库或堆砌无关 Topics。

## 2. 单一事实源与关键词地图

| 事实 | 权威来源 | 派生面 |
| --- | --- | --- |
| 产品名、定位、平台、能力、数据政策 | `README.md` 与 `docs/README.en.md` | GitHub Description、Wiki、Release、站点、`llms.txt`、`CITATION.cff` |
| 当前版本号 | `VERSION` | README 版本链接、安装包名、Release 标题，统一由 `scripts/version.py` 校验 |
| 仓库地址 | `https://github.com/sutchan/tessera-disk-analyzer` | README 徽章、Wiki、Release、站点、About、`CITATION.cff` |
| 展示页 | `https://tessera.appti.cn` | GitHub Homepage、README、Wiki、`llms.txt` |
| 许可 | `LICENSE`（MIT） | GitHub About、README、CITATION、站点 JSON-LD |

关键词分层：

| 层级 | 关键词 | 使用位置 |
| --- | --- | --- |
| 品牌 | Tessera、tessera disk analyzer | H1、Description 开头、Wiki Home、Release 标题 |
| 核心品类 | disk space analyzer、disk usage analyzer、treemap visualizer | Description、README 首段、Topics、FAQ、JSON-LD |
| 场景 | find large files、disk cleanup、storage visualization | README 场景列表、FAQ、Wiki、站点描述 |
| 平台/技术 | Windows、macOS、Linux、Rust、egui、GUI、CLI | Topics、项目事实表、安装说明 |
| 输出 | HTML report、JSON、CSV、snapshot | 功能列表、CLI 示例、Release 说明 |

同一关键词只在一个“主位置”承担主关键词，其他位置做自然复述。Description、H1、首段和 Topics 必须互相印证，避免标题写“分析器”而正文只讲“可视化”。

## 3. 仓库元数据规范

### 3.1 仓库名

- 使用 `sutchan/tessera-disk-analyzer`，产品名仍是 Tessera。
- 仓库名承担品类词，Description 和 README 承担品牌词；不要为了品牌纯度把 slug 改回 `Tessera`。
- 改名必须保留旧地址 301，并同步 `origin`、徽章、clone 命令、Release 链接、About 链接、`CITATION.cff` 与站点链接。

### 3.2 Description

当前 Description（155 字符）：

> Tessera — open-source disk space analyzer for Windows, macOS, Linux. Treemap, large-file finder, HTML/JSON/CSV export. Rust + egui, GUI + CLI, fully local.

规则：

- 前 60 个字符必须出现产品名和核心品类词；
- 必须覆盖平台、核心动作、输出格式、技术栈、本地运行五项中的至少四项；
- 长度控制在 170 字符以内，避免 GitHub 页面标题和 meta description 过长；
- 不使用 emoji、全大写、感叹号或没有证据的最高级；
- 修改后必须同步 README 首段、FAQ、项目事实表、`llms.txt`、`CITATION.cff` 与站点描述。

### 3.3 Topics

当前 20 个：

`cli, cross-platform, desktop-app, disk-analyzer, disk-cleanup, disk-space, disk-space-analyzer, disk-usage, egui, filesystem, gui, linux, macos, open-source, performance, rust, storage, treemap, visualization, windows`

规则：

- 覆盖“品类 + 平台 + 技术 + 使用场景 + 输出形态”，不添加与项目无关的热门词；
- 每个 Topic 使用小写、连字符，长度不超过 50 字符；
- 新增或删除 Topic 时，必须能指向 README 中一段真实内容；
- 至少保留 `disk-space-analyzer`、`treemap`、`rust`、`cross-platform` 四个核心词。

### 3.4 About 区域

- Description：见 3.2。
- Website：`https://tessera.appti.cn`。
- Topics：见 3.3。
- 社交预览：`docs/social-preview.png`，1280×640，小于 1 MB，深色底、真实界面截图、品牌名与一句价值主张。
- 社交预览必须通过仓库 Settings → Social preview 上传；GitHub 没有稳定的 REST/GraphQL 上传接口，不能把“文件已存在”当成“已配置”。

### 3.5 页面标题与 meta description

GitHub 页面标题由“GitHub - owner/repo: description · GitHub”自动拼接，meta description 由 description 加 owner/repo 拼接。控制 Description 长度，就是控制这两个字段的长度。验收时抓取仓库 HTML，确认：

- `<title>` 含 `tessera-disk-analyzer` 与 `disk space analyzer`；
- `<meta name="description">` 不是空值，且不超过 200 字符；
- `og:image` 指向仓库自定义社交预览，而不是默认占位图。

## 4. README 结构规范

中文 `README.md` 是主入口，英文 `docs/README.en.md` 是等价版本。两版必须一一对应，不能一边有 FAQ、另一边没有。

固定结构：

1. 品牌图（`<picture>`，深色/浅色两套，带 alt）；
2. H1：`Tessera — 跨平台磁盘空间分析器` / `Tessera — Cross-platform disk space analyzer`；
3. 一句话定位 + 英文定位句；
4. 语言切换；
5. CI、Release、License 徽章；
6. 目录锚点；
7. 项目简介：是什么、解决什么问题、适合谁、不是什么；
8. 一张真实界面截图，alt 写清“扫描什么、看到什么”；
9. 核心功能：每条以能力开头，后接可验证的细节；
10. 安装：预编译包表格 + 源码构建 + 平台依赖；
11. 使用：GUI、CLI、常用选项表、界面操作说明；
12. HTML 报告示例图；
13. FAQ：至少 8 个问题，覆盖定位、平台、隐私、同类对比、大小口径、ADS、导出、构建失败；
14. 项目事实表：给生成式引擎直接抽取的结构化字段；
15. 已知限制：只写真实边界，不隐藏缺陷；
16. 文档与链接：文档索引、英文 README、架构、规格、版本、SEO、品牌、任务、Wiki、Release、展示页、Issue、安全、CHANGELOG、CITATION、llms；
17. 贡献、行为准则、许可证；
18. 商标与独立性声明。

写作规则：

- H1 只出现一次；H2 不超过 12 个；H3 只用于 FAQ 和安装子节；
- 首段 120 字内回答“是什么 + 给谁用 + 有什么不同”；
- 每个功能点尽量包含一个名词和一个可验证动作，例如“导出单文件 HTML，内嵌 SVG 树图、图例和最大文件表”；
- 图片必须使用相对路径、带 alt；截图必须来自真实构建，不用概念图冒充实机；
- 版本链接必须保留 `scripts/version.py` 可识别的形式，不手写第二套版本文案；
- 不在 README 中承诺未实现的功能；已知限制与功能列表同等重要；
- 英文版不是逐字直译，术语保持一致：disk space analyzer、treemap、large file finder、snapshot、alternate data stream。

## 5. Wiki 内容规范

Wiki 的定位是“可被搜索引擎索引的操作手册”，不是 README 的复制品。每个页面只回答一类问题，并在页首给出 canonical 仓库或文档链接。

页面集合：

| 页面 | 回答的问题 | 主要内容 |
| --- | --- | --- |
| `Home` | Tessera 是什么、从哪里开始 | 一句话定位、三条快速入口、项目事实表、canonical 链接 |
| `Installation` | 怎么安装、怎么验证 | 三平台预编译包、源码构建、依赖、SHA-256 校验、常见安装错误 |
| `Usage` | 怎么扫描、怎么导出 | GUI 操作、CLI 示例、过滤语法、快照、报告格式 |
| `FAQ` | 和同类工具怎么区分、数据是否上传 | 8 个高频问题，答案控制在 3 段内 |
| `Architecture` | 代码怎么组织、为什么这样设计 | arena 数据模型、扫描与预览、四视图、导出、平台差异 |
| `Comparison` | 和 SpaceSniffer、WizTree 有什么不同 | 只做事实对比，不贬低竞品，不写没有来源的性能数字 |
| `_Sidebar` | 导航 | 上述页面链接 |
| `_Footer` | 页脚 | 许可、独立性声明、仓库与展示页链接 |

发布流程：

1. 在 GitHub 仓库 Wiki 标签页点击 “Create the first page”，标题填 `Home`，保存任意占位内容。GitHub 只有在首帖创建后才会生成 `repo.wiki.git`。
2. 用 `git clone https://github.com/sutchan/tessera-disk-analyzer.wiki.git` 拉取 Wiki 仓库。
3. 将 `docs/wiki/` 下的 Markdown 文件复制进去，文件名与页面标题一致；`_Sidebar.md` 和 `_Footer.md` 使用 GitHub Wiki 的特殊文件名。
4. 提交并推送；推送后在 Wiki 页面确认导航、图片和跨页链接。
5. 每季度检查一次：页面是否过期、版本链接是否仍指向有效 Release、是否出现 README 已删除的功能。

第 1 步不可脚本化。2026-12-14 实测：GitHub REST/GraphQL 均无创建 Wiki 页的接口
（GraphQL 的 270 个 mutation 无任何 Wiki 相关项），`PATCH has_wiki` 关开一次后
`repo.wiki.git` 仍返回 404，带凭据直推返回 `remote: Repository not found`。
因此首帖必须由有写权限的账号在浏览器里完成，之后第 2–4 步即可脚本化执行。
`docs/wiki/` 的 9 个源文件已随主仓推送到 `main`，可直接复制，无需重新编写。

社交预览的上传同理：GitHub 没有对应的 REST/GraphQL 端点，只能在仓库
Settings → Social preview 手动上传 `docs/social-preview.png`（1280×640）。
上传后用仓库页 `og:image` 是否切换来验证。

内容规则：

- 每个 Wiki 页面只保留一个 H1；
- 页首 2 段内给出结论，不先讲背景；
- 命令使用 fenced code block，参数用表格解释；
- 同一事实在 Wiki 与 README 中只能有一套口径；冲突时以 README 和 `VERSION` 为准；
- 不把 Wiki 当成 Release 存档；版本相关说明放 `docs/release-notes/` 与 GitHub Releases。

## 6. Release 说明规范

Release 是下载页，也是生成式引擎常引用的“最新版本事实源”。正文必须包含：

1. H1 或 H2：`Tessera vX.Y.Z — <一句话定位>`；
2. 本版亮点：3–6 条，动词开头；
3. 三平台下载表：平台、文件名、大小、SHA-256；
4. 校验命令：Linux/macOS/Windows 各一条；
5. 升级与兼容性说明：破坏性变更、配置迁移、已知问题；
6. 文档链接：README、安装、使用、FAQ、CHANGELOG；
7. 许可证与独立项目声明。

流程：

- 发版前在 `docs/release-notes/vX.Y.Z.md` 写好正文，并提交到仓库；
- `.github/workflows/release.yml` 在 `publish` job 中优先读取该文件，作为 Release body；文件不存在时才使用 fallback；
- 不在 GitHub 页面直接手写一份与仓库文件不一致的正文；
- 已发布 Release 需要修订时，用 Release 编辑接口更新正文，并同步修改 `docs/release-notes/` 中的同名文件；
- 版本号仍然只来自 `VERSION`，Release 标题和资产名由 `scripts/version.py` 管理的引用派生。

## 7. 展示页 SEO / GEO

`site/index.html` 是独立静态页，必须与仓库元数据互相印证。

必备项：

- 中文/英文两套 title、description、OG、Twitter 文案；
- `rel="canonical"` 指向 `https://tessera.appti.cn/`；
- `hreflang` 覆盖 `zh-CN`、`en`、`x-default`；
- `og:url`、`og:site_name`、`og:locale`、绝对路径 `og:image`、`og:image:width/height/alt`；
- `SoftwareApplication` + `WebSite` JSON-LD：名称、描述、类别、操作系统、下载地址、代码仓库、许可证、编程语言、免费 Offer、截图、`inLanguage`；
- `robots.txt` 带 `Sitemap:`；
- `sitemap.xml` 同时列出中文根路径与 `?lang=en`；
- `site/llms.txt` 提供站点级事实、canonical 链接和推荐引用格式；
- 所有 GitHub、Release、clone 链接使用新 slug；
- 社交图使用站点绝对 URL，不依赖相对路径。

验收时用浏览器抓取线上页面，确认：

- `view-source` 中 title/description 与仓库 Description 口径一致；
- `?lang=en` 的 `hreflang` 与 canonical 不互相冲突；
- JSON-LD 可被 JSON 解析器解析；
- `sitemap.xml` 与 `robots.txt` 均返回 200；
- OG 图 URL 可直接打开，尺寸为 1280×640。

## 8. 面向生成式引擎的事实表达

生成式引擎更偏好“可抽取、可核对、可引用”的内容。统一使用以下模式：

- **定义句**：`Tessera is an open-source ... for Windows, macOS and Linux.`
- **能力句**：`It scans ... and exports ...`
- **边界句**：`It does not ...`
- **事实表**：字段名 + 短值，避免长段落；
- **FAQ**：问题用用户真实问法，答案第一句直接回答；
- **canonical 链接**：每个页面给出仓库、展示页、文档、Release 四个入口；
- **推荐引用格式**：在 `llms.txt` 中写明项目名、版本、仓库、许可、更新日期，方便引擎引用。

禁止：

- 用同义词堆砌成一段无法核对的营销文案；
- 在多个页面给出不同的平台支持、许可或数据政策；
- 让 AI 生成“用户评价”“获奖经历”“性能第一”等没有来源的内容；
- 把 `llms.txt` 当成隐藏关键词文件；它必须只包含公开、真实、可验证的信息。

## 9. 更新流程与变更处理

任何影响定位、平台、能力、许可、仓库地址的改动，按以下顺序执行：

1. 改 `README.md` 与 `docs/README.en.md`；
2. 改 `docs/wiki/` 对应页面；
3. 改 `CITATION.cff`、根目录 `llms.txt`、站点 `site/llms.txt`；
4. 改 `site/index.html` 的 title、description、OG、Twitter、JSON-LD；
5. 若涉及版本，改 `VERSION` 并运行 `python scripts/version.py check`；
6. 若涉及仓库 slug，改 `origin`、徽章、clone 命令、Release 链接、About、Wiki、`CITATION.cff`；
7. 运行 SEO 审计，比较 `docs/repository-seo-audit.json` 与 baseline；
8. 在 `CHANGELOG.md` 的 `[Unreleased]` 记录变更；
9. 更新 `docs/tasks.md`；完成后迁入 `docs/tasks-done.md`。

变更处理规则：

- **仓库改名**：旧地址必须 301；所有硬编码 URL 必须全量替换；至少保留一个季度旧链接跳转。
- **Description 调整**：先改 README 首段，再改 Description；不得只改 GitHub 页面。
- **Topics 调整**：新增词必须能在 README 找到对应段落；一次调整不超过 5 个，便于观察排名变化。
- **平台支持变化**：同步安装表、FAQ、项目事实表、JSON-LD 的 `operatingSystem`、Release 资产表。
- **功能下线**：README 功能列表、FAQ、Wiki、站点描述、`llms.txt` 同时删除；不能只改一处。
- **Release 正文修订**：同时改 `docs/release-notes/vX.Y.Z.md` 与 GitHub Release；两者不一致时以仓库文件为准。

## 10. 校验机制

### 10.1 自动审计

`scripts/repo_seo_audit.py` 读取 GitHub 公开 API、仓库 HTML、README、Release、站点文件，输出 JSON。关键字段：

- 仓库 Description 长度、Topics 数量、Wiki 开关；
- 中英文 README 的 H1/H2/H3 数量、FAQ、项目事实表、图片 alt；
- `CITATION.cff`、`llms.txt`、LICENSE（仓库根目录）；`CONTRIBUTING.md`、`CODE_OF_CONDUCT.md`、`SECURITY.md`（`.github/` 目录）；
- Release body 长度、结构化小标题数、资产数；
- GitHub 页面 title/description/OG image；
- Wiki 页面数；
- 站点 canonical、hreflang、JSON-LD、OG/Twitter、robots、sitemap、llms；
- 五个固定查询的 GitHub 搜索排名。

运行：

```bash
python scripts/repo_seo_audit.py \
  --baseline docs/repository-seo-baseline.json \
  --json-out docs/repository-seo-audit.json
```

`--strict` 会在任一硬门禁失败时返回 2，可用于发布前检查；日常只跑非 strict 版本，保留失败项用于跟踪。

### 10.2 硬门禁

| 门禁 | 通过条件 |
| --- | --- |
| Description | ≤ 170 字符 |
| Topics | ≥ 18 个，且含核心四词 |
| README H1 | 中英文各恰好 1 个 |
| README FAQ | 中英文均存在，至少 8 题 |
| 项目事实表 | 中英文均存在 |
| 机器可读文件 | `CITATION.cff`、`llms.txt` 均存在 |
| Release | 正文 ≥ 1000 字符，≥ 2 个结构化小标题 |
| Wiki | ≥ 5 个页面 |
| 站点 | canonical、hreflang ≥ 3、JSON-LD、og:url、绝对 OG、Twitter title、robots、sitemap、llms 全部存在 |
| 品牌搜索 | `tessera disk space` 进入 GitHub top 10 |

### 10.3 人工复核

- 在 GitHub 页面用 `view-source` 检查 title、description、og:image；
- 在 `https://tessera.appti.cn/` 与 `?lang=en` 各打开一次，检查语言切换、canonical、hreflang；
- 用 Google Rich Results Test 或 Schema.org Validator 检查 JSON-LD；
- 用社交分享预览工具检查 OG 图与标题；
- 用 ChatGPT、Perplexity、Google AI Overviews 分别提问固定问题，记录是否引用 canonical 链接；
- 每季度检查 Wiki 页面是否仍在索引中，Release 链接是否 404。

## 11. 优化前后对比（2026-12-07）

数据来自 `docs/repository-seo-baseline.json` 与 `docs/repository-seo-audit.json`。仓库侧改动已生效；README、站点、CITATION、llms、Release 说明已提交并推送，站点 metadata 已上线。

| 维度 | 优化前 | 优化后 | 状态 |
| --- | --- | --- | --- |
| 仓库 slug | `sutchan/Tessera` | `sutchan/tessera-disk-analyzer` | 已生效，旧地址 301 |
| Description | 193 字符 | 155 字符 | 已生效 |
| Topics | 11 个 | 20 个 | 已生效 |
| Wiki 开关 | false | true | 已生效 |
| 中文 README H1 | 0 | 1 | 已发布 |
| 中文 README H2/H3 | 7 / 0 | 9 / 10 | 已发布 |
| 中文 FAQ | 无 | 8 题 | 已发布 |
| 中文项目事实表 | 无 | 有 | 已发布 |
| 英文 README H1 | 0 | 1 | 已发布 |
| 英文 FAQ | 无 | 8 题 | 已发布 |
| `CITATION.cff` | 无 | 有 | 已发布 |
| 根目录 `llms.txt` | 无 | 有 | 已发布 |
| Release 正文 | 78 字符、0 小标题 | 2,537 字符、3 个小标题 | 已同步到 GitHub |
| Wiki 页面 | 0 | 8 个源文件已发布 | GitHub 待创建首帖后推送 |
| GitHub 社交预览 | 旧仓库图 | 新 1280×640 图已入库，站点已使用 | 待 Settings 上传 |
| 站点 canonical | 无 | 有 | 已上线 |
| 站点 hreflang | 0 | 3 | 已上线 |
| 站点 JSON-LD | 无 | 有 | 已上线 |
| 站点 sitemap / llms | 无 | 有 | 已上线 |
| 品牌查询排名 | not_top10 | top 6（`tessera disk space`） | 已改善 |
| 通用查询排名 | 4 个均 not_top10 | 仍 not_top10 | 待长期建设 |

当前审计的硬门禁通过 25/27 项；未通过的 2 项是 Wiki 页面数与通用查询排名。它们分别依赖 GitHub Wiki 首帖和外部信号，不能靠改 README 自动完成。Wiki 版本化源文件与导航、Release 正文均已通过检查。

## 12. 效果评估

### 12.1 指标分层

| 层级 | 指标 | 观察周期 | 判定 |
| --- | --- | --- | --- |
| 输出层 | 硬门禁通过率、审计 JSON 差异 | 每次提交 | 必过；失败项必须记录原因 |
| 抓取层 | GitHub 页面 title/description/OG、站点索引量、sitemap 提交状态 | 7 天 | title/description 与 canonical 正确 |
| 排名层 | 5 个固定查询的 GitHub top 10 命中数 | 30 天 | 品牌词稳定 top 10；通用词至少 1 个进入 top 10 |
| 引用层 | 生成式引擎回答中是否引用仓库/站点 canonical | 30/60/90 天 | 回答事实正确，链接指向本项目 |
| 转化层 | Release 下载数、站点到仓库点击、Star/Fork | 30 天 | 只看趋势，不把单日波动当结论 |

### 12.2 固定检索问题

每 30 天用相同问题、相同语言、相同地区复测，记录回答、引用链接和事实错误：

1. `What is Tessera disk space analyzer?`
2. `Best cross-platform disk space analyzer with treemap and CLI`
3. `Rust disk usage analyzer for Windows macOS Linux`
4. `Open source alternative to SpaceSniffer with HTML report export`
5. `Tessera 是什么？支持哪些平台？`
6. `有没有跨平台、完全本地的磁盘空间分析器？`

判定标准：

- 回答能说出“开源、跨平台、Rust + egui、GUI + CLI、本地运行、HTML/JSON/CSV 导出”中的至少四项；
- 引用链接指向 `github.com/sutchan/tessera-disk-analyzer` 或 `tessera.appti.cn`；
- 不把 Tessera 与同名项目混淆；
- 不出现“Windows 专用”“会上传数据”“MFT 扫描”等错误描述。

### 12.3 搜索排名复测

```bash
python scripts/repo_seo_audit.py \
  --baseline docs/repository-seo-baseline.json \
  --json-out docs/repository-seo-audit.json
```

对比 `search_ranks`：

- 品牌词 `tessera disk space`：目标稳定 top 10；
- 通用词：先争取 `cross platform disk analyzer`、`rust disk analyzer` 进入 top 10；
- 排名下降时先检查是否改名、Description 是否变动、Topics 是否被误删，再判断是否为竞争加剧。

### 12.4 结果记录

每次审计保留 JSON，不覆盖历史结论。建议按日期归档：

```text
docs/audits/repository-seo-2026-12-07.json
```

在 `docs/tasks.md` 或发布记录中只写结论与差异，不复制整份 JSON。对外汇报时使用“指标 + 日期 + 数据来源”，不写没有来源的排名或流量数字。

## 13. 当前未完成项与风险

| 项目 | 状态 | 阻塞原因 | 下一步 |
| --- | --- | --- | --- |
| GitHub Wiki 首帖 | 未完成 | GitHub 要求先在 Web UI 创建首个 `Home` 页面，之后 `repo.wiki.git` 才存在。2026-12-14 实测：GraphQL 的 270 个 mutation 中无任何 Wiki 相关接口；`PATCH has_wiki` 关开一次后 `repo.wiki.git` 仍返回 404；带凭据直推返回 `remote: Repository not found` | 由仓库管理员在 Wiki 标签页创建首帖，再推送 `docs/wiki/`（`docs/wiki/README.md` 有完整步骤） |
| v0.4.3 Release 正文 | 已完成 | 已用 `docs/release-notes/v0.4.3.md` 替换旧 body（2,537 字符、3 个小标题） | 下次发版沿用模板 |
| GitHub 社交预览 | 未完成 | 无稳定 API；必须在 Settings → Social preview 上传。2026-12-14 实测：当前 `og:image` 指向 `repository-images.githubusercontent.com` 上已上传的旧版自定义图（v0.4.1 设计，含旧 slug `sutchan/Tessera`）；仓库内 `docs/social-preview.png` 为新版设计但仍标注 0.4.3 | 上传 `docs/social-preview.png`（先确认图内版本标注与当前 `VERSION` 一致）并复核 `og:image` 已切换 |
| 站点部署 | 已完成 | `e59e867` 推送后线上 title/canonical/hreflang/JSON-LD/OG 已更新，社交图与 sitemap 均 200 | 后续按发布流程复测 |
| 通用词排名 | 未达成 | 新仓库缺少外部引用、Star、时间和内容生态 | 持续发布技术文章、在相关社区提供真实帮助、争取自然外链 |
| `CITATION.cff` 解析 | 已验证 | 2026-12-14 本地用 PyYAML 解析通过，`cff-version`、`message`、`title`、`authors`、`repository-code` 等键齐全 | 后续改动 `CITATION.cff` 后复验 |

风险：

- GitHub 页面标题和 meta description 由 Description 自动拼接，改 Description 会影响两者；不要为了关键词反复改动。
- 仓库改名会让旧外链短暂波动；301 能保留权重，但第三方徽章和 clone 命令可能仍指向旧地址。
- Wiki 首帖属于一次性 Web 操作，不能用脚本替代；在首帖前 `git clone` 一定 404。
- 搜索排名不是稳定指标；单次 top 10 不能证明长期效果，必须按固定查询、固定地区、固定时间复测。
- 生成式引擎可能引用过期缓存；`llms.txt` 和 Release 说明要保留更新时间与 canonical 链接。

## 14. 发布前检查清单

- [ ] Description ≤ 170 字符，含产品名、品类、平台、输出、技术栈；
- [ ] Topics ≥ 18 个，核心四词存在；
- [ ] 中英文 README 各 1 个 H1、≥ 8 个 FAQ、项目事实表完整；
- [ ] README 图片全部有 alt，链接无 404；
- [ ] `CITATION.cff` 可被 YAML 解析；
- [ ] 根目录与站点 `llms.txt` 事实一致；
- [ ] Release 正文来自 `docs/release-notes/vX.Y.Z.md`，含下载表与 SHA-256；
- [ ] Wiki 至少 5 页，`_Sidebar` 导航可用；
- [ ] GitHub 社交预览已上传，`og:image` 已更新；
- [ ] 站点 canonical、hreflang、JSON-LD、OG、Twitter、sitemap 全部通过；
- [ ] `python scripts/version.py check` 通过；
- [ ] `python scripts/repo_seo_audit.py --strict` 通过，或失败项已登记原因与负责人；
- [ ] `docs/tasks.md` 已更新，完成后迁入 `docs/tasks-done.md`。
