<template>
  <view class="page">
    <view class="card">
      <view class="title">服务器配置</view>
      <view class="form-row">
        <text class="label">服务器地址</text>
        <input
          v-model="serverUrl"
          class="input"
          placeholder="如：192.168.1.100:21888"
        />
      </view>
      <view class="form-row">
        <text class="label">API Token</text>
        <input v-model="token" class="input" placeholder="请输入 X-Api-Token" />
      </view>
      <view class="btn-row">
        <button class="btn primary" type="primary" @tap="save">保存</button>
        <button class="btn ghost" @tap="test">连接测试</button>
      </view>
      <view class="hint">
        管理员 Token 可访问全部功能；子 Token 仅可访问订单/字典
      </view>
    </view>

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

    <view class="card">
      <button class="btn danger" @tap="logout">清空配置并退出</button>
    </view>

    <view class="version">v1.0.0</view>
  </view>
</template>

<script setup>
import { ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
import { getServerUrl, setServerUrl } from '../../common/config.js'
import { getToken, setToken, clearToken } from '../../common/util.js'
import { getNextOrderId } from '../../api/order.js'

const serverUrl = ref('')
const token = ref('')
const displayServer = ref('')
const maskedToken = ref('')

function maskToken(t) {
  if (!t) return '（未设置）'
  if (t.length <= 8) return t
  return t.slice(0, 4) + '****' + t.slice(-4)
}

function load() {
  serverUrl.value = getServerUrl().replace(/^https?:\/\//i, '')
  token.value = getToken()
  displayServer.value = getServerUrl()
  maskedToken.value = maskToken(token.value)
}

function save() {
  if (!serverUrl.value.trim() || !token.value.trim()) {
    uni.showToast({ title: '服务器地址和 Token 不能为空', icon: 'none' })
    return
  }
  setServerUrl(serverUrl.value)
  setToken(token.value)
  load()
  uni.showToast({ title: '已保存', icon: 'success' })
}

async function test() {
  if (!serverUrl.value.trim() || !token.value.trim()) {
    uni.showToast({ title: '请先填写服务器地址和 Token', icon: 'none' })
    return
  }
  setServerUrl(serverUrl.value)
  setToken(token.value)
  try {
    await getNextOrderId()
    uni.showToast({ title: '连接成功', icon: 'success' })
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

function logout() {
  uni.showModal({
    title: '确认退出',
    content: '将清空服务器配置与 Token',
    success: (r) => {
      if (!r.confirm) return
      clearToken()
      uni.removeStorageSync('serverBaseUrl')
      uni.reLaunch({ url: '/pages/login/login' })
    }
  })
}

onShow(() => {
  load()
})
</script>

<style lang="scss" scoped>
.page {
  padding: 24rpx 24rpx;
}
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
