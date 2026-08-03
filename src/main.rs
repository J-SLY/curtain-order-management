mod order;
use actix_web::{App, HttpServer, Responder, get, post,web};
#[actix_web::main]
async fn main()->std::io::Result<()>{
    HttpServer::new(||{
        App::new()
    })
    .bind("127.0.0.1:6666")
    .expect("Bind address failed.")
    .run()
    .await
}