use crate::order::{OrderDetails, Status};
use crate::storage::OrderStore;
use actix_web::{HttpResponse, Responder, get, post, web};
use serde::Deserialize;
use std::sync::Mutex;

#[derive(Clone)]
pub struct IdConfig {
    pub prefix: String,
    pub digits: usize,
}

enum NewOrderError {
    Conflict,
    Read,
    Save,
}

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

#[post("/api/order/new")]
pub async fn new_order(
    store: web::Data<Mutex<OrderStore>>,
    config: web::Data<IdConfig>,
    order: web::Json<OrderDetails>,
) -> impl Responder {
    let mut order = order.into_inner();
    let store = store.clone();
    let config = config.clone();
    let result = web::block(move || -> Result<OrderDetails, NewOrderError> {
        let store = store.lock().unwrap();
        if order.id.trim().is_empty() {
            order.id = store
                .next_id(&config.prefix, config.digits)
                .map_err(|_| NewOrderError::Read)?;
        }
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
        Ok(Ok(order)) => HttpResponse::Ok().json(order),
        Ok(Err(NewOrderError::Conflict)) => {
            HttpResponse::Conflict().json(serde_json::json!({"error": "订单已存在"}))
        }
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"})),
    }
}

#[get("/api/order/get/{id}")]
pub async fn get_order(
    store: web::Data<Mutex<OrderStore>>,
    path: web::Path<String>,
) -> impl Responder {
    let id = path.into_inner();
    let store = store.clone();
    let result = web::block(move || {
        let store = store.lock().unwrap();
        store.get(&id)
    })
    .await;
    match result {
        Ok(Ok(Some(order))) => HttpResponse::Ok().json(order),
        Ok(Ok(None)) => HttpResponse::NotFound().json(serde_json::json!({"error": "订单不存在"})),
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "读取失败"})),
    }
}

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
        Ok(Ok(true)) => HttpResponse::Ok().json(order),
        Ok(Ok(false)) => {
            HttpResponse::NotFound().json(serde_json::json!({"error": "订单不存在"}))
        }
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"})),
    }
}

#[derive(Deserialize)]
pub struct SetStatusReq {
    pub id: String,
    pub status: Status,
}

#[post("/api/order/status")]
pub async fn set_order_status(
    store: web::Data<Mutex<OrderStore>>,
    req: web::Json<SetStatusReq>,
) -> impl Responder {
    let req = req.into_inner();
    let id = req.id.trim().to_string();
    let status = req.status;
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
        Ok(Ok(true)) => HttpResponse::Ok().json(serde_json::json!({"ok": true})),
        Ok(Ok(false)) => {
            HttpResponse::NotFound().json(serde_json::json!({"error": "订单不存在"}))
        }
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "保存失败"})),
    }
}

#[derive(Deserialize)]
pub struct DeleteOrderReq {
    pub id: String,
}

#[post("/api/order/delete")]
pub async fn delete_order(
    store: web::Data<Mutex<OrderStore>>,
    req: web::Json<DeleteOrderReq>,
) -> impl Responder {
    let id = req.id.trim().to_string();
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
        Ok(Ok(true)) => HttpResponse::Ok().json(serde_json::json!({"ok": true})),
        Ok(Ok(false)) => {
            HttpResponse::NotFound().json(serde_json::json!({"error": "订单不存在"}))
        }
        _ => HttpResponse::InternalServerError().json(serde_json::json!({"error": "删除失败"})),
    }
}
