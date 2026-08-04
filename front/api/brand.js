// ============================================================================
// 品牌字典接口模块
//
// 封装与后端品牌字典（/api/brand/*）相关的所有 HTTP 请求。
// 品牌字典用于管理「商品类型 -> 品牌 -> 型号」的三级数据。
// ============================================================================

import { request } from './request.js'

/** 新增品牌型号 */
export const newBrand = (type, brand, model) =>
  request({ url: '/api/brand/new', method: 'POST', data: { type, brand, model } })

/** 删除品牌型号 */
export const deleteBrand = (type, brand, model) =>
  request({ url: '/api/brand/delete', method: 'POST', data: { type, brand, model } })

/** 查询全部品牌（按品牌分组，返回 BrandGroup 数组） */
export const listBrands = () => request({ url: '/api/brand/list' })