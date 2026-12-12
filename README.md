# A 股策略辅助系统

面向 A 股股票与 ETF 的多用户 Web 应用，提供策略选股、交易计划、持仓诊断、历史回测和 DeepSeek 辅助分析。

> 本系统不接入券商交易接口，不提供真实下单能力。所有买卖点、加仓建议和持仓诊断仅用于研究、复盘和辅助决策，不构成投资建议。

## 当前状态

V1 核心闭环已完成初始实现：

- 多用户注册、登录、Session 认证和用户隔离
- 线上 SQLite + 本地 Python/uv 计算引擎
- 股票与 ETF 日线数据模型和行情快照同步
- 碎步小阳、上升通道、趋势回踩三个内置策略
- Top N 推荐、因子得分、入选理由和交易计划
- 手动持仓、成本计算和基础持仓诊断
- 日线回测、净值曲线和核心指标
- DeepSeek 解释、策略 DSL 草稿生成和人工确认发布
- Worker 主动拉取任务并通过 HTTPS 回传结果

行情源已提供 AkShare / Baostock 适配器；当前开发数据库可使用确定性示例数据验证完整流程。截图识别属于 V2，尚未实现。

详细记录：

- [阶段 1 实现记录](docs/11-phase-1-implementation.md)
- [阶段 2-7 实现记录](docs/12-phase-2-7-implementation.md)

## 快速启动

需要 Rust 1.99+、Node.js、npm、Python 3.11+ 和 uv。

### 1. 线上 Web

```bash
cp .env.example .env
cargo run -- key:generate --force
npm install
npm run build
cargo run -- migrate
cargo run -- db:seed strategies
cargo run
```

访问 `http://127.0.0.1:8000`。

### 2. 本地量化引擎

```bash
cd quant
cp .env.example .env
UV_CACHE_DIR="$PWD/../.uv-cache" uv sync --extra dev --extra postgres
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant seed-demo
```

### 3. 启动本地 Worker

先确保线上 `.env` 和 `quant/.env` 中的 `WORKER_API_TOKEN` 一致，然后：

```bash
cd quant
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant worker
```

在 Web 页面进入“策略选股”创建扫描任务，Worker 会自动领取并回传 Top N 和交易计划。

### 本地注意

如果当前 shell 已经设置了 `DATABASE_URL` 环境变量，它会覆盖 `.env` 中的 SQLite 配置。启动前可先取消：

```bash
unset DATABASE_URL
```

### 质量检查

```bash
cargo test
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
npm run build
cd quant && UV_CACHE_DIR="$PWD/../.uv-cache" uv run pytest -q
```

## 核心决策

| 领域 | 决策 |
|---|---|
| 市场范围 | A 股股票 + 场内 ETF |
| 前端 | Inertia.js + React + TypeScript + Tailwind CSS |
| Web 框架 | Laravel for Rust |
| 线上服务 | 2 核 2G 单机，公网 HTTPS |
| 线上数据库 | SQLite，WAL 模式，单写者 |
| 本地计算 | Python + uv，按需执行 |
| 本地数据库 | PostgreSQL，全量行情与量化分析库 |
| 计算任务模式 | 本地 Worker 主动通过 HTTPS 拉取任务 |
| 数据同步 | 任务结果和行情快照上传线上，不开放本地数据库 |
| AI | DeepSeek API，仅由线上 AI 网关调用 |
| 图片识别 | 第二版 |
| 回测粒度 | 日线 |
| 开源数据 | AkShare 为主，Baostock 为备用，封装数据源适配层 |

## 系统拓扑

```mermaid
flowchart LR
    U[公网用户] --> C[Caddy / HTTPS]
    C --> W[线上 Laravel for Rust Web]
    W --> S[(线上 SQLite)]
    W --> Q[轻量任务队列]
    Q <-->|HTTPS 任务协议| L[本地 Compute Worker]
    L --> P[(本地 PostgreSQL)]
    L --> PY[Python + uv 计算引擎]
    W --> D[DeepSeek API]
```

## 任务清单

后续开发任务见 [TODO.md](TODO.md)，按 P0 → P1 → P2 → P3 排序。

## 文档索引

| 文档 | 内容 |
|---|---|
| [01-产品需求](docs/01-product-requirements.md) | 产品定位、范围、用户故事、验收标准 |
| [02-系统架构](docs/02-system-architecture.md) | 线上/本地职责、组件、数据流、故障处理 |
| [03-数据模型](docs/03-data-model.md) | SQLite 与 PostgreSQL 的表所有权和核心字段 |
| [04-策略引擎](docs/04-strategy-engine.md) | 策略 DSL、股票/ETF 评分、Top 20、交易计划 |
| [05-回测系统](docs/05-backtesting.md) | 日线事件驱动回测、指标、防过拟合 |
| [06-API 契约](docs/06-api-contracts.md) | 公网 API、Worker API、任务与结果结构 |
| [07-AI 集成](docs/07-ai-integration.md) | DeepSeek 使用边界、策略生成和优化流程 |
| [08-安全与运维](docs/08-security-and-operations.md) | 权限、密钥、SQLite 运维、备份、监控 |
| [09-部署方案](docs/09-deployment.md) | 线上/本地拓扑、配置、发布与回滚 |
| [10-开发路线图](docs/10-roadmap.md) | 阶段计划、验收门槛、风险清单 |
| [11-阶段 1 实现记录](docs/11-phase-1-implementation.md) | 认证、SQLite 与页面骨架 |
| [12-阶段 2-7 实现记录](docs/12-phase-2-7-implementation.md) | 行情、策略、回测、AI 与 Worker 实现 |
| [架构决策记录](docs/decisions/) | 关键技术决策及原因 |

## 非目标

- 不接入券商实盘交易
- 不做 Tick 级或分钟级回测
- 不提供收益承诺
- 不向公网暴露本地 PostgreSQL
- 不把线上 SQLite 文件共享给本地 Worker
- 不允许 DeepSeek 直接执行任意 SQL 或 Python 代码

## 后续工作

- V2 券商持仓截图识别
- 策略 DSL 更严格的参数编译和字段白名单
- Walk-forward 与样本外验证 UI
- 任务租约回收和 Worker 重试的完整运维界面
- 真实行情源长期运行的数据质量告警
- 线上 SQLite 备份和恢复演练自动化
# stock-trading
