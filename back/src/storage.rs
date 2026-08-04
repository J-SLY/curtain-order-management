use crate::order::OrderDetails;
use chrono::{Datelike, NaiveDate, NaiveDateTime};
use serde_json::Value;
use std::fs;
use std::io;
use std::path::PathBuf;

fn parse_date(time: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(time, "%Y-%m-%d")
        .ok()
        .or_else(|| NaiveDateTime::parse_from_str(time, "%Y-%m-%d %H:%M:%S").ok().map(|dt| dt.date()))
}

fn normalized(order: &OrderDetails) -> OrderDetails {
    let mut to_store = order.clone();
    if let Some(date) = parse_date(&order.time) {
        to_store.time = date.format("%Y-%m-%d").to_string();
    }
    to_store
}

pub struct OrderStore {
    base_dir: PathBuf,
}

impl OrderStore {
    pub fn new(base_dir: &str) -> Self {
        Self {
            base_dir: PathBuf::from(base_dir),
        }
    }

    fn day_path(&self, order: &OrderDetails) -> PathBuf {
        if let Some(date) = parse_date(&order.time) {
            let dir = self
                .base_dir
                .join(format!("{:04}", date.year()))
                .join(format!("{:02}", date.month()));
            dir.join(format!("{}.json", date.format("%Y-%m-%d")))
        } else {
            self.base_dir.join("unknown").join("unknown.json")
        }
    }

    pub fn save(&self, order: &OrderDetails) -> io::Result<()> {
        let to_store = normalized(order);
        let path = self.day_path(order);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut orders: Vec<Value> = if path.exists() {
            let content = fs::read_to_string(&path)?;
            serde_json::from_str(&content).map_err(io::Error::other)?
        } else {
            Vec::new()
        };
        orders.push(serde_json::to_value(&to_store).map_err(io::Error::other)?);
        fs::write(&path, serde_json::to_string_pretty(&orders).map_err(io::Error::other)?)
    }

    pub fn remove(&self, id: &str) -> io::Result<bool> {
        let mut found = false;
        for path in self.all_json_paths()? {
            let content = fs::read_to_string(&path)?;
            let mut orders: Vec<OrderDetails> =
                serde_json::from_str(&content).map_err(io::Error::other)?;
            let before = orders.len();
            orders.retain(|o| o.id != id);
            if orders.len() != before {
                found = true;
                fs::write(&path, serde_json::to_string_pretty(&orders).map_err(io::Error::other)?)?;
            }
        }
        Ok(found)
    }

    pub fn update(&self, order: &OrderDetails) -> io::Result<bool> {
        let old = self.get(&order.id)?;
        let Some(old) = old else { return Ok(false) };
        let new_path = self.day_path(order);
        let old_path = self.day_path(&old);
        if new_path == old_path {
            let content = fs::read_to_string(&new_path)?;
            let mut orders: Vec<OrderDetails> =
                serde_json::from_str(&content).map_err(io::Error::other)?;
            let to_store = normalized(order);
            for o in &mut orders {
                if o.id == order.id {
                    *o = to_store.clone();
                }
            }
            fs::write(&new_path, serde_json::to_string_pretty(&orders).map_err(io::Error::other)?)?;
            Ok(true)
        } else {
            self.remove(&order.id)?;
            self.save(order)?;
            Ok(true)
        }
    }

    pub fn set_status(&self, id: &str, status: crate::order::Status) -> io::Result<bool> {
        let old = self.get(id)?;
        let Some(mut order) = old else { return Ok(false) };
        order.status = status;
        self.update(&order)?;
        Ok(true)
    }

    fn all_json_paths(&self) -> io::Result<Vec<PathBuf>> {
        if !self.base_dir.exists() {
            return Ok(Vec::new());
        }
        let mut paths = Vec::new();
        let mut stack = vec![self.base_dir.clone()];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().map(|e| e == "json").unwrap_or(false) {
                    paths.push(path);
                }
            }
        }
        Ok(paths)
    }

    pub fn get(&self, id: &str) -> io::Result<Option<OrderDetails>> {
        for path in self.all_json_paths()? {
            let content = fs::read_to_string(path)?;
            let orders: Vec<OrderDetails> =
                serde_json::from_str(&content).map_err(io::Error::other)?;
            if let Some(order) = orders.into_iter().find(|o| o.id == id) {
                return Ok(Some(order));
            }
        }
        Ok(None)
    }

    pub fn list(&self) -> io::Result<Vec<OrderDetails>> {
        let mut all = Vec::new();
        for path in self.all_json_paths()? {
            let content = fs::read_to_string(path)?;
            let mut orders: Vec<OrderDetails> =
                serde_json::from_str(&content).map_err(io::Error::other)?;
            all.append(&mut orders);
        }
        Ok(all)
    }

    pub fn next_id(&self, prefix: &str, digits: usize) -> io::Result<String> {
        let mut max = 0u64;
        for order in self.list()? {
            if let Some(rest) = order.id.strip_prefix(prefix) {
                if let Some(num_str) = rest.strip_prefix('-') {
                    if let Ok(num) = num_str.parse::<u64>() {
                        max = max.max(num);
                    }
                }
            }
        }
        let width = digits.max(1);
        Ok(format!("{}-{:0width$}", prefix, max + 1))
    }
}
