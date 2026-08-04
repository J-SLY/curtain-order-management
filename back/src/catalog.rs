use actix_web::{HttpResponse, Responder, get, post, web};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

const DEFAULT_TYPE: &str = "curtain";

#[derive(Serialize, Deserialize)]
pub struct BrandEntry {
    #[serde(default)]
    pub r#type: String,
    pub brand: String,
    pub model: String,
}

#[derive(Serialize)]
pub struct BrandGroup {
    pub r#type: String,
    pub brand: String,
    pub models: Vec<String>,
}

fn normalize_type(t: &str) -> String {
    if t.trim().is_empty() {
        DEFAULT_TYPE.to_string()
    } else {
        t.to_string()
    }
}

pub struct BrandStore {
    path: PathBuf,
}

impl BrandStore {
    pub fn new(base_dir: &str) -> Self {
        Self {
            path: PathBuf::from(base_dir).join("brands.json"),
        }
    }

    fn load(&self) -> io::Result<Vec<BrandEntry>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(&self.path)?;
        let mut entries: Vec<BrandEntry> =
            serde_json::from_str(&content).map_err(io::Error::other)?;
        for e in &mut entries {
            if e.r#type.trim().is_empty() {
                e.r#type = DEFAULT_TYPE.to_string();
            }
        }
        Ok(entries)
    }

    fn save(&self, entries: &[BrandEntry]) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(
            &self.path,
            serde_json::to_string_pretty(entries).map_err(io::Error::other)?,
        )
    }

    pub fn add(&self, t: &str, brand: &str, model: &str) -> io::Result<bool> {
        let t = normalize_type(t);
        let mut entries = self.load()?;
        if entries
            .iter()
            .any(|e| e.r#type == t && e.brand == brand && e.model == model)
        {
            return Ok(false);
        }
        entries.push(BrandEntry {
            r#type: t,
            brand: brand.to_string(),
            model: model.to_string(),
        });
        self.save(&entries)?;
        Ok(true)
    }

    pub fn remove(&self, t: &str, brand: &str, model: &str) -> io::Result<bool> {
        let t = normalize_type(t);
        let mut entries = self.load()?;
        let before = entries.len();
        entries.retain(|e| e.r#type != t || e.brand != brand || e.model != model);
        if entries.len() != before {
            self.save(&entries)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn list_grouped(&self) -> io::Result<Vec<BrandGroup>> {
        let entries = self.load()?;
        let mut groups: Vec<BrandGroup> = Vec::new();
        let mut index: HashMap<(String, String), usize> = HashMap::new();
        for entry in entries {
            let key = (entry.brand.clone(), entry.r#type.clone());
            if let Some(&idx) = index.get(&key) {
                groups[idx].models.push(entry.model);
            } else {
                index.insert(key, groups.len());
                groups.push(BrandGroup {
                    r#type: entry.r#type,
                    brand: entry.brand,
                    models: vec![entry.model],
                });
            }
        }
        Ok(groups)
    }
}

#[derive(Deserialize)]
pub struct NewBrandReq {
    #[serde(default)]
    pub r#type: String,
    pub brand: String,
    pub model: String,
}

#[post("/api/brand/new")]
pub async fn new_brand(
    store: web::Data<Mutex<BrandStore>>,
    req: web::Json<NewBrandReq>,
) -> impl Responder {
    let t = normalize_type(&req.r#type);
    let brand = req.brand.trim().to_string();
    let model = req.model.trim().to_string();
    if brand.is_empty() || model.is_empty() {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({"error": "品牌和型号不能为空"}));
    }
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.add(&t, &brand, &model)
    })
    .await;
    match result {
        Ok(Ok(true)) => HttpResponse::Ok().json(serde_json::json!({"ok": true})),
        Ok(Ok(false)) => {
            HttpResponse::Conflict().json(serde_json::json!({"error": "品牌型号已存在"}))
        }
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"})),
    }
}

#[get("/api/brand/list")]
pub async fn list_brands(store: web::Data<Mutex<BrandStore>>) -> impl Responder {
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.list_grouped()
    })
    .await;
    match result {
        Ok(Ok(groups)) => HttpResponse::Ok().json(groups),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "读取失败"})),
    }
}

