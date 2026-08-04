<!-- ======================================================================
  Token 管理页（仅拥有 Token 管理权限的 Token 可正常使用）
  功能：
    - 签发子 Token（可设置有效期、备注与细粒度权限）
    - 展示新签发的 Token 并支持复制
    - 列出全部有效子 Token，支持复制与吊销
  说明：
    - 无任何 Token 管理权限的 Token：不渲染管理界面，仅提示并返回首页
    - 签发表单需要 token:issue、列表需要 token:list、吊销需要 token:revoke
====================================================================== -->
<template>
  <view class="page">
    <!-- 无管理权限：不渲染管理界面 -->
    <view v-if="noPerm" class="no-perm">
      <text>当前 Token 无 Token 管理权限</text>
      <button class="btn back" type="primary" @tap="backHome">返回首页</button>
    </view>

    <block v-else>
      <!-- 签发卡片（需要 token:issue 权限） -->
      <view v-if="hasPerm('token:issue')" class="issue-card">
        <view class="title">签发子 Token</view>
        <!-- 有效期（秒），留空为永不过期 -->
        <view class="form-row">
          <input
            v-model="expiresIn"
            class="input"
            type="number"
            placeholder="有效期（秒），留空为永不过期"
          />
        </view>
        <!-- 备注说明 -->
        <view class="form-row">
          <input v-model="remark" class="input" placeholder="备注，如：前台收银" />
        </view>
        <!-- 细粒度权限勾选 -->
        <view class="perm-section">
          <view class="perm-head">
            <text class="perm-title">权限</text>
            <text class="perm-all" @tap="toggleAll">全选/清空</text>
          </view>
          <view v-for="g in PERM_GROUPS" :key="g.name" class="perm-group">
            <view class="perm-group-name">{{ g.name }}</view>
            <view class="perm-items">
              <view
                v-for="it in g.items"
                :key="it.key"
                class="perm-item"
                @tap="togglePerm(it.key)"
              >
                <view class="perm-check" :class="{ checked: checkedPerms.includes(it.key) }" />
                <text class="perm-label">{{ it.label }}</text>
              </view>
            </view>
          </view>
        </view>
        <button class="btn" type="primary" @tap="issue">签发</button>
      </view>

      <!-- 新签发成功后的 Token 展示卡片 -->
      <view v-if="issuedToken" class="issued-card">
        <view class="issued-head">
          <text class="title">新签发的 Token</text>
          <text class="link" @tap="copyIssued">复制</text>
        </view>
        <text class="issued-token">{{ issuedToken }}</text>
      </view>

      <!-- 有效子 Token 列表（需要 token:list 权限） -->
      <block v-if="hasPerm('token:list')">
        <view class="list-title">有效子 Token（{{ tokens.length }}）</view>
        <view v-if="loading" class="loading">加载中...</view>
        <view v-else-if="tokens.length === 0" class="empty">暂无子 Token</view>
        <view v-else class="token-list">
          <view v-for="t in tokens" :key="t.token" class="token-card">
            <view class="token-head">
              <text class="token-val">{{ maskToken(t.token) }}</text>
              <text class="link" @tap="copyToken(t.token)">复制</text>
              <text v-if="hasPerm('token:revoke')" class="revoke" @tap="doRevoke(t)">
                吊销
              </text>
            </view>
            <!-- 备注 / 签发时间 / 过期时间 -->
            <view class="token-meta">备注：{{ t.remark || '-' }}</view>
            <view class="token-meta">签发：{{ formatTimestamp(t.created_at) }}</view>
            <view class="token-meta">过期：{{ formatTimestamp(t.expires_at) }}</view>
            <!-- 权限徽章 -->
            <view class="perm-badges">
              <text v-for="p in t.permissions" :key="p" class="perm-badge">
                {{ permLabel(p) }}
              </text>
            </view>
          </view>
        </view>
      </block>
    </block>

    <!-- 底部导航（管理入口按权限渲染） -->
    <tab-bar current="token" />
  </view>
</template>

<script setup>
// 引入 Vue 响应式 API 与页面生命周期钩子
import { ref } from 'vue'
import { onShow } from '@dcloudio/uni-app'
// 底部导航组件
import TabBar from '../../components/tab-bar.vue'
// Token 管理相关接口
import { listTokens, issueToken, revokeToken } from '../../api/token.js'
// 通用工具：时间戳格式化、复制文本、权限判断
import {
  formatTimestamp,
  copyText,
  getPermissions,
  hasTokenManage
} from '../../common/util.js'
// 权限分组、权限中文名、业务默认权限
import { PERM_GROUPS, PERM_LABELS, BUSINESS_PERMS } from '../../common/constants.js'

// 是否无管理权限（不渲染管理界面）
const noPerm = ref(false)
// 有效子 Token 列表
const tokens = ref([])
const loading = ref(false)
// 签发表单：有效期（秒）与备注
const expiresIn = ref('')
const remark = ref('')
// 新签发的 Token（用于展示）
const issuedToken = ref('')
// 权限勾选集合（默认勾选全部业务权限）
const checkedPerms = ref([...BUSINESS_PERMS])

/** 判断当前 Token 是否拥有指定权限 */
const hasPerm = (key) => getPermissions().includes(key)

/** 权限标识 -> 中文名（未知标识原样展示） */
const permLabel = (key) => PERM_LABELS[key] || key

/** 切换单个权限的勾选状态 */
function togglePerm(key) {
  const i = checkedPerms.value.indexOf(key)
  if (i >= 0) {
    checkedPerms.value.splice(i, 1)
  } else {
    checkedPerms.value.push(key)
  }
}

