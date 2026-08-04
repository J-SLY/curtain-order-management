<!-- ======================================================================
  订单详情页
  功能：
    - 展示订单概要（编号、状态、日期、备注）
    - 展示客户信息与金额明细
    - 展示商品列表（兼容新版 Good 与旧版 Curtain 结构）
    - 支持：修改状态、编辑订单、复制订单号、删除订单
====================================================================== -->
<template>
  <view class="page">
    <!-- 加载中 / 空态 -->
    <view v-if="loading" class="loading">加载中...</view>
    <view v-else-if="!order" class="empty">订单不存在</view>

    <block v-else>
      <!-- 订单概要卡片 -->
      <view class="card head-card">
        <view class="head-top">
          <text class="order-id">{{ order.id }}</text>
          <!-- 状态标签：点击可唤起修改状态菜单 -->
          <text class="status" :style="{ color: statusColor }" @tap="changeStatus">
            {{ statusLabel }} ▾
          </text>
        </view>
        <view class="info-row">
          <text class="label">下单日期</text>
          <text class="value">{{ order.time }}</text>
        </view>
        <view class="info-row">
          <text class="label">备注</text>
          <text class="value">{{ order.remark || '-' }}</text>
        </view>
      </view>

      <!-- 客户信息卡片 -->
      <view class="card">
        <view class="title">客户信息</view>
        <view class="info-row">
          <text class="label">姓名</text>
          <text class="value">{{ order.customer.name || '-' }}</text>
        </view>
        <view class="info-row">
          <text class="label">电话</text>
          <text class="value">{{ order.customer.phone || '-' }}</text>
        </view>
        <view class="info-row">
          <text class="label">地址</text>
          <text class="value">{{ order.customer.address || '-' }}</text>
        </view>
        <view class="info-row">
          <text class="label">备注</text>
          <text class="value">{{ order.customer.remark || '-' }}</text>
        </view>
      </view>

      <!-- 金额卡片 -->
      <view class="card">
        <view class="title">金额</view>
        <view class="info-row">
          <text class="label">售价</text>
          <text class="value">¥{{ money(order.price) }}</text>
        </view>
        <view class="info-row">
          <text class="label">成本</text>
          <text class="value">¥{{ money(order.cost) }}</text>
        </view>
        <view class="info-row">
          <text class="label">利润</text>
          <!-- 利润：负数为红，非负为绿 -->
          <text class="value" :class="order.profit < 0 ? 'loss' : 'gain'">
            ¥{{ money(order.profit) }}
          </text>
        </view>
      </view>

      <!-- 商品列表卡片 -->
      <view class="card">
        <view class="title">商品（{{ order.goods.length }}）</view>
        <view v-for="(g, idx) in order.goods" :key="idx" class="goods-card">
          <view class="goods-head">
            <text>{{ goodLabel(g) }} #{{ idx + 1 }}</text>
          </view>
          <!-- 商品属性行（品牌/型号/数量/单价/备注/自定义字段） -->
          <view v-for="(row, ridx) in goodRows(g)" :key="ridx" class="info-row">
            <text class="label">{{ row.label }}</text>
            <text class="value">{{ row.value }}</text>
          </view>
        </view>
      </view>

      <!-- 操作按钮区 -->
      <view class="actions">
        <button class="btn edit-btn" @tap="goEdit">编辑订单</button>
        <button class="btn copy-btn" @tap="copyId">复制订单号</button>
        <button class="btn delete-btn" @tap="doDelete">删除订单</button>
      </view>
    </block>
  </view>
</template>

<script setup>
// 引入 Vue 响应式 API 与页面生命周期钩子
import { ref, computed } from 'vue'
import { onLoad } from '@dcloudio/uni-app'
// 订单相关接口
import {
  getOrder,
  setOrderStatus,
  deleteOrder
} from '../../../api/order.js'
// 模板接口：用于把自定义字段 key 映射成中文 label
import { listTemplates } from '../../../api/template.js'
// 订单状态常量
import {
  ORDER_STATUS,
  STATUS_KEYS,
  STATUS_COLOR
} from '../../../common/constants.js'
// 通用工具：金额格式化、复制文本
import { formatMoney, copyText } from '../../../common/util.js'

