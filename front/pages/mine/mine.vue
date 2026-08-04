<!-- ======================================================================
  我的页
  功能：
    - 配置服务器地址与 API Token（保存到本地）
    - 连接测试
    - 查看当前生效的配置（服务器 / 打码后的 Token）
    - 清空配置并退出（回到登录页）
====================================================================== -->
<template>
  <view class="page">
    <!-- 配置卡片：填写服务器地址与 Token -->
    <view class="card">
      <view class="title">服务器配置</view>
      <!-- 服务器地址输入 -->
      <view class="form-row">
        <text class="label">服务器地址</text>
        <input
          v-model="serverUrl"
          class="input"
          placeholder="如：192.168.1.100:21888"
        />
      </view>
      <!-- API Token 输入 -->
      <view class="form-row">
        <text class="label">API Token</text>
        <input v-model="token" class="input" placeholder="请输入 X-Api-Token" />
      </view>
      <!-- 保存 / 连接测试按钮 -->
      <view class="btn-row">
        <button class="btn primary" type="primary" @tap="save">保存</button>
        <button class="btn ghost" @tap="test">连接测试</button>
      </view>
      <view class="hint">
        管理员 Token 拥有全部权限；子 Token 按签发时勾选的权限访问相应功能
      </view>
    </view>

    <!-- 当前生效配置卡片 -->
    <view class="card">
      <view class="title">当前配置</view>
      <view class="info-row">
        <text class="label">服务器</text>
        <text class="value">{{ displayServer }}</text>
      </view>
      <view class="info-row">
        <text class="label">Token</text>
        <text class="value">{{ maskedToken }}</text>
      </view>
    </view>

    <!-- 退出卡片 -->
    <view class="card">
      <button class="btn danger" @tap="logout">清空配置并退出</button>
    </view>

    <!-- 版本号 -->
    <view class="version">v1.0.0</view>

    <!-- 底部导航（管理入口按权限渲染） -->
    <tab-bar current="mine" />
  </view>
</template>

<script setup>
// 引入 Vue 响应式 API 与页面生命周期钩子
import { ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
// 底部导航组件
import TabBar from '../../components/tab-bar.vue'
// 服务器地址配置读写
import { getServerUrl, setServerUrl } from '../../common/config.js'
// Token 存取
import { getToken, setToken, clearToken, clearPermissions } from '../../common/util.js'
// 查询并刷新当前 Token 的权限
import { refreshMe } from '../../api/token.js'

// 表单输入：服务器地址（不含协议）与 Token
const serverUrl = ref('')
const token = ref('')
// 展示用：完整服务器地址、打码后的 Token
const displayServer = ref('')
const maskedToken = ref('')

/**
 * 将 Token 打码显示：保留前 4 位与后 4 位，中间用 **** 代替。
 * 未设置或长度不足 8 位时返回相应占位/原文。
 */
function maskToken(t) {
  if (!t) return '（未设置）'
  if (t.length <= 8) return t
  return t.slice(0, 4) + '****' + t.slice(-4)
}

/** 从本地存储读取并展示当前配置 */
function load() {
  // 展示时去掉地址的协议前缀，方便编辑
  serverUrl.value = getServerUrl().replace(/^https?:\/\//i, '')
  token.value = getToken()
  displayServer.value = getServerUrl()
  maskedToken.value = maskToken(token.value)
}

/** 保存服务器地址与 Token 到本地（并尝试刷新权限） */
function save() {
  // 必填校验
  if (!serverUrl.value.trim() || !token.value.trim()) {
    uni.showToast({ title: '服务器地址和 Token 不能为空', icon: 'none' })
    return
  }
  setServerUrl(serverUrl.value)
  setToken(token.value)
  // 保存后尝试拉取新 Token 的权限，用于刷新功能入口
  refreshMe().catch(() => {})
  load()
  uni.showToast({ title: '已保存', icon: 'success' })
}

/** 连接测试：保存配置后调用轻量接口验证连通性 */
async function test() {
  if (!serverUrl.value.trim() || !token.value.trim()) {
    uni.showToast({ title: '请先填写服务器地址和 Token', icon: 'none' })
    return
  }
  // 先保存，保证测试用的是最新配置
  setServerUrl(serverUrl.value)
  setToken(token.value)
  try {
    await refreshMe()
    uni.showToast({ title: '连接成功', icon: 'success' })
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

/** 清空配置并退出（回到登录页） */
function logout() {
  uni.showModal({
    title: '确认退出',
    content: '将清空服务器配置与 Token',
    success: (r) => {
      if (!r.confirm) return
      clearToken()
      clearPermissions()
      uni.removeStorageSync('serverBaseUrl')
      uni.reLaunch({ url: '/pages/login/login' })
    }
  })
}

// 页面每次显示时刷新当前配置展示
onShow(() => {
  load()
})
</script>

<style lang="scss" scoped>
.page {
  padding: 24rpx 24rpx 160rpx; /* 底部预留导航栏空间 */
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
/* 表单行 */
.form-row {
  display: flex;
  align-items: center;
  padding: 16rpx 0;
}
.label {
  width: 180rpx;
  color: $text-secondary;
  font-size: 26rpx;
}
.input {
  flex: 1;
  height: 72rpx;
  line-height: 72rpx;
  background: $bg-color;
  border-radius: 8rpx;
  padding: 0 20rpx;
  font-size: 28rpx;
}
/* 按钮行 */
.btn-row {
  display: flex;
  margin-top: 24rpx;
}
.btn {
  flex: 1;
  margin: 0 12rpx;
  border-radius: 10rpx;
  font-size: 28rpx;
}
.btn.primary {
  flex: 1;
}
.btn.ghost {
  background: #fff;
  color: $primary-color;
  border: 2rpx solid $primary-color;
}
.btn.danger {
  background: $danger-color;
  color: #fff;
}
.hint {
  margin-top: 24rpx;
  color: $text-secondary;
  font-size: 24rpx;
}
/* 配置展示行 */
.info-row {
  display: flex;
  padding: 12rpx 0;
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
.version {
  text-align: center;
  color: $text-secondary;
  font-size: 24rpx;
  margin-top: 24rpx;
}
</style>