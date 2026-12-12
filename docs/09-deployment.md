# 09 部署方案

## 1. 部署目标

- 线上服务器：2 vCPU / 2 GB RAM，提供公网 Web 服务
- 本地机器：资源较富余，运行 PostgreSQL 和 Python 计算任务
- 线上不运行重型回测
- 本地不向公网开放数据库端口
- 所有计算任务通过 HTTPS 任务协议传输

---

## 2. 环境划分

| 环境 | 用途 | 数据库 | 计算 |
|---|---|---|---|
| 本地开发 | 开发调试 | SQLite 或本地 PostgreSQL | 本机 |
| 线上生产 | 公网服务 | SQLite | 仅轻量任务调度 |
| 本地生产 Worker | 行情与回测 | PostgreSQL | Python + uv |

开发和线上可以使用同一套 Rust/React 代码，但数据库迁移应分别管理。

---

## 3. 线上生产拓扑

```text
internet
   │
   ▼
Caddy :443
   │
   ▼
Rust Web :8080（仅内网）
   │
   ├── SQLite 文件
   ├── 静态资源
   ├── 任务队列
   └── Worker API
```

同时运行一个轻量 Rust Worker，用于：

- 创建队列任务
- 超时回收
- Worker 心跳监控
- 发送通知
- 清理临时数据

线上不运行 Python 计算进程。

### 3.1 线上目录建议

```text
/opt/stock-trading/
  app/
    binary
    public/
  storage/
    sqlite/
      app.sqlite
    backups/
    logs/
  config/
    app.env
```

SQLite 文件目录必须位于持久化磁盘，不能放在临时容器层。

### 3.2 Caddy 配置原则

- 自动申请和续期 TLS 证书
- 只暴露 80/443
- 反向代理到 Rust Web
- 限制请求体大小
- 添加安全响应头
- 日志脱敏
- 限制管理接口来源或增加额外认证

---

## 4. 本地 Worker 拓扑

```text
本地机器
  ├── Python + uv
  ├── Compute Worker
  ├── PostgreSQL
  └── 本地文件缓存
```

建议：

- PostgreSQL 仅监听 localhost
- Worker 作为 systemd 服务或手动启动
- Python 由 `uv run` 启动固定版本环境
- 任务并发为 1
- 本地不开放 80/443 入站
- 出站只允许访问线上 API 和开源数据源

### 4.1 uv 管理

Python 项目必须包含：

- `pyproject.toml`
- `uv.lock`
- Python 版本声明
- 固定依赖组

常用命令约定：

```bash
uv sync --frozen
uv run python -m quant healthcheck
uv run python -m quant worker
uv run python -m quant backtest --config /tmp/job.json
```

生产任务不使用未锁定的全局 Python 环境。

### 4.2 本地任务目录

```text
~/.local/share/stock-trading/
  cache/
  tmp/
  exports/
  logs/
```

任务完成后清理临时文件；完整回测明细保存在 PostgreSQL。

---

## 5. 环境变量

### 5.1 线上

| 变量 | 说明 |
|---|---|
| `APP_ENV` | `production` |
| `APP_URL` | 公网 HTTPS 地址 |
| `APP_KEY` | 应用加密密钥 |
| `DATABASE_URL` | SQLite 路径 |
| `SESSION_DRIVER` | 数据库或安全 Cookie |
| `CACHE_STORE` | 数据库 |
| `QUEUE_CONNECTION` | 数据库队列 |
| `DEEPSEEK_API_KEY` | 仅线上保存 |
| `DEEPSEEK_BASE_URL` | DeepSeek API 地址 |
| `WORKER_TOKEN_TTL` | Worker Token 有效期 |
| `BACKUP_PATH` | 备份目录 |
| `LOG_LEVEL` | 日志级别 |

### 5.2 本地

| 变量 | 说明 |
|---|---|
| `ONLINE_API_BASE_URL` | 线上 API 地址 |
| `WORKER_ID` | Worker 唯一 ID |
| `WORKER_TOKEN` | Worker 凭证 |
| `LOCAL_DATABASE_URL` | 本地 PostgreSQL 连接串 |
| `UV_PROJECT_ENVIRONMENT` | uv 环境目录 |
| `TASK_TMP_DIR` | 任务临时目录 |
| `PYTHONUNBUFFERED` | 建议为 1 |

