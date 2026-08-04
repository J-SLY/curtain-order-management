// ============================================================================
// 商品类型模板接口模块
//
// 封装与后端商品类型模板（/api/template/*）相关的所有 HTTP 请求。
// 模板定义了一类商品的名称、是否使用品牌型号及自定义字段。
// ============================================================================

import { request } from './request.js'

/** 查询全部商品类型模板 */
export const listTemplates = () => request({ url: '/api/template/list' })

/** 新增或更新商品类型模板 */
export const saveTemplate = (data) =>
  request({ url: '/api/template/save', method: 'POST', data })

/** 删除指定类型的模板 */
export const deleteTemplate = (type) =>
  request({ url: '/api/template/delete', method: 'POST', data: { type } })