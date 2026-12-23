# Tessera 展示页

纯静态项目页，目录即 Vercel 的 Output Directory。没有构建依赖，不读取 `Cargo.toml`，也不编译 Rust。四份 HTML：`index.html`（首页）、`guide/index.html`（磁盘空间排查指南）、`cli/index.html`（CLI 参考）、`404.html`（兜底）。

页面支持右上角深浅色切换：默认跟随 `prefers-color-scheme`，手动选择写入 `localStorage` 的 `tessera-theme`。应用截图、代码块与下载面板在浅色模式下仍保持深色。

右上角还有中英文切换：中文是默认页面文案，按钮在 `EN` / `中文` 之间切换。语言选择优先读取 URL 参数 `?lang=en` 或 `?lang=zh`，其次读取 `localStorage` 的 `tessera-lang`；两者都没有时按浏览器语言决定。首页切换会同步 `<html lang>`、页面标题、描述、Open Graph 文案、图片 `alt`、灯箱说明与无障碍标签；`/guide/` 与 `/cli/` 把两种语言同时写在 DOM 里，用 `html[data-lang]` 控制显隐，切换时同步更新标题、描述与 OG 文案。技术标识、命令和代码保持原文。

## SEO / GEO

- 每页有独立的 title、description、canonical 与三条 `hreflang`；`/guide/` 与 `/cli/` 用 `/guide/?lang=en`、`/cli/?lang=en` 作为英文替代。
- 首页 `SoftwareApplication` + `WebSite`，指南 `BreadcrumbList` + `HowTo` + `FAQPage`，CLI `BreadcrumbList` + `TechArticle` + `FAQPage`；结构化数据只描述页面可见内容。
- 社交分享图使用 `assets/social-preview.png`（1280×640），Open Graph 与 Twitter 同时声明类型、尺寸与替代文本。
- `robots.txt` 放行通配与 10 个主流 AI 爬虫并声明 sitemap；`sitemap.xml` 只列三条规范地址，不列 `?lang=en`、不列 404。
- `404.html` 标记 `noindex,follow`，不声明 canonical，并提供回首页与两条内容页入口。
- `llms.txt` 含 canonical 源、逐页 page map、产品事实表、直接回答与首选引用格式。
- 页面文案覆盖中英文检索意图：disk space analyzer、treemap visualizer、large file finder、disk cleanup guide、disk usage CLI。
- 页面规范（逐页元数据矩阵、标题层级、内链图、关键词地图、预算与校验）见仓库 `docs/site-seo-geo.md`；审计命令：`python scripts/site_seo_audit.py --strict`。

## 本地预览

直接双击 `index.html`，或在仓库根目录启动任意静态服务器：

```bash
python -m http.server 8080
# 打开 http://localhost:8080/site/
```

## 部署

仓库根目录的 `vercel.json` 已固定：

- `framework: null`
- `buildCommand` 仅输出一行提示，跳过 `cargo build`
- `outputDirectory: site`

`.vercelignore` 把 Rust 源码、`target/` 与文档排除在上传之外，避免 Vercel 再按 Rust 项目探测并调用当前环境不支持的 rustc 1.92。

## 资源

- `assets/preview.png`：Tessera 单视图扫描截图（v0.4.4 实拍，含中英文件名）
- `assets/preview-views.png`：四视图 + 颜色标签截图（v0.4.4 实拍，含中英文件名）
- `assets/report.png`：单文件 HTML 报告截图（0.4.1 实拍）
- `assets/social-preview.png`：1280×640 社交分享图，GitHub 与站点的 Open Graph / Twitter 共用
- `assets/pages.css`、`assets/pages-components.css`：`/guide/` 与 `/cli/` 共用样式；`assets/index*.css`、`assets/index*.js`：首页拆出的外部样式与脚本（首屏防闪烁启动脚本与 JSON-LD 仍内联）
- `assets/fonts/SpaceGrotesk.ttf`：品牌可变字体（wght 300–700），由 `pages.css` 与 `index.css` 的 `@font-face` 引用；中文仍走下位系统字体
- `sitemap.xml`、`robots.txt`、`llms.txt`：搜索引擎与生成式引擎入口

截图由 `tessera --shot` 与当前 HTML 报告实拍生成；UI 大版本变化后应重新生成并覆盖。当前发布版本为 `0.4.4`，下载面板与其 SHA256 已同步。
