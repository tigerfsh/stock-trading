# 02 系统架构

## 1. 架构结论

采用 **公网控制面 + 本地计算面** 的混合部署：

- **线上 2C2G 节点**负责公网访问、认证、业务 CRUD、任务队列和结果展示
- **本地资源富余机器**负责行情抓取、策略扫描、回测和参数优化
- 两端通过 HTTPS 任务协议通信
- 本地不开放入站端口
- 线上不直接连接本地 PostgreSQL
- 线上 SQLite 与本地 PostgreSQL 各自拥有明确的数据所有权

该架构不是分布式数据库，也不是双写系统，而是面向异步计算的职责分离。

---

## 2. 系统上下文

```mermaid
flowchart LR
    U[用户浏览器] -->|HTTPS| C[Caddy]
    C --> W[Laravel for Rust Web]
    W --> S[(线上 SQLite)]
    W --> API[Worker API]
    API <-->|HTTPS 出站轮询| WK[本地 Worker]
    WK --> PY[Python Quant Engine]
    PY --> PG[(本地 PostgreSQL)]
    WK --> DS[开源行情数据源]
    W --> AI[DeepSeek API]
```

### 2.1 线上节点

| 组件 | 职责 |
|---|---|
| Caddy | TLS、反向代理、静态资源 |
| Laravel for Rust Web | 页面、认证、业务 API、任务 API |
| 线上 SQLite | 用户、策略、持仓、任务、结果摘要 |
| Rust Worker | 轻量任务调度、重试、通知、数据写入 |
| AI Gateway | DeepSeek 调用、校验、限流、审计 |

线上节点不执行全市场回测，不保存完整的 20 年行情明细。

### 2.2 本地节点

| 组件 | 职责 |
|---|---|
| Compute Worker | 注册、心跳、拉取任务、上传结果 |
| Python Quant Engine | 指标、因子、扫描、回测、优化 |
| 本地 PostgreSQL | 全量行情、财务数据、因子、回测明细 |
| 本地文件缓存 | 临时导出、Parquet、日志 |

本地节点可以随时离线；离线时线上 Web 仍可访问已有数据，任务进入等待状态。

---

## 3. 线上/本地数据所有权

> 一张表只能有一个主数据库，禁止双写。

| 数据域 | 主库 | 说明 |
|---|---|---|
| 用户、Session、权限 | 线上 SQLite | 唯一事实来源 |
| 组合、持仓、交易计划 | 线上 SQLite | 唯一事实来源 |
| 策略元数据、版本、参数 | 线上 SQLite | 策略定义 |
| 任务队列和状态 | 线上 SQLite | 控制面 |
| 推荐结果、计划快照 | 线上 SQLite | 展示与审计 |
| 回测摘要、净值曲线 | 线上 SQLite | 摘要数据 |
| AI 会话和消息 | 线上 SQLite | 审计与展示 |
| 全量日线、复权因子 | 本地 PostgreSQL | 分析数据 |
| 财务、ETF 明细 | 本地 PostgreSQL | 分析数据 |
| 指标、因子 | 本地 PostgreSQL | 计算缓存 |
| 完整回测交易明细 | 本地 PostgreSQL | 大数据量明细 |
| 参数优化实验 | 本地 PostgreSQL | 本地分析 |

### 3.1 行情快照同步

本地 → 线上：

- 标的元数据
- 最新交易日行情
- 最近 1～3 年 K 线
- 最新因子快照
- 最新策略结果
- 回测摘要

线上不接收本地完整历史数据库。

### 3.2 用户数据同步

线上 → 本地：

- 仅发送任务所需的用户策略参数
- 必要时发送任务所需的临时持仓数据
- 不发送用户密码、Session、Token 或无关用户信息
- 临时数据设置 TTL，任务完成后清理

---

## 4. 任务生命周期

```mermaid
stateDiagram-v2
    [*] --> pending
    pending --> claimed: Worker 领取
    claimed --> running: 开始执行
    running --> uploading: 结果上传
    uploading --> completed: 上传成功
    pending --> cancelled: 用户取消
    claimed --> pending: 租约超时
    running --> pending: 租约超时或 Worker 失联
    running --> failed: 不可重试错误
    uploading --> failed: 校验失败
    failed --> pending: 人工重试
    completed --> [*]
    cancelled --> [*]
```

### 4.1 任务类型

- `market_sync`：行情同步
- `strategy_scan`：策略扫描
- `backtest`：历史回测
- `optimization`：参数优化
- `portfolio_diagnosis`：持仓诊断
- `ocr_import`：图片识别（V2）

### 4.2 任务字段

