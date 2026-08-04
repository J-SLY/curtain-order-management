// ============================================================================
// 商品目录模块（品牌字典 + 商品类型模板）
//
// 职责：
//   - BrandStore：管理「品牌 / 型号」字典，持久化到 brands.json
//   - TemplateStore：管理「商品类型模板」（定义商品类型及其自定义字段），
//     持久化到 templates.json
//   - 提供对应的 HTTP 接口处理器：新增/删除品牌型号、查询品牌列表、
//     查询/保存/删除商品类型模板
// ============================================================================

use actix_web::{HttpResponse, Responder, get, post, web};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

/// 默认商品类型标识：当类型字段为空时使用
const DEFAULT_TYPE: &str = "curtain";

/// 品牌型号条目（与 brands.json 中存储的 JSON 一一对应）。
///
/// 一条记录代表「某类型的某品牌下的某个型号」。
#[derive(Serialize, Deserialize)]
pub struct BrandEntry {
    /// 商品类型标识（如 curtain）；为空时加载后会归一化为 DEFAULT_TYPE
    #[serde(default)]
    pub r#type: String,
    /// 品牌名称
    pub brand: String,
    /// 型号名称
    pub model: String,
}

/// 按品牌分组的品牌列表（供接口返回给前端展示）。
#[derive(Serialize)]
pub struct BrandGroup {
    /// 商品类型标识
    pub r#type: String,
    /// 品牌名称
    pub brand: String,
    /// 该品牌下所有型号
    pub models: Vec<String>,
}

/// 将类型标识归一化：空字符串时使用默认类型。
fn normalize_type(t: &str) -> String {
    if t.trim().is_empty() {
        DEFAULT_TYPE.to_string()
    } else {
        t.to_string()
    }
}

/// 品牌字典文件存储：全部品牌型号条目以 JSON 数组保存在 brands.json。
pub struct BrandStore {
    /// brands.json 的文件路径
    path: PathBuf,
}

impl BrandStore {
    /// 创建品牌存储实例，文件路径为 `base_dir/brands.json`。
    pub fn new(base_dir: &str) -> Self {
        Self {
            path: PathBuf::from(base_dir).join("brands.json"),
        }
    }

    /// 从磁盘加载全部品牌条目。
    /// 文件不存在时视为空列表；并顺手将空类型归一化为默认类型。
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

