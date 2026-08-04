mod auth;
mod catalog;
mod order;
mod storage;
use actix_web::{App, HttpServer, web};
use auth::{TokenStore, auth_middleware, issue_token, list_tokens, revoke_token};
use catalog::{
    BrandStore, TemplateStore, delete_brand, delete_template, list_brands, list_templates,
    new_brand, save_template,
};
use order::handlers::{
    IdConfig, delete_order, edit_order, get_order, list_orders, new_order, next_order_id,
    set_order_status,
};
use storage::OrderStore;
use std::sync::Mutex;

fn bind_addr() -> String {
    std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:21888".to_string())
}

fn data_dir() -> String {
    std::env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string())
}

fn id_config() -> IdConfig {
    let prefix = std::env::var("ORDER_PREFIX").unwrap_or_else(|_| "T".to_string());
    let digits = std::env::var("ID_DIGITS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3);
    IdConfig { prefix, digits }
}

fn admin_token_from_env() -> std::io::Result<()> {
    let token = std::env::var("ADMIN_TOKEN").map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "ADMIN_TOKEN 环境变量未设置，拒绝启动",
        )
    })?;
    if token.trim().is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "ADMIN_TOKEN 不能为空",
        ));
    }
    auth::set_admin_token(token);
    Ok(())
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    admin_token_from_env()?;
    let data_dir = data_dir();
    let store = web::Data::new(Mutex::new(OrderStore::new(&format!("{data_dir}/orders"))));
    let token_store = web::Data::new(Mutex::new(TokenStore::new(&format!("{data_dir}/auth"))));
    let brand_store = web::Data::new(Mutex::new(BrandStore::new(&format!("{data_dir}/catalog"))));
    let template_store =
        web::Data::new(Mutex::new(TemplateStore::new(&format!("{data_dir}/catalog"))));
    let id_config = web::Data::new(id_config());
    let addr = bind_addr();
    log::info!("listening on {}", addr);
    HttpServer::new(move || {
        App::new()
            .app_data(store.clone())
            .app_data(token_store.clone())
            .app_data(brand_store.clone())
            .app_data(template_store.clone())
            .app_data(id_config.clone())
            .wrap(actix_web::middleware::from_fn(auth_middleware))
            .service(issue_token)
            .service(revoke_token)
            .service(list_tokens)
            .service(next_order_id)
            .service(new_order)
            .service(get_order)
            .service(list_orders)
            .service(edit_order)
            .service(set_order_status)
            .service(delete_order)
            .service(new_brand)
            .service(list_brands)
            .service(delete_brand)
            .service(list_templates)
            .service(save_template)
            .service(delete_template)
    })
    .bind(&addr)
    .expect("Bind address failed.")
    .run()
    .await
}
