<!-- ======================================================================
  底部导航组件
  功能：
    - 提供 订单 / 字典 / [管理] / 我的 四个底部入口
    - 「管理」入口仅在当前 Token 拥有任一 Token 管理权限时渲染
      （无管理权限的 Token 不显示管理界面入口）
 用法：在四个主页面（index / catalog / token / mine）中引入，
      通过 current 属性标识当前所在页面。
====================================================================== -->
<template>
  <view class="tab-bar">
    <view
      v-for="item in items"
      :key="item.path"
      class="tab-item"
      :class="{ active: current === item.key }"
      @tap="go(item)"
    >
      <text class="tab-text">{{ item.label }}</text>
    </view>
  </view>
</template>

<script setup>
import { computed } from 'vue'
import { hasTokenManage } from '../common/util.js'

// 当前所在页面的 key（由父页面传入，如 'index'）
const props = defineProps({
  current: { type: String, required: true }
})

// 基础导航项：订单 / 字典 / 我的
const baseItems = [
  { key: 'index', label: '订单', path: '/pages/index/index' },
  { key: 'catalog', label: '字典', path: '/pages/catalog/catalog' },
  { key: 'mine', label: '我的', path: '/pages/mine/mine' }
]

// 计算导航项：根据权限动态插入「管理」入口
const items = computed(() => {
  const list = [baseItems[0], baseItems[1]]
  // 仅拥有 Token 管理权限时渲染「管理」入口
  if (hasTokenManage()) {
    list.push({ key: 'token', label: '管理', path: '/pages/token/token' })
  }
  list.push(baseItems[2])
  return list
})

/** 切换到目标页面（reLaunch 保证只保留目标页面栈，行为类似 tabBar 切换） */
function go(item) {
  if (item.key === props.current) return
  uni.reLaunch({ url: item.path })
}
</script>

<style lang="scss" scoped>
.tab-bar {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  height: 100rpx;
  padding-bottom: env(safe-area-inset-bottom);
  display: flex;
  background: #fff;
  border-top: 2rpx solid $border-color;
  z-index: 100;
}
.tab-item {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 26rpx;
  color: $text-secondary;
}
.tab-item.active {
  color: $primary-color;
  font-weight: bold;
}
</style>
