// Token 存取
export function getToken() {
  return uni.getStorageSync('token') || ''
}

export function setToken(token) {
  uni.setStorageSync('token', token || '')
}

export function clearToken() {
  uni.removeStorageSync('token')
}

// 金额格式化：保留两位小数
export function formatMoney(n) {
  const num = Number(n) || 0
  return num.toFixed(2)
}

function pad(x) {
  return x < 10 ? '0' + x : '' + x
}

// 将 Date 格式化为 YYYY-MM-DD HH:mm:ss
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

// 时间戳（秒）转时间字符串，空值显示「永久」
export function formatTimestamp(sec) {
  if (!sec) return '永久'
  return formatTime(new Date(sec * 1000))
}

// 获取枚举中文 label
export function enumLabel(map, key) {
  return map[key] || key || '-'
}

export function copyText(text) {
  uni.setClipboardData({ data: text })
}
