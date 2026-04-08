# Snake Game API 接口规范

基于前端代码分析得出的API接口规范，供测试和开发参考。

## 基础信息

- **基础URL**: `http://localhost:3000/api`
- **认证方式**: Bearer Token (JWT)
- **数据格式**: JSON
- **字符编码**: UTF-8

## 响应格式

### 成功响应
```json
{
  "success": true,
  "data": { /* 响应数据 */ },
  "message": "操作成功"
}
```

### 错误响应
```json
{
  "success": false,
  "error": {
    "code": "ERROR_CODE",
    "message": "错误描述"
  }
}
```

## 认证接口

### 1. 用户注册
**端点**: `POST /api/register`

**请求头**:
```
Content-Type: application/json
```

**请求体**:
```json
{
  "username": "string (3-50字符)",
  "email": "string (有效邮箱格式)",
  "password": "string (最小6字符)"
}
```

**成功响应** (HTTP 201):
```json
{
  "success": true,
  "data": {
    "user": {
      "id": "number",
      "username": "string",
      "email": "string",
      "created_at": "timestamp"
    },
    "token": "jwt_token_string"
  },
  "message": "注册成功"
}
```

**错误响应**:
- HTTP 400: 输入验证失败
- HTTP 409: 用户名或邮箱已存在
- HTTP 500: 服务器内部错误

### 2. 用户登录
**端点**: `POST /api/login`

**请求头**:
```
Content-Type: application/json
```

**请求体**:
```json
{
  "username": "string",
  "password": "string"
}
```

**成功响应** (HTTP 200):
```json
{
  "success": true,
  "data": {
    "user": {
      "id": "number",
      "username": "string",
      "email": "string",
      "highest_score": "number (可选)",
      "created_at": "timestamp"
    },
    "token": "jwt_token_string"
  },
  "message": "登录成功"
}
```

**错误响应**:
- HTTP 400: 输入验证失败
- HTTP 401: 用户名或密码错误
- HTTP 500: 服务器内部错误

### 3. 用户登出
**端点**: `POST /api/logout` (可选，前端可能本地清除token)

**请求头**:
```
Authorization: Bearer <token>
```

**成功响应** (HTTP 200):
```json
{
  "success": true,
  "message": "登出成功"
}
```

## 分数管理接口

### 4. 提交游戏分数
**端点**: `POST /api/scores`

**请求头**:
```
Content-Type: application/json
Authorization: Bearer <token>
```

**请求体**:
```json
{
  "score": "number (非负整数)"
}
```

**成功响应** (HTTP 201):
```json
{
  "success": true,
  "data": {
    "score": {
      "id": "number",
      "user_id": "number",
      "score": "number",
      "rank": "number (全局排名)",
      "created_at": "timestamp"
    },
    "is_new_high_score": "boolean",
    "previous_high_score": "number (可选)"
  },
  "message": "分数提交成功"
}
```

**错误响应**:
- HTTP 400: 分数无效（负数、非数字等）
- HTTP 401: 未认证
- HTTP 500: 服务器内部错误

### 5. 获取全局排行榜
**端点**: `GET /api/leaderboard`

**查询参数**:
- `limit`: number (可选，默认20，最大100)
- `offset`: number (可选，默认0，用于分页)

**请求头**:
```
Accept: application/json
```

**成功响应** (HTTP 200):
```json
{
  "success": true,
  "data": {
    "leaderboard": [
      {
        "rank": 1,
        "user_id": "number",
        "username": "string",
        "score": "number",
        "submitted_at": "timestamp"
      },
      // ... 更多记录
    ],
    "pagination": {
      "total": "number",
      "limit": "number",
      "offset": "number",
      "has_more": "boolean"
    }
  }
}
```

### 6. 获取个人排行榜/历史记录
**端点**: `GET /api/scores/user/{user_id}` 或 `GET /api/scores/me`

**请求头**:
```
Authorization: Bearer <token> (对于/me端点)
Accept: application/json
```

**查询参数**:
- `limit`: number (可选，默认10)
- `offset`: number (可选，默认0)

**成功响应** (HTTP 200):
```json
{
  "success": true,
  "data": {
    "scores": [
      {
        "id": "number",
        "score": "number",
        "rank_at_time": "number (提交时的排名)",
        "created_at": "timestamp"
      }
    ],
    "user_info": {
      "id": "number",
      "username": "string",
      "highest_score": "number",
      "global_rank": "number (当前排名)"
    },
    "pagination": {
      "total": "number",
      "limit": "number",
      "offset": "number"
    }
  }
}
```

