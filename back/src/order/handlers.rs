// ============================================================================
// 订单 HTTP 接口处理器模块
//
// 提供订单相关的全部接口：
//   - GET  /api/order/next_id   获取下一个自动编号
//   - POST /api/order/new       新建订单
//   - GET  /api/order/get/{id}  查询单个订单
//   - GET  /api/order/list      查询全部订单
//   - POST /api/order/edit      更新订单
//   - POST /api/order/status    修改订单状态
//   - POST /api/order/delete    删除订单
//
// 为不阻塞异步运行时，所有文件 IO 均通过 web::block 移到阻塞线程池执行。
// ============================================================================

use crate::order::{OrderDetails, Status};
use crate::storage::OrderStore;
use actix_web::{HttpResponse, Responder, get, post, web};
use serde::Deserialize;
use std::sync::Mutex;

/// 订单自动编号配置。
#[derive(Clone)]
pub struct IdConfig {
    /// 订单号前缀（如 T）
    pub prefix: String,
    /// 序号位数（不足则前补零）
    pub digits: usize,
}

/// 新建订单时的内部错误类型，用于区分具体的失败原因以返回对应 HTTP 状态码。
enum NewOrderError {
    /// 订单号已存在
    Conflict,
    /// 读取数据失败
    Read,
    /// 保存失败
    Save,
}

/// 处理 GET /api/order/next_id —— 获取下一个自动订单编号。
#[get("/api/order/next_id")]
pub async fn next_order_id(
    store: web::Data<Mutex<OrderStore>>,
    config: web::Data<IdConfig>,
) -> impl Responder {
    let store = store.clone();
    let config = config.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.next_id(&config.prefix, config.digits)
    })
    .await;
    match result {
        Ok(Ok(id)) => HttpResponse::Ok().json(serde_json::json!({"id": id})),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "读取失败"})),
    }
}

/// 处理 POST /api/order/new —— 新建订单。
///
/// - 若请求中未提供订单号，则自动生成
/// - 若订单号已存在则返回 409 冲突
#[post("/api/order/new")]
pub async fn new_order(
    store: web::Data<Mutex<OrderStore>>,
    config: web::Data<IdConfig>,
    order: web::Json<OrderDetails>,
) -> impl Responder {
    let mut order = order.into_inner();
    // 记录订单号用于日志输出（order 随后被移入阻塞闭包）
    let log_id = order.id.clone();
    let store = store.clone();
    let config = config.clone();
    let result = web::block(move || -> Result<OrderDetails, NewOrderError> {
        let store = store.lock().unwrap();
        // 订单号为空时自动生成
        if order.id.trim().is_empty() {
            order.id = store
                .next_id(&config.prefix, config.digits)
                .map_err(|_| NewOrderError::Read)?;
        }
        // 校验订单号是否已被占用
        match store.get(&order.id).map_err(|_| NewOrderError::Read)? {
            Some(_) => Err(NewOrderError::Conflict),
            None => {
                store.save(&order).map_err(|_| NewOrderError::Save)?;
                Ok(order)
            }
        }
    })
    .await;
    match result {
        Ok(Ok(order)) => {
            log::info!("新建订单 {} 成功", order.id);
            HttpResponse::Ok().json(order)
        }
        Ok(Err(NewOrderError::Conflict)) => {
            log::warn!("新建订单失败: 订单号 {} 已存在", log_id);
            HttpResponse::Conflict().json(serde_json::json!({"error": "订单已存在"}))
        }
        _ => {
            log::error!("新建订单 {} 失败: 保存出错", log_id);
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"}))
        }
    }
}

/// 处理 GET /api/order/get/{id} —— 查询单个订单。
#[get("/api/order/get/{id}")]
pub async fn get_order(
    store: web::Data<Mutex<OrderStore>>,
    path: web::Path<String>,
) -> impl Responder {
    let id = path.into_inner();
    // 记录订单号用于日志输出
    let log_id = id.clone();
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.get(&id)
    })
    .await;
    match result {
        Ok(Ok(Some(order))) => HttpResponse::Ok().json(order),
        Ok(Ok(None)) => {
            log::warn!("查询订单 {} 失败: 订单不存在", log_id);
            HttpResponse::NotFound().json(serde_json::json!({"error": "订单不存在"}))
        }
        _ => {
            log::error!("查询订单 {} 失败: 读取出错", log_id);
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "读取失败"}))
        }
    }
}

