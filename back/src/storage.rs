// ============================================================================
// 订单文件存储模块
//
// 职责：将订单保存到磁盘上的 JSON 文件中。
//   存储结构：`<orders_dir>/<年>/<月>/<YYYY-MM-DD>.json`
//   每个日期文件内含当天全部订单组成的 JSON 数组。
//   提供订单的保存、删除、更新、状态修改、查找、列表与自动编号能力。
// ============================================================================

use crate::order::OrderDetails;
use chrono::{Datelike, NaiveDate, NaiveDateTime};
use serde_json::Value;
use std::fs;
use std::io;
use std::path::PathBuf;

/// 从时间字符串解析出日期。
///
/// 兼容两种格式：
///   - `YYYY-MM-DD`（新版本）
///   - `YYYY-MM-DD HH:mm:ss`（旧版本，仅取日期部分）
/// 解析失败返回 None。
fn parse_date(time: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(time, "%Y-%m-%d")
        .ok()
        .or_else(|| NaiveDateTime::parse_from_str(time, "%Y-%m-%d %H:%M:%S").ok().map(|dt| dt.date()))
}

/// 归一化订单的日期字段。
///
/// 若订单的 time 能解析出日期，则统一改写为标准 `YYYY-MM-DD` 格式，
/// 保证落盘内容一致、便于按天分文件管理。
fn normalized(order: &OrderDetails) -> OrderDetails {
    let mut to_store = order.clone();
    if let Some(date) = parse_date(&order.time) {
        to_store.time = date.format("%Y-%m-%d").to_string();
    }
    to_store
}

/// 订单存储：管理订单 JSON 文件目录。
pub struct OrderStore {
    /// 订单数据根目录
    base_dir: PathBuf,
}

impl OrderStore {
    /// 创建订单存储实例，使用给定的根目录。
    pub fn new(base_dir: &str) -> Self {
        Self {
            base_dir: PathBuf::from(base_dir),
        }
    }

    /// 根据订单日期计算其应该所在的 JSON 文件路径。
    ///
    /// 路径规则：`<base_dir>/<year(4位)>/<month(2位)>/<YYYY-MM-DD>.json`。
    /// 若日期无法解析，则归入 `<base_dir>/unknown/unknown.json`。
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

    /// 保存一个新订单。
    ///
    /// 先归一化订单日期，将其追加到对应日期的 JSON 文件末尾。
    pub fn save(&self, order: &OrderDetails) -> io::Result<()> {
        // 归一化日期并计算目标文件路径
        let to_store = normalized(order);
        let path = self.day_path(order);
        // 确保父目录存在
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        // 读取该文件现有订单；文件不存在则视为空列表
        let mut orders: Vec<Value> = if path.exists() {
            let content = fs::read_to_string(&path)?;
            serde_json::from_str(&content).map_err(io::Error::other)?
        } else {
            Vec::new()
        };
        // 追加新订单并写回
        orders.push(serde_json::to_value(&to_store).map_err(io::Error::other)?);
        fs::write(&path, serde_json::to_string_pretty(&orders).map_err(io::Error::other)?)
    }

    /// 删除指定 id 的订单。
    ///
    /// 需要遍历所有日期文件查找目标订单；返回是否确实删除了。
    pub fn remove(&self, id: &str) -> io::Result<bool> {
        let mut found = false;
        for path in self.all_json_paths()? {
            let content = fs::read_to_string(&path)?;
            let mut orders: Vec<OrderDetails> =
                serde_json::from_str(&content).map_err(io::Error::other)?;
            let before = orders.len();
            // 移除 id 匹配的订单
            orders.retain(|o| o.id != id);
            // 若确实发生了变化才写回，避免无谓 IO
            if orders.len() != before {
                found = true;
                fs::write(&path, serde_json::to_string_pretty(&orders).map_err(io::Error::other)?)?;
            }
        }
        Ok(found)
    }

    /// 更新一个已存在的订单。
    ///
    /// - 若订单不存在，返回 false
    /// - 若更新前后日期未变化（文件路径相同），直接在该文件内替换
    /// - 若日期发生了变化（文件路径不同），先删除旧记录，再保存到新位置
    pub fn update(&self, order: &OrderDetails) -> io::Result<bool> {
        // 取出旧订单
        let old = self.get(&order.id)?;
        let Some(old) = old else { return Ok(false) };
        let new_path = self.day_path(order);
        let old_path = self.day_path(&old);
        if new_path == old_path {
            // 日期未变：在同一个文件内原地替换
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
            // 日期已变：先删旧文件中的记录，再按新日期保存
            self.remove(&order.id)?;
            self.save(order)?;
            Ok(true)
        }
    }

    /// 修改指定订单的状态。
    ///
    /// 订单不存在时返回 false；否则更新状态并持久化。
    pub fn set_status(&self, id: &str, status: crate::order::Status) -> io::Result<bool> {
        let old = self.get(id)?;
        let Some(mut order) = old else { return Ok(false) };
        order.status = status;
        self.update(&order)?;
        Ok(true)
    }

    /// 递归收集订单根目录下所有 .json 文件的路径。
    ///
    /// 使用显式栈进行深度优先遍历，避免递归深度问题。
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
                    // 子目录压栈继续遍历
                    stack.push(path);
                } else if path.extension().map(|e| e == "json").unwrap_or(false) {
                    // json 文件收集起来
                    paths.push(path);
                }
            }
        }
        Ok(paths)
    }

    /// 根据 id 查找订单；找到返回 Some，找不到返回 None。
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

    /// 列出全部订单（合并所有日期文件，顺序不做保证）。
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

    /// 生成下一个订单编号。
    ///
    /// 遍历全部订单，找出以 `prefix-` 开头且后续为纯数字的最大序号，
    /// 返回 `{prefix}-{max+1}`，序号不足 `digits` 位时前面补零。
    pub fn next_id(&self, prefix: &str, digits: usize) -> io::Result<String> {
        let mut max = 0u64;
        for order in self.list()? {
            // 匹配形如 `T-003` 的编号，提取数字部分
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