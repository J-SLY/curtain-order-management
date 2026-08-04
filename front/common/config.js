// 服务器地址配置
// 用户可在「登录页 / 我的」页自行填写并持久化到本地，
// 此处仅为兜底默认值（H5 本地调试用，真机请改为后端所在电脑的局域网 IP）。
export const DEFAULT_SERVER_URL = 'http://localhost:21888'

export function getServerUrl() {
  const saved = uni.getStorageSync('serverBaseUrl')
  if (saved) {
    return normalizeServerUrl(saved)
  }
  return DEFAULT_SERVER_URL
}

export function setServerUrl(url) {
  uni.setStorageSync('serverBaseUrl', normalizeServerUrl(url))
}

// 将用户输入规范化为完整 URL：自动补全 http://，并去掉末尾斜杠
export function normalizeServerUrl(url) {
  let u = (url || '').trim()
  if (!u) return ''
  if (!/^https?:\/\//i.test(u)) {
    u = 'http://' + u
  }
  return u.replace(/\/+$/, '')
}