/// 处理 GET /api/order/list —— 查询全部订单。
#[get("/api/order/list")]
pub async fn list_orders(store: web::Data<Mutex<OrderStore>>) -> impl Responder {
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.list()
    })
    .await;
    match result {
        Ok(Ok(orders)) => HttpResponse::Ok().json(orders),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "读取失败"})),
    }
}

/// 处理 POST /api/order/edit —— 更新订单。
///
/// 订单号必填；订单不存在时返回 404。
#[post("/api/order/edit")]
pub async fn edit_order(
    store: web::Data<Mutex<OrderStore>>,
    order: web::Json<OrderDetails>,
) -> impl Responder {
    let order = order.into_inner();
    if order.id.trim().is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"error": "订单号不能为空"}));
    }
    let store = store.clone();
    let update = order.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.update(&update)
    })
    .await;
    match result {
        Ok(Ok(true)) => {
            log::info!("更新订单 {} 成功", order.id);
            HttpResponse::Ok().json(order)
        }
        Ok(Ok(false)) => {
            log::warn!("更新订单 {} 失败: 订单不存在", order.id);
            HttpResponse::NotFound().json(serde_json::json!({"error": "订单不存在"}))
        }
        _ => {
            log::error!("更新订单 {} 失败: 保存出错", order.id);
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"}))
        }
    }
}

/// 修改订单状态的请求体。
#[derive(Deserialize)]
pub struct SetStatusReq {
    /// 订单编号
    pub id: String,
    /// 目标状态
    pub status: Status,
}

/// 处理 POST /api/order/status —— 修改订单状态。
#[post("/api/order/status")]
pub async fn set_order_status(
    store: web::Data<Mutex<OrderStore>>,
    req: web::Json<SetStatusReq>,
) -> impl Responder {
    let req = req.into_inner();
    let id = req.id.trim().to_string();
    let status = req.status;
    // 记录参数用于日志输出（id/status 随后被移入阻塞闭包）
    let log_id = id.clone();
    let log_status = status.clone();
    if id.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"error": "订单号不能为空"}));
    }
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.set_status(&id, status)
    })
    .await;
    match result {
        Ok(Ok(true)) => {
            log::info!("修改订单 {} 状态为 {:?} 成功", log_id, log_status);
            HttpResponse::Ok().json(serde_json::json!({"ok": true}))
        }
        Ok(Ok(false)) => {
            log::warn!("修改订单 {} 状态失败: 订单不存在", log_id);
            HttpResponse::NotFound().json(serde_json::json!({"error": "订单不存在"}))
        }
        _ => {
            log::error!("修改订单 {} 状态失败: 保存出错", log_id);
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"}))
        }
    }
}

/// 删除订单的请求体。
#[derive(Deserialize)]
pub struct DeleteOrderReq {
    /// 订单编号
    pub id: String,
}

/// 处理 POST /api/order/delete —— 删除订单。
#[post("/api/order/delete")]
pub async fn delete_order(
    store: web::Data<Mutex<OrderStore>>,
    req: web::Json<DeleteOrderReq>,
) -> impl Responder {
    let id = req.id.trim().to_string();
    // 记录订单号用于日志输出（id 随后被移入阻塞闭包）
    let log_id = id.clone();
    if id.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"error": "订单号不能为空"}));
    }
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.remove(&id)
    })
    .await;
    match result {
        Ok(Ok(true)) => {
            log::info!("删除订单 {} 成功", log_id);
            HttpResponse::Ok().json(serde_json::json!({"ok": true}))
        }
        Ok(Ok(false)) => {
            log::warn!("删除订单 {} 失败: 订单不存在", log_id);
            HttpResponse::NotFound().json(serde_json::json!({"error": "订单不存在"}))
        }
        _ => {
            log::error!("删除订单 {} 失败: 删除出错", log_id);
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "删除失败"}))
        }
    }
}