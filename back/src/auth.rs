// ============================================================================
// 认证与 Token 管理模块
//
// 职责：
//   - 管理「子 Token」的签发、吊销、校验与列表查询（持久化到 tokens.json）
//   - 提供管理员 Token（由环境变量 ADMIN_TOKEN 注入）的访问入口
//   - 实现全局认证中间件 auth_middleware，对所有请求进行鉴权
//
// 权限模型：
//   - 管理员 Token：拥有最高权限（全部权限），可访问所有接口
//   - 子 Token：通过 permissions 字段记录细粒度权限（如 order:create），
//     仅能访问被授予权限的接口
//   - 兼容旧数据：未设置 permissions 字段的旧 Token 视为拥有全部业务权限
//     （订单 / 字典 / 模板，不含 Token 管理）
// ============================================================================

use actix_web::body::{BoxBody, MessageBody};
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::middleware::Next;
use actix_web::{Error, HttpResponse, HttpRequest, Responder, get, post, web};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// 生成 Token 时使用的十六进制字符表
const HEX: &[u8] = b"0123456789abcdef";

// ============================================================================
// 权限定义
//
// 权限标识格式：`模块:操作`，如 order:create 表示「新建订单」。
// ============================================================================

/// 订单：查看列表 / 详情
pub const PERM_ORDER_VIEW: &str = "order:view";
/// 订单：新建 / 获取编号
pub const PERM_ORDER_CREATE: &str = "order:create";
/// 订单：编辑
pub const PERM_ORDER_EDIT: &str = "order:edit";
/// 订单：修改状态
pub const PERM_ORDER_STATUS: &str = "order:status";
/// 订单：删除
pub const PERM_ORDER_DELETE: &str = "order:delete";
/// 品牌字典：查看
pub const PERM_BRAND_VIEW: &str = "brand:view";
/// 品牌字典：新增 / 删除
pub const PERM_BRAND_EDIT: &str = "brand:edit";
/// 商品模板：查看
pub const PERM_TEMPLATE_VIEW: &str = "template:view";
/// 商品模板：保存 / 删除
pub const PERM_TEMPLATE_EDIT: &str = "template:edit";
/// Token 管理：列表
pub const PERM_TOKEN_LIST: &str = "token:list";
/// Token 管理：签发
pub const PERM_TOKEN_ISSUE: &str = "token:issue";
/// Token 管理：吊销
pub const PERM_TOKEN_REVOKE: &str = "token:revoke";

/// 全部权限（管理员 Token 默认拥有）。
pub const ALL_PERMISSIONS: &[&str] = &[
    PERM_ORDER_VIEW,
    PERM_ORDER_CREATE,
    PERM_ORDER_EDIT,
    PERM_ORDER_STATUS,
    PERM_ORDER_DELETE,
    PERM_BRAND_VIEW,
    PERM_BRAND_EDIT,
    PERM_TEMPLATE_VIEW,
    PERM_TEMPLATE_EDIT,
    PERM_TOKEN_LIST,
    PERM_TOKEN_ISSUE,
    PERM_TOKEN_REVOKE,
];

/// 业务权限（旧 Token 的默认权限：全部业务接口，不含 Token 管理）。
pub const BUSINESS_PERMISSIONS: &[&str] = &[
    PERM_ORDER_VIEW,
    PERM_ORDER_CREATE,
    PERM_ORDER_EDIT,
    PERM_ORDER_STATUS,
    PERM_ORDER_DELETE,
    PERM_BRAND_VIEW,
    PERM_BRAND_EDIT,
    PERM_TEMPLATE_VIEW,
    PERM_TEMPLATE_EDIT,
];

/// 特殊权限标记：`/api/token/me` 等「任意有效 Token 均可访问」的接口使用。
const PERM_ANY: &str = "";

/// 全局管理员 Token 的单例存储。
/// 仅在程序启动时通过 `set_admin_token` 初始化一次。
static ADMIN_TOKEN: OnceLock<String> = OnceLock::new();

/// 设置管理员 Token（仅启动时调用一次）。
pub fn set_admin_token(token: String) {
    let _ = ADMIN_TOKEN.set(token);
}

