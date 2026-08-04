<template>
  <view class="page">
    <view v-if="noPermission" class="no-perm">
      <text>当前 Token 无管理员权限，无法管理子 Token</text>
      <text class="hint">请使用 ADMIN_TOKEN 登录后重试</text>
    </view>

    <block v-else>
      <view class="issue-card">
        <view class="title">签发子 Token</view>
        <view class="form-row">
          <input
            v-model="expiresIn"
            class="input"
            type="number"
            placeholder="有效期（秒），留空为永不过期"
          />
        </view>
        <view class="form-row">
          <input v-model="remark" class="input" placeholder="备注，如：前台收银" />
        </view>
        <button class="btn" type="primary" @tap="issue">签发</button>
      </view>

      <view v-if="issuedToken" class="issued-card">
        <view class="issued-head">
          <text class="title">新签发的 Token</text>
          <text class="link" @tap="copyIssued">复制</text>
        </view>
        <text class="issued-token">{{ issuedToken }}</text>
      </view>

      <view class="list-title">有效子 Token（{{ tokens.length }}）</view>
      <view v-if="loading" class="loading">加载中...</view>
      <view v-else-if="tokens.length === 0" class="empty">暂无子 Token</view>
      <view v-else class="token-list">
        <view v-for="t in tokens" :key="t.token" class="token-card">
          <view class="token-head">
            <text class="token-val">{{ maskToken(t.token) }}</text>
            <text class="link" @tap="copyToken(t.token)">复制</text>
            <text class="revoke" @tap="doRevoke(t)">吊销</text>
          </view>
          <view class="token-meta">备注：{{ t.remark || '-' }}</view>
          <view class="token-meta">签发：{{ formatTimestamp(t.created_at) }}</view>
          <view class="token-meta">过期：{{ formatTimestamp(t.expires_at) }}</view>
        </view>
      </view>
    </block>
  </view>
</template>

<script setup>
import { ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
import { listTokens, issueToken, revokeToken } from '../../api/token.js'
import { formatTimestamp, copyText } from '../../common/util.js'

const noPermission = ref(false)
const tokens = ref([])
const loading = ref(false)
const expiresIn = ref('')
const remark = ref('')
const issuedToken = ref('')

async function load() {
  loading.value = true
  try {
    tokens.value = await listTokens()
    noPermission.value = false
  } catch (e) {
    if (e && e.statusCode === 401) {
      noPermission.value = true
    }
  } finally {
    loading.value = false
  }
}

async function issue() {
  const data = {}
  if (expiresIn.value !== '' && expiresIn.value !== null) {
    const n = parseInt(expiresIn.value, 10)
    if (isNaN(n) || n <= 0) {
      uni.showToast({ title: '有效期需为正整数', icon: 'none' })
      return
    }
    data.expires_in = n
  }
  if (remark.value.trim()) {
    data.remark = remark.value.trim()
  }
  try {
    const res = await issueToken(data)
    issuedToken.value = res.token
    expiresIn.value = ''
    remark.value = ''
    load()
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

function maskToken(t) {
  if (!t) return ''
  if (t.length <= 8) return t
  return t.slice(0, 4) + '****' + t.slice(-4)
}

function copyToken(t) {
  copyText(t)
}

function copyIssued() {
  if (issuedToken.value) copyText(issuedToken.value)
}

function doRevoke(t) {
  uni.showModal({
    title: '吊销 Token',
    content: '确定吊销 ' + maskToken(t.token) + ' 吗？此操作不可恢复',
    success: async (r) => {
      if (!r.confirm) return
      try {
        await revokeToken(t.token)
        uni.showToast({ title: '已吊销', icon: 'success' })
        load()
      } catch (e) {
        // 错误提示已在 request 中统一处理
      }
    }
  })
}

onShow(() => {
  load()
})
</script>

<style lang="scss" scoped>
.page {
  padding: 24rpx;
}
.no-perm {
  background: #fff;
  border-radius: $card-radius;
  padding: 80rpx 32rpx;
  text-align: center;
  color: $text-secondary;
  font-size: 28rpx;
  margin-top: 80rpx;
}
.no-perm .hint {
  display: block;
  margin-top: 16rpx;
  font-size: 24rpx;
}
.issue-card {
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
  padding: 12rpx 0;
}
.input {
  height: 72rpx;
  line-height: 72rpx;
  background: $bg-color;
  border-radius: 8rpx;
  padding: 0 20rpx;
  font-size: 28rpx;
}
.btn {
  margin-top: 20rpx;
  border-radius: 10rpx;
  font-size: 28rpx;
}
.issued-card {
  background: #fffdf5;
  border: 2rpx dashed $warning-color;
  border-radius: $card-radius;
  padding: 24rpx;
  margin-bottom: 24rpx;
}
.issued-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.issued-token {
  display: block;
  font-size: 26rpx;
  color: $primary-color;
  word-break: break-all;
  margin-top: 12rpx;
}
.link {
  color: $primary-color;
  font-size: 26rpx;
  padding: 4rpx 12rpx;
}
.list-title {
  font-size: 28rpx;
  font-weight: bold;
  margin: 8rpx 0 20rpx;
}
.loading,
.empty {
  text-align: center;
  color: $text-secondary;
  padding: 60rpx 0;
  font-size: 26rpx;
}
.token-card {
  background: #fff;
  border-radius: $card-radius;
  padding: 24rpx;
  margin-bottom: 20rpx;
}
.token-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16rpx;
}
.token-val {
  flex: 1;
  font-size: 28rpx;
  font-weight: bold;
  color: $text-color;
  word-break: break-all;
}
.revoke {
  color: $danger-color;
  font-size: 26rpx;
  padding: 4rpx 12rpx;
}
.token-meta {
  font-size: 24rpx;
  color: $text-secondary;
  padding: 4rpx 0;
}
</style>
