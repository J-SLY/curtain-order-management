import { TOKEN_MANAGE_PERMS } from './constants.js'

// ============================================================================
// 通用工具函数模块
//
// 提供 Token 存取、权限存取、金额/时间格式化、枚举映射、剪贴板等通用能力。
// ============================================================================

// ---------- Token 存取 ----------

/** 读取当前 Token（不存在时返回空字符串） */
export function getToken() {
  return uni.getStorageSync('token') || ''
}

/** 保存 Token 到本地存储 */
export function setToken(token) {
  uni.setStorageSync('token', token || '')
}

/** 清除本地存储的 Token */
export function clearToken() {
  uni.removeStorageSync('token')
}

// ---------- 权限存取 ----------

/**
 * 保存当前 Token 的权限列表到本地。
 * @param {string[]} list - 权限标识数组
 */
export function setPermissions(list) {
  uni.setStorageSync('permissions', list || [])
}

/** 读取当前 Token 的权限列表（未设置时返回空数组） */
export function getPermissions() {
  return uni.getStorageSync('permissions') || []
}

/** 清除本地存储的权限 */
export function clearPermissions() {
  uni.removeStorageSync('permissions')
}

/**
 * 判断当前 Token 是否拥有指定权限。
 * @param {string} key - 权限标识（如 order:view）
 * @returns {boolean}
 */
export function hasPermission(key) {
  return getPermissions().includes(key)
}

/**
 * 判断当前 Token 是否具备「管理」权限（任一 Token 管理权限即视为可管理）。
 * @returns {boolean}
 */
export function hasTokenManage() {
  const perms = getPermissions()
  return TOKEN_MANAGE_PERMS.some((k) => perms.includes(k))
}

// ---------- 格式化 ----------

/** 金额格式化：保留两位小数（非法输入按 0 处理） */
export function formatMoney(n) {
  const num = Number(n) || 0
  return num.toFixed(2)
}

/**
 * 数字补零辅助函数：个位数前补 '0'。
 * @param {number} x - 0~99 的数字
 * @returns {string} 格式化为两位字符串
 */
function pad(x) {
  return x < 10 ? '0' + x : '' + x
}

/**
 * 将 Date 格式化为字符串 `YYYY-MM-DD HH:mm:ss`。
 * @param {Date} [date] - 时间对象；缺省时使用当前时间
 * @returns {string} 格式化后的时间字符串
 */
export function formatTime(date) {
  const d = date || new Date()
  return (
    d.getFullYear() +
    '-' +
    pad(d.getMonth() + 1) +
    '-' +
    pad(d.getDate()) +
    ' ' +
    pad(d.getHours()) +
    ':' +
    pad(d.getMinutes()) +
    ':' +
    pad(d.getSeconds())
  )
}

/**
 * 时间戳（秒）转时间字符串。
 * 用于展示 Token 的签发/过期时间；传入空值时显示「永久」。
 * @param {number} sec - Unix 秒级时间戳
 * @returns {string} 格式化时间，或「永久」
 */
export function formatTimestamp(sec) {
  if (!sec) return '永久'
  return formatTime(new Date(sec * 1000))
}

// ---------- 枚举映射 ----------

/**
 * 获取枚举的中文 label。
 * @param {Object} map - 枚举映射表（如 ORDER_STATUS）
 * @param {string} key - 枚举键
 * @returns {string} 对应的 label；找不到时返回原 key 或占位符 '-'
 */
export function enumLabel(map, key) {
  return map[key] || key || '-'
}

// ---------- 剪贴板 ----------

/** 复制文本到剪贴板 */
export function copyText(text) {
  uni.setClipboardData({ data: text })
}