# 设计文档目录

本目录保存系统设计基线。实现代码必须与这些文档保持一致；发生重大变更时，同时更新文档并新增 ADR。

## 阅读顺序

1. [产品需求](01-product-requirements.md)
2. [系统架构](02-system-architecture.md)
3. [数据模型](03-data-model.md)
4. [策略引擎](04-strategy-engine.md)
5. [回测系统](05-backtesting.md)
6. [API 契约](06-api-contracts.md)
7. [AI 集成](07-ai-integration.md)
8. [安全与运维](08-security-and-operations.md)
9. [部署方案](09-deployment.md)
10. [开发路线图](10-roadmap.md)
11. [阶段 1 实现记录](11-phase-1-implementation.md)
12. [阶段 2-7 实现记录](12-phase-2-7-implementation.md)

## 文档维护规则

- 所有 ID 保持稳定，例如 `FR-001`、`NFR-002`、`ADR-0001`
- 表名、字段名、任务状态和 API 路径必须跨文档一致
- 设计变更必须先更新文档，再修改代码
- 影响架构、数据所有权或安全边界的变更必须新增 ADR
- 行情数据样例和用户数据不得提交到仓库

## 后续任务

完整任务清单见仓库根目录 [TODO.md](../TODO.md)。
