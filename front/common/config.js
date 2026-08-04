// ============================================================================
// 服务器地址配置模块
//
// 负责服务器地址的读取、保存与规范化。
// 用户可在「登录页 / 我的」页自行填写地址并持久化到本地存储，
// 因此需要同时维护「默认值」与「用户自定义值」两套逻辑。
// ============================================================================

// 服务器地址配置
// 用户可在「登录页 / 我的」页自行填写并持久化到本地，
// 此处仅为兜底默认值（H5 本地调试用，真机请改为后端所在电脑的局域网 IP）。
export const DEFAULT_SERVER_URL = 'http://localhost:21888'

/**
 * 获取当前生效的服务器地址。
 *
 * 优先使用本地已保存的地址；若未设置则返回默认地址。
 * @returns {string} 规范化后的服务器地址
 */
export function getServerUrl() {
  const saved = uni.getStorageSync('serverBaseUrl')
  if (saved) {
    return normalizeServerUrl(saved)
  }
  return DEFAULT_SERVER_URL
}

/**
 * 保存服务器地址到本地存储（会自动规范化）。
 * @param {string} url - 用户输入的地址
 */
export function setServerUrl(url) {
  uni.setStorageSync('serverBaseUrl', normalizeServerUrl(url))
}

/**
 * 将用户输入规范化为完整 URL。
 * 自动补全 `http://` 协议前缀，并去掉末尾多余的斜杠。
 * @param {string} url - 原始输入
 * @returns {string} 规范化后的 URL；输入为空时返回空字符串
 */
export function normalizeServerUrl(url) {
  let u = (url || '').trim()
  if (!u) return ''
  // 缺少协议前缀时自动补全 http://
  if (!/^https?:\/\//i.test(u)) {
    u = 'http://' + u
  }
  // 去掉末尾连续斜杠，避免与接口路径拼接时产生多余 '/'
  return u.replace(/\/+$/, '')
}