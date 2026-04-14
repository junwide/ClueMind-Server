# ClueMind Server

[English](./README.md)

[ClueMind](https://github.com/junwide/ClueMind) 的轻量级 HTTP API 服务器，为移动端和浏览器插件提供素材捕获（Drop CRUD）能力。

复盘和框架整理在 PC 桌面端完成，服务器仅负责远程素材收集。

## 特性

- 纯 Rust 实现，基于 Axum 0.7
- SQLite 存储，FTS5 全文搜索
- Bearer Token 认证（常量时间比较，防时序攻击）
- 支持 5 种素材类型：文本、URL、图片、文件、语音
- Multipart 文件上传，大小可配
- CORS 可配置，支持多源
- 单二进制部署，无外部依赖

## 快速开始

### 构建

```bash
cargo build --release
```

### 运行

```bash
# 必须设置 Token
CLUEMIND_TOKEN=my-secret-token ./target/release/cluemind-server

# 自定义配置
CLUEMIND_HOST=0.0.0.0 \
CLUEMIND_PORT=3817 \
CLUEMIND_TOKEN=my-secret-token \
CLUEMIND_DATA_DIR=./data \
CLUEMIND_MAX_UPLOAD_SIZE=52428800 \
CLUEMIND_CORS_ORIGINS="https://app.example.com,chrome-extension://abc" \
./target/release/cluemind-server
```

启动后输出：

```
ClueMind Server v0.3.0 listening on 0.0.0.0:3817
Health check: http://0.0.0.0:3817/health
```

## 配置

| 环境变量 | 默认值 | 说明 |
|----------|--------|------|
| `CLUEMIND_HOST` | `0.0.0.0` | 监听地址 |
| `CLUEMIND_PORT` | `3817` | 监听端口 |
| `CLUEMIND_TOKEN` | （必填） | Bearer Token 认证密钥 |
| `CLUEMIND_DATA_DIR` | `./data` | 数据存储目录 |
| `CLUEMIND_MAX_UPLOAD_SIZE` | `52428800` (50MB) | 文件上传大小限制（字节） |
| `CLUEMIND_CORS_ORIGINS` | （空） | 允许的 CORS 源，逗号分隔。留空 = 允许所有（仅开发用） |

## API 接口

所有接口（除 `/health`）需要在请求头中携带 Token：

```
Authorization: Bearer <your-token>
```

### 健康检查

```
GET /health
```

无需认证。返回：

```json
{ "status": "ok", "version": "0.3.0" }
```

### 创建文本素材

```
POST /api/v1/drops/text
Content-Type: application/json

{ "text": "这是一段笔记" }
```

### 创建 URL 素材

```
POST /api/v1/drops/url
Content-Type: application/json

{ "url": "https://example.com", "title": "示例网站" }
```

### 创建图片素材

```
POST /api/v1/drops/image
Content-Type: multipart/form-data

file: <图片文件>
ocr_text: <可选，OCR 识别文本>
```

### 创建文件素材

```
POST /api/v1/drops/file
Content-Type: multipart/form-data

file: <任意文件>
file_type: <可选，MIME 类型>
```

### 创建语音素材

```
POST /api/v1/drops/voice
Content-Type: multipart/form-data

file: <音频文件>
transcription: <可选，语音转写文本>
```

### 获取单个素材

```
GET /api/v1/drops/:id
```

### 素材列表

```
GET /api/v1/drops?status=raw&limit=50&offset=0
```

参数：

| 参数 | 默认值 | 说明 |
|------|--------|------|
| `status` | 全部 | 按状态筛选：`raw` / `processed` / `archived` |
| `limit` | 50 | 每页数量（最大 200） |
| `offset` | 0 | 偏移量 |

返回：

```json
{
  "items": [...],
  "total": 42,
  "limit": 50,
  "offset": 0
}
```

### 搜索素材

```
GET /api/v1/drops/search?q=关键词&limit=50&offset=0
```

基于 FTS5 前缀匹配搜索。

### 更新素材

```
PUT /api/v1/drops/:id
Content-Type: application/json

{
  "content": { ... },
  "metadata": { "tags": ["tag1"] },
  "status": "processed"
}
```

仅允许更新 content、tags、status 三个字段。

### 删除素材

```
DELETE /api/v1/drops/:id
```

返回 `204 No Content`。

## 错误响应

所有错误返回统一格式：

```json
{
  "error": {
    "kind": "validation",
    "message": "具体错误信息"
  }
}
```

| kind | HTTP 状态码 | 说明 |
|------|------------|------|
| `auth` | 401 | 认证失败 |
| `validation` | 422 | 请求参数无效 |
| `not_found` | 404 | 资源不存在 |
| `upload` | 400 | 文件上传错误 |
| `database` / `io` / `serialization` | 500 | 内部错误（具体信息不暴露给客户端） |

## 数据模型

### Drop

```json
{
  "id": "uuid",
  "content": { "type": "text", "text": "..." },
  "metadata": {
    "source": "manual",
    "tags": [],
    "relatedFrameworkIds": []
  },
  "createdAt": "2025-01-01T00:00:00Z",
  "updatedAt": "2025-01-01T00:00:00Z",
  "status": "raw"
}
```

### Content 类型（tagged union）

| type | 字段 |
|------|------|
| `text` | `text` |
| `url` | `url`, `title`（可选） |
| `image` | `path`, `ocrText`（可选） |
| `file` | `path`, `fileType` |
| `voice` | `path`, `transcription`（可选） |

### Status

| 值 | 说明 |
|----|------|
| `raw` | 原始素材，未处理 |
| `processed` | 已处理 |
| `archived` | 已归档 |

## 数据存储

```
data/
├── index.db              # SQLite 数据库（含 FTS 索引）
└── assets/
    ├── images/           # 图片文件
    ├── files/            # 通用文件
    └── voice/            # 语音文件
```

## 测试

```bash
cargo test        # 运行全部测试（单元 + 集成）
cargo clippy      # Lint 检查
```

项目包含 38 个测试，覆盖模型序列化、数据库操作和 API 端点。

## 技术栈

| 组件 | 技术 |
|------|------|
| HTTP 框架 | Axum 0.7 |
| 异步运行时 | Tokio |
| 数据库 | SQLite (rusqlite, bundled) |
| 全文搜索 | FTS5 |
| 序列化 | serde + serde_json |
| 认证 | Bearer Token + subtle (常量时间比较) |
| HTTP 中间件 | tower-http (CORS, tracing) |

## License

Private
