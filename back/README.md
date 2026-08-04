# 窗帘订单管理系统 (curtain-order-management)

一个基于 Rust + Actix-Web 的窗帘订单管理后端服务，提供订单的增、查、列表与 Token 鉴权管理。

## 技术栈

- **语言/框架**: Rust 2024 edition + actix-web 4
- **存储**: 本地 JSON 文件（无需数据库），订单按日期分目录存放
- **鉴权**: 自定义 Token 体系，请求头 `X-Api-Token`

## 功能

- 订单创建（支持自动编号，如 `T-001`）、按 ID 查询、列表
- 订单号生成（前缀 `T` + 3 位数字，可配置）
- 品牌/型号字典（按商品类型）：客户端提交、查询全部
- 子 Token 签发 / 吊销 / 列表，支持过期时间与备注
- ADMIN_TOKEN 为最高权限，可管理所有 Token

## 快速开始（Docker）

### 方式一：Docker Hub 拉取

```bash
mkdir curtain && cd curtain
# 编写 .env
cat > .env <<'EOF'
ADMIN_TOKEN=请改成你自己的随机字符串
EOF

docker run -d --name curtain \
  --env-file .env \
  -p 21888:21888 \
  -v $(pwd)/data:/data \
  jelsedelvance/curtain-order-management:latest
```

### 方式二：Docker Compose 本地构建

```bash
cp .env.example .env   # 然后编辑 ADMIN_TOKEN
docker compose up -d --build
```

启动后访问 `http://localhost:21888`。

### 常用命令

```bash
docker compose logs -f    # 查看日志（控制台实时输出）
docker compose restart     # 重启
docker compose down        # 停止
```

> 日志同时写入 `<DATA_DIR>/logs/app.log`（容器内为 `/data/logs/app.log`，
> 即宿主机的 `data/logs/app.log`），便于持久化排查。日志级别可通过
> `RUST_LOG` 环境变量调整（默认 `info`）。

## 环境变量

| 变量 | 必填 | 默认值 | 说明 |
|---|---|---|---|
| `ADMIN_TOKEN` | 是 | - | 管理员 Token，未设置则拒绝启动 |
| `BIND_ADDR` | 否 | `0.0.0.0:21888` | 监听地址 |
| `DATA_DIR` | 否 | `data`（镜像内为 `/data`） | 数据目录 |
| `ORDER_PREFIX` | 否 | `T` | 订单号前缀 |
| `ID_DIGITS` | 否 | `3` | 订单号位数 |
| `RUST_LOG` | 否 | `info` | 日志级别 |

## API 文档

### 通用约定

- **Base URL**: `http://localhost:21888`（按部署环境调整）
- **鉴权方式**: 请求头 `X-Api-Token`。Token 分两类：
  - `ADMIN_TOKEN`：管理员 Token，拥有全部权限，可访问所有接口（含 `/api/token/*`）
  - 子 Token：通过 `/api/token/issue` 签发，携带**细粒度权限**（如 `order:create`），
    只能访问被授予权限的接口；旧版（无 `permissions` 字段）子 Token 默认拥有全部业务权限
- **Content-Type**: 所有 `POST` 请求需带 `Content-Type: application/json`
- **响应格式**: JSON
- **公共错误**：
  - `401` 未授权（Token 缺失 / 无效 / 已吊销 / 已过期）
    ```json
    {"error": "未授权"}
    ```
  - `403` 无权限（Token 有效，但不具备该接口所需权限）
    ```json
    {"error": "无权限"}
    ```
  - `500` 服务端错误（读写失败、服务未初始化）
    ```json
    {"error": "读取失败"}
    ```

#### 权限清单

| 权限标识 | 说明 | 对应接口 |
|---|---|---|
| `order:view` | 查看订单 | `GET /api/order/list`、`GET /api/order/get/{id}` |
| `order:create` | 新建订单 | `POST /api/order/new`、`GET /api/order/next_id` |
| `order:edit` | 修改订单 | `POST /api/order/edit` |
| `order:status` | 修改订单状态 | `POST /api/order/status` |
| `order:delete` | 删除订单 | `POST /api/order/delete` |
| `brand:view` | 查看品牌字典 | `GET /api/brand/list` |
| `brand:edit` | 新增/删除品牌型号 | `POST /api/brand/new`、`POST /api/brand/delete` |
| `template:view` | 查看商品模板 | `GET /api/template/list` |
| `template:edit` | 保存/删除商品模板 | `POST /api/template/save`、`POST /api/template/delete` |
| `token:list` | 列出子 Token | `GET /api/token/list` |
| `token:issue` | 签发子 Token | `POST /api/token/issue` |
| `token:revoke` | 吊销子 Token | `POST /api/token/revoke` |

