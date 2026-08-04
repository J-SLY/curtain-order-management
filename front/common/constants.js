// 订单状态：英文枚举 -> 中文
export const ORDER_STATUS = {
  Pending: '待处理',
  Producing: '制作中',
  Shipped: '已发货',
  Completed: '已完成'
}

// 状态标签颜色
export const STATUS_COLOR = {
  Pending: '#f5a623',
  Producing: '#4a90d9',
  Shipped: '#9013fe',
  Completed: '#7ed321'
}

export const STATUS_KEYS = Object.keys(ORDER_STATUS)
