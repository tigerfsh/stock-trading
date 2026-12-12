# 12 阶段 2-7 实现记录

## 1. 状态

已完成 V1 核心闭环的初始实现：

```text
开源/示例行情
  -> 本地 Python 量化引擎
  -> 策略扫描和 Top N
  -> 交易计划
  -> 线上结果展示
  -> 持仓诊断
  -> 日线回测
  -> DeepSeek 辅助和策略草稿
```

截图识别按路线图保留在 V2。

---

## 2. 行情数据底座

### 已实现

- 股票、ETF 和日线行情数据模型
- 本地 Python 数据表
- 线上行情快照表
- 复权因子字段
- 停牌字段
- 行情快照 Worker 任务
- `market_sync` 结果处理和批量入库
- AkShare 适配器
- Baostock 适配器
- 确定性示例数据：60 只股票 + 10 只 ETF

### 开源数据命令

```bash
cd quant
uv sync --extra data --extra dev
uv run python -m quant ingest --source akshare --asset-type stock --limit 50
```

仓库不提交真实行情数据。

---

## 3. 策略引擎

### 已实现策略

- 碎步小阳 `small_bullish`
- 上升通道 `ascending_channel`
- 趋势回踩 `trend_pullback`

### 已实现能力

- 技术指标计算
- 线性回归趋势通道
- 均线、ATR、波动率、量比、成交额
- 股票/ETF 分池评分
- 综合分和分因子得分
- 入选原因
- 风险提示
- Top N 排序
- 行情版本和引擎版本记录

### 评分

股票：

```text
技术 40%
成长/质量 20%
流动性 15%
动量 15%
风险 10%
```

ETF：

```text
技术 45%
流动性 30%
动量 15%
风险 10%
```

---

## 4. 交易计划

每个推荐生成：

- 买入观察区间
- 首仓建议
- 止损价
- 两个加仓价位
- 两个减仓/止盈目标
- 风险收益比
- 计划说明
- 结构化 levels 列表

交易计划写入线上 SQLite 的 `trade_plans` 和 `trade_plan_levels`。

---

## 5. Worker 任务系统

### 已实现

- 线上 `analysis_jobs`
- Worker 心跳
- Worker 注册/更新
- 任务领取
- 进度上报
- 结果上传
- 失败上报
- 任务幂等状态
- 本地 Python Worker 主动轮询
- Bearer Token 鉴权
- `market_sync`
- `strategy_scan`
- `backtest`

### 可靠性增强

- 任务领取前自动回收过期租约
- 每分钟调度 `recover_expired_scheduled`
- 失败任务指数退避：30 秒、60 秒、120 秒，最长 30 分钟
- 超过最大尝试次数后标记失败
- Worker API 集成测试覆盖心跳、领取、进度、结果、失败、重试和租约回收

---

## 6. Web 页面

已实现：

- 仪表盘
- 策略选股页
- 扫描结果页
- 个股/ETF 详情和价格曲线
- 回测中心
- 回测详情和净值曲线
- 组合列表
- 组合详情
- 持仓录入
- 持仓诊断
- AI 助手
- 系统状态 API

---

## 7. 持仓诊断

当前使用规则进行基础诊断：

- 已跌破交易计划止损
- 浮盈达到止盈观察阈值
- 浮亏超过风险阈值
- 价格回到计划买入区间
- 没有交易计划时提示补充策略跟踪

输出包括：

- 继续持有观察
- 可观察加仓
- 考虑分批止盈
- 建议减仓观察
- 建议止损/清仓

后续可接入 Python Worker 做更完整的组合风险计算。

---

## 8. 回测

已实现：

- 日线事件驱动回测
- T+1 买入后次日才允许卖出
- 止损
- 目标止盈
- 时间退出
- 手续费
- 股票卖出印花税
- 滑点
- 最大持仓数
- 净值曲线
- 最大回撤
- 年化收益
- 夏普
- 胜率
- 盈亏比
- 交易次数

当前回测基于示例数据和规则策略，仍需接入真实历史行情做长期验证。

---

## 9. 参数优化

Python CLI 提供参数网格候选：

```bash
uv run python -m quant optimize \
  --strategy trend-pullback \
  --start 2025-10-01 \
  --end 2026-12-01 \
  --max-runs 6
```

结果只用于候选筛选，不能自动发布。

---

## 10. DeepSeek

已实现：

- 线上 DeepSeek 网关
- 用户会话和历史消息
- 选股/策略解释
- 策略 DSL 草稿生成
- JSON 提取和策略类型白名单校验
- AI 草稿写入私有策略
- 人工确认发布
- 未配置 Key 时降级提示

安全边界：

- Key 只在线上服务端
- AI 不能执行 SQL/Python
- AI 不能直接发布策略
- AI 输出经过类型白名单和 Schema 版本校验

---

## 11. 部署辅助

已增加：

- `deploy/Caddyfile`
- `deploy/systemd/stock-trading.service`
- `deploy/systemd/quant-worker.service`
- `scripts/backup-sqlite.sh`
- `quant/.env.example`
- `quant/README.md`

---

## 12. 验证结果

当前自动化验证：

- Rust：17 个集成测试通过
- Rust：格式化通过
- Rust：Clippy `-D warnings` 通过
- TypeScript：类型检查通过
- 前端：格式和 lint 通过
- 前端：生产构建通过
- Python：5 个 pytest 测试通过
- 登录失败限流测试通过
- 交易日历与停牌过滤测试通过
- 手动端到端验证：
  - 行情快照同步
  - 策略扫描任务
  - 回测任务
  - 推荐和交易计划入库
  - Web 页面渲染

---

## 13. 已知限制

- 示例数据不是投资依据
- 真实开源数据源长期稳定性尚未验证
- 策略参数优化尚未接入 Web UI
- 完整交易明细尚未实现按需导出
- 持仓诊断仍是规则版
- Worker 自动租约回收和任务调度界面尚未完成
- 图片识别持仓属于 V2
- DeepSeek 策略优化尚未自动执行 Walk-forward
