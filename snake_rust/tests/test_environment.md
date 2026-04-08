# 测试环境配置指南

## 环境概述

本测试环境用于验证snake_rust项目的用户认证和积分保存功能。环境包括前端、后端和数据库组件。

## 硬件要求

### 最低配置
- CPU: 2核心
- 内存: 4GB RAM
- 存储: 10GB可用空间
- 网络: 本地网络连接

### 推荐配置
- CPU: 4核心
- 内存: 8GB RAM
- 存储: 20GB可用空间
- 网络: 稳定网络连接

## 软件要求

### 操作系统
- Windows 10/11
- macOS 10.15+
- Ubuntu 20.04+ 或其他Linux发行版

### 开发工具
1. **Rust工具链**
   ```bash
   # 安装Rust
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

   # 验证安装
   rustc --version
   cargo --version
   ```

2. **wasm-pack** (用于构建WASM模块)
   ```bash
   # 安装wasm-pack
   curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh

   # 验证安装
   wasm-pack --version
   ```

3. **Node.js** (可选，用于HTTP服务器)
   ```bash
   # 安装Node.js (推荐版本16+)
   # 从 https://nodejs.org/ 下载安装

   # 验证安装
   node --version
   npm --version
   ```

4. **Python 3** (可选，用于HTTP服务器)
   ```bash
   # 验证Python安装
   python3 --version
   ```

5. **数据库** (根据后端选择)
   - SQLite (轻量级，测试推荐)
   - PostgreSQL (生产推荐)
   - MySQL (可选)

### 测试工具
1. **Postman** 或 **curl** - API测试
2. **浏览器开发者工具** - 前端调试
3. **Apache JMeter** 或 **wrk** - 性能测试
4. **DBeaver** 或 **pgAdmin** - 数据库管理

## 环境搭建步骤

### 步骤1: 克隆项目
```bash
# 假设项目已在D:\dev_data\ClaudeCode\snake_rust
cd "D:\dev_data\ClaudeCode\snake_rust"
```

### 步骤2: 构建游戏WASM模块
```bash
# 构建WASM模块
wasm-pack build --target web --release

# 验证构建结果
ls pkg/
# 应包含: snake_game.js, snake_game_bg.wasm 等文件
```

### 步骤3: 启动前端服务器
```bash
# 方法1: 使用Python
python3 -m http.server 8080

# 方法2: 使用Node.js (需要安装http-server)
npm install -g http-server
http-server -p 8080

# 方法3: 使用其他静态服务器
# 访问 http://localhost:8080 验证游戏运行
```

### 步骤4: 设置后端环境 (等待backend-dev完成)
根据backend-dev提供的文档设置后端服务，可能包括:

1. 数据库初始化
2. 后端服务编译和启动
3. 环境变量配置
4. API文档访问

### 步骤5: 配置测试数据
```bash
# 根据backend-dev提供的脚本或文档
# 初始化测试数据库
# 创建测试用户
# 准备测试分数数据
```

## 环境配置检查清单