/// 获取管理员 Token 的只读引用。
/// 若尚未初始化，会 panic（确保程序启动时必然先调用 set_admin_token）。
pub fn admin_token() -> &'static str {
    ADMIN_TOKEN
        .get()
        .expect("admin token 未初始化，请先调用 set_admin_token()")
}

/// 获取当前 Unix 时间戳（秒）。
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// 一条子 Token 记录（与 tokens.json 中存储的 JSON 一一对应）。
#[derive(Serialize, Deserialize)]
pub struct TokenRecord {
    /// Token 字符串
    pub token: String,
    /// 签发时间（Unix 秒）
    pub created_at: i64,
    /// 过期时间（Unix 秒）；为 None 表示永不过期
    #[serde(default)]
    pub expires_at: Option<i64>,
    /// 是否已被吊销
    #[serde(default)]
    pub revoked: bool,
    /// 备注说明（如“前台收银”）
    pub remark: String,
    /// 细粒度权限列表；为空时按业务默认权限处理（兼容旧数据）
    #[serde(default)]
    pub permissions: Vec<String>,
}

/// 计算一条 Token 记录的「生效权限」。
///
/// 旧数据（permissions 为空）返回全部业务权限；新数据原样返回。
fn effective_permissions(record: &TokenRecord) -> Vec<String> {
    if record.permissions.is_empty() {
        BUSINESS_PERMISSIONS.iter().map(|s| s.to_string()).collect()
    } else {
        record.permissions.clone()
    }
}

/// 根据请求路径返回所需权限。
///
/// - 返回 `Some(PERM_ANY)`：任意有效 Token 均可访问（如 /api/token/me）
/// - 返回 `Some(具体权限)`：必须拥有该权限才能访问
/// - 返回 `None`：未知路径，一律拒绝
fn required_perm(path: &str) -> Option<&'static str> {
    // 自省接口：任意有效 Token 可查询自身权限
    if path == "/api/token/me" {
        return Some(PERM_ANY);
    }
    // ---- 订单接口 ----
    if path.starts_with("/api/order/") {
        if path.starts_with("/api/order/get/") {
            return Some(PERM_ORDER_VIEW);
        }
        return match path {
            "/api/order/list" => Some(PERM_ORDER_VIEW),
            "/api/order/next_id" | "/api/order/new" => Some(PERM_ORDER_CREATE),
            "/api/order/edit" => Some(PERM_ORDER_EDIT),
            "/api/order/status" => Some(PERM_ORDER_STATUS),
            "/api/order/delete" => Some(PERM_ORDER_DELETE),
            _ => None,
        };
    }
    // ---- 品牌字典接口 ----
    if path.starts_with("/api/brand/") {
        return match path {
            "/api/brand/list" => Some(PERM_BRAND_VIEW),
            "/api/brand/new" | "/api/brand/delete" => Some(PERM_BRAND_EDIT),
            _ => None,
        };
    }
    // ---- 商品模板接口 ----
    if path.starts_with("/api/template/") {
        return match path {
            "/api/template/list" => Some(PERM_TEMPLATE_VIEW),
            "/api/template/save" | "/api/template/delete" => Some(PERM_TEMPLATE_EDIT),
            _ => None,
        };
    }
    // ---- Token 管理接口 ----
    if path.starts_with("/api/token/") {
        return match path {
            "/api/token/list" => Some(PERM_TOKEN_LIST),
            "/api/token/issue" => Some(PERM_TOKEN_ISSUE),
            "/api/token/revoke" => Some(PERM_TOKEN_REVOKE),
            _ => None,
        };
    }
    None
}

/// Token 文件存储：将全部 Token 记录以 JSON 数组形式保存在指定文件中。
pub struct TokenStore {
    /// tokens.json 的文件路径
    path: PathBuf,
}

impl TokenStore {
    /// 创建 Token 存储实例，文件路径为 `base_dir/tokens.json`。
    pub fn new(base_dir: &str) -> Self {
        Self {
            path: PathBuf::from(base_dir).join("tokens.json"),
        }
    }

