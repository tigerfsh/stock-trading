# ADR-0001：Web 技术栈

- 状态：已接受
- 日期：2026-06-30

## 背景

用户指定采用 Laravel for Rust 生态，并希望使用 React 前端。系统需要多用户 Web 服务、复杂表单、图表和异步任务展示。

## 决策

采用：

- Laravel for Rust 作为 Web 框架
- Inertia.js + React + TypeScript + Tailwind CSS 作为前端
- Python + uv 作为本地量化计算环境

## 后果

优点：

- 前后端统一在 Rust Web 框架中组织
- Inertia 减少前后端 API 重复
- React 生态适合图表和复杂交互
- Python 生态适合量化和 OCR

风险：

- Laravel for Rust 生态较新，文档和社区有限
- 必须固定版本并隔离框架 API
- Python 和 Rust 之间需要明确的协议边界

## 替代方案

- Laravel PHP：生态成熟，但不符合用户指定的 Rust 技术栈
- Axum + React SPA：更底层，但需要自行实现更多 Web 基础设施
- Next.js + Rust API：前端体验好，但增加运行时和部署复杂度