说明：
- 签发时 `permissions` 为空默认授予全部业务权限（订单/字典/模板，不含 `token:*`）。
- 子 Token 只能签发**自身权限的子集**，越权返回 `403`。

### 接口总览

| 方法 | 路径 | 权限 | 说明 |
|---|---|---|---|
| `POST` | `/api/token/issue` | `token:issue` | 签发子 Token |
| `POST` | `/api/token/revoke` | `token:revoke` | 吊销子 Token |
| `GET` | `/api/token/list` | `token:list` | 列出有效子 Token |
| `GET` | `/api/token/me` | 任意有效 Token | 查询当前 Token 自身权限 |
| `GET` | `/api/order/next_id` | `order:create` | 获取下一个订单号 |
| `POST` | `/api/order/new` | `order:create` | 创建订单 |
| `GET` | `/api/order/get/{id}` | `order:view` | 按 ID 查询订单 |
| `GET` | `/api/order/list` | `order:view` | 订单列表 |
| `POST` | `/api/order/edit` | `order:edit` | 修改订单 |
| `POST` | `/api/order/status` | `order:status` | 设置订单状态 |
| `POST` | `/api/order/delete` | `order:delete` | 删除订单 |
| `POST` | `/api/brand/new` | `brand:edit` | 提交品牌/型号（按商品类型） |
| `GET` | `/api/brand/list` | `brand:view` | 返回全部品牌/型号（按类型+品牌分组） |
| `POST` | `/api/brand/delete` | `brand:edit` | 删除品牌/型号（按商品类型） |
| `GET` | `/api/template/list` | `template:view` | 商品类型模板列表 |
| `POST` | `/api/template/save` | `template:edit` | 新增/更新商品类型模板 |
| `POST` | `/api/template/delete` | `template:edit` | 删除商品类型模板 |

---

### 1. 签发子 Token

签发一个带细粒度权限的子 Token。

**请求**

```
POST /api/token/issue
X-Api-Token: <ADMIN_TOKEN>
Content-Type: application/json
```

**请求体**（字段均可省略）：

```json
{
  "expires_in": 3600,
  "remark": "前台收银",
  "permissions": ["order:view", "order:create", "brand:view"]
}
```

| 字段 | 类型 | 必填 | 说明 |
|---|---|---|---|
| `expires_in` | number | 否 | 有效期（秒）。省略则永不过期 |
| `remark` | string | 否 | 备注，便于识别用途 |
| `permissions` | string[] | 否 | 权限标识列表（见权限清单）。空则默认授予全部业务权限 |

**响应 `200`**：

```json
{"token": "7eadc19046bcf01afdd664935f3547e0"}
```

**响应 `403`**（请求的权限超出签发者权限）：

```json
{"error": "无权限签发包含更高权限的 Token"}
```

**示例**：

```bash
curl -X POST http://localhost:21888/api/token/issue \
  -H "X-Api-Token: $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"expires_in": 3600, "remark": "前台收银", "permissions": ["order:view", "order:create"]}'
```

---

### 2. 吊销子 Token

使指定子 Token 立即失效（不可恢复）。

**请求**

```
POST /api/token/revoke
X-Api-Token: <ADMIN_TOKEN>
Content-Type: application/json
```

**请求体**：

```json
{"token": "7eadc19046bcf01afdd664935f3547e0"}
```

| 字段 | 类型 | 必填 | 说明 |
|---|---|---|---|
| `token` | string | 是 | 要吊销的子 Token |

**响应 `200`**：

```json
{"ok": true}
```

**响应 `404`**（Token 不存在或已吊销）：

```json
{"error": "Token 不存在或已吊销"}
```

---

### 3. 列出有效子 Token

返回所有未吊销且未过期的子 Token 列表。

**请求**

```
GET /api/token/list
X-Api-Token: <ADMIN_TOKEN>
```

**响应 `200`**：

```json
[
  {
    "token": "7eadc19046bcf01afdd664935f3547e0",
    "created_at": 1785729700,
    "expires_at": 1785733300,
    "revoked": false,
    "remark": "前台收银",
    "permissions": ["order:view", "order:create"]
  }
]
```

