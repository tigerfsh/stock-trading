# 03 数据模型

## 1. 设计原则

- 线上 SQLite 与本地 PostgreSQL 职责分离
- 一张表只能有一个主库
- 所有业务数据带创建/更新时间和必要的用户归属
- 策略、回测、任务、推荐均保留版本引用
- 所有金额和价格使用定点数或整数最小单位，不用浮点数存储
- 时间字段统一为 UTC 或明确的交易日
- 行情表使用自然键或联合唯一索引，避免重复数据
- 不保存明文密码、Token、API Key

### 1.1 标识规范

- 业务主键使用整数自增 ID
- 对外暴露资源使用 UUID 或公开 ID
- 用户数据表包含 `user_id`
- 系统策略 `owner_user_id` 可为空
- 所有策略运行、回测、推荐必须引用 `strategy_version_id`
- 数据版本使用 `data_version`

---

## 2. 线上 SQLite 数据模型

线上 SQLite 是以下数据的主库：

- 用户、认证、Session
- 组合、持仓、持仓快照
- 策略及策略版本
- 任务队列
- 推荐和交易计划
- 回测摘要
- AI 会话
- 行情快照
- 审计日志

### 2.1 用户与认证

#### `users`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 用户 ID |
| `uuid` | TEXT UNIQUE | 对外标识 |
| `username` | TEXT UNIQUE | 用户名 |
| `email` | TEXT UNIQUE | 邮箱 |
| `password_hash` | TEXT | 密码哈希 |
| `role` | TEXT | `user` / `admin` |
| `status` | TEXT | `active` / `disabled` |
| `ai_daily_quota` | INTEGER | 每日 AI 调用额度 |
| `created_at` | TEXT | 创建时间 |
| `updated_at` | TEXT | 更新时间 |

#### `sessions`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | TEXT PK | Session ID |
| `user_id` | INTEGER | 关联用户 |
| `payload` | TEXT | Session 内容 |
| `last_activity` | INTEGER | 最后活跃时间 |
| `expires_at` | TEXT | 过期时间 |

#### `audit_logs`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 日志 ID |
| `user_id` | INTEGER | 操作用户，系统任务可空 |
| `action` | TEXT | 操作类型 |
| `resource_type` | TEXT | 资源类型 |
| `resource_id` | TEXT | 资源 ID |
| `metadata` | TEXT JSON | 脱敏后的附加信息 |
| `ip_hash` | TEXT | IP 哈希 |
| `created_at` | TEXT | 创建时间 |

### 2.2 组合与持仓

#### `portfolios`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 组合 ID |
| `uuid` | TEXT UNIQUE | 对外标识 |
| `user_id` | INTEGER | 所属用户 |
| `name` | TEXT | 组合名称 |
| `description` | TEXT | 描述 |
| `base_currency` | TEXT | 默认 CNY |
| `created_at` | TEXT | 创建时间 |
| `updated_at` | TEXT | 更新时间 |

#### `holdings`

当前持仓的聚合视图。

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 持仓 ID |
| `portfolio_id` | INTEGER | 组合 |
| `instrument_id` | INTEGER | 标的 |
| `quantity` | INTEGER | 持有数量 |
| `available_quantity` | INTEGER | 可用数量 |
| `average_cost` | INTEGER | 平均成本，最小价格单位 |
| `opened_at` | TEXT | 首次买入日期 |
| `source` | TEXT | `manual` / `ocr` / `import` |
| `updated_at` | TEXT | 更新时间 |

唯一索引：`(portfolio_id, instrument_id)`。

#### `holding_snapshots`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 快照 ID |
| `portfolio_id` | INTEGER | 组合 |
| `snapshot_date` | TEXT | 快照日期 |
| `total_market_value` | INTEGER | 总市值 |
| `total_cost` | INTEGER | 总成本 |
| `cash` | INTEGER | 现金 |
| `payload` | TEXT JSON | 持仓明细快照 |
| `source_job_id` | INTEGER | 生成任务 |
| `created_at` | TEXT | 创建时间 |

#### `holding_transactions`

手动记录或导入的买卖流水，用于历史复盘。

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 流水 ID |
| `portfolio_id` | INTEGER | 组合 |
| `instrument_id` | INTEGER | 标的 |
| `side` | TEXT | `buy` / `sell` / `adjust` |
| `quantity` | INTEGER | 数量 |
| `price` | INTEGER | 成交价 |
| `fee` | INTEGER | 费用 |
| `traded_at` | TEXT | 交易日期 |
| `note` | TEXT | 备注 |
| `source` | TEXT | 来源 |
| `created_at` | TEXT | 创建时间 |

