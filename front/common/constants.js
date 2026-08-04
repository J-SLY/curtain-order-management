// ============================================================================
// 业务常量模块
//
// 集中定义订单状态的展示映射与颜色配置，方便全局统一使用与维护。
// ============================================================================

// 订单状态：英文枚举 -> 中文
// （英文枚举与后端 Status 序列化后的字符串保持一致）
export const ORDER_STATUS = {
  Pending: '待处理',
  Producing: '制作中',
  Shipped: '已发货',
  Completed: '已完成'
}

// 状态标签颜色：每个状态对应的显示颜色
export const STATUS_COLOR = {
  Pending: '#f5a623',
  Producing: '#4a90d9',
  Shipped: '#9013fe',
  Completed: '#7ed321'
}

// 全部状态键数组（按定义顺序），用于遍历生成选择器选项等场景
export const STATUS_KEYS = Object.keys(ORDER_STATUS)

// ============================================================================
// 权限定义
//
// 与后端权限标识保持一致，分组展示，方便签发 Token 时勾选。
// ============================================================================

// 权限分组：签发 Token 时的复选框分组结构
export const PERM_GROUPS = [
  {
    name: '订单',
    items: [
      { key: 'order:view', label: '查看订单' },
      { key: 'order:create', label: '新建订单' },
      { key: 'order:edit', label: '修改订单' },
      { key: 'order:status', label: '修改状态' },
      { key: 'order:delete', label: '删除订单' }
    ]
  },
  {
    name: '品牌字典',
    items: [
      { key: 'brand:view', label: '查看字典' },
      { key: 'brand:edit', label: '编辑字典' }
    ]
  },
  {
    name: '商品模板',
    items: [
      { key: 'template:view', label: '查看模板' },
      { key: 'template:edit', label: '编辑模板' }
    ]
  },
  {
    name: 'Token 管理',
    items: [
      { key: 'token:list', label: '查看 Token 列表' },
      { key: 'token:issue', label: '签发 Token' },
      { key: 'token:revoke', label: '吊销 Token' }
    ]
  }
]

// 权限标识 -> 中文名（扁平映射，便于展示徽章）
export const PERM_LABELS = {}
for (const group of PERM_GROUPS) {
  for (const item of group.items) {
    PERM_LABELS[item.key] = item.label
  }
}

// 业务默认权限（签发时默认勾选，不含 Token 管理）
export const BUSINESS_PERMS = [
  'order:view',
  'order:create',
  'order:edit',
  'order:status',
  'order:delete',
  'brand:view',
  'brand:edit',
  'template:view',
  'template:edit'
]

// Token 管理相关权限（任一拥有即视为具备「管理」权限）
export const TOKEN_MANAGE_PERMS = ['token:list', 'token:issue', 'token:revoke']