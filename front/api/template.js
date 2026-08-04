import { request } from './request.js'

export const listTemplates = () => request({ url: '/api/template/list' })

export const saveTemplate = (data) =>
  request({ url: '/api/template/save', method: 'POST', data })

export const deleteTemplate = (type) =>
  request({ url: '/api/template/delete', method: 'POST', data: { type } })