// 旧版「窗帘」商品字段的中文标签（模板字段不存在时的兜底映射）
const LEGACY_FIELD_LABELS = {
  process: '加工方式',
  height: '高度(m)',
  width: '宽度(m)',
  fabric: '面料',
  brand: '品牌',
  model: '型号',
  quantity: '数量',
  unit_price: '单价',
  remark: '备注'
}

// 订单数据
const order = ref(null)
const loading = ref(false)
// 模板字段 label 映射：key -> 中文名（由模板列表构建）
const labelMap = ref({})

// 订单状态的中文显示与颜色（计算属性）
const statusLabel = computed(() =>
  order.value ? ORDER_STATUS[order.value.status] || order.value.status : ''
)
const statusColor = computed(() =>
  order.value ? STATUS_COLOR[order.value.status] || '#666666' : '#666666'
)

// 金额格式化
const money = (n) => formatMoney(n)

/**
 * 获取字段的中文标签。
 * 优先使用模板中的 label，其次使用旧版映射表，最后原样显示 key。
 */
const fieldLabel = (key) => labelMap.value[key] || LEGACY_FIELD_LABELS[key] || key

/** 商品的显示名称 */
function goodLabel(g) {
  if (g.Curtain) return '窗帘'
  return g.label || g.type_name || '商品'
}

/** 生成新版商品（Good）的属性行列表 */
function goodRows(g) {
  // 旧版 Curtain 商品走独立处理
  if (g.Curtain) return curtainRows(g.Curtain)
  const rows = []
  // 品牌/型号合并展示（都有值时）
  const brandModel = [g.brand, g.model].filter(Boolean).join(' / ')
  if (brandModel) rows.push({ label: '品牌/型号', value: brandModel })
  rows.push({
    label: '数量',
    value: g.quantity != null ? String(g.quantity) : '-'
  })
  rows.push({
    label: '单价',
    value: g.unit_price != null ? '¥' + money(g.unit_price) : '-'
  })
  rows.push({ label: '备注', value: g.remark || '-' })
  // 自定义字段
  const fields = g.fields || {}
  Object.keys(fields).forEach((k) => {
    rows.push({ label: fieldLabel(k), value: String(fields[k]) })
  })
  return rows
}

/** 生成旧版「窗帘」商品（g.Curtain）的属性行列表，兼容历史订单 */
function curtainRows(c) {
  const rows = []
  const brandModel = [c.brand, c.model].filter(Boolean).join(' / ')
  if (brandModel) rows.push({ label: '品牌/型号', value: brandModel })
  rows.push({ label: '数量', value: '-' })
  rows.push({
    label: '单价',
    value: c.unit_price != null ? '¥' + money(c.unit_price) : '-'
  })
  rows.push({ label: '备注', value: c.remark || '-' })
  // 旧版特有字段：仅展示有值的
  ;['process', 'height', 'width', 'fabric'].forEach((k) => {
    if (c[k] != null && c[k] !== '') {
      rows.push({ label: fieldLabel(k), value: String(c[k]) })
    }
  })
  return rows
}

