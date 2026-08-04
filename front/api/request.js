import { getServerUrl } from '../common/config.js'
import { getToken } from '../common/util.js'

export function request({ url, method = 'GET', data = {}, showError = true, redirectOn401 = true }) {
  const serverUrl = getServerUrl()
  const token = getToken()

  return new Promise((resolve, reject) => {
    uni.request({
      url: serverUrl + url,
      method,
      data,
      header: {
        'Content-Type': 'application/json',
        'X-Api-Token': token
      },
      timeout: 15000,
      success: (res) => {
        if (res.statusCode >= 200 && res.statusCode < 300) {
          resolve(res.data)
          return
        }
        const msg = (res.data && res.data.error) || '请求失败'
        if (showError) {
          uni.showToast({ title: msg, icon: 'none' })
        }
        if (res.statusCode === 401 && redirectOn401) {
          setTimeout(() => {
            uni.reLaunch({ url: '/pages/login/login' })
          }, 800)
        }
        reject({ statusCode: res.statusCode, data: res.data })
      },
      fail: (err) => {
        if (showError) {
          uni.showToast({ title: '网络请求失败，请检查服务器地址', icon: 'none' })
        }
        reject(err)
      }
    })
  })
}
