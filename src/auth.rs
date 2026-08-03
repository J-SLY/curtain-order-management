use actix_web::body::{BoxBody, MessageBody};
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::middleware::Next;
use actix_web::{Error, HttpResponse, Responder, get, post, web};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const HEX: &[u8] = b"0123456789abcdef";

static ADMIN_TOKEN: OnceLock<String> = OnceLock::new();

pub fn set_admin_token(token: String) {
    let _ = ADMIN_TOKEN.set(token);
}

pub fn admin_token() -> &'static str {
    ADMIN_TOKEN
        .get()
        .expect("admin token 未初始化，请先调用 set_admin_token()")
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Serialize, Deserialize)]
pub struct TokenRecord {
    pub token: String,
    pub created_at: i64,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub revoked: bool,
    pub remark: String,
}

pub struct TokenStore {
    path: PathBuf,
}

impl TokenStore {
    pub fn new(base_dir: &str) -> Self {
        Self {
            path: PathBuf::from(base_dir).join("tokens.json"),
        }
    }

    fn load(&self) -> io::Result<Vec<TokenRecord>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(&self.path)?;
        serde_json::from_str(&content).map_err(io::Error::other)
    }

    fn save(&self, tokens: &[TokenRecord]) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&self.path, serde_json::to_string_pretty(tokens).map_err(io::Error::other)?)
    }

    pub fn issue(
        &self,
        expires_in: Option<u64>,
        remark: Option<String>,
    ) -> io::Result<String> {
        let mut tokens = self.load()?;
        let now = now();
        let token = generate_token();
        tokens.push(TokenRecord {
            token: token.clone(),
            created_at: now,
            expires_at: expires_in.map(|secs| now.saturating_add(secs as i64)),
            revoked: false,
            remark: remark.unwrap_or_default(),
        });
        self.save(&tokens)?;
        Ok(token)
    }

    pub fn revoke(&self, token: &str) -> io::Result<bool> {
        let mut tokens = self.load()?;
        let mut found = false;
        for record in &mut tokens {
            if record.token == token && !record.revoked {
                record.revoked = true;
                found = true;
            }
        }
        if found {
            self.save(&tokens)?;
        }
        Ok(found)
    }

    pub fn is_valid(&self, token: &str) -> bool {
        let now = now();
        self.load()
            .map(|tokens| {
                tokens.iter().any(|r| {
                    r.token == token
                        && !r.revoked
                        && r.expires_at.map(|exp| exp > now).unwrap_or(true)
                })
            })
            .unwrap_or(false)
    }

    pub fn list_active(&self) -> io::Result<Vec<TokenRecord>> {
        let now = now();
        Ok(self
            .load()?
            .into_iter()
            .filter(|r| !r.revoked && r.expires_at.map(|e| e > now).unwrap_or(true))
            .collect())
    }
}

fn generate_token() -> String {
    let mut rng = rand::thread_rng();
    (0..32)
        .map(|_| HEX[rng.gen_range(0..HEX.len())] as char)
        .collect()
}

#[derive(Deserialize)]
pub struct IssueTokenReq {
    pub expires_in: Option<u64>,
    pub remark: Option<String>,
}

#[derive(Deserialize)]
pub struct RevokeTokenReq {
    pub token: String,
}

#[post("/api/token/issue")]
pub async fn issue_token(
    store: web::Data<Mutex<TokenStore>>,
    req: web::Json<IssueTokenReq>,
) -> impl Responder {
    let req = req.into_inner();
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.issue(req.expires_in, req.remark)
    })
    .await;
    match result {
        Ok(Ok(token)) => HttpResponse::Ok().json(serde_json::json!({"token": token})),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "签发失败"})),
    }
}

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
        Ok(Ok(true)) => HttpResponse::Ok().json(serde_json::json!({"ok": true})),
        Ok(Ok(false)) => HttpResponse::NotFound().json(serde_json::json!({"error": "Token 不存在或已吊销"})),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "吊销失败"})),
    }
}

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

pub async fn auth_middleware(
    req: ServiceRequest,
    next: Next<impl MessageBody + 'static>,
) -> Result<ServiceResponse<BoxBody>, Error> {
    let Some(store) = req.app_data::<web::Data<Mutex<TokenStore>>>() else {
        return Ok(req.into_response(
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "服务未初始化"})),
        ));
    };
    let is_admin_only = req.path().starts_with("/api/token/");
    let token = req
        .headers()
        .get("X-Api-Token")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    let authorized = match token {
        Some(t) if t == admin_token() => true,
        Some(t) if !is_admin_only => {
            let store = store.clone();
            web::block(move || {
                store
                    .lock()
                    .map(|guard| guard.is_valid(&t))
                    .unwrap_or(false)
            })
            .await
            .unwrap_or(false)
        }
        _ => false,
    };

    if authorized {
        next.call(req).await.map(ServiceResponse::map_into_boxed_body)
    } else {
        Ok(req.into_response(
            HttpResponse::Unauthorized().json(serde_json::json!({"error": "未授权"})),
        ))
    }
}