## 用户信息接口

### 7. 获取当前用户信息
**端点**: `GET /api/user/me`

**请求头**:
```
Authorization: Bearer <token>
Accept: application/json
```

**成功响应** (HTTP 200):
```json
{
  "success": true,
  "data": {
    "user": {
      "id": "number",
      "username": "string",
      "email": "string",
      "highest_score": "number",
      "global_rank": "number",
      "total_games": "number",
      "created_at": "timestamp"
    }
  }
}
```

## 错误码定义

### 认证相关错误
- `AUTH_INVALID_CREDENTIALS`: 无效的用户名或密码
- `AUTH_TOKEN_EXPIRED`: Token已过期
- `AUTH_TOKEN_INVALID`: Token无效
- `AUTH_USER_NOT_FOUND`: 用户不存在
- `AUTH_INSUFFICIENT_PERMISSIONS`: 权限不足

### 用户相关错误
- `USER_ALREADY_EXISTS`: 用户已存在
- `USER_VALIDATION_FAILED`: 用户数据验证失败
- `USER_NOT_FOUND`: 用户不存在

### 分数相关错误
- `SCORE_INVALID`: 无效的分数
- `SCORE_SUBMISSION_FAILED`: 分数提交失败
- `SCORE_NOT_FOUND`: 分数记录不存在

### 系统错误
- `INTERNAL_SERVER_ERROR`: 服务器内部错误
- `DATABASE_ERROR`: 数据库错误
- `VALIDATION_ERROR`: 输入验证错误

## 安全要求

### 1. 密码安全
- 密码必须加密存储（推荐使用bcrypt或Argon2）
- 密码最小长度6字符
- 建议包含大小写字母、数字和特殊字符

### 2. Token安全
- JWT Token过期时间建议24小时
- Token必须通过HTTPS传输
- 实现Token刷新机制（可选）

### 3. 输入验证
- 所有输入必须验证
- 防止SQL注入
- 防止XSS攻击
- 限制请求频率

### 4. CORS配置
```javascript
// 后端CORS配置示例
Access-Control-Allow-Origin: http://localhost:8080
Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS
Access-Control-Allow-Headers: Content-Type, Authorization
Access-Control-Allow-Credentials: true
```

## 数据库设计参考

### 用户表 (users)
```sql
CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(100) UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    highest_score INTEGER DEFAULT 0,
    total_games INTEGER DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### 分数表 (scores)
```sql
CREATE TABLE scores (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    score INTEGER NOT NULL,
    game_data TEXT, -- 可选：存储游戏状态JSON
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- 索引优化
CREATE INDEX idx_scores_user_id ON scores(user_id);
CREATE INDEX idx_scores_score ON scores(score DESC);
CREATE INDEX idx_scores_created_at ON scores(created_at DESC);
```

## 测试数据示例

### 注册请求
```bash
curl -X POST http://localhost:3000/api/register \
  -H "Content-Type: application/json" \
  -d '{
    "username": "testplayer",
    "email": "test@example.com",
    "password": "Test123!"
  }'
```

### 登录请求
```bash
curl -X POST http://localhost:3000/api/login \
  -H "Content-Type: application/json" \
  -d '{
    "username": "testplayer",
    "password": "Test123!"
  }'
```

### 提交分数请求
```bash
curl -X POST http://localhost:3000/api/scores \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..." \
  -d '{
    "score": 250
  }'
```

### 查询排行榜
```bash
curl -X GET "http://localhost:3000/api/leaderboard?limit=10"
```

## 性能要求

### 响应时间目标
- 认证接口: < 500ms
- 分数提交: < 300ms
- 排行榜查询: < 200ms
- 用户信息查询: < 100ms

### 并发能力目标
- 支持100并发用户登录
- 支持50并发分数提交
- 支持1000+用户排行榜查询

## 监控指标

### 关键指标
1. API响应时间（P50, P95, P99）
2. 错误率（< 1%）
3. 并发用户数
4. 数据库查询性能
5. 内存使用情况

### 日志记录
- 所有API请求和响应
- 认证成功/失败事件
- 分数提交事件
- 错误和异常

---
**文档版本**: 1.0
**创建日期**: 2026-03-19
**基于分析**: 前端代码中的ApiService类
**待确认**: 需要backend-dev确认接口细节