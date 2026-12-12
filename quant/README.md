# Local Quant Engine

本地量化计算服务，负责：

- 开源数据导入
- 技术指标与策略扫描
- Top N 排序
- 交易计划生成
- 日线回测
- 参数候选优化
- 行情快照生成
- 通过 HTTPS 拉取线上任务并上传结果

## 环境

```bash
cd quant
cp .env.example .env
UV_CACHE_DIR="$PWD/../.uv-cache" uv sync --extra dev --extra postgres
```

如果只使用 SQLite，可省略 `--extra postgres`。

需要开源行情数据能力时：

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv sync --extra data --extra dev
```

## 示例数据

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant seed-demo
```

该命令会生成 60 只示例股票和 10 只示例 ETF 的日线数据，仅用于开发验证。

## 策略扫描

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant scan \
  --strategy small-bullish \
  --universe all \
  --top 20
```

内置策略 slug：

- `small-bullish`
- `ascending-channel`
- `trend-pullback`

## 回测

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant backtest \
  --strategy ascending-channel \
  --start 2025-01-01 \
  --end 2026-12-01 \
  --initial-cash 100000000
```

金额使用分。历史回测不代表未来收益。

## 数据质量校验

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant validate
```

检查内容包括：

- 交易日历是否为空
- 非交易日出现行情
- OHLC 价格关系
- 停牌但存在成交量
- 缺失最新行情的标的数量

## 交易日历同步

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant calendar-sync \
  --source akshare \
  --start 2024-01-01 \
  --end 2026-12-31
```

## 参数优化

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant optimize \
  --strategy trend-pullback \
  --start 2025-10-01 \
  --end 2026-12-01 \
  --max-runs 6
```

参数优化只用于生成候选，不能自动发布策略。

## 开源数据导入

安装可选数据依赖后：

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant ingest \
  --source akshare \
  --asset-type stock \
  --start 2024-01-01 \
  --end 2026-12-01 \
  --limit 50
```

显式指定代码：

```bash
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant ingest \
  --source baostock \
  --asset-type stock \
  --codes 600000,000001 \
  --start 2024-01-01 \
  --end 2026-12-01
```

仓库不附带真实行情数据，使用数据源时请遵守其授权和使用条款。

## 启动 Worker

线上设置 `WORKER_API_TOKEN` 后，本地执行：

```bash
cp .env.example .env
# 编辑 ONLINE_API_BASE_URL、WORKER_API_TOKEN 和 QUANT_DATABASE_URL
UV_CACHE_DIR="$PWD/../.uv-cache" uv run python -m quant worker
```

`--once` 适合调试：只领取一个任务后退出。

## 数据库

开发默认使用：

```text
../storage/quant.sqlite3
```

生产建议本地使用 PostgreSQL：

```env
QUANT_DATABASE_URL=postgresql+psycopg://quant:change-me@127.0.0.1:5432/stock_quant
```

线上 SQLite 与本地 PostgreSQL 不互相直连，只通过 Worker API 交换任务和结果。
