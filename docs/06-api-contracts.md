# 06 API 契约

## 1. 通用约定

### 1.1 基础路径

- 公网 API：`/api/v1`
- 内部 Worker API：`/internal/worker/v1`
- 页面请求由 Inertia 处理，不在此文档展开

### 1.2 内容类型

- 请求和响应：`application/json`
- 文件上传：`multipart/form-data`
- 时间：ISO 8601 UTC
- 交易日：`YYYY-MM-DD`
- 金额和价格使用整数最小单位或明确的定点数字符串

### 1.3 认证

公网接口：

- 用户 Session 或 Bearer Token
- 所有用户资源接口校验资源归属

Worker 接口：

- `Worker-Token`
- Token 只能访问 `/internal/worker/v1/*`
- 不允许使用用户 Session 调用 Worker 接口

### 1.4 请求 ID

每个请求可携带：

```text
X-Request-Id: <uuid>
```

响应回传同一个请求 ID，用于日志追踪。

### 1.5 标准错误格式

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "strategy_version_id is invalid",
    "details": {},
    "request_id": "..."
  }
}
```

常用错误码：

- `UNAUTHENTICATED`
- `FORBIDDEN`
- `NOT_FOUND`
- `VALIDATION_ERROR`
- `CONFLICT`
- `RATE_LIMITED`
- `JOB_NOT_READY`
- `WORKER_OFFLINE`
- `DATA_VERSION_MISSING`
- `SCHEMA_INVALID`
- `INTERNAL_ERROR`

### 1.6 分页

```text
?page=1&page_size=20
```

响应：

```json
{
  "data": [],
  "pagination": {
    "page": 1,
    "page_size": 20,
    "total": 100
  }
}
```

---

## 2. 公网 API

### 2.1 认证

#### `POST /api/v1/auth/login`

#### `POST /api/v1/auth/logout`

#### `GET /api/v1/auth/me`

返回当前用户和权限。

### 2.2 标的

#### `GET /api/v1/instruments`

查询股票和 ETF。

参数：

- `q`
- `asset_type=stock|etf|all`
- `exchange`
- `industry`
- `status`
- `page`
- `page_size`

#### `GET /api/v1/instruments/:code`

返回：

- 基础信息
- 最新行情
- 资产类型
- ETF 扩展信息
- 数据更新时间

#### `GET /api/v1/instruments/:code/bars`

参数：

- `start_date`
- `end_date`
- `limit`

返回复权或未复权 K 线，默认返回复权展示数据。

### 2.3 策略

#### `GET /api/v1/strategies`

返回系统策略和用户策略。

#### `POST /api/v1/strategies`

创建策略草稿。

#### `GET /api/v1/strategies/:id`

#### `PATCH /api/v1/strategies/:id`

#### `POST /api/v1/strategies/:id/versions`

创建新版本。

#### `GET /api/v1/strategies/:id/versions`

#### `GET /api/v1/strategy-versions/:id`

#### `POST /api/v1/strategy-versions/:id/validate`

校验 DSL。

#### `POST /api/v1/strategy-versions/:id/publish`

发布版本，要求校验通过且人工确认。

### 2.4 策略扫描

#### `POST /api/v1/strategy-runs`

创建扫描任务。

请求：

```json
{
  "strategy_version_id": 42,
  "asset_scope": "all",
  "top_n": 20,
  "as_of_date": "2026-06-30"
}
```

响应：

```json
{
  "data": {
    "run_id": "uuid",
    "job_id": "uuid",
    "status": "pending"
  }
}
```

#### `GET /api/v1/strategy-runs/:id`

返回运行状态、摘要和进度。

#### `GET /api/v1/strategy-runs/:id/recommendations`

返回 Top N 推荐。

#### `GET /api/v1/recommendations/:id`

返回入选原因、因子分和交易计划。

### 2.5 组合与持仓

#### `GET /api/v1/portfolios`

#### `POST /api/v1/portfolios`

#### `GET /api/v1/portfolios/:id`

#### `PATCH /api/v1/portfolios/:id`

#### `DELETE /api/v1/portfolios/:id`

#### `GET /api/v1/portfolios/:id/holdings`

#### `POST /api/v1/portfolios/:id/holdings`

#### `PATCH /api/v1/portfolios/:id/holdings/:holding_id`

#### `DELETE /api/v1/portfolios/:id/holdings/:holding_id`

#### `GET /api/v1/portfolios/:id/snapshots`

#### `POST /api/v1/portfolios/:id/diagnose`

创建持仓诊断任务。

### 2.6 交易计划

#### `GET /api/v1/trade-plans`

#### `GET /api/v1/trade-plans/:id`

#### `POST /api/v1/trade-plans`

#### `PATCH /api/v1/trade-plans/:id`

#### `POST /api/v1/trade-plans/:id/status`

状态流转必须校验合法状态。

### 2.7 回测

#### `POST /api/v1/backtests`

创建回测任务。

请求：

```json
{
  "strategy_version_id": 42,
  "start_date": "2020-01-01",
  "end_date": "2025-12-31",
  "initial_cash": 100000000,
  "commission_rate": 0.00025,
  "stamp_duty_rate": 0.0005,
  "slippage_bps": 5,
  "benchmark": "000300",
  "max_positions": 20
}
```

响应：

```json
{
  "data": {
    "backtest_id": "uuid",
    "job_id": "uuid",
    "status": "pending"
  }
}
```

#### `GET /api/v1/backtests/:id`

返回摘要、指标、净值曲线和警告。

#### `GET /api/v1/backtests/:id/trades`

返回线上保存的关键交易或导出引用。完整明细通过 `GET /api/v1/backtests/:id/export` 生成异步导出任务。

#### `GET /api/v1/backtests/:id/export`

创建导出任务，由本地 Worker 生成 CSV/Parquet 文件并上传对象存储，返回签名下载地址。

### 2.8 AI

#### `POST /api/v1/ai/conversations`

#### `GET /api/v1/ai/conversations`

#### `GET /api/v1/ai/conversations/:id`

#### `POST /api/v1/ai/conversations/:id/messages`

发送消息。若涉及策略生成，响应中返回：

- 自然语言说明
- 策略 DSL 草稿
- Schema 校验结果
- 待用户确认状态

#### `POST /api/v1/ai/strategy-drafts`

将 AI 生成的 DSL 保存为草稿。

#### `POST /api/v1/ai/strategy-drafts/:id/backtest`

对草案发起回测。

### 2.9 任务

#### `GET /api/v1/jobs/:id`

返回任务状态、进度、错误和结果引用。

#### `POST /api/v1/jobs/:id/cancel`

#### `POST /api/v1/jobs/:id/retry`

仅允许可重试任务。

### 2.10 系统状态

#### `GET /api/v1/system/status`

返回：

- 线上服务状态
- Worker 在线状态
- 最后行情数据版本
- 队列积压数
- DeepSeek 可用性

---

## 3. 内部 Worker API

### 3.1 Worker 注册

#### `POST /internal/worker/v1/register`

请求：

```json
{
  "worker_id": "local-main",
  "name": "Local Quant Worker",
  "version": "1.0.0",
  "capabilities": [
    "market_sync",
    "strategy_scan",
    "backtest",
    "optimization",
    "portfolio_diagnosis"
  ]
}
```

### 3.2 心跳

#### `POST /internal/worker/v1/heartbeat`

请求：

```json
{
  "worker_id": "local-main",
  "status": "online",
  "current_job_id": null,
  "metrics": {
    "cpu_pct": 12.5,
    "memory_mb": 350
  }
}
```

### 3.3 领取任务

#### `POST /internal/worker/v1/jobs/claim`

请求：

```json
{
  "worker_id": "local-main",
  "capabilities": ["backtest", "strategy_scan"],
  "max_jobs": 1
}
```

响应：

```json
{
  "data": {
    "job": {
      "id": "uuid",
      "job_type": "backtest",
      "payload_version": "1.0",
      "payload": {},
      "lease_until": "2026-06-30T12:00:00Z"
    }
  }
}
```

无任务时返回 `data.job = null`。

### 3.4 进度上报

#### `POST /internal/worker/v1/jobs/:id/progress`

请求：

```json
{
  "worker_id": "local-main",
  "progress": 35,
  "message": "processing 2021-03"
}
```

### 3.5 上传结果

#### `POST /internal/worker/v1/jobs/:id/result`

请求：

```json
{
  "worker_id": "local-main",
  "idempotency_key": "job-uuid:result:v1",
  "engine_version": "quant-engine-1.0.0",
  "data_version": "market-v2026-06-30.1",
  "result_schema_version": "1.0",
  "sha256": "hex",
  "result": {}
}
```

要求：

- 重复提交同一 `idempotency_key` 返回相同结果
- 结果必须符合对应任务类型的 Schema
- 线上不执行结果中的任意代码
- 大文件结果上传对象存储，接口只传引用和校验和

### 3.6 任务失败

#### `POST /internal/worker/v1/jobs/:id/fail`

请求：

```json
{
  "worker_id": "local-main",
  "error_code": "DATA_QUALITY_FAILED",
  "message": "missing bars for 2021-03-15",
  "retryable": true
}
```

### 3.7 获取行情快照

#### `GET /internal/worker/v1/market-snapshot`

参数：

- `data_version`
- `asset_type`
- `since`

返回线上当前可用的行情快照版本和下载地址。Worker 也可以自己从开源数据源更新本地 PostgreSQL。

---

## 4. 任务 Payload 版本

每个任务必须带 `payload_version`。

V1：

- `market_sync@1.0`
- `strategy_scan@1.0`
- `backtest@1.0`
- `optimization@1.0`
- `portfolio_diagnosis@1.0`

规则：

- 新增可选字段不提升大版本
- 删除字段或改变语义必须提升大版本
- Worker 遇到不支持版本时返回 `UNSUPPORTED_PAYLOAD_VERSION`
- 线上保留旧版 Worker 一段时间以支持滚动升级

---

## 5. 策略 DSL 校验接口

#### `POST /api/v1/strategy-dsl/validate`

请求：

```json
{
  "schema_version": "1.0",
  "dsl": {}
}
```

响应：

```json
{
  "valid": true,
  "normalized_dsl": {},
  "warnings": [],
  "errors": []
}
```

校验内容：

- JSON Schema
- 指标白名单
- 参数范围和类型
- 逻辑树深度限制
- 不存在的资产字段
- 交易计划完整性
- 不支持的运算符

---

## 6. 限流

建议：

- 登录：按 IP 和用户名限流
- AI：按用户日额度和每分钟调用数限流
- 回测：按用户并发任务数和每日任务数限流
- Worker：按 Worker ID 限流
- 普通 API：按用户和 IP 限流

超限返回 `429 RATE_LIMITED`。
