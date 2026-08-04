// ============================================================================
// Token 管理接口模块
//
// 封装与后端 Token 管理（/api/token/*）相关的所有 HTTP 请求。
// 说明：签发/吊销/列表需要 token:issue / token:revoke / token:list 权限；
//       查询自身（/api/token/me）任意有效 Token 均可访问。
// ============================================================================

import { request } from './request.js'
import { setPermissions } from '../common/util.js'

/** 签发子 Token（需要 token:issue 权限） */
export const issueToken = (data) =>
  request({ url: '/api/token/issue', method: 'POST', data })

/** 吊销子 Token（需要 token:revoke 权限） */
export const revokeToken = (token) =>
  request({ url: '/api/token/revoke', method: 'POST', data: { token } })

/** 列出有效子 Token（需要 token:list 权限） */
export const listTokens = () =>
  request({ url: '/api/token/list', redirectOn401: false })

/** 查询当前 Token 自身的信息（is_admin + permissions，任意有效 Token 可访问） */
export const getMe = () =>
  request({ url: '/api/token/me', redirectOn401: false })

/**
 * 查询当前 Token 权限并写入本地存储。
 * 登录/连接测试/应用启动时调用，用于前端判断登录级别与渲染入口。
 */
export const refreshMe = async () => {
  const me = await getMe()
  setPermissions(me.permissions || [])
  return me
}