#### `ocr_imports`（V2）

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 识别记录 |
| `user_id` | INTEGER | 用户 |
| `attachment_id` | INTEGER | 原始图片 |
| `status` | TEXT | `pending` / `parsed` / `confirmed` / `failed` |
| `raw_result` | TEXT JSON | OCR 原始输出 |
| `parsed_result` | TEXT JSON | 结构化结果 |
| `confidence` | REAL | 综合置信度 |
| `confirmed_at` | TEXT | 用户确认时间 |
| `created_at` | TEXT | 创建时间 |

### 2.3 策略与版本

#### `strategies`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 策略 ID |
| `uuid` | TEXT UNIQUE | 对外标识 |
| `owner_user_id` | INTEGER NULL | 空表示系统策略 |
| `name` | TEXT | 策略名称 |
| `description` | TEXT | 描述 |
| `asset_scope` | TEXT | `stock` / `etf` / `all` |
| `visibility` | TEXT | `public` / `private` |
| `created_at` | TEXT | 创建时间 |
| `updated_at` | TEXT | 更新时间 |

#### `strategy_versions`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 版本 ID |
| `strategy_id` | INTEGER | 策略 |
| `version` | INTEGER | 版本号 |
| `status` | TEXT | `draft` / `validated` / `published` / `archived` |
| `dsl_json` | TEXT JSON | 策略 DSL |
| `dsl_schema_version` | TEXT | DSL Schema 版本 |
| `created_by` | INTEGER | 创建者 |
| `validated_at` | TEXT | 校验时间 |
| `created_at` | TEXT | 创建时间 |

唯一索引：`(strategy_id, version)`。

#### `strategy_runs`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 扫描运行 ID |
| `uuid` | TEXT UNIQUE | 对外标识 |
| `user_id` | INTEGER | 触发用户 |
| `strategy_version_id` | INTEGER | 策略版本 |
| `job_id` | INTEGER | 对应任务 |
| `data_version` | TEXT | 行情数据版本 |
| `engine_version` | TEXT | 计算引擎版本 |
| `universe` | TEXT | `stock` / `etf` / `all` |
| `status` | TEXT | 状态 |
| `summary_json` | TEXT JSON | 扫描摘要 |
| `created_at` | TEXT | 创建时间 |
| `finished_at` | TEXT | 完成时间 |

#### `recommendations`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 推荐 ID |
| `strategy_run_id` | INTEGER | 扫描运行 |
| `instrument_id` | INTEGER | 标的 |
| `rank` | INTEGER | 排名 |
| `total_score` | REAL | 综合分 |
| `factor_scores` | TEXT JSON | 各因子分 |
| `reason_json` | TEXT JSON | 入选理由 |
| `risk_json` | TEXT JSON | 风险提示 |
| `created_at` | TEXT | 创建时间 |

唯一索引：`(strategy_run_id, instrument_id)`。

### 2.4 交易计划

#### `trade_plans`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 计划 ID |
| `uuid` | TEXT UNIQUE | 对外标识 |
| `user_id` | INTEGER | 用户 |
| `portfolio_id` | INTEGER NULL | 关联组合 |
| `recommendation_id` | INTEGER NULL | 来源推荐 |
| `instrument_id` | INTEGER | 标的 |
| `strategy_version_id` | INTEGER | 策略版本 |
| `status` | TEXT | `active` / `triggered` / `expired` / `closed` |
| `entry_low` | INTEGER NULL | 买入区间下沿 |
| `entry_high` | INTEGER NULL | 买入区间上沿 |
| `stop_loss` | INTEGER NULL | 止损价 |
| `take_profit_json` | TEXT JSON | 止盈规则 |
| `position_plan_json` | TEXT JSON | 仓位计划 |
| `valid_until` | TEXT | 计划有效期 |
| `created_at` | TEXT | 创建时间 |
| `updated_at` | TEXT | 更新时间 |

#### `trade_plan_levels`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 价位 ID |
| `trade_plan_id` | INTEGER | 计划 |
| `level_type` | TEXT | `buy` / `add` / `reduce` / `stop` / `target` |
| `sequence` | INTEGER | 顺序 |
| `price` | INTEGER | 触发价格 |
| `condition_json` | TEXT JSON | 触发条件 |
| `position_pct` | REAL | 建议仓位比例 |
| `status` | TEXT | `pending` / `triggered` / `cancelled` |
| `created_at` | TEXT | 创建时间 |

