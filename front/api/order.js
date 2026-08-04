import { request } from './request.js'

export const getNextOrderId = () => request({ url: '/api/order/next_id' })

export const createOrder = (data) =>
  request({ url: '/api/order/new', method: 'POST', data })

export const editOrder = (data) =>
  request({ url: '/api/order/edit', method: 'POST', data })

export const setOrderStatus = (id, status) =>
  request({ url: '/api/order/status', method: 'POST', data: { id, status } })

export const deleteOrder = (id) =>
  request({ url: '/api/order/delete', method: 'POST', data: { id } })

export const getOrder = (id) =>
  request({ url: '/api/order/get/' + encodeURIComponent(id) })

export const listOrders = () => request({ url: '/api/order/list' })