### 前端环境检查
- [ ] 游戏页面可访问 (http://localhost:8080)
- [ ] WASM模块正确加载
- [ ] 游戏可正常开始和操作
- [ ] 控制台无JavaScript错误

### 后端环境检查 (开发完成后)
- [ ] 后端服务运行正常
- [ ] API文档可访问
- [ ] 数据库连接正常
- [ ] 健康检查接口返回正常

### 网络配置检查
- [ ] 前端可访问后端API (CORS配置)
- [ ] 端口无冲突
- [ ] 防火墙设置允许本地通信

## 测试数据初始化

### 数据库初始化脚本示例
```sql
-- 用户表 (示例结构，实际以backend-dev为准)
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(100) UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 分数表
CREATE TABLE IF NOT EXISTS scores (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    score INTEGER NOT NULL,
    game_data TEXT, -- 可选：存储游戏状态JSON
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id)
);

-- 创建测试用户
INSERT OR IGNORE INTO users (username, email, password_hash) VALUES
('testuser_001', 'testuser_001@example.com', 'hashed_password_1'),
('testuser_002', 'testuser_002@example.com', 'hashed_password_2'),
('testuser_003', 'testuser_003@example.com', 'hashed_password_3');

-- 创建测试分数
INSERT INTO scores (user_id, score) VALUES
(1, 150),
(1, 250),
(2, 100),
(2, 300),
(3, 50),
(3, 200);
```

### 环境变量配置示例
```bash
# 后端环境变量 (.env文件)
DATABASE_URL=sqlite:./snake_game.db
JWT_SECRET=your_super_secret_jwt_key_here
FRONTEND_URL=http://localhost:8080
PORT=3000

# 前端环境变量 (config.js)
const CONFIG = {
    API_BASE_URL: 'http://localhost:3000/api',
    WEBSOCKET_URL: 'ws://localhost:3000/ws',
    ENABLE_DEBUG: true
};
```

## 测试工具配置

### Postman集合配置
1. 创建新的Postman集合 "Snake Game API Tests"
2. 配置环境变量:
   - base_url: http://localhost:3000
   - auth_token: {{从登录响应获取}}
3. 创建测试文件夹:
   - Authentication (认证相关)
   - Scores (分数相关)
   - Game (游戏相关)
   - Performance (性能测试)

### JMeter测试计划配置
1. 创建线程组:
   - 用户登录测试: 10, 50, 100并发用户
   - 分数提交测试: 10, 50, 100并发请求
2. 配置HTTP请求默认值:
   - 服务器名称: localhost
   - 端口: 3000
   - 协议: http
3. 添加监听器:
   - 查看结果树
   - 聚合报告
   - 响应时间图

### 浏览器测试配置
1. Chrome开发者工具预设:
   - 网络节流: Slow 3G / Fast 3G
   - CPU节流: 4x slowdown / 6x slowdown
   - 禁用缓存
2. 测试设备预设:
   - 桌面: 1920x1080
   - 平板: 768x1024
   - 手机: 375x667

## 故障排除

### 常见问题1: WASM模块加载失败
**症状**: 游戏无法启动，控制台显示WASM相关错误
**解决方案**:
1. 检查wasm-pack构建是否成功
2. 检查HTTP服务器是否正确配置MIME类型
3. 检查浏览器控制台错误详情
4. 尝试使用不同的HTTP服务器

### 常见问题2: CORS错误
**症状**: 前端无法访问后端API，控制台显示CORS错误
**解决方案**:
1. 检查后端CORS配置
2. 验证前端请求的Origin头
3. 检查预检请求(OPTIONS)响应
4. 临时禁用CORS进行测试（仅开发环境）

### 常见问题3: 数据库连接失败
**症状**: 后端启动失败，显示数据库连接错误
**解决方案**:
1. 检查数据库URL配置
2. 验证数据库服务是否运行
3. 检查文件权限（SQLite）
4. 检查网络连接（远程数据库）

### 常见问题4: 性能测试工具问题
**症状**: JMeter或wrk无法正常测试
**解决方案**:
1. 检查端口是否被占用
2. 验证测试脚本语法
3. 检查系统资源限制
4. 降低并发数测试

## 环境维护

### 每日检查
1. 验证所有服务运行状态
2. 检查日志文件错误
3. 备份测试数据
4. 清理临时文件

### 数据清理
```bash
# 清理测试数据库（谨慎操作）
# SQLite示例
rm -f snake_game.db

# 重新初始化
sqlite3 snake_game.db < init.sql
```

### 版本控制
1. 记录环境配置变更
2. 备份重要配置文件
3. 文档化特殊设置
4. 创建环境快照（如使用Docker）

## 扩展配置

### Docker环境 (可选)
```dockerfile
# Dockerfile示例
FROM rust:latest as builder
WORKDIR /app
COPY . .
RUN wasm-pack build --target web --release

FROM nginx:alpine
COPY --from=builder /app/pkg /usr/share/nginx/html
COPY nginx.conf /etc/nginx/nginx.conf
EXPOSE 80
```

### CI/CD集成 (可选)
```yaml
# GitHub Actions示例
name: Test Pipeline
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Setup Rust
        uses: actions-rs/toolchain@v1
      - name: Build WASM
        run: wasm-pack build --target web --release
      - name: Run Tests
        run: cargo test
```

---
**环境配置版本**: 1.0
**最后更新**: 2026-03-19
**维护者**: tester