### 2.5 任务系统

#### `jobs`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 任务 ID |
| `uuid` | TEXT UNIQUE | 对外标识 |
| `user_id` | INTEGER NULL | 用户任务，系统任务可空 |
| `job_type` | TEXT | 任务类型 |
| `status` | TEXT | 任务状态 |
| `priority` | INTEGER | 优先级 |
| `payload_version` | TEXT | Payload Schema 版本 |
| `payload_json` | TEXT JSON | 任务参数 |
| `idempotency_key` | TEXT UNIQUE | 幂等键 |
| `attempt_count` | INTEGER | 已尝试次数 |
| `max_attempts` | INTEGER | 最大尝试次数 |
| `lease_until` | TEXT | 租约到期 |
| `worker_id` | TEXT NULL | 执行 Worker |
| `progress` | INTEGER | 0～100 |
| `result_ref` | TEXT NULL | 结果引用 |
| `error_code` | TEXT NULL | 错误码 |
| `error_message` | TEXT NULL | 错误信息 |
| `created_at` | TEXT | 创建时间 |
| `started_at` | TEXT NULL | 开始时间 |
| `finished_at` | TEXT NULL | 完成时间 |

#### `workers`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | TEXT PK | Worker ID |
| `name` | TEXT | 显示名称 |
| `version` | TEXT | Worker 版本 |
| `status` | TEXT | `online` / `offline` / `disabled` |
| `capabilities` | TEXT JSON | 支持的任务类型 |
| `last_heartbeat_at` | TEXT | 最后心跳 |
| `created_at` | TEXT | 创建时间 |

### 2.6 回测摘要

#### `backtest_runs`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 回测 ID |
| `uuid` | TEXT UNIQUE | 对外标识 |
| `user_id` | INTEGER | 用户 |
| `strategy_version_id` | INTEGER | 策略版本 |
| `job_id` | INTEGER | 任务 |
| `data_version` | TEXT | 数据版本 |
| `engine_version` | TEXT | 引擎版本 |
| `start_date` | TEXT | 回测开始 |
| `end_date` | TEXT | 回测结束 |
| `initial_cash` | INTEGER | 初始资金 |
| `status` | TEXT | 状态 |
| `metrics_json` | TEXT JSON | 核心指标 |
| `equity_curve_json` | TEXT JSON | 净值曲线摘要 |
| `created_at` | TEXT | 创建时间 |
| `finished_at` | TEXT | 完成时间 |

完整交易明细不写入线上 SQLite，保存在本地 PostgreSQL；线上仅保存摘要和导出引用。

### 2.7 AI 会话

#### `ai_conversations`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 会话 ID |
| `uuid` | TEXT UNIQUE | 对外标识 |
| `user_id` | INTEGER | 用户 |
| `conversation_type` | TEXT | `explain` / `strategy_generate` / `portfolio_review` |
| `title` | TEXT | 标题 |
| `status` | TEXT | `active` / `archived` |
| `created_at` | TEXT | 创建时间 |
| `updated_at` | TEXT | 更新时间 |

#### `ai_messages`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 消息 ID |
| `conversation_id` | INTEGER | 会话 |
| `role` | TEXT | `user` / `assistant` / `system` |
| `content` | TEXT | 内容 |
| `structured_json` | TEXT JSON | 结构化结果 |
| `model` | TEXT | DeepSeek 模型 |
| `token_input` | INTEGER | 输入 Token |
| `token_output` | INTEGER | 输出 Token |
| `cost_estimate` | REAL | 估算费用 |
| `schema_valid` | INTEGER | 是否通过 Schema 校验 |
| `created_at` | TEXT | 创建时间 |

### 2.8 行情快照

#### `instruments`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 标的 ID |
| `code` | TEXT | 证券代码 |
| `exchange` | TEXT | 交易所 |
| `asset_type` | TEXT | `stock` / `etf` / `index` |
| `name` | TEXT | 名称 |
| `industry` | TEXT NULL | 行业 |
| `listed_at` | TEXT NULL | 上市日期 |
| `delisted_at` | TEXT NULL | 退市日期 |
| `status` | TEXT | 交易状态 |
| `updated_at` | TEXT | 更新时间 |