- `job_id`
- `job_type`
- `user_id`
- `status`
- `priority`
- `payload_version`
- `payload`（JSON）
- `idempotency_key`
- `attempt_count`
- `max_attempts`
- `lease_until`
- `worker_id`
- `progress`
- `result_ref`
- `error_code`
- `error_message`
- `created_at`
- `started_at`
- `finished_at`

### 4.3 幂等和重试

- 每个任务创建时生成 `idempotency_key`
- Worker 上传结果时携带同一个 key
- 线上对相同 key 的重复上传返回已存在结果
- 可重试错误：网络失败、Worker 重启、临时文件错误
- 不可重试错误：策略 Schema 非法、数据版本不存在、参数越界
- 默认最大重试 3 次，退避时间递增

---

## 5. Worker 通信方式

本地 Worker 只发起出站 HTTPS 请求：

```text
POST /internal/worker/register
POST /internal/worker/heartbeat
POST /internal/worker/jobs/claim
POST /internal/worker/jobs/:id/progress
POST /internal/worker/jobs/:id/result
POST /internal/worker/jobs/:id/fail
GET  /internal/worker/market-snapshot
```

安全要求：

- Worker Token 与用户 Session 完全分离
- Worker 只拥有任务接口权限
- 任务 payload 添加签名或防重放字段
- Worker 不保存用户密码和用户 Session
- 线上不接受 Worker 发起的任意 SQL 或任意命令
- 结果上传前计算 SHA-256 校验和

---

## 6. 故障处理

### 6.1 本地 Worker 离线

- 线上 Web 正常工作
- 任务保持 `pending`
- 页面显示 Worker 最后心跳时间
- 已有推荐和回测结果仍可查看
- 用户可取消等待中的任务

### 6.2 本地 PostgreSQL 故障

- Worker 停止领取新任务
- 正在执行任务标记失败或超时
- 上报明确错误码
- 线上不尝试回退到本地数据库

### 6.3 线上 SQLite 繁忙

- 使用 WAL、busy timeout 和单写者
- 长任务写入分批提交
- 任务结果以摘要为主
- 大明细保存在本地
- 必要时降低 Worker 并发

### 6.4 网络中断

- Worker 重新连接后通过 heartbeat 恢复
- 超时任务重新变为 `pending`
- 结果上传支持重试
- 所有上传接口要求幂等

### 6.5 DeepSeek 不可用

- 选股和回测功能不受影响
- AI 解释任务标记失败并允许重试
- 页面展示降级提示，不阻断核心功能

---

## 7. 技术栈

| 层级 | 技术 | 备注 |
|---|---|---|
| 反向代理 | Caddy | 自动 HTTPS |
| Web 框架 | Laravel for Rust | 固定版本 |
| 前端 | Inertia + React + TypeScript + Tailwind | Web only |
| 线上数据库 | SQLite | WAL 模式 |
| 本地数据库 | PostgreSQL | 量化分析库 |
| 本地计算 | Python + uv | 按需启动 |
| 数据处理 | Polars / pandas / numpy | 分批计算 |
| AI | DeepSeek API | 线上网关调用 |
| 部署 | Docker Compose 或 systemd | 单机优先 |

---

## 8. 资源预算

线上 2C2G 建议上限：

| 组件 | 预算 |
|---|---|
| Rust Web | 100～250 MB |
| Rust Worker | 50～150 MB |
| SQLite cache | 64 MB |
| Caddy | 20～50 MB |
| 系统与文件缓存 | 300～500 MB |
| 余量 | 500 MB+ |

约束：

- 线上不运行 Python 重任务
- 线上不同时执行多个数据库重写事务
- 本地 Python 同时只执行一个重任务
- 回测按时间区间和标的池分批读取
- 不将完整历史交易明细写入线上 SQLite

---

## 9. 日志与可观测性

必须记录：

- 请求 ID、用户 ID、任务 ID
- 任务状态变化
- Worker 心跳、版本和最后领取时间
- 行情同步结果和数据质量
- DeepSeek Token 使用量和耗时
- 慢查询和 SQLite 锁等待
- 备份成功/失败

日志中禁止记录：

- 明文密码
- Session Cookie
- Worker Token
- DeepSeek API Key
- 完整券商账户截图内容
- 未经脱敏的用户持仓明细

---

## 10. 扩展路径

当出现以下情况时再考虑升级：

| 条件 | 升级方向 |
|---|---|
| 线上并发写明显增加 | 线上迁移 PostgreSQL |
| 多 Worker 同时写 | 引入中心数据库和分布式队列 |
| 全量行情超过本地单机能力 | 引入列式存储/对象存储 |
| 多人同时回测 | 本地任务并发或独立计算节点 |
| 需要实时行情 | 引入消息总线或流式数据管线 |

V1 不提前引入 Redis、TimescaleDB、Kafka 或 Kubernetes。
