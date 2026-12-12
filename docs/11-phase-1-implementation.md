# 11 阶段 1 实现记录

## 1. 状态

- 状态：已完成初始实现
- 对应路线图：阶段 0、阶段 1
- 实现范围：线上基础骨架、多用户认证、SQLite、Inertia React 前端、组合基础能力

---

## 2. 已完成内容

### 2.1 项目骨架

- Laravel for Rust `0.3` Web 项目
- Inertia + React + TypeScript + Tailwind CSS 前端
- SQLite 数据库驱动
- `/up` 健康检查
- `/api/version`
- `/api/system/status`

### 2.2 数据库

已创建迁移：

- `users`
- `sessions`
- `cache`
- `jobs`
- `portfolios`

线上开发数据库使用：

```text
storage/app/database.sqlite
```

SQLite 连接配置包含：

- WAL
- synchronous normal
- busy timeout

### 2.3 多用户认证

已实现：

- 注册
- 登录
- 记住我
- 退出
- Session 认证
- 停用账户拦截
- 登录失败验证错误
- Inertia 历史加密
- 退出时清理历史

用户字段包含：

- 名称
- 邮箱
- 密码哈希
- remember token
- 角色
- 状态
- AI 每日额度

### 2.4 用户隔离

已实现组合资源的用户隔离：

- 用户只能查看自己的组合
- 组合名称在同一用户内唯一
- 创建组合时由服务端绑定当前用户 ID
- 测试验证用户 A 看不到用户 B 的组合

### 2.5 页面

已实现：

- 产品首页
- 登录页
- 注册页
- 仪表盘
- 我的组合页
- 错误页
- 响应式后台布局
- 退出登录表单
- 创建组合表单

### 2.6 测试

已有测试：

- 游客访问受保护页面跳转登录
- 用户注册
- 用户登录和退出
- 错误密码拒绝
- 用户组合隔离
- 创建组合
- API 版本
- 系统状态
- 首页渲染

---

## 3. 验证命令

```bash
cargo test
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
npm run build
```

当前验证结果：

- Rust 测试全部通过
- Rust 格式检查通过
- Rust Clippy 通过
- TypeScript 类型检查通过
- 前端格式、Lint 和类型检查通过
- Vite 生产构建通过
- 本地服务器健康检查返回 200

---

## 4. 已知限制

- 当前只有基础认证，没有邮箱验证和密码找回
- 登录限流尚未接入
- 组合详情、编辑和删除尚未实现
- 持仓、交易计划和持仓诊断尚未实现
- 行情数据模型和导入尚未实现
- 策略 DSL、扫描和回测尚未实现
- Worker 任务协议尚未实现
- DeepSeek 和 OCR 尚未实现
- 当前 SQLite 通过 URL 配置 WAL；后续会补充连接初始化和备份命令
- 如果 Shell 中已有 `DATABASE_URL`，需要先 unset 才能使用 `.env` 的 SQLite

---

## 5. 下一阶段

建议按路线图进入阶段 2：

1. 增加股票、ETF、日线行情、复权因子和交易日历表
2. 建立 Python + uv 本地量化项目骨架
3. 实现 AkShare / Baostock 数据源适配层
4. 导入股票和 ETF 日线数据
5. 建立数据质量检查
6. 将最近行情快照同步到线上 SQLite