唯一索引：`(code, exchange)`。

#### `instrument_daily_bars`

| 字段 | 类型 | 说明 |
|---|---|---|
| `instrument_id` | INTEGER | 标的 |
| `trade_date` | TEXT | 交易日 |
| `open` | INTEGER | 开盘价 |
| `high` | INTEGER | 最高价 |
| `low` | INTEGER | 最低价 |
| `close` | INTEGER | 收盘价 |
| `volume` | INTEGER | 成交量 |
| `amount` | INTEGER | 成交额 |
| `turnover_rate` | REAL | 换手率 |
| `adj_factor` | REAL | 复权因子 |
| `is_suspended` | INTEGER | 是否停牌 |

主键或唯一索引：`(instrument_id, trade_date)`。

#### `instrument_factor_snapshots`

| 字段 | 类型 | 说明 |
|---|---|---|
| `instrument_id` | INTEGER | 标的 |
| `trade_date` | TEXT | 交易日 |
| `factor_json` | TEXT JSON | 因子值 |
| `score_json` | TEXT JSON | 分项得分 |
| `data_version` | TEXT | 数据版本 |

### 2.9 附件（V2）

#### `attachments`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | INTEGER PK | 附件 ID |
| `user_id` | INTEGER | 用户 |
| `kind` | TEXT | `holding_screenshot` / `report` |
| `storage_key` | TEXT | 对象存储键 |
| `mime_type` | TEXT | 文件类型 |
| `size_bytes` | INTEGER | 大小 |
| `sha256` | TEXT | 校验和 |
| `expires_at` | TEXT | 过期时间 |
| `created_at` | TEXT | 创建时间 |

---

## 3. 本地 PostgreSQL 数据模型

本地 PostgreSQL 使用 schema 隔离：

- `market`：行情和基础数据
- `quant`：因子、扫描、回测
- `ops`：同步日志和数据质量

### 3.1 `market` schema

#### `market.instruments`

与线上 `instruments` 字段一致，但本地保留更完整的历史状态和扩展字段。

#### `market.daily_bars`

| 字段 | 类型 | 说明 |
|---|---|---|
| `instrument_id` | BIGINT | 标的 |
| `trade_date` | DATE | 交易日 |
| `open` | BIGINT | 未复权开盘价 |
| `high` | BIGINT | 未复权最高价 |
| `low` | BIGINT | 未复权最低价 |
| `close` | BIGINT | 未复权收盘价 |
| `volume` | BIGINT | 成交量 |
| `amount` | BIGINT | 成交额 |
| `turnover_rate` | DOUBLE PRECISION | 换手率 |
| `is_suspended` | BOOLEAN | 是否停牌 |
| `limit_up` | BIGINT NULL | 涨停价 |
| `limit_down` | BIGINT NULL | 跌停价 |
| `data_source` | TEXT | 数据源 |
| `ingested_at` | TIMESTAMPTZ | 入库时间 |

主键：`(instrument_id, trade_date)`。

建议索引：

- `(trade_date, instrument_id)`
- `(instrument_id, trade_date)`

#### `market.adjustment_factors`

| 字段 | 类型 | 说明 |
|---|---|---|
| `instrument_id` | BIGINT | 标的 |
| `trade_date` | DATE | 交易日 |
| `factor` | NUMERIC | 复权因子 |
| `source` | TEXT | 数据源 |

#### `market.financials`

保存财务指标及其公告日期，禁止用未来公告前数据。

| 字段 | 类型 | 说明 |
|---|---|---|
| `instrument_id` | BIGINT | 标的 |
| `report_period` | DATE | 报告期 |
| `announced_at` | DATE | 公告日期 |
| `revenue` | NUMERIC | 营收 |
| `revenue_yoy` | NUMERIC | 营收同比 |
| `net_profit` | NUMERIC | 净利润 |
| `net_profit_yoy` | NUMERIC | 净利润同比 |
| `roe` | NUMERIC | ROE |
| `gross_margin` | NUMERIC | 毛利率 |
| `debt_ratio` | NUMERIC | 负债率 |
| `operating_cashflow` | NUMERIC | 经营现金流 |
| `pe` | NUMERIC | 市盈率 |
| `pb` | NUMERIC | 市净率 |
| `market_cap` | NUMERIC | 总市值 |
| `float_market_cap` | NUMERIC | 流通市值 |

#### `market.etf_profiles`

