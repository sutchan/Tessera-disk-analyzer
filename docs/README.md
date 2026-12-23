# Tessera 文档索引

> 中文文档为主；英文产品说明见 [README.en.md](README.en.md)。最后更新：2026-12-23。

## 产品与决策

- [项目 README](../README.md)：产品定位、特性、构建、使用、已知限制。
- [English README](README.en.md)：英文产品说明与构建/使用入口。
- [品牌资产](brand.md)：标志概念、色板、图标尺寸、文件清单与使用规则。
- [仓库 SEO / GEO](repository-seo.md)：GitHub 页面元数据、README/Wiki/Release 规范、优化前后指标与评估方法。
- [展示站 SEO / GEO](site-seo-geo.md)：逐页元数据矩阵、URL 与标题层级、内链图、结构化数据、关键词地图、性能/可访问性预算与审计校验。
- [Wiki 源文件](wiki/README.md)：GitHub Wiki 页面源文件、首帖发布流程与维护规则。
- [可行性分析](feasibility.md)：技术/功能/性能/跨平台判断、基准数据、风险登记、投产门槛。

## 规范与实现

- [技术架构](architecture.md)：模块边界、arena 数据模型、扫描与预览、GUI 状态、数据格式、平台差异。
- [功能规格](functional-spec.md)：功能需求、CLI 契约、非功能需求、验收清单。
- [项目规范](project-standard.md)：文档 SSOT、任务流转、代码/测试/CI/发布/安全/跨平台规则。
- [项目记忆](project-memory.md)：当前状态、常用命令、近期决策与已知限制的快速恢复快照。
- [版本号管理](versioning.md)：唯一版本源、派生面、更新流程、异常处理与一致性校验。
- [安装包与发布流程](installer.md)：MSI / DEB / DMG 的构建脚本、CI 矩阵、签名与公证凭据、校验方式与已知限制。
- [核心库审查报告](audit/core-review.md)：模型/扫描/缓存/导出/标签的发现项、已落地改动与遗留风险证据（`84156ee` 基线快照，报告内含 2026-12-12 收口状态）。
- [GUI/UX 审查报告](audit/ui-review.md)：交互一致性、状态管理、可访问性与可维护性发现项及已落地修正（`84156ee` 基线快照，报告内含 2026-12-12 收口状态）。
- [无障碍验收记录](a11y-acceptance.md)：可自动核查的证据、待人工验收步骤与 NFR-06 已知缺口。

## 任务与变更

- [任务清单](tasks.md)：唯一未完成任务来源。
- [已完成任务](tasks-done.md)：历史交付、验证与提交记录。
- [剩余外部动作交接清单](handoff.md)：Wiki 首帖、社交预览上传、签名/公证的逐步操作与一键核验工具。
- [CHANGELOG](../CHANGELOG.md)：版本变更记录。
- [发布说明](release-notes/v0.4.5.md)：tag 驱动的 Release 正文；[模板](release-notes/TEMPLATE.md) 与历史版本正文同目录。
- [展示页说明](../site/README.md)：`site/` 四份静态页的构建、部署、中英文切换与 SEO 入口。

## 阅读建议

- 第一次了解项目：README → 可行性分析 → 功能规格。
- 改代码前：技术架构 → 项目规范 → 任务清单。
- 发版前：项目规范第 4/8 节 → 版本号管理 → 任务清单 → CHANGELOG。