    /// 将全部品牌条目写回磁盘（确保父目录存在，使用美化 JSON）。
    fn save(&self, entries: &[BrandEntry]) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(
            &self.path,
            serde_json::to_string_pretty(entries).map_err(io::Error::other)?,
        )
    }

    /// 新增一个品牌型号条目。
    ///
    /// 若同类型下已存在完全相同的「品牌 + 型号」组合，则返回 false（不重复添加）。
    pub fn add(&self, t: &str, brand: &str, model: &str) -> io::Result<bool> {
        let t = normalize_type(t);
        let mut entries = self.load()?;
        // 去重判断：类型、品牌、型号三者均相同则视为已存在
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

    /// 删除指定「类型 + 品牌 + 型号」的条目。
    ///
    /// 返回是否确实删除了条目；若不存在则返回 false。
    pub fn remove(&self, t: &str, brand: &str, model: &str) -> io::Result<bool> {
        let t = normalize_type(t);
        let mut entries = self.load()?;
        let before = entries.len();
        // 保留所有不符合条件的条目
        entries.retain(|e| e.r#type != t || e.brand != brand || e.model != model);
        if entries.len() != before {
            self.save(&entries)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// 查询全部品牌并按「品牌」分组返回。
    ///
    /// 使用 HashMap 记录 `(类型, 品牌) -> 组索引`，把相同品牌的型号归并到一个组内。
    pub fn list_grouped(&self) -> io::Result<Vec<BrandGroup>> {
        let entries = self.load()?;
        let mut groups: Vec<BrandGroup> = Vec::new();
        let mut index: HashMap<(String, String), usize> = HashMap::new();
        for entry in entries {
            let key = (entry.brand.clone(), entry.r#type.clone());
            // 组已存在：追加型号
            if let Some(&idx) = index.get(&key) {
                groups[idx].models.push(entry.model);
            } else {
                // 组不存在：新建组并记录索引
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

/// 新增/删除品牌型号的请求体。
#[derive(Deserialize)]
pub struct NewBrandReq {
    /// 商品类型标识（可选，为空时使用默认类型）
    #[serde(default)]
    pub r#type: String,
    /// 品牌名称
    pub brand: String,
    /// 型号名称
    pub model: String,
}

/// 处理 POST /api/brand/new —— 新增品牌型号。
#[post("/api/brand/new")]
pub async fn new_brand(
    store: web::Data<Mutex<BrandStore>>,
    req: web::Json<NewBrandReq>,
) -> impl Responder {
    // 预处理：类型归一化 + 去除品牌/型号首尾空白
    let t = normalize_type(&req.r#type);
    let brand = req.brand.trim().to_string();
    let model = req.model.trim().to_string();
    // 记录参数用于日志输出（t/brand/model 随后被移入阻塞闭包）
    let log_t = t.clone();
    let log_brand = brand.clone();
    let log_model = model.clone();
    // 品牌与型号必填校验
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
        // 新增成功
        Ok(Ok(true)) => {
            log::info!("新增品牌型号成功: 类型 {}，品牌 {}，型号 {}", log_t, log_brand, log_model);
            HttpResponse::Ok().json(serde_json::json!({"ok": true}))
        }
        // 已存在相同组合
        Ok(Ok(false)) => {
            log::warn!("新增品牌型号失败: 品牌 {} 型号 {} 已存在", log_brand, log_model);
            HttpResponse::Conflict().json(serde_json::json!({"error": "品牌型号已存在"}))
        }
        _ => {
            log::error!("新增品牌型号失败: 保存出错");
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"}))
        }
    }
}

/// 处理 GET /api/brand/list —— 查询全部品牌（按品牌分组）。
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

/// 处理 POST /api/brand/delete —— 删除指定品牌型号。
#[post("/api/brand/delete")]
pub async fn delete_brand(
    store: web::Data<Mutex<BrandStore>>,
    req: web::Json<NewBrandReq>,
) -> impl Responder {
    let t = normalize_type(&req.r#type);
    let brand = req.brand.trim().to_string();
    let model = req.model.trim().to_string();
    // 记录参数用于日志输出（t/brand/model 随后被移入阻塞闭包）
    let log_t = t.clone();
    let log_brand = brand.clone();
    let log_model = model.clone();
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
        // 删除成功
        Ok(Ok(true)) => {
            log::info!("删除品牌型号成功: 类型 {}，品牌 {}，型号 {}", log_t, log_brand, log_model);
            HttpResponse::Ok().json(serde_json::json!({"ok": true}))
        }
        // 要删除的条目不存在
        Ok(Ok(false)) => {
            log::warn!("删除品牌型号失败: 品牌 {} 型号 {} 不存在", log_brand, log_model);
            HttpResponse::NotFound().json(serde_json::json!({"error": "品牌型号不存在"}))
        }
        _ => {
            log::error!("删除品牌型号失败: 删除出错");
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "删除失败"}))
        }
    }
}

/// 商品模板中的「自定义字段」定义。
///
/// 字段类型支持 text（文本）/ number（数字）/ select（下拉）。
#[derive(Clone, Serialize, Deserialize)]
pub struct FieldDef {
    /// 字段标识（英文 key，如 process）
    pub key: String,
    /// 字段显示名（如 加工方式）
    pub label: String,
    /// 字段类型：text / number / select
    #[serde(rename = "field_type")]
    pub field_type: String,
    /// 下拉选项列表（仅 field_type == select 时使用）
    #[serde(default)]
    pub options: Vec<String>,
}

/// 商品类型模板：定义一类商品的名称、是否使用品牌型号，以及自定义字段。
#[derive(Clone, Serialize, Deserialize)]
pub struct GoodsTemplate {
    /// 类型标识（唯一，如 curtain）
    pub r#type: String,
    /// 类型显示名（如 窗帘）
    pub label: String,
    /// 该类型下单商品是否需要选择「品牌 / 型号」
    #[serde(default)]
    pub use_brand_model: bool,
    /// 该类型的自定义字段列表
    #[serde(default)]
    pub fields: Vec<FieldDef>,
}

/// 商品类型模板文件存储：全部模板以 JSON 数组保存在 templates.json。
pub struct TemplateStore {
    /// templates.json 的文件路径
    path: PathBuf,
}

impl TemplateStore {
    /// 创建模板存储实例，文件路径为 `base_dir/templates.json`。
    pub fn new(base_dir: &str) -> Self {
        Self {
            path: PathBuf::from(base_dir).join("templates.json"),
        }
    }

    /// 从磁盘加载全部模板；文件不存在时视为空列表。
    fn load(&self) -> io::Result<Vec<GoodsTemplate>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(&self.path)?;
        serde_json::from_str(&content).map_err(io::Error::other)
    }

    /// 将全部模板写回磁盘（确保父目录存在，使用美化 JSON）。
    fn save(&self, list: &[GoodsTemplate]) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(
            &self.path,
            serde_json::to_string_pretty(list).map_err(io::Error::other)?,
        )
    }

    /// 查询全部商品类型模板。
    pub fn list(&self) -> io::Result<Vec<GoodsTemplate>> {
        self.load()
    }

    /// 新增或更新一个模板（以 `type` 为唯一键）。
    ///
    /// - 类型标识为空时返回 false（拒绝保存）
    /// - 若已存在同类型的模板则整体替换；否则追加到列表末尾
    pub fn upsert(&self, tpl: GoodsTemplate) -> io::Result<bool> {
        if tpl.r#type.trim().is_empty() {
            return Ok(false);
        }
        let mut list = self.load()?;
        let exists = list.iter().any(|t| t.r#type == tpl.r#type);
        if exists {
            // 找到同类型模板并替换为传入内容
            let mut inserted = false;
            for t in &mut list {
                if t.r#type == tpl.r#type {
                    *t = tpl.clone();
                    inserted = true;
                    break;
                }
            }
            // 防御性分支：理论上 exists 为真时必然命中
            if !inserted {
                list.push(tpl);
            }
        } else {
            // 全新类型：直接追加
            list.push(tpl);
        }
        self.save(&list)?;
        Ok(true)
    }

    /// 删除指定类型的模板。
    ///
    /// 返回是否确实删除了；若类型不存在则返回 false。
    pub fn delete(&self, t: &str) -> io::Result<bool> {
        let mut list = self.load()?;
        let before = list.len();
        // 保留所有类型标识不同的模板
        list.retain(|tpl| tpl.r#type != t);
        if list.len() != before {
            self.save(&list)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

/// 删除商品类型模板的请求体。
#[derive(Deserialize)]
pub struct DeleteTypeReq {
    /// 要删除的类型标识
    pub r#type: String,
}

/// 处理 GET /api/template/list —— 查询全部商品类型模板。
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

/// 处理 POST /api/template/save —— 新增或更新商品类型模板。
#[post("/api/template/save")]
pub async fn save_template(
    store: web::Data<Mutex<TemplateStore>>,
    req: web::Json<GoodsTemplate>,
) -> impl Responder {
    let mut tpl = req.into_inner();
    // 去除类型标识与名称的首尾空白
    tpl.r#type = tpl.r#type.trim().to_string();
    tpl.label = tpl.label.trim().to_string();
    // 记录参数用于日志输出（tpl 随后被移入阻塞闭包）
    let log_type = tpl.r#type.clone();
    let log_label = tpl.label.clone();
    // 必填校验：类型标识与名称均不能为空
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
        Ok(Ok(true)) => {
            log::info!("保存商品类型模板成功: 类型 {}，名称 {}", log_type, log_label);
            HttpResponse::Ok().json(serde_json::json!({"ok": true}))
        }
        _ => {
            log::error!("保存商品类型模板失败: 保存出错");
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"}))
        }
    }
}

/// 处理 POST /api/template/delete —— 删除指定类型的模板。
#[post("/api/template/delete")]
pub async fn delete_template(
    store: web::Data<Mutex<TemplateStore>>,
    req: web::Json<DeleteTypeReq>,
) -> impl Responder {
    let t = req.r#type.trim().to_string();
    // 记录类型标识用于日志输出（t 随后被移入阻塞闭包）
    let log_t = t.clone();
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
        // 删除成功
        Ok(Ok(true)) => {
            log::info!("删除商品类型模板成功: 类型 {}", log_t);
            HttpResponse::Ok().json(serde_json::json!({"ok": true}))
        }
        // 类型不存在
        Ok(Ok(false)) => {
            log::warn!("删除商品类型模板失败: 类型 {} 不存在", log_t);
            HttpResponse::NotFound().json(serde_json::json!({"error": "类型不存在"}))
        }
        _ => {
            log::error!("删除商品类型模板失败: 删除出错");
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "删除失败"}))
        }
    }
}