    /// 从磁盘加载全部 Token 记录。
    /// 文件不存在时视为空列表；解析失败返回 IO 错误。
    fn load(&self) -> io::Result<Vec<TokenRecord>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(&self.path)?;
        serde_json::from_str(&content).map_err(io::Error::other)
    }

    /// 将全部 Token 记录写回磁盘（先确保父目录存在，再以美化 JSON 格式写入）。
    fn save(&self, tokens: &[TokenRecord]) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&self.path, serde_json::to_string_pretty(tokens).map_err(io::Error::other)?)
    }

    /// 签发一个新的子 Token。
    ///
    /// 参数：
    ///   - `expires_in`：有效期秒数；为 None 表示永不过期
    ///   - `remark`：备注说明（可选）
    ///   - `permissions`：细粒度权限列表；空时默认授予全部业务权限
    ///
    /// 返回新生成的 Token 字符串。
    pub fn issue(
        &self,
        expires_in: Option<u64>,
        remark: Option<String>,
        permissions: Vec<String>,
    ) -> io::Result<String> {
        let mut tokens = self.load()?;
        let now = now();
        // 过滤掉未知的权限标识；空则使用业务默认权限
        let permissions: Vec<String> = permissions
            .into_iter()
            .filter(|p| ALL_PERMISSIONS.contains(&p.as_str()))
            .collect();
        let permissions = if permissions.is_empty() {
            BUSINESS_PERMISSIONS.iter().map(|s| s.to_string()).collect()
        } else {
            permissions
        };
        // 生成 32 位十六进制随机串作为 Token
        let token = generate_token();
        tokens.push(TokenRecord {
            token: token.clone(),
            created_at: now,
            // 过期时间为当前时间 + 有效期；使用 saturating_add 防止溢出
            expires_at: expires_in.map(|secs| now.saturating_add(secs as i64)),
            revoked: false,
            remark: remark.unwrap_or_default(),
            permissions,
        });
        self.save(&tokens)?;
        Ok(token)
    }

    /// 吊销一个 Token（将对应记录标记为 revoked = true）。
    ///
    /// 返回是否确实找到了一个未被吊销的 Token 并完成吊销。
    pub fn revoke(&self, token: &str) -> io::Result<bool> {
        let mut tokens = self.load()?;
        let mut found = false;
        for record in &mut tokens {
            if record.token == token && !record.revoked {
                record.revoked = true;
                found = true;
            }
        }
        // 仅在有变化时写回磁盘，避免无谓的 IO
        if found {
            self.save(&tokens)?;
        }
        Ok(found)
    }

    /// 查找一个有效 Token 的记录。
    ///
    /// 有效条件：记录存在、未被吊销、且（若设置了过期时间）未过期。
    pub fn find(&self, token: &str) -> Option<TokenRecord> {
        let now = now();
        self.load().ok().and_then(|tokens| {
            tokens.into_iter().find(|r| {
                r.token == token
                    && !r.revoked
                    && r.expires_at.map(|exp| exp > now).unwrap_or(true)
            })
        })
    }

    /// 列出所有当前有效的 Token 记录（未被吊销且未过期）。
    ///
    /// 返回时每条记录的 permissions 已归一化为「生效权限」（旧数据补全业务默认权限）。
    pub fn list_active(&self) -> io::Result<Vec<TokenRecord>> {
        let now = now();
        Ok(self
            .load()?
            .into_iter()
            .filter(|r| !r.revoked && r.expires_at.map(|e| e > now).unwrap_or(true))
            .map(|mut r| {
                let perms = effective_permissions(&r);
                r.permissions = perms;
                r
            })
            .collect())
    }
}

/// 生成一个 32 位十六进制随机 Token 字符串（等效于 128 位随机性）。
fn generate_token() -> String {
    let mut rng = rand::thread_rng();
    (0..32)
        .map(|_| HEX[rng.gen_range(0..HEX.len())] as char)
        .collect()
}

/// 签发 Token 的请求体：有效期（秒，可选）、备注（可选）与权限列表（可选）。
#[derive(Deserialize)]
pub struct IssueTokenReq {
    pub expires_in: Option<u64>,
    pub remark: Option<String>,
    /// 权限列表；为空时后端默认授予全部业务权限
    #[serde(default)]
    pub permissions: Option<Vec<String>>,
}

/// 吊销 Token 的请求体：需要吊销的 Token 字符串。
#[derive(Deserialize)]
pub struct RevokeTokenReq {
    pub token: String,
}

/// 签发 Token 时的内部错误类型。
enum IssueError {
    /// 越权：请求的权限超出签发者拥有的权限
    Forbidden,
    /// 保存失败
    Save,
}