/** 全选 / 清空所有权限 */
function toggleAll() {
  const allKeys = []
  for (const g of PERM_GROUPS) {
    for (const it of g.items) allKeys.push(it.key)
  }
  checkedPerms.value = checkedPerms.value.length === allKeys.length ? [] : allKeys
}

/** 加载有效子 Token 列表（无管理权限时不加载） */
async function load() {
  // 无任何 Token 管理权限：不渲染管理界面
  if (!hasTokenManage()) {
    noPerm.value = true
    return
  }
  noPerm.value = false
  // 无列表权限则无需请求列表数据
  if (!hasPerm('token:list')) {
    tokens.value = []
    return
  }
  loading.value = true
  try {
    tokens.value = await listTokens()
  } catch (e) {
    // 401 表示 Token 已失效，交由 request 统一处理
  } finally {
    loading.value = false
  }
}

/** 无管理权限时返回首页 */
function backHome() {
  uni.reLaunch({ url: '/pages/index/index' })
}

/** 签发新的子 Token */
async function issue() {
  const data = {}
  // 如有填写有效期：校验为正整数后加入请求体
  if (expiresIn.value !== '' && expiresIn.value !== null) {
    const n = parseInt(expiresIn.value, 10)
    if (isNaN(n) || n <= 0) {
      uni.showToast({ title: '有效期需为正整数', icon: 'none' })
      return
    }
    data.expires_in = n
  }
  // 如有填写备注则一并提交
  if (remark.value.trim()) {
    data.remark = remark.value.trim()
  }
  // 只提交自己拥有的权限（后端也会做越权校验）
  const mine = getPermissions()
  const perms = checkedPerms.value.filter((p) => mine.includes(p))
  if (perms.length === 0 && checkedPerms.value.length > 0) {
    uni.showToast({ title: '所选权限超出当前 Token 权限', icon: 'none' })
    return
  }
  data.permissions = perms
  try {
    const res = await issueToken(data)
    // 展示新 Token 并清空表单、刷新列表
    issuedToken.value = res.token
    expiresIn.value = ''
    remark.value = ''
    load()
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

/**
 * 将 Token 打码显示：仅保留前 4 位与后 4 位，中间用 **** 代替。
 * 长度不足 8 位时原样显示。
 */
function maskToken(t) {
  if (!t) return ''
  if (t.length <= 8) return t
  return t.slice(0, 4) + '****' + t.slice(-4)
}

/** 复制指定 Token 到剪贴板 */
function copyToken(t) {
  copyText(t)
}

/** 复制新签发的 Token */
function copyIssued() {
  if (issuedToken.value) copyText(issuedToken.value)
}

/** 吊销子 Token（带确认弹窗，注明不可恢复） */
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

// 页面每次显示时刷新列表
onShow(() => {
  load()
})
</script>

<style lang="scss" scoped>
.page {
  padding: 24rpx 24rpx 160rpx; /* 底部预留导航栏空间 */
}
/* 无权限提示卡片 */
.no-perm {
  background: #fff;
  border-radius: $card-radius;
  padding: 80rpx 32rpx;
  text-align: center;
  color: $text-secondary;
  font-size: 28rpx;
  margin-top: 80rpx;
}
.no-perm .btn.back {
  margin-top: 40rpx;
  width: 320rpx;
  border-radius: 10rpx;
  font-size: 28rpx;
}
/* 签发表单卡片 */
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
/* 权限勾选区 */
.perm-section {
  margin-top: 16rpx;
  border: 2rpx solid $border-color;
  border-radius: 12rpx;
  padding: 20rpx;
}
.perm-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12rpx;
}
.perm-title {
  font-size: 28rpx;
  font-weight: bold;
}
.perm-all {
  color: $primary-color;
  font-size: 26rpx;
}
.perm-group {
  margin-bottom: 16rpx;
}
.perm-group:last-child {
  margin-bottom: 0;
}
.perm-group-name {
  font-size: 26rpx;
  color: $text-secondary;
  margin-bottom: 8rpx;
}
.perm-items {
  display: flex;
  flex-wrap: wrap;
}
.perm-item {
  display: flex;
  align-items: center;
  padding: 10rpx 20rpx 10rpx 0;
}
.perm-check {
  width: 32rpx;
  height: 32rpx;
  border: 2rpx solid $border-color;
  border-radius: 6rpx;
  margin-right: 12rpx;
  box-sizing: border-box;
}
.perm-check.checked {
  background: $primary-color;
  border-color: $primary-color;
  position: relative;
}
.perm-check.checked::after {
  content: '';
  position: absolute;
  left: 10rpx;
  top: 5rpx;
  width: 8rpx;
  height: 16rpx;
  border: solid #fff;
  border-width: 0 4rpx 4rpx 0;
  transform: rotate(45deg);
}
.perm-label {
  font-size: 26rpx;
  color: $text-color;
}
/* 新签发 Token 展示卡片（虚线高亮边框） */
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
/* 加载中 / 空态 */
.loading,
.empty {
  text-align: center;
  color: $text-secondary;
  padding: 60rpx 0;
  font-size: 26rpx;
}
/* 单个 Token 卡片 */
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
/* 权限徽章 */
.perm-badges {
  display: flex;
  flex-wrap: wrap;
  margin-top: 12rpx;
}
.perm-badge {
  padding: 4rpx 16rpx;
  margin: 0 12rpx 12rpx 0;
  background: #eaf1fa;
  color: $primary-color;
  border-radius: 999rpx;
  font-size: 22rpx;
}
</style>
