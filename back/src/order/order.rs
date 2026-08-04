use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;

#[derive(Clone, Serialize, Deserialize)]
pub struct OrderDetails {
    pub id: String,
    pub customer: Customer,
    pub status: Status,
    pub time: String,
    pub price: usize,
    pub cost: usize,
    pub profit: isize,
    pub remark: String,
    pub goods: Vec<Good>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Customer {
    pub name: String,
    pub phone: String,
    pub address: String,
    pub remark: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub enum Status {
    Pending,
    Producing,
    Shipped,
    Completed,
}

#[derive(Clone, Serialize)]
pub struct Good {
    #[serde(default)]
    pub type_name: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub brand: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub quantity: f32,
    #[serde(default)]
    pub unit_price: f32,
    #[serde(default)]
    pub remark: String,
    #[serde(default)]
    pub fields: HashMap<String, Value>,
}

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
        let value = Value::deserialize(deserializer)?;
        if let Some(obj) = value.as_object() {
            if obj.len() == 1 {
                if let Some((type_name, inner)) = obj.iter().next() {
                    if type_name != "fields" && inner.is_object() {
                        return Ok(Good::from_legacy(type_name, inner));
                    }
                }
            }
        }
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
    fn from_legacy(type_name: &str, inner: &Value) -> Self {
        let inner = inner
            .as_object()
            .cloned()
            .unwrap_or_default();
        let str_field = |obj: &Map<String, Value>, key: &str| -> String {
            obj.get(key)
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_default()
        };
        let float_field = |obj: &Map<String, Value>, key: &str| -> f32 {
            obj.get(key)
                .and_then(|v| v.as_f64())
                .map(|f| f as f32)
                .unwrap_or(0.0)
        };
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
#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn legacy_partial() {
        let partial = r#"{"Curtain":{"brand":"b"}}"#;
        let g: Good = serde_json::from_str(partial).unwrap();
        assert_eq!(g.brand, "b");
        assert_eq!(g.model, "");
        assert_eq!(g.unit_price, 0.0);
        assert!(g.fields.is_empty());
    }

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