/// 处理 POST /api/token/issue —— 签发子 Token。
///
/// 说明：
///   - 文件 IO 通过 `web::block` 放到阻塞线程池执行，避免阻塞异步运行时。
///   - 越权校验：子 Token 只能签发自身权限的子集（防止权限批发）；
///     管理员 Token 不受限制。
#[post("/api/token/issue")]
pub async fn issue_token(
    req: HttpRequest,
    store: web::Data<Mutex<TokenStore>>,
    body: web::Json<IssueTokenReq>,
) -> impl Responder {
    let body = body.into_inner();
    // 记录请求参数用于日志输出（body 随后被移入阻塞闭包）
    let log_expires_in = body.expires_in;
    let log_perm_count = body.permissions.as_ref().map(|p| p.len()).unwrap_or(0);
    let log_remark = body.remark.clone();
    let cur_token = req
        .headers()
        .get("X-Api-Token")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let store = store.clone();
    let result = web::block(move || -> Result<String, IssueError> {
        let store = store.lock().map_err(|_| IssueError::Save)?;
        // 归一化请求权限：过滤未知标识，空则使用业务默认权限
        let mut perms: Vec<String> = body
            .permissions
            .unwrap_or_default()
            .into_iter()
            .filter(|p| ALL_PERMISSIONS.contains(&p.as_str()))
            .collect();
        if perms.is_empty() {
            perms = BUSINESS_PERMISSIONS.iter().map(|s| s.to_string()).collect();
        }
        // 越权校验：非管理员只能签发自己权限的子集
        if let Some(t) = cur_token.as_deref() {
            if t != admin_token() {
                let issuer = store.find(t).ok_or(IssueError::Forbidden)?;
                let issuer_perms = effective_permissions(&issuer);
                if perms.iter().any(|p| !issuer_perms.contains(p)) {
                    return Err(IssueError::Forbidden);
                }
            }
        }
        store
            .issue(body.expires_in, body.remark, perms)
            .map_err(|_| IssueError::Save)
    })
    .await;
    match result {
        Ok(Ok(token)) => {
            log::info!(
                "签发子 Token 成功: 有效期 {:?} 秒，权限 {} 项，备注 {:?}",
                log_expires_in,
                log_perm_count,
                log_remark
            );
            HttpResponse::Ok().json(serde_json::json!({"token": token}))
        }
        Ok(Err(IssueError::Forbidden)) => {
            log::warn!("签发子 Token 被拒绝: 请求的权限超出签发者拥有的权限");
            HttpResponse::Forbidden().json(serde_json::json!({"error": "无权限签发包含更高权限的 Token"}))
        }
        _ => {
            log::error!("签发子 Token 失败: 保存出错");
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "签发失败"}))
        }
    }
}

/// 处理 POST /api/token/revoke —— 吊销子 Token。
#[post("/api/token/revoke")]
pub async fn revoke_token(
    store: web::Data<Mutex<TokenStore>>,
    req: web::Json<RevokeTokenReq>,
) -> impl Responder {
    let token = req.token.clone();
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.revoke(&token)
    })
    .await;
    match result {
        // 吊销成功
        Ok(Ok(true)) => {
            log::info!("吊销 Token 成功");
            HttpResponse::Ok().json(serde_json::json!({"ok": true}))
        }
        // Token 不存在或已被吊销
        Ok(Ok(false)) => {
            log::warn!("吊销 Token 失败: Token 不存在或已被吊销");
            HttpResponse::NotFound().json(serde_json::json!({"error": "Token 不存在或已吊销"}))
        }
        _ => {
            log::error!("吊销 Token 失败: 保存出错");
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "吊销失败"}))
        }
    }
}

/// 处理 GET /api/token/list —— 列出所有有效子 Token。
///
/// 需要权限：token:list。
#[get("/api/token/list")]
pub async fn list_tokens(store: web::Data<Mutex<TokenStore>>) -> impl Responder {
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.list_active()
    })
    .await;
    match result {
        Ok(Ok(tokens)) => HttpResponse::Ok().json(tokens),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "读取失败"})),
    }
}