| 字段 | 类型 | 说明 |
|---|---|---|
| `token` | string | Token 值 |
| `created_at` | number | 签发时间（Unix 秒） |
| `expires_at` | number \| null | 过期时间（Unix 秒），`null` 表示永不过期 |
| `revoked` | boolean | 是否已吊销 |
| `remark` | string | 备注 |
| `permissions` | string[] | 生效权限列表（旧数据已补全为业务默认权限） |

---

### 4. 查询当前 Token 权限

返回当前登录 Token 的身份与生效权限，供前端判断登录级别、决定渲染哪些功能入口。

**请求**

```
GET /api/token/me
X-Api-Token: <具备对应权限的 Token>
```

**响应 `200`**（管理员）：

```json
{
  "is_admin": true,
  "permissions": ["order:view", "order:create", "...", "token:list", "token:issue", "token:revoke"]
}
```

**响应 `200`**（子 Token）：

```json
{
  "is_admin": false,
  "permissions": ["order:view", "order:create"]
}
```

| 字段 | 类型 | 说明 |
|---|---|---|
| `is_admin` | boolean | 是否为管理员 Token |
| `permissions` | string[] | 当前 Token 的生效权限列表 |

---

### 5. 获取下一个订单号

返回下一个可用订单号（不占用、不创建订单）。

**请求**

```
GET /api/order/next_id
X-Api-Token: <具备对应权限的 Token>
```

**响应 `200`**：

```json
{"id": "T-001"}
```

订单号格式：`{ORDER_PREFIX}-{序号}`，序号位数由 `ID_DIGITS` 决定，从 1 开始自动递增，取当前最大号 + 1。

---

### 5. 创建订单

创建一条新订单。`id` 为空字符串时自动编号；手动指定 `id` 时若已存在则返回 409。

**请求**

```
POST /api/order/new
X-Api-Token: <具备对应权限的 Token>
Content-Type: application/json
```

**请求体**（见下方「订单 JSON 结构」）：

```json
{
  "id": "",
  "customer": {
    "name": "张三",
    "phone": "13800001111",
    "address": "测试路1号",
    "remark": ""
  },
  "status": "Pending",
  "time": "2026-08-03",
  "price": 1000,
  "cost": 600,
  "profit": 400,
  "remark": "",
  "goods": []
}
```

**响应 `200`**：创建成功，返回完整订单（`id` 为自动生成后的值）：

```json
{"id": "T-001", "customer": {"name": "张三", "phone": "13800001111", "address": "测试路1号", "remark": ""}, "status": "Pending", "time": "2026-08-03", "price": 1000, "cost": 600, "profit": 400, "remark": "", "goods": []}
```

**响应 `409`**：订单已存在（ID 冲突）：

```json
{"error": "订单已存在"}
```

**响应 `400`**：请求体非法（JSON 格式错误、字段缺失或类型不符）。

---

### 6. 查询订单

按订单 ID 查询单条订单。

**请求**

```
GET /api/order/get/{id}
X-Api-Token: <具备对应权限的 Token>
```

路径参数 `id`：订单号，如 `T-001`。

**响应 `200`**：返回完整订单。

**响应 `404`**：订单不存在：

```json
{"error": "订单不存在"}
```

**示例**：

```bash
curl http://localhost:21888/api/order/get/T-001 -H "X-Api-Token: $ADMIN_TOKEN"
```

---

### 7. 订单列表

返回全部订单（跨所有日期文件合并，无分页）。

**请求**

```
GET /api/order/list
X-Api-Token: <具备对应权限的 Token>
```

**响应 `200`**：订单数组，按存储顺序排列：

```json
[
  {
    "id": "T-001",
    "customer": {"name": "张三", "phone": "13800001111", "address": "测试路1号", "remark": ""},
    "status": "Pending",
    "time": "2026-08-03",
    "price": 1000,
    "cost": 600,
    "profit": 400,
    "remark": "",
    "goods": []
  }
]
```

---

### 8. 修改订单

按 `id` 覆盖更新一条已存在的订单（其他字段整体替换）。若修改后 `time` 仍属于同一天，则原地更新；若跨天则自动迁移到新的日期文件。

**请求**

```
POST /api/order/edit
X-Api-Token: <具备对应权限的 Token>
Content-Type: application/json
```

**请求体**：完整订单 JSON（结构同创建订单），`id` 必填且必须已存在。

**响应 `200`**：返回更新后的完整订单。

**响应 `400`**：`id` 为空：

```json
{"error": "订单号不能为空"}
```

**响应 `404`**：订单不存在：

```json
{"error": "订单不存在"}
```

---

### 9. 设置订单状态

仅更新订单状态，不触碰其他字段。

**请求**

