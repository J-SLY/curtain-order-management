// ============================================================================
// 订单领域模型模块
//
// 定义订单（OrderDetails）、客户（Customer）、状态（Status）与商品（Good）
// 的数据结构，并实现 Good 的反序列化逻辑，以兼容新旧两种数据格式：
//   - 新格式：扁平化结构（type_name, brand, model, fields ...）
//   - 旧格式（Legacy）：形如 `{"Curtain":{...}}` 的嵌套结构
// ============================================================================

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;

/// 订单详情。以 JSON 形式持久化到磁盘。
#[derive(Clone, Serialize, Deserialize)]
pub struct OrderDetails {
    /// 订单编号（如 T-001）
    pub id: String,
    /// 客户信息
    pub customer: Customer,
    /// 订单状态
    pub status: Status,
    /// 下单日期（YYYY-MM-DD）
    pub time: String,
    /// 售价（单位：分/整数存储）
    pub price: usize,
    /// 成本（单位：分/整数存储）
    pub cost: usize,
    /// 利润（售价 - 成本，可为负）
    pub profit: isize,
    /// 订单备注
    pub remark: String,
    /// 商品明细列表
    pub goods: Vec<Good>,
}

/// 客户信息。
#[derive(Clone, Serialize, Deserialize)]
pub struct Customer {
    /// 姓名
    pub name: String,
    /// 联系电话
    pub phone: String,
    /// 收货地址
    pub address: String,
    /// 客户备注
    pub remark: String,
}

/// 订单状态枚举。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Status {
    /// 待处理
    Pending,
    /// 制作中
    Producing,
    /// 已发货
    Shipped,
    /// 已完成
    Completed,
}

/// 一件商品（新扁平化格式，仅用于序列化输出）。
#[derive(Clone, Serialize)]
pub struct Good {
    /// 商品类型标识（如 curtain）
    #[serde(default)]
    pub type_name: String,
    /// 商品类型显示名（如 窗帘）
    #[serde(default)]
    pub label: String,
    /// 品牌
    #[serde(default)]
    pub brand: String,
    /// 型号
    #[serde(default)]
    pub model: String,
    /// 数量
    #[serde(default)]
    pub quantity: f32,
    /// 单价
    #[serde(default)]
    pub unit_price: f32,
    /// 商品备注
    #[serde(default)]
    pub remark: String,
    /// 自定义字段值（key -> value）
    #[serde(default)]
    pub fields: HashMap<String, Value>,
}

/// 反序列化商品时使用的中间辅助结构（对应新扁平格式的字段）。
#[derive(Deserialize)]
struct GoodFields {
    #[serde(default)]
    type_name: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    brand: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    quantity: f32,
    #[serde(default)]
    unit_price: f32,
    #[serde(default)]
    remark: String,
    #[serde(default)]
    fields: HashMap<String, Value>,
}

impl<'de> Deserialize<'de> for Good {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        // 先解析为通用 JSON Value 再分支处理
        let value = Value::deserialize(deserializer)?;
        // 旧格式识别：整个对象只有一个键，且该键名不是 "fields"、键值为对象
        // 形如 `{"Curtain":{...}}`，此时把键名当作类型名，内层对象用于填充字段
        if let Some(obj) = value.as_object() {
            if obj.len() == 1 {
                if let Some((type_name, inner)) = obj.iter().next() {
                    if type_name != "fields" && inner.is_object() {
                        return Ok(Good::from_legacy(type_name, inner));
                    }
                }
            }
        }
        // 新扁平格式：直接反序列化为辅助结构再转换
        let g: GoodFields =
            serde_json::from_value(value).map_err(serde::de::Error::custom)?;
        Ok(Good {
            type_name: g.type_name,
            label: g.label,
            brand: g.brand,
            model: g.model,
            quantity: g.quantity,
            unit_price: g.unit_price,
            remark: g.remark,
            fields: g.fields,
        })
    }
}

impl Good {
    /// 将旧版商品数据（`{"类型名":{...}}` 的内层对象）转换为新的 Good 结构。
    ///
    /// 旧版数据包含品牌、型号、单价、备注，以及 process/height/width/fabric
    /// 等自定义字段；数量固定为 1。兼容历史订单数据。
    fn from_legacy(type_name: &str, inner: &Value) -> Self {
        let inner = inner
            .as_object()
            .cloned()
            .unwrap_or_default();
        // 读取字符串类型的辅助闭包
        let str_field = |obj: &Map<String, Value>, key: &str| -> String {
            obj.get(key)
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_default()
        };
        // 读取浮点数类型的辅助闭包
        let float_field = |obj: &Map<String, Value>, key: &str| -> f32 {
            obj.get(key)
                .and_then(|v| v.as_f64())
                .map(|f| f as f32)
                .unwrap_or(0.0)
        };
        // 提取旧版的特殊字段作为自定义字段
        let mut fields = HashMap::new();
        for key in ["process", "height", "width", "fabric"] {
            if let Some(v) = inner.get(key) {
                fields.insert(key.to_string(), v.clone());
            }
        }
        Good {
            type_name: type_name.to_string(),
            label: type_name.to_string(),
            brand: str_field(&inner, "brand"),
            model: str_field(&inner, "model"),
            quantity: 1.0,
            unit_price: float_field(&inner, "unit_price"),
            remark: str_field(&inner, "remark"),
            fields,
        }
    }
}

/// 单元测试：验证新旧格式的解析与往返序列化是否正常。
#[cfg(test)]
mod tests {
    use super::*;

    /// 解析完整的旧版数据
    #[test]
    fn legacy_parse() {
        let legacy = r#"{"Curtain":{"brand":"好帘","model":"A1","process":"KoreanPleat","height":2.5,"width":3.0,"fabric":"FixedHeight","unit_price":100.0,"remark":"x"}}"#;
        let g: Good = serde_json::from_str(legacy).unwrap();
        assert_eq!(g.type_name, "Curtain");
        assert_eq!(g.label, "Curtain");
        assert_eq!(g.brand, "好帘");
        assert_eq!(g.model, "A1");
        assert_eq!(g.quantity, 1.0);
        assert_eq!(g.unit_price, 100.0);
        assert_eq!(g.fields["process"], "KoreanPleat");
        assert_eq!(g.fields["fabric"], "FixedHeight");
        assert_eq!(g.fields["height"], 2.5);
    }

    /// 解析字段缺失的旧版数据（应能给默认值）
    #[test]
    fn legacy_partial() {
        let partial = r#"{"Curtain":{"brand":"b"}}"#;
        let g: Good = serde_json::from_str(partial).unwrap();
        assert_eq!(g.brand, "b");
        assert_eq!(g.model, "");
        assert_eq!(g.unit_price, 0.0);
        assert!(g.fields.is_empty());
    }

    /// 新格式的解析与序列化往返测试
    #[test]
    fn flat_roundtrip() {
        let flat = r#"{"type_name":"curtain","label":"窗帘","brand":"b","model":"m","quantity":2.0,"unit_price":50.0,"remark":"","fields":{"process":"Grommet"}}"#;
        let g: Good = serde_json::from_str(flat).unwrap();
        assert_eq!(g.quantity, 2.0);
        let s = serde_json::to_string(&g).unwrap();
        assert!(s.contains("\"type_name\":\"curtain\""));
        assert!(s.contains("\"fields\":{\"process\":\"Grommet\"}"));
    }
}