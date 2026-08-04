<!-- ======================================================================
  订单列表页（首页）
  功能：
    - 按订单状态筛选（全部/待处理/制作中/已发货/已完成）
    - 按订单号 / 客户姓名关键词搜索
    - 展示订单卡片，点击进入详情
    - 右下角悬浮按钮跳转新建订单
====================================================================== -->
<template>
  <view class="page">
    <!-- 顶部筛选区：状态标签 + 搜索框 -->
    <view class="filter">
      <!-- 横向滑动的状态筛选标签 -->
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
      <!-- 搜索区：输入关键词，回车或点搜索按钮触发刷新 -->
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

    <!-- 列表内容：加载中 / 空态 / 订单卡片列表 -->
    <view v-if="loading" class="loading">加载中...</view>
    <view v-else-if="filteredOrders.length === 0" class="empty">暂无订单</view>
    <view v-else class="list">
      <view
        v-for="order in filteredOrders"
        :key="order.id"
        class="card"
        @tap="goDetail(order.id)"
      >
        <!-- 卡片头部：订单号 + 状态 -->
        <view class="card-head">
          <text class="order-id">{{ order.id }}</text>
          <text class="status" :style="{ color: statusColor(order.status) }">
            {{ statusLabel(order.status) }}
          </text>
        </view>
        <!-- 卡片主体：客户 / 电话 / 日期 -->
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
        <!-- 卡片底部：售价 + 利润 -->
        <view class="card-foot">
          <text class="price">¥{{ money(order.price) }}</text>
          <text class="profit" :class="order.profit < 0 ? 'loss' : 'gain'">
            利润 {{ money(order.profit) }}
          </text>
        </view>
      </view>
    </view>

    <!-- 悬浮「新建订单」按钮 -->
    <view class="fab" @tap="goEdit">＋</view>

    <!-- 底部导航（管理入口按权限渲染） -->
    <tab-bar current="index" />
  </view>
</template>

<script setup>
// 引入 Vue 响应式 API 与页面生命周期钩子
import { ref, computed } from 'vue'
import { onLoad, onShow, onPullDownRefresh } from '@dcloudio/uni-app'
// 底部导航组件
import TabBar from '../../components/tab-bar.vue'
import { listOrders } from '../../api/order.js'
import { ORDER_STATUS, STATUS_COLOR } from '../../common/constants.js'
import { formatMoney, getToken } from '../../common/util.js'

// 全部订单数据（从后端一次拉取后在前端过滤）
const allOrders = ref([])
// 是否正在加载
const loading = ref(false)
// 当前选中的状态标签索引
const currentTab = ref(0)
// 搜索关键词
const keyword = ref('')

// 状态筛选标签配置：label 为显示名，value 为对应状态枚举（空字符串表示全部）
const filterTabs = [
  { label: '全部', value: '' },
  { label: '待处理', value: 'Pending' },
  { label: '制作中', value: 'Producing' },
  { label: '已发货', value: 'Shipped' },
  { label: '已完成', value: 'Completed' }
]

// 过滤后的订单列表（计算属性）：先按状态筛选，再按关键词（订单号/客户名）筛选
const filteredOrders = computed(() => {
  let list = allOrders.value
  const status = filterTabs[currentTab.value].value
  // 1. 按状态过滤
  if (status) {
    list = list.filter((o) => o.status === status)
  }
  // 2. 按关键词过滤（订单号或客户姓名包含关键词）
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

// 状态枚举 -> 中文显示
const statusLabel = (s) => ORDER_STATUS[s] || s
// 状态枚举 -> 颜色
const statusColor = (s) => STATUS_COLOR[s] || '#666666'
// 金额格式化
const money = (n) => formatMoney(n)

/** 拉取订单列表 */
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

/** 切换状态筛选标签 */
function switchTab(i) {
  currentTab.value = i
}

/** 刷新列表 */
function refresh() {
  load()
}

/** 跳转到订单详情页 */
function goDetail(id) {
  uni.navigateTo({
    url: '/pages/order/detail/detail?id=' + encodeURIComponent(id)
  })
}

/** 跳转到新建订单页 */
function goEdit() {
  uni.navigateTo({ url: '/pages/order/edit/edit' })
}

// 页面每次显示时重新加载数据（保证从其他页面返回后数据是最新的）
onShow(() => {
  load()
})

// 首页作为登录中转页：App 启动（onLaunch）阶段同步 reLaunch 在 App 端存在黑屏/白屏兼容问题，
// 因此将登录态判断移到首页 onLoad——此时页面框架已就绪，跳转安全。
onLoad(() => {
  if (!getToken()) {
    uni.reLaunch({ url: '/pages/login/login' })
  }
})

// 下拉刷新时重新加载
onPullDownRefresh(() => {
  load().then(() => uni.stopPullDownRefresh())
})
</script>

<style lang="scss" scoped>
.page {
  padding-bottom: 200rpx; /* 预留底部导航与悬浮按钮空间 */
}
/* 筛选区：吸顶展示 */
.filter {
  position: sticky;
  top: 0;
  z-index: 10;
  background: $bg-color;
  padding: 16rpx 24rpx 8rpx;
}
/* 标签横向滚动容器 */
.tabs {
  white-space: nowrap;
}
/* 单个状态标签 */
.tab {
  display: inline-block;
  padding: 10rpx 28rpx;
  margin-right: 16rpx;
  border-radius: 999rpx;
  background: #fff;
  color: $text-secondary;
  font-size: 26rpx;
}
/* 选中态标签 */
.tab.active {
  background: $primary-color;
  color: #fff;
}
/* 搜索行 */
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
/* 加载中 / 空态 */
.loading,
.empty {
  text-align: center;
  color: $text-secondary;
  padding: 80rpx 0;
  font-size: 26rpx;
}
/* 订单列表 */
.list {
  padding: 8rpx 24rpx;
}
/* 订单卡片 */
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
/* 正利润（绿）/ 负利润（红） */
.profit.gain {
  color: $success-color;
}
.profit.loss {
  color: $danger-color;
}
/* 悬浮「新建」按钮 */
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