```
POST /api/order/status
X-Api-Token: <具备对应权限的 Token>
Content-Type: application/json
```

**请求体**：

```json
{"id": "T-001", "status": "Completed"}
```

| 字段 | 类型 | 必填 | 说明 |
|---|---|---|---|
| `id` | string | 是 | 订单号 |
| `status` | string | 是 | 目标状态，见「枚举取值」 |

**响应 `200`**：

```json
{"ok": true}
```

**响应 `400`**：`id` 为空或 `status` 非法（JSON 解析失败）。

**响应 `404`**：订单不存在。

---

### 10. 删除订单

**请求**

```
POST /api/order/delete
X-Api-Token: <具备对应权限的 Token>
Content-Type: application/json
```

**请求体**：

```json
{"id": "T-001"}
```

**响应 `200`**：

```json
{"ok": true}
```

**响应 `400`**：`id` 为空。

**响应 `404`**：订单不存在：

```json
{"error": "订单不存在"}
```

---

### 11. 提交品牌/型号

向字典新增一条（商品类型 + 品牌 + 型号）组合。`type` 省略或为空时按 `curtain` 处理。已存在的组合返回 409。

**请求**

```
POST /api/brand/new
X-Api-Token: <具备对应权限的 Token>
Content-Type: application/json
```

**请求体**：

```json
{"type": "curtain", "brand": "好帘", "model": "A1"}
```

| 字段 | 类型 | 必填 | 说明 |
|---|---|---|---|
| `type` | string | 否 | 商品类型标识，对应商品模板，缺省 `curtain` |
| `brand` | string | 是 | 品牌 |
| `model` | string | 是 | 型号 |

**响应 `200`**：

```json
{"ok": true}
```

**响应 `400`**（品牌或型号为空）：

```json
{"error": "品牌和型号不能为空"}
```

**响应 `409`**（组合已存在）：

```json
{"error": "品牌型号已存在"}
```

**示例**：

```bash
curl -X POST http://localhost:21888/api/brand/new \
  -H "X-Api-Token: $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"brand": "好帘", "model": "A1"}'
```

---

### 12. 查询全部品牌/型号

返回字典中全部品牌/型号，按（类型 + 品牌）分组，保持首次提交顺序。`type` 指示该品牌所属的商品类型。

**请求**

```
GET /api/brand/list
X-Api-Token: <具备对应权限的 Token>
```

**响应 `200`**：

```json
[
  {"type": "curtain", "brand": "好帘", "models": ["A1", "A2"]},
  {"type": "curtain", "brand": "罗曼", "models": ["B1"]},
  {"type": "roman", "brand": "晨光", "models": ["C1"]}
]
```

---

### 13. 删除品牌/型号

从字典中删除一条（类型 + 品牌 + 型号）组合。`type` 省略或为空时按 `curtain` 处理。

**请求**

```
POST /api/brand/delete
X-Api-Token: <具备对应权限的 Token>
Content-Type: application/json
```

**请求体**：

```json
{"type": "curtain", "brand": "好帘", "model": "A1"}
```

**响应 `200`**：

```json
{"ok": true}
```

**响应 `400`**（品牌或型号为空）：

```json
{"error": "品牌和型号不能为空"}
```

**响应 `404`**（组合不存在）：

```json
{"error": "品牌型号不存在"}
```

---

### 14. 商品类型模板列表

返回全部商品类型模板。模板用于定义商品的类型标识、展示名称、是否使用品牌/型号字典，以及自定义字段。

**请求**

```
GET /api/template/list
X-Api-Token: <具备对应权限的 Token>
```

**响应 `200`**：

```json
[
  {
    "type": "curtain",
    "label": "窗帘",
    "use_brand_model": true,
    "fields": []
  }
]
```

---

### 15. 商品类型模板保存

新增或更新一条商品类型模板（按 `type` 覆盖，`type` 相同时整体替换）。

**请求**

```
POST /api/template/save
X-Api-Token: <具备对应权限的 Token>
Content-Type: application/json
```

**请求体**：

```json
{
  "type": "curtain",
  "label": "窗帘",
  "use_brand_model": true,
  "fields": [
    {"key": "process", "label": "加工方式", "field_type": "select", "options": ["KoreanPleat", "Grommet"]}
  ]
}
```

| 字段 | 类型 | 必填 | 说明 |
|---|---|---|---|
| `type` | string | 是 | 类型标识，模板主键 |
| `label` | string | 是 | 显示名称 |
| `use_brand_model` | boolean | 否 | 是否启用品牌/型号字典 |
| `fields` | array | 否 | 自定义字段定义 |

