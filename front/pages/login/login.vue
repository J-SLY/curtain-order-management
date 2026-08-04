<template>
  <view class="page">
    <view class="login-card">
      <view class="logo">窗帘订单管理</view>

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
        <input
          v-model="token"
          class="input"
          password
          placeholder="请输入 X-Api-Token"
        />
      </view>

      <button class="btn primary" type="primary" @tap="login">登录</button>
      <button class="btn ghost" @tap="test">连接测试</button>

      <view class="hint">提示：服务器地址与 Token 仅保存在本机</view>
    </view>
  </view>
</template>

<script setup>
import { ref } from 'vue'
import { setServerUrl } from '../../common/config.js'
import { setToken } from '../../common/util.js'
import { getNextOrderId } from '../../api/order.js'

const serverUrl = ref('')
const token = ref('')

function save() {
  if (!serverUrl.value.trim() || !token.value.trim()) {
    uni.showToast({ title: '服务器地址和 Token 不能为空', icon: 'none' })
    return false
  }
  setServerUrl(serverUrl.value)
  setToken(token.value)
  return true
}

function login() {
  if (!save()) return
  uni.reLaunch({ url: '/pages/index/index' })
}

async function test() {
  if (!save()) return
  try {
    await getNextOrderId()
    uni.showToast({ title: '连接成功', icon: 'success' })
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}
</script>

<style lang="scss" scoped>
.page {
  padding: 60rpx 32rpx;
}
.login-card {
  background: #fff;
  border-radius: $card-radius;
  padding: 48rpx 32rpx;
  box-shadow: 0 4rpx 16rpx rgba(0, 0, 0, 0.06);
}
.logo {
  font-size: 44rpx;
  font-weight: bold;
  color: $primary-color;
  text-align: center;
  margin-bottom: 48rpx;
}
.form-row {
  display: flex;
  align-items: center;
  padding: 20rpx 0;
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
.btn {
  margin-top: 32rpx;
  border-radius: 10rpx;
  font-size: 30rpx;
}
.btn.ghost {
  background: #fff;
  color: $primary-color;
  border: 2rpx solid $primary-color;
  margin-top: 20rpx;
}
.hint {
  margin-top: 32rpx;
  text-align: center;
  color: $text-secondary;
  font-size: 24rpx;
}
</style>
