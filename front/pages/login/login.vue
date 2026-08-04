<!-- ======================================================================
  登录设置页
  功能：
    - 填写服务器地址与 API Token
    - 保存后进入系统（订单首页）
    - 支持「连接测试」验证配置是否可用
  说明：地址与 Token 仅保存在本机，没有独立的账号密码体系。
====================================================================== -->
<template>
  <view class="page">
    <!-- 登录卡片 -->
    <view class="login-card">
      <!-- 系统标题 -->
      <view class="logo">窗帘订单管理</view>

      <!-- 服务器地址输入 -->
      <view class="form-row">
        <text class="label">服务器地址</text>
        <input
          v-model="serverUrl"
          class="input"
          placeholder="如：192.168.1.100:21888"
        />
      </view>
      <!-- API Token 输入（密码掩码显示） -->
      <view class="form-row">
        <text class="label">API Token</text>
        <input
          v-model="token"
          class="input"
          password
          placeholder="请输入 X-Api-Token"
        />
      </view>

      <!-- 登录 / 连接测试按钮 -->
      <button class="btn primary" type="primary" @tap="login">登录</button>
      <button class="btn ghost" @tap="test">连接测试</button>

      <!-- 提示说明 -->
      <view class="hint">提示：服务器地址与 Token 仅保存在本机</view>
    </view>
  </view>
</template>

<script setup>
// 引入 Vue 响应式 API
import { ref } from 'vue'
// 服务器地址配置写入
import { setServerUrl } from '../../common/config.js'
// Token 写入
import { setToken } from '../../common/util.js'
// 查询并刷新当前 Token 的权限
import { refreshMe } from '../../api/token.js'

// 表单输入：服务器地址与 Token
const serverUrl = ref('')
const token = ref('')

/**
 * 校验并保存配置到本地。
 * 若地址或 Token 为空则提示并返回 false；否则保存并返回 true。
 * @returns {boolean} 是否保存成功
 */
function save() {
  if (!serverUrl.value.trim() || !token.value.trim()) {
    uni.showToast({ title: '服务器地址和 Token 不能为空', icon: 'none' })
    return false
  }
  setServerUrl(serverUrl.value)
  setToken(token.value)
  return true
}

/** 登录：保存配置、刷新权限并进入订单首页 */
async function login() {
  if (!save()) return
  try {
    await refreshMe()
  } catch (e) {
    // 权限刷新失败不阻塞登录，进入后由各接口自行鉴权
  }
  uni.reLaunch({ url: '/pages/index/index' })
}

/** 连接测试：保存配置后调用轻量接口验证连通性（不跳转） */
async function test() {
  if (!save()) return
  try {
    await refreshMe()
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
/* 登录卡片 */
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
/* 表单行 */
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