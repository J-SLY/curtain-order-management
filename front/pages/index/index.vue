<template>
  <view class="page">
    <view class="filter">
      <scroll-view scroll-x class="tabs" :show-scrollbar="false">
        <view
          v-for="(item, index) in filterTabs"
          :key="index"
          class="tab"
          :class="{ active: currentTab === index }"
          @tap="switchTab(index)"
        >
          {{ item.label }}
        </view>
      </scroll-view>
      <view class="search">
        <input
          v-model="keyword"
          class="search-input"
          placeholder="搜索订单号 / 客户姓名"
          confirm-type="search"
          @confirm="refresh"
        />
        <view class="search-btn" @tap="refresh">搜索</view>
      </view>
    </view>

    <view v-if="loading" class="loading">加载中...</view>
    <view v-else-if="filteredOrders.length === 0" class="empty">暂无订单</view>
    <view v-else class="list">
      <view
        v-for="order in filteredOrders"
        :key="order.id"
        class="card"
        @tap="goDetail(order.id)"
      >
        <view class="card-head">
          <text class="order-id">{{ order.id }}</text>
          <text class="status" :style="{ color: statusColor(order.status) }">
            {{ statusLabel(order.status) }}
          </text>
        </view>
        <view class="card-body">
          <view class="row">
            <text class="label">客户</text>
            <text class="value">{{ order.customer.name || '-' }}</text>
          </view>
          <view class="row">
            <text class="label">电话</text>
            <text class="value">{{ order.customer.phone || '-' }}</text>
          </view>
          <view class="row">
            <text class="label">日期</text>
            <text class="value">{{ order.time }}</text>
          </view>
        </view>
        <view class="card-foot">
          <text class="price">¥{{ money(order.price) }}</text>
          <text class="profit" :class="order.profit < 0 ? 'loss' : 'gain'">
            利润 {{ money(order.profit) }}
          </text>
        </view>
      </view>
    </view>

    <view class="fab" @tap="goEdit">＋</view>
  </view>
</template>

<script setup>
import { ref, computed } from 'vue'
import { onShow, onPullDownRefresh } from '@dcloudio/uni-app'
import { listOrders } from '../../api/order.js'
import { ORDER_STATUS, STATUS_COLOR } from '../../common/constants.js'
import { formatMoney } from '../../common/util.js'

const allOrders = ref([])
const loading = ref(false)
const currentTab = ref(0)
const keyword = ref('')

const filterTabs = [
  { label: '全部', value: '' },
  { label: '待处理', value: 'Pending' },
  { label: '制作中', value: 'Producing' },
  { label: '已发货', value: 'Shipped' },
  { label: '已完成', value: 'Completed' }
]

const filteredOrders = computed(() => {
  let list = allOrders.value
  const status = filterTabs[currentTab.value].value
  if (status) {
    list = list.filter((o) => o.status === status)
  }
  const kw = keyword.value.trim()
  if (kw) {
    list = list.filter(
      (o) =>
        (o.id && o.id.includes(kw)) ||
        (o.customer && o.customer.name && o.customer.name.includes(kw))
    )
  }
  return list
})

const statusLabel = (s) => ORDER_STATUS[s] || s
const statusColor = (s) => STATUS_COLOR[s] || '#666666'
const money = (n) => formatMoney(n)

async function load() {
  loading.value = true
  try {
    allOrders.value = await listOrders()
  } catch (e) {
    // 错误提示已在 request 中统一处理
  } finally {
    loading.value = false
  }
}

function switchTab(i) {
  currentTab.value = i
}

function refresh() {
  load()
}

function goDetail(id) {
  uni.navigateTo({
    url: '/pages/order/detail/detail?id=' + encodeURIComponent(id)
  })
}

function goEdit() {
  uni.navigateTo({ url: '/pages/order/edit/edit' })
}

onShow(() => {
  load()
})

onPullDownRefresh(() => {
  load().then(() => uni.stopPullDownRefresh())
})
</script>

<style lang="scss" scoped>
.page {
  padding-bottom: 140rpx;
}
.filter {
  position: sticky;
  top: 0;
  z-index: 10;
  background: $bg-color;
  padding: 16rpx 24rpx 8rpx;
}
.tabs {
  white-space: nowrap;
}
.tab {
  display: inline-block;
  padding: 10rpx 28rpx;
  margin-right: 16rpx;
  border-radius: 999rpx;
  background: #fff;
  color: $text-secondary;
  font-size: 26rpx;
}
.tab.active {
  background: $primary-color;
  color: #fff;
}
.search {
  display: flex;
  align-items: center;
  margin-top: 16rpx;
}
.search-input {
  flex: 1;
  height: 68rpx;
  background: #fff;
  border-radius: 8rpx;
  padding: 0 20rpx;
  font-size: 26rpx;
}
.search-btn {
  margin-left: 16rpx;
  padding: 0 28rpx;
  height: 68rpx;
  line-height: 68rpx;
  background: $primary-color;
  color: #fff;
  border-radius: 8rpx;
  font-size: 26rpx;
}
.loading,
.empty {
  text-align: center;
  color: $text-secondary;
  padding: 80rpx 0;
  font-size: 26rpx;
}
.list {
  padding: 8rpx 24rpx;
}
.card {
  background: #fff;
  border-radius: $card-radius;
  padding: 24rpx;
  margin-bottom: 20rpx;
}
.card-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-bottom: 2rpx solid $border-color;
  padding-bottom: 16rpx;
}
.order-id {
  font-size: 32rpx;
  font-weight: bold;
  color: $primary-color;
}
.status {
  font-size: 26rpx;
}
.card-body {
  padding: 12rpx 0;
}
.row {
  display: flex;
  padding: 6rpx 0;
}
.row .label {
  width: 100rpx;
  color: $text-secondary;
  font-size: 24rpx;
}
.row .value {
  flex: 1;
  font-size: 24rpx;
}
.card-foot {
  display: flex;
  justify-content: space-between;
  align-items: center;
  border-top: 2rpx solid $border-color;
  padding-top: 16rpx;
}
.price {
  font-size: 32rpx;
  font-weight: bold;
  color: $danger-color;
}
.profit {
  font-size: 24rpx;
}
.profit.gain {
  color: $success-color;
}
.profit.loss {
  color: $danger-color;
}
.fab {
  position: fixed;
  right: 40rpx;
  bottom: 120rpx;
  width: 100rpx;
  height: 100rpx;
  border-radius: 50%;
  background: $primary-color;
  color: #fff;
  font-size: 56rpx;
  text-align: center;
  line-height: 96rpx;
  box-shadow: 0 8rpx 24rpx rgba(43, 108, 176, 0.4);
  z-index: 20;
}
</style>
