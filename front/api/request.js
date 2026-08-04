// ============================================================================
// 网络请求封装模块
//
// 对 uni.request 做统一封装，集中处理：
//   - 服务器地址拼接（使用本地配置的地址）
//   - 自动携带认证 Token（X-Api-Token 请求头）
//   - 统一错误提示（Toast）
//   - 401 未授权时自动跳转回登录页
//   - 403 权限不足时仅提示，不跳转（Token 有效但缺少权限）
// 所有业务接口均应通过本封装发起请求，避免重复代码。
// ============================================================================

import { getServerUrl } from '../common/config.js'
import { getToken } from '../common/util.js'

/**
 * 发起一次 HTTP 请求。
 *
 * @param {Object} options - 请求配置
 * @param {string} options.url - 接口路径（相对路径，如 /api/order/list）
 * @param {string} [options.method='GET'] - 请求方法
 * @param {Object} [options.data={}] - 请求体数据
 * @param {boolean} [options.showError=true] - 是否自动弹出错误提示
 * @param {boolean} [options.redirectOn401=true] - 401 时是否自动跳转登录页
 * @returns {Promise<any>} 成功时 resolve 返回响应数据（res.data）
 */
export function request({ url, method = 'GET', data = {}, showError = true, redirectOn401 = true }) {
  // 从本地配置读取服务器地址，并读取已保存的 Token
  const serverUrl = getServerUrl()
  const token = getToken()

  return new Promise((resolve, reject) => {
    uni.request({
      // 拼接完整请求地址
      url: serverUrl + url,
      method,
      data,
      header: {
        // 以 JSON 格式提交，并携带认证 Token
        'Content-Type': 'application/json',
        'X-Api-Token': token
      },
      timeout: 15000,
      success: (res) => {
        // 2xx 视为成功，直接返回响应体
        if (res.statusCode >= 200 && res.statusCode < 300) {
          resolve(res.data)
          return
        }
        // 非 2xx：提取后端返回的错误信息并提示
        const msg = (res.data && res.data.error) || '请求失败'
        if (showError) {
          uni.showToast({ title: msg, icon: 'none' })
        }
        // 401 未授权：延迟跳转到登录页重新输入 Token
        if (res.statusCode === 401 && redirectOn401) {
          setTimeout(() => {
            uni.reLaunch({ url: '/pages/login/login' })
          }, 800)
        }
        // 403 无权限：Token 有效但缺少权限，仅提示，不跳转
        reject({ statusCode: res.statusCode, data: res.data })
      },
      fail: (err) => {
        // 网络层失败（如无法连接服务器）
        if (showError) {
          uni.showToast({ title: '网络请求失败，请检查服务器地址', icon: 'none' })
        }
        reject(err)
      }
    })
  })
}