/// 处理 GET /api/token/me —— 查询当前 Token 自身的信息。
///
/// 任意有效 Token（含子 Token）均可访问，用于前端判断当前登录身份与权限：
///   - `is_admin`：是否为管理员 Token
///   - `permissions`：当前 Token 的生效权限列表
#[get("/api/token/me")]
pub async fn token_me(req: HttpRequest, store: web::Data<Mutex<TokenStore>>) -> impl Responder {
    let cur_token = req
        .headers()
        .get("X-Api-Token")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        match cur_token.as_deref() {
            // 管理员 Token：拥有全部权限
            Some(t) if t == admin_token() => Ok(serde_json::json!({
                "is_admin": true,
                "permissions": ALL_PERMISSIONS,
            })),
            // 子 Token：返回生效权限
            Some(t) => match store.find(t) {
                Some(r) => Ok(serde_json::json!({
                    "is_admin": false,
                    "permissions": effective_permissions(&r),
                })),
                None => Err(()),
            },
            None => Err(()),
        }
    })
    .await;
    match result {
        Ok(Ok(body)) => HttpResponse::Ok().json(body),
        _ => HttpResponse::Unauthorized().json(serde_json::json!({"error": "未授权"})),
    }
}

/// 生成 401 未授权响应（Token 缺失 / 无效 / 已过期 / 已吊销）。
fn unauthorized(req: ServiceRequest) -> Result<ServiceResponse<BoxBody>, Error> {
    log::warn!(
        "认证失败: {} {}（Token 缺失、无效、已过期或已吊销）",
        req.method(),
        req.path()
    );
    Ok(req.into_response(
        HttpResponse::Unauthorized().json(serde_json::json!({"error": "未授权"})),
    ))
}

/// 生成 403 无权限响应（Token 有效但缺少所需权限）。
fn forbidden(req: ServiceRequest) -> Result<ServiceResponse<BoxBody>, Error> {
    log::warn!(
        "无权限: {} {}（Token 有效但缺少所需权限）",
        req.method(),
        req.path()
    );
    Ok(req.into_response(
        HttpResponse::Forbidden().json(serde_json::json!({"error": "无权限"})),
    ))
}

/// 全局认证中间件。
///
/// 对所有进入的请求执行以下鉴权流程：
///   1. Token 等于管理员 Token  -> 放行（拥有全部权限）
///   2. 从请求头 `X-Api-Token` 取出 Token，查询对应有效记录
///      - 无 Token / 记录不存在 / 已吊销 / 已过期 -> 401
///   3. 根据请求路径查出所需权限：
///      - Token 拥有该权限（或接口对任意有效 Token 开放）-> 放行
///      - Token 有效但缺少权限 -> 403
///      - 未知路径 -> 403
pub async fn auth_middleware(
    req: ServiceRequest,
    next: Next<impl MessageBody + 'static>,
) -> Result<ServiceResponse<BoxBody>, Error> {
    // 获取 TokenStore；若应用尚未注入（理论不会发生），返回 500
    let Some(store) = req.app_data::<web::Data<Mutex<TokenStore>>>() else {
        return Ok(req.into_response(
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "服务未初始化"})),
        ));
    };
    let path = req.path().to_owned();
    // 从请求头读取 Token
    let token = req
        .headers()
        .get("X-Api-Token")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    // 1. 管理员 Token：直接放行（拥有全部权限）
    if token.as_deref() == Some(admin_token()) {
        return next.call(req).await.map(ServiceResponse::map_into_boxed_body);
    }

    // 2. 查询并校验 Token 记录（在阻塞线程池中做文件 IO）
    let Some(tok) = token else {
        return unauthorized(req);
    };
    let store = store.clone();
    let record = web::block(move || store.lock().map(|g| g.find(&tok)).unwrap_or(None))
        .await
        .unwrap_or(None);
    let Some(record) = record else {
        return unauthorized(req);
    };

    // 3. 权限校验
    match required_perm(&path) {
        Some(perm) => {
            let perms = effective_permissions(&record);
            // perm 为空表示「任意有效 Token 均可访问」
            if perm.is_empty() || perms.iter().any(|p| p == perm) {
                next.call(req).await.map(ServiceResponse::map_into_boxed_body)
            } else {
                forbidden(req)
            }
        }
        // 未知路径：拒绝
        None => forbidden(req),
    }
}
