use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct OrderDetails {
    pub id: String,
    pub customer: Customer,
    pub status: Status,
    pub time: String,
    pub price: usize,
    pub cost: usize,
    pub profit: isize,
    pub remark: String,
    pub goods: Vec<GoodType>,
}
#[derive(Serialize, Deserialize)]
pub struct Customer {
    pub name: String,
    pub phone: String,
    pub address: String,
    pub remark: String,
}
#[derive(Serialize, Deserialize)]
pub enum Status {
    Pending,
    Producing,
    Shipped,
    Completed,
}
#[derive(Serialize, Deserialize)]
pub enum GoodType {
    Curtain(Curtain),
}
#[derive(Serialize, Deserialize)]
pub struct Curtain {
    pub brand: String,
    pub model: String,
    pub process: ProcessType,
    pub height: f32,
    pub width: f32,
    pub fabric: FabricType,
    pub unit_price: f32,
    pub remark: String,
}
#[derive(Serialize, Deserialize)]
pub enum ProcessType {
    KoreanPleat,
    Grommet,
}
#[derive(Serialize, Deserialize)]
pub enum FabricType {
    FixedHeight,
    FixedWidth,
}