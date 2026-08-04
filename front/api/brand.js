import { request } from './request.js'

export const newBrand = (type, brand, model) =>
  request({ url: '/api/brand/new', method: 'POST', data: { type, brand, model } })

export const deleteBrand = (type, brand, model) =>
  request({ url: '/api/brand/delete', method: 'POST', data: { type, brand, model } })

export const listBrands = () => request({ url: '/api/brand/list' })