/** 加载模板并构建「字段 key -> 中文 label」映射 */
async function loadLabels() {
  try {
    const list = await listTemplates()
    const m = {}
    list.forEach((t) => {
      ;(t.fields || []).forEach((f) => {
        m[f.key] = f.label
      })
    })
    labelMap.value = m
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

/** 复制订单号 */
function copyId() {
  if (order.value) copyText(order.value.id)
}

/** 跳转到编辑订单页 */
function goEdit() {
  if (!order.value) return
  uni.navigateTo({
    url: '/pages/order/edit/edit?id=' + encodeURIComponent(order.value.id)
  })
}

/** 修改订单状态：弹出操作菜单选择新状态 */
function changeStatus() {
  if (!order.value) return
  uni.showActionSheet({
    itemList: STATUS_KEYS.map((k) => ORDER_STATUS[k]),
    success: async (res) => {
      const status = STATUS_KEYS[res.tapIndex]
      // 未选择或与当前状态相同则忽略
      if (!status || status === order.value.status) return
      try {
        await setOrderStatus(order.value.id, status)
        uni.showToast({ title: '状态已更新', icon: 'success' })
        load(order.value.id)
      } catch (e) {
        // 错误提示已在 request 中统一处理
      }
    }
  })
}

/** 删除订单（带确认弹窗，注明不可恢复） */
function doDelete() {
  if (!order.value) return
  uni.showModal({
    title: '删除订单',
    content: '确定删除订单 ' + order.value.id + ' 吗？此操作不可恢复',
    confirmColor: '#e02e2e',
    success: async (r) => {
      if (!r.confirm) return
      try {
        await deleteOrder(order.value.id)
        uni.showToast({ title: '已删除', icon: 'success' })
        // 删除成功后返回上一页
        setTimeout(() => uni.navigateBack(), 600)
      } catch (e) {
        // 错误提示已在 request 中统一处理
      }
    }
  })
}

/** 加载订单详情 */
async function load(id) {
  loading.value = true
  try {
    order.value = await getOrder(id)
  } catch (e) {
    // 错误提示已在 request 中统一处理
  } finally {
    loading.value = false
  }
}

// 页面加载：从 URL 参数取订单号并加载详情；同时加载字段 label 映射
onLoad((options) => {
  const id = options && options.id
  if (id) {
    load(id)
  }
  loadLabels()
})
</script>

<style lang="scss" scoped>
.page {
  padding: 24rpx;
}
/* 加载中 / 空态 */
.loading,
.empty {
  text-align: center;
  color: $text-secondary;
  padding: 100rpx 0;
  font-size: 26rpx;
}
/* 卡片容器 */
.card {
  background: #fff;
  border-radius: $card-radius;
  padding: 32rpx 24rpx;
  margin-bottom: 24rpx;
}
.title {
  font-size: 30rpx;
  font-weight: bold;
  margin-bottom: 20rpx;
}
.head-top {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20rpx;
}
.order-id {
  font-size: 40rpx;
  font-weight: bold;
  color: $primary-color;
}
.status {
  font-size: 28rpx;
  padding: 4rpx 12rpx;
}
/* 信息展示行 */
.info-row {
  display: flex;
  padding: 8rpx 0;
}
.info-row .label {
  width: 180rpx;
  color: $text-secondary;
  font-size: 26rpx;
}
.info-row .value {
  flex: 1;
  font-size: 26rpx;
  word-break: break-all;
}
/* 单个商品卡片 */
.goods-card {
  border: 2rpx solid $border-color;
  border-radius: 12rpx;
  padding: 20rpx;
  margin-bottom: 20rpx;
}
.goods-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 28rpx;
  font-weight: bold;
  margin-bottom: 12rpx;
}
/* 利润颜色：正绿负红 */
.gain {
  color: $success-color;
}
.loss {
  color: $danger-color;
}
/* 操作按钮区 */
.actions {
  margin-top: 16rpx;
  padding-bottom: 40rpx;
}
.btn {
  border-radius: 10rpx;
  font-size: 30rpx;
  margin-bottom: 20rpx;
}
.edit-btn {
  background: $primary-color;
  color: #fff;
}
.copy-btn {
  background: #fff;
  color: $primary-color;
  border: 2rpx solid $primary-color;
}
.delete-btn {
  background: #fff;
  color: $danger-color;
  border: 2rpx solid $danger-color;
}
</style>