use chrono::Utc;
use serde::Serialize;
pub struct Order{
    time:Utc,
    details:OrderDetails,
}
#[derive(Serialize)]
struct OrderDetails{
    customer:Customer,
    status:Status,
    price:usize,
    cost:usize,
    profit:isize,
    remark:String,
    goods:Vec<GoodType>
}
#[derive(Serialize)]
struct Customer{
    name:String,
    phone:String,
    address:String,
    remark:String
}
#[derive(Serialize)]
enum Status{
    Pending,
    Producing,
    Shipped,
    Completed,
}
#[derive(Serialize)]
enum GoodType{
    Curtain(Curtain),
}
#[derive(Serialize)]
struct Curtain{
    brand:String,
    model:String,
    process:ProcessType,
    height:f32,
    width:f32,
    fabric:FabricType,
    price:f32,
    remark:String,
}
#[derive(Serialize)]
enum ProcessType{
    KoreanPleat,
    Grommet
}
#[derive(Serialize)]
enum FabricType{
    FixedHeight,
    FixedWidth,
}