所有密钥通过环境变量或 Secret 管理器注入，不提交仓库。

---

## 6. 任务调度

### 6.1 线上定时任务

- 检查 Worker 心跳
- 回收超时任务
- 清理过期会话
- 清理过期 AI 会话
- 触发每日行情同步任务
- 触发每日策略扫描任务（如果用户启用）

### 6.2 本地定时任务

- 收盘后抓取行情
- 数据质量检查
- 更新因子
- 上传行情快照
- 执行队列中的扫描/回测任务
- 上传结果

### 6.2 调度器

线上需要运行 Laravel 调度器，用于回收过期任务租约：

```cron
* * * * * cd /opt/stock-trading && ./target/release/a-share-strategy-lab schedule:run >> storage/logs/schedule.log 2>&1
```

Worker 任务失败后会按 30 秒、60 秒、120 秒等指数退避重试，最长间隔 30 分钟，达到最大次数后标记失败。

### 6.3 时间安排建议

```text
15:30  本地同步日线行情
16:00  数据质量检查
16:10  更新因子
16:30  执行每日策略扫描
17:00  上传结果和行情快照
夜间   执行回测和参数优化任务
```

具体时间需根据数据源可用时间调整。

---

## 7. 发布流程

### 7.1 线上发布

1. 备份 SQLite
2. 拉取新版本二进制和前端资源
3. 运行数据库迁移
4. 启动新版本
5. 健康检查
6. 保留旧版本用于快速回滚
7. 观察 5xx、锁等待和内存

### 7.2 本地发布

1. 更新代码
2. 执行 `uv sync --frozen`
3. 运行本地数据库迁移
4. 启动 Worker 健康检查
5. 领取一个测试任务
6. 确认结果上传成功

### 7.3 协议兼容

- 线上任务 Payload 带版本
- Worker 必须声明支持的版本
- 线上保留旧版任务协议一段时间
- 升级顺序：先升级 Worker，再升级线上；或保持双向兼容
- 未知任务版本拒绝领取并上报

---

## 8. 备份和恢复

### 线上 SQLite

- 每日自动备份
- 备份文件加密
- 保留 7～30 天
- 每周做一次恢复演练
- 备份内容包括用户、组合、策略、任务和结果摘要

### 本地 PostgreSQL

- 每日备份行情和因子
- 定期备份回测明细
- 行情可通过数据源重新抓取，但因子版本和回测明细需保留

### 恢复优先级

1. 用户和组合数据
2. 策略和版本
3. 任务和推荐结果
4. 回测摘要
5. 行情快照
6. AI 会话

---

## 9. 升级与扩展路径

### 9.1 线上迁移 PostgreSQL

触发条件：

- 并发写增加
- 多 Worker 需要同时写
- SQLite 锁等待持续出现
- 数据量明显增长

迁移原则：

- 保持 API 不变
- 先在本地验证迁移
- 数据库迁移脚本分阶段执行
- 保留回滚窗口

### 9.2 增加计算节点

当本地单机不够时：

- Worker 通过同一任务 API 注册
- 每个 Worker 使用独立 Worker ID
- 任务按能力路由
- 同一任务只能被一个 Worker 领取
- 大结果仍通过对象存储或本地导出

### 9.3 增加 Redis / 消息队列

当任务量明显增加时，可引入 Redis 或专业消息队列。V1 不引入。

---

## 10. 运行检查清单

### 线上

- HTTPS 正常
- 登录和权限正常
- SQLite WAL 正常
- 任务队列有 Worker 心跳
- 备份任务成功
- 磁盘空间充足
- DeepSeek 配额正常

### 本地

- PostgreSQL 可连接
- 行情数据版本最新
- Worker 心跳正常
- uv 环境锁定
- 磁盘空间充足
- 任务处理时间和内存在可控范围