#[post("/api/brand/delete")]
pub async fn delete_brand(
    store: web::Data<Mutex<BrandStore>>,
    req: web::Json<NewBrandReq>,
) -> impl Responder {
    let t = normalize_type(&req.r#type);
    let brand = req.brand.trim().to_string();
    let model = req.model.trim().to_string();
    if brand.is_empty() || model.is_empty() {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({"error": "品牌和型号不能为空"}));
    }
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.remove(&t, &brand, &model)
    })
    .await;
    match result {
        Ok(Ok(true)) => HttpResponse::Ok().json(serde_json::json!({"ok": true})),
        Ok(Ok(false)) => {
            HttpResponse::NotFound().json(serde_json::json!({"error": "品牌型号不存在"}))
        }
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "删除失败"})),
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct FieldDef {
    pub key: String,
    pub label: String,
    #[serde(rename = "field_type")]
    pub field_type: String,
    #[serde(default)]
    pub options: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct GoodsTemplate {
    pub r#type: String,
    pub label: String,
    #[serde(default)]
    pub use_brand_model: bool,
    #[serde(default)]
    pub fields: Vec<FieldDef>,
}

pub struct TemplateStore {
    path: PathBuf,
}

impl TemplateStore {
    pub fn new(base_dir: &str) -> Self {
        Self {
            path: PathBuf::from(base_dir).join("templates.json"),
        }
    }

    fn load(&self) -> io::Result<Vec<GoodsTemplate>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(&self.path)?;
        serde_json::from_str(&content).map_err(io::Error::other)
    }

    fn save(&self, list: &[GoodsTemplate]) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(
            &self.path,
            serde_json::to_string_pretty(list).map_err(io::Error::other)?,
        )
    }

    pub fn list(&self) -> io::Result<Vec<GoodsTemplate>> {
        self.load()
    }

    pub fn upsert(&self, tpl: GoodsTemplate) -> io::Result<bool> {
        if tpl.r#type.trim().is_empty() {
            return Ok(false);
        }
        let mut list = self.load()?;
        let exists = list.iter().any(|t| t.r#type == tpl.r#type);
        if exists {
            let mut inserted = false;
            for t in &mut list {
                if t.r#type == tpl.r#type {
                    *t = tpl.clone();
                    inserted = true;
                    break;
                }
            }
            if !inserted {
                list.push(tpl);
            }
        } else {
            list.push(tpl);
        }
        self.save(&list)?;
        Ok(true)
    }

    pub fn delete(&self, t: &str) -> io::Result<bool> {
        let mut list = self.load()?;
        let before = list.len();
        list.retain(|tpl| tpl.r#type != t);
        if list.len() != before {
            self.save(&list)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[derive(Deserialize)]
pub struct DeleteTypeReq {
    pub r#type: String,
}

#[get("/api/template/list")]
pub async fn list_templates(store: web::Data<Mutex<TemplateStore>>) -> impl Responder {
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.list()
    })
    .await;
    match result {
        Ok(Ok(list)) => HttpResponse::Ok().json(list),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "读取失败"})),
    }
}

#[post("/api/template/save")]
pub async fn save_template(
    store: web::Data<Mutex<TemplateStore>>,
    req: web::Json<GoodsTemplate>,
) -> impl Responder {
    let mut tpl = req.into_inner();
    tpl.r#type = tpl.r#type.trim().to_string();
    tpl.label = tpl.label.trim().to_string();
    if tpl.r#type.is_empty() || tpl.label.is_empty() {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({"error": "类型标识和名称不能为空"}));
    }
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.upsert(tpl)
    })
    .await;
    match result {
        Ok(Ok(true)) => HttpResponse::Ok().json(serde_json::json!({"ok": true})),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"})),
    }
}

#[post("/api/template/delete")]
pub async fn delete_template(
    store: web::Data<Mutex<TemplateStore>>,
    req: web::Json<DeleteTypeReq>,
) -> impl Responder {
    let t = req.r#type.trim().to_string();
    if t.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"error": "类型标识不能为空"}));
    }
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.delete(&t)
    })
    .await;
    match result {
        Ok(Ok(true)) => HttpResponse::Ok().json(serde_json::json!({"ok": true})),
        Ok(Ok(false)) => HttpResponse::NotFound().json(serde_json::json!({"error": "类型不存在"})),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "删除失败"})),
    }
}