**响应 `200`**：

```json
{"ok": true}
```

**响应 `400`**（类型标识或名称为空）：

```json
{"error": "类型标识和名称不能为空"}
```

---

### 16. 商品类型模板删除

**请求**

```
POST /api/template/delete
X-Api-Token: <具备对应权限的 Token>
Content-Type: application/json
```

**请求体**：

```json
{"type": "curtain"}
```

**响应 `200`**：

```json
{"ok": true}
```

**响应 `404`**（类型不存在）：

```json
{"error": "类型不存在"}
```

---

### 订单 JSON 结构

```json
{
  "id": "T-001",
  "customer": {
    "name": "张三",
    "phone": "13800001111",
    "address": "测试路1号",
    "remark": ""
  },
  "status": "Pending",
  "time": "2026-08-03",
  "price": 1000,
  "cost": 600,
  "profit": 400,
  "remark": "",
  "goods": [
    {
      "type_name": "curtain",
      "label": "窗帘",
      "brand": "好帘",
      "model": "A1",
      "quantity": 2.0,
      "unit_price": 100.0,
      "remark": "",
      "fields": {
        "process": "KoreanPleat",
        "height": 2.5,
        "width": 3.0,
        "fabric": "FixedHeight"
      }
    }
  ]
}
```

**顶层字段说明**：

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | string | 订单号。创建时为空则自动生成 |
| `customer` | object | 客户信息（见下） |
| `status` | string | 订单状态（见枚举） |
| `time` | string | 下单日期，格式 `YYYY-MM-DD`，同时决定存储日期目录（兼容旧的 `YYYY-MM-DD HH:mm:ss`，保存时自动截取为日期） |
| `price` | number | 售价 |
| `cost` | number | 成本 |
| `profit` | number | 利润（可为负） |
| `remark` | string | 订单备注 |
| `goods` | array | 商品列表，为通用自由格式，不限定商品类型 |

**customer 字段**：

| 字段 | 类型 | 说明 |
|---|---|---|
| `name` | string | 客户姓名 |
| `phone` | string | 联系电话 |
| `address` | string | 地址 |
| `remark` | string | 客户备注 |

**goods 元素字段**：

| 字段 | 类型 | 说明 |
|---|---|---|
| `type_name` | string | 商品类型标识，对应 `/api/template/*` 中的模板 |
| `label` | string | 商品类型显示名称 |
| `brand` | string | 品牌（来自该类型的品牌/型号字典） |
| `model` | string | 型号 |
| `quantity` | number | 数量 |
| `unit_price` | number | 单价 |
| `remark` | string | 备注 |
| `fields` | object | 自定义字段，键值对由商品类型模板（`/api/template/*`）定义，如窗帘的 `process`/`height`/`width`/`fabric` |

> 商品类型由前端通过 `/api/template/save` 提交并存储于后端；每个类型的品牌/型号子字典通过 `/api/brand/*` 管理（请求需携带 `type`）。
>
> 兼容性：旧的标记式结构 `{"Curtain": {"brand": ..., "process": ..., "height": ..., "width": ..., "fabric": ..., "unit_price": ..., "remark": ...}}` 仍可正常加载，会转换为 `type_name`/`label` 均为 `Curtain` 的 goods 元素，`process`/`height`/`width`/`fabric` 归入 `fields`，`quantity` 记为 `1.0`。

**枚举取值**：

- `status`: `Pending`（待处理）/ `Producing`（制作中）/ `Shipped`（已发货）/ `Completed`（已完成）

## 数据存储

数据保存在 `DATA_DIR` 下：

```
data/
├── orders/                 # 订单，按 年/月/日 分目录
│   └── 2026/08/2026-08-03.json
├── catalog/
│   ├── brands.json         # 品牌/型号字典（按商品类型）
│   └── templates.json      # 商品类型模板
├── auth/
│   └── tokens.json         # Token 记录
└── logs/
    └── app.log             # 运行日志（追加写入）
```

## 本地开发

```bash
cargo run
```

测试（需服务运行在 21888 端口）：

```bash
curl -H "X-Api-Token: $ADMIN_TOKEN" http://localhost:21888/api/order/list
```

## 构建说明

Dockerfile 采用两阶段构建：

1. **builder**: 预编译依赖层缓存，再编译源码，输出 release 二进制
2. **runtime**: `debian:bookworm-slim`，仅包含 `ca-certificates` 与二进制，镜像精简

## 许可证

（待补充）