| 字段 | 类型 | 说明 |
|---|---|---|
| `instrument_id` | BIGINT | ETF 标的 |
| `tracking_index` | TEXT | 跟踪指数 |
| `fund_size` | NUMERIC | 规模 |
| `management_fee` | NUMERIC | 管理费 |
| `custody_fee` | NUMERIC | 托管费 |
| `premium_discount` | NUMERIC | 折溢价 |
| `tracking_error` | NUMERIC | 跟踪误差 |
| `updated_at` | TIMESTAMPTZ | 更新时间 |

#### `market.trading_calendar`

| 字段 | 类型 | 说明 |
|---|---|---|
| `trade_date` | DATE PK | 交易日 |
| `is_open` | BOOLEAN | 是否开市 |
| `exchange` | TEXT | 交易所 |

### 3.2 `quant` schema

#### `quant.factors`

| 字段 | 类型 | 说明 |
|---|---|---|
| `instrument_id` | BIGINT | 标的 |
| `trade_date` | DATE | 交易日 |
| `factor_name` | TEXT | 因子名 |
| `factor_value` | NUMERIC | 因子值 |
| `version` | TEXT | 因子版本 |

建议按时间分区或按年份分表。

#### `quant.strategy_signals`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | BIGSERIAL PK | 信号 ID |
| `run_id` | UUID | 扫描运行 |
| `instrument_id` | BIGINT | 标的 |
| `signal_date` | DATE | 信号日 |
| `strategy_version` | TEXT | 策略版本 |
| `matched` | BOOLEAN | 是否命中 |
| `score` | NUMERIC | 得分 |
| `reason_json` | JSONB | 命中原因 |
| `data_version` | TEXT | 数据版本 |

#### `quant.backtest_trades`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | BIGSERIAL PK | 交易 ID |
| `backtest_id` | UUID | 回测 |
| `instrument_id` | BIGINT | 标的 |
| `side` | TEXT | 买/卖 |
| `trade_date` | DATE | 交易日 |
| `price` | NUMERIC | 成交价 |
| `quantity` | BIGINT | 数量 |
| `fee` | NUMERIC | 费用 |
| `reason` | TEXT | 交易原因 |

#### `quant.backtest_equity`

| 字段 | 类型 | 说明 |
|---|---|---|
| `backtest_id` | UUID | 回测 |
| `trade_date` | DATE | 日期 |
| `cash` | NUMERIC | 现金 |
| `market_value` | NUMERIC | 市值 |
| `equity` | NUMERIC | 总权益 |
| `drawdown` | NUMERIC | 回撤 |

### 3.3 `ops` schema

- `ops.data_sync_runs`：数据同步记录
- `ops.data_quality_checks`：数据质量检查
- `ops.worker_events`：Worker 心跳和执行日志
- `ops.engine_versions`：计算引擎版本记录

---

## 4. 数据版本和可复现性

推荐数据版本格式：

```text
market-v2026-06-30.1
factors-v1.3.0
strategy-{strategy_id}-v{version}
engine-v5.2.0
```

任何推荐和回测结果必须记录：

- 策略版本
- 行情数据版本
- 因子版本
- 引擎版本
- 运行时间
- 输入标的池

---

## 5. 索引和性能

### 线上 SQLite

- `jobs(status, priority, created_at)`
- `recommendations(strategy_run_id, rank)`
- `trade_plans(user_id, status)`
- `holdings(portfolio_id)`
- `instrument_daily_bars(instrument_id, trade_date)`
- `audit_logs(user_id, created_at)`

### 本地 PostgreSQL

- 日线按 `(instrument_id, trade_date)` 主键
- 回测按 `(backtest_id, trade_date)`
- 因子按 `(trade_date, factor_name)` 和 `(instrument_id, trade_date)`
- 财务按 `(instrument_id, announced_at)`

---

## 6. 保留策略

| 数据 | 线上 | 本地 |
|---|---|---|
| 用户和业务数据 | 永久，除非用户删除 | 不保存 |
| 行情近期快照 | 保留 1～3 年 | 全历史 |
| 推荐结果 | 建议保留 2 年 | 原始信号可保留 |
| 回测摘要 | 长期 | 长期 |
| 回测交易明细 | 仅摘要 | 长期 |
| AI 会话 | 用户可删除，默认 1 年 | 不保存 |
| 上传截图（V2） | 默认 30 天，可配置 | 不保存 |
| 审计日志 | 1～2 年 | 可选 |
