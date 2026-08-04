import { request } from './request.js'

export const issueToken = (data) =>
  request({ url: '/api/token/issue', method: 'POST', data })

export const revokeToken = (token) =>
  request({ url: '/api/token/revoke', method: 'POST', data: { token } })

// 列表接口用 redirectOn401:false，由页面自行判断是否为管理员权限
export const listTokens = () =>
  request({ url: '/api/token/list', redirectOn401: false })
