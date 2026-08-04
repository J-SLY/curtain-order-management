// ============================================================================
// 订单接口模块
//
// 封装与后端订单（/api/order/*）相关的所有 HTTP 请求。
// ============================================================================

import { request } from './request.js'

/** 获取下一个自动订单编号 */
export const getNextOrderId = () => request({ url: '/api/order/next_id' })

/** 新建订单 */
export const createOrder = (data) =>
  request({ url: '/api/order/new', method: 'POST', data })

/** 更新订单 */
export const editOrder = (data) =>
  request({ url: '/api/order/edit', method: 'POST', data })

/** 修改订单状态 */
export const setOrderStatus = (id, status) =>
  request({ url: '/api/order/status', method: 'POST', data: { id, status } })

/** 删除订单 */
export const deleteOrder = (id) =>
  request({ url: '/api/order/delete', method: 'POST', data: { id } })

/** 查询单个订单（id 做 URL 编码以兼容特殊字符） */
export const getOrder = (id) =>
  request({ url: '/api/order/get/' + encodeURIComponent(id) })

/** 查询全部订单 */
export const listOrders = () => request({ url: '/api/order/list' })