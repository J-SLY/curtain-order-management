// ============================================================================
// 主程序入口
//
// 本文件负责应用的整体初始化与启动流程：
//   1. 读取环境变量，确定监听地址、数据目录、订单编号规则与管理员 Token
//   2. 初始化各类数据存储（订单 / Token / 品牌 / 模板）
//   3. 组装 Actix-Web 应用，注册所有 HTTP 路由，并挂载全局认证中间件
//   4. 启动 HTTP 服务器
// ============================================================================

// 声明内部模块：认证、商品目录（品牌+模板）、订单、文件存储
mod auth;
mod catalog;
mod order;
mod storage;

// Actix-Web 应用构建与路由相关的基础类型
use actix_web::{App, HttpServer, web};
// 认证模块：Token 存储、认证中间件以及 Token 的四个接口处理器
use auth::{TokenStore, auth_middleware, issue_token, list_tokens, revoke_token, token_me};
// 目录模块：品牌与模板的存储结构及接口处理器
use catalog::{
    BrandStore, TemplateStore, delete_brand, delete_template, list_brands, list_templates,
    new_brand, save_template,
};
// 订单模块：订单编号配置与各接口处理器
use order::handlers::{
    IdConfig, delete_order, edit_order, get_order, list_orders, new_order, next_order_id,
    set_order_status,
};
use storage::OrderStore;
use std::sync::Mutex;

/// 获取 HTTP 服务器监听地址。
///
/// 优先读取环境变量 `BIND_ADDR`，未设置时使用默认值 `0.0.0.0:21888`。
fn bind_addr() -> String {
    std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:21888".to_string())
}

/// 获取数据存储的根目录。
///
/// 优先读取环境变量 `DATA_DIR`，未设置时使用默认值 `data`（相对当前工作目录）。
fn data_dir() -> String {
    std::env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string())
}

/// 构建订单编号配置。
///
/// 通过环境变量配置自动生成订单号的规则：
///   - `ORDER_PREFIX`：订单号前缀，默认 `T`
///   - `ID_DIGITS`：序号位数（不足前补零），默认 3
/// 最终订单号形如 `T-001`。
fn id_config() -> IdConfig {
    let prefix = std::env::var("ORDER_PREFIX").unwrap_or_else(|_| "T".to_string());
    let digits = std::env::var("ID_DIGITS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3);
    IdConfig { prefix, digits }
}

/// 从环境变量读取并设置管理员 Token。
///
/// 管理员 Token 是系统最高权限凭证，可访问全部接口（包括 Token 管理）。
/// 若环境变量 `ADMIN_TOKEN` 未设置或为空，则返回错误并拒绝启动，
/// 防止系统在无认证保护的情况下运行。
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

/// 程序入口：初始化环境并启动 HTTP 服务器。
///
/// 启动步骤：
///   1. 初始化日志系统（env_logger）
///   2. 校验并设置管理员 Token
///   3. 根据 `DATA_DIR` 创建四个文件存储实例（订单/Token/品牌/模板）
///   4. 组装 App：注入共享状态、挂载认证中间件、注册所有路由
///   5. 绑定地址并运行
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 初始化日志
    env_logger::init();
    // 校验管理员 Token，失败则直接退出
    admin_token_from_env()?;

    let data_dir = data_dir();
    // 订单存储在 <data>/orders 目录下，按日期分目录保存为 JSON 文件
    let store = web::Data::new(Mutex::new(OrderStore::new(&format!("{data_dir}/orders"))));
    // Token 记录存储在 <data>/auth/tokens.json
    let token_store = web::Data::new(Mutex::new(TokenStore::new(&format!("{data_dir}/auth"))));
    // 品牌字典存储在 <data>/catalog/brands.json
    let brand_store = web::Data::new(Mutex::new(BrandStore::new(&format!("{data_dir}/catalog"))));
    // 商品类型模板存储在 <data>/catalog/templates.json
    let template_store =
        web::Data::new(Mutex::new(TemplateStore::new(&format!("{data_dir}/catalog"))));
    // 订单自动编号配置
    let id_config = web::Data::new(id_config());

    let addr = bind_addr();
    log::info!("listening on {}", addr);

    HttpServer::new(move || {
        App::new()
            // 注入共享数据：各处理器通过 web::Data 获取
            .app_data(store.clone())
            .app_data(token_store.clone())
            .app_data(brand_store.clone())
            .app_data(template_store.clone())
            .app_data(id_config.clone())
            // 全局认证中间件：除登录相关外所有请求都需要携带有效 Token
            .wrap(actix_web::middleware::from_fn(auth_middleware))
            // ---- Token 管理接口（按细粒度权限校验） ----
            .service(issue_token)
            .service(revoke_token)
            .service(list_tokens)
            .service(token_me)
            // ---- 订单接口 ----
            .service(next_order_id)
            .service(new_order)
            .service(get_order)
            .service(list_orders)
            .service(edit_order)
            .service(set_order_status)
            .service(delete_order)
            // ---- 品牌字典接口 ----
            .service(new_brand)
            .service(list_brands)
            .service(delete_brand)
            // ---- 商品类型模板接口 ----
            .service(list_templates)
            .service(save_template)
            .service(delete_template)
    })
    .bind(&addr)
    .expect("Bind address failed.")
    .run()
    .await
}
