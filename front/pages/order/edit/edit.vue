<template>
  <view class="page">
    <view class="card">
      <view class="title">订单信息</view>
      <view class="form-row">
        <text class="label">订单号</text>
        <input
          v-model="order.id"
          class="input"
          :disabled="isEdit"
          placeholder="留空自动编号"
        />
        <text v-if="!isEdit && autoId" class="auto-id">自动：{{ autoId }}</text>
      </view>
      <view class="form-row">
        <text class="label">状态</text>
        <picker :range="statusNames" @change="onStatusChange">
          <view class="picker-value">{{ statusName }}</view>
        </picker>
      </view>
      <view class="form-row">
        <text class="label">日期</text>
        <picker mode="date" :value="datePart" @change="onDateChange">
          <view class="picker-value">{{ datePart }}</view>
        </picker>
      </view>
    </view>

    <view class="card">
      <view class="title">客户信息</view>
      <view class="form-row">
        <text class="label">姓名</text>
        <input v-model="order.customer.name" class="input" placeholder="客户姓名" />
      </view>
      <view class="form-row">
        <text class="label">电话</text>
        <input
          v-model="order.customer.phone"
          class="input"
          type="number"
          placeholder="联系电话"
        />
      </view>
      <view class="form-row">
        <text class="label">地址</text>
        <input v-model="order.customer.address" class="input" placeholder="收货地址" />
      </view>
      <view class="form-row">
        <text class="label">备注</text>
        <input v-model="order.customer.remark" class="input" placeholder="客户备注" />
      </view>
    </view>

    <view class="card">
      <view class="title">金额（利润自动计算）</view>
      <view class="form-row">
        <text class="label">售价</text>
        <input v-model="priceText" class="input" type="digit" placeholder="0.00" />
      </view>
      <view class="form-row">
        <text class="label">成本</text>
        <input v-model="costText" class="input" type="digit" placeholder="0.00" />
      </view>
      <view class="form-row">
        <text class="label">利润</text>
        <text class="profit" :class="profit < 0 ? 'loss' : 'gain'">
          {{ profitText }}
        </text>
      </view>
      <view class="form-row">
        <text class="label">备注</text>
        <input v-model="order.remark" class="input" placeholder="订单备注" />
      </view>
    </view>

    <view class="card">
      <view class="title-row">
        <text class="title">商品列表</text>
        <text class="add-goods" @tap="addGoods">＋ 添加商品</text>
      </view>

      <view v-for="(g, idx) in goods" :key="idx" class="goods-card">
        <view class="goods-head">
          <text>{{ g.label || '商品' }} #{{ idx + 1 }}</text>
          <text class="remove" @tap="removeGoods(idx)">删除</text>
        </view>
        <view class="form-row">
          <text class="label">商品类型</text>
          <picker
            v-if="templateFor(g)"
            :range="typeNames"
            @change="(e) => onTypeChange(idx, e)"
          >
            <view class="picker-value">{{ g.label || '请选择' }}</view>
          </picker>
          <input
            v-else
            v-model="g.label"
            class="input"
            disabled
            placeholder="类型名称"
          />
        </view>
        <view class="form-row">
          <text class="label">品牌</text>
          <picker
            v-if="usesBrandModel(g)"
            :range="brandNamesFor(g)"
            @change="(e) => onBrandChange(idx, e)"
          >
            <view class="picker-value">{{ g.brand || '请选择' }}</view>
          </picker>
          <input
            v-else
            v-model="g.brand"
            class="input"
            placeholder="品牌"
          />
        </view>
        <view class="form-row">
          <text class="label">型号</text>
          <picker
            v-if="usesBrandModel(g)"
            :range="modelNamesFor(g)"
            :disabled="!g.brand"
            @change="(e) => onModelChange(idx, e)"
          >
            <view class="picker-value">{{ g.model || '请选择' }}</view>
          </picker>
          <input
            v-else
            v-model="g.model"
            class="input"
            placeholder="型号"
          />
        </view>
        <view class="form-row">
          <text class="label">数量</text>
          <input
            v-model="g.quantityText"
            class="input"
            type="digit"
            placeholder="0"
          />
        </view>
        <view class="form-row">
          <text class="label">单价</text>
          <input
            v-model="g.unitPriceText"
            class="input"
            type="digit"
            placeholder="0.00"
          />
        </view>
        <view class="form-row">
          <text class="label">备注</text>
          <input v-model="g.remark" class="input" placeholder="商品备注" />
        </view>

        <view
          v-for="f in fieldsFor(g)"
          :key="f.key"
          class="form-row"
        >
          <text class="label">{{ f.label }}</text>
          <picker
            v-if="f.field_type === 'select'"
            :range="f.options"
            @change="(e) => onFieldChange(idx, f.key, e)"
          >
            <view class="picker-value">{{ g.fieldValues[f.key] || '请选择' }}</view>
          </picker>
          <input
            v-else
            v-model="g.fieldValues[f.key]"
            class="input"
            :type="f.field_type === 'number' ? 'digit' : 'text'"
            :placeholder="f.label"
          />
        </view>
      </view>
    </view>

    <view class="bottom-bar">
      <button
        class="btn submit"
        type="primary"
        :loading="submitting"
        @tap="submit"
      >
        {{ isEdit ? '保存修改' : '保存订单' }}
      </button>
    </view>
  </view>
</template>

<script setup>
import { ref, computed } from 'vue'
import { onLoad } from '@dcloudio/uni-app'
import {
  getNextOrderId,
  createOrder,
  editOrder,
  getOrder
} from '../../../api/order.js'
import { listBrands } from '../../../api/brand.js'
import { listTemplates } from '../../../api/template.js'
import { ORDER_STATUS, STATUS_KEYS } from '../../../common/constants.js'

const isEdit = ref(false)
const editId = ref('')

const order = ref({
  id: '',
  customer: { name: '', phone: '', address: '', remark: '' },
  status: 'Pending',
  remark: ''
})
const autoId = ref('')
const datePart = ref('')
const priceText = ref('')
const costText = ref('')
const goods = ref([])
const templates = ref([])
const brands = ref([])
const submitting = ref(false)

const statusNames = STATUS_KEYS.map((k) => ORDER_STATUS[k])
const typeNames = computed(() => templates.value.map((t) => t.label))
const templateMap = computed(() => {
  const m = {}
  templates.value.forEach((t) => {
    m[t.type] = t
  })
  return m
})

const statusName = computed(() => ORDER_STATUS[order.value.status] || order.value.status)

const profit = computed(() => {
  const p = Math.max(0, Math.round(parseFloat(priceText.value) || 0))
  const c = Math.max(0, Math.round(parseFloat(costText.value) || 0))
  return p - c
})
const profitText = computed(() => profit.value.toFixed(2))

function pad(x) {
  return x < 10 ? '0' + x : '' + x
}

function today() {
  const now = new Date()
  return now.getFullYear() + '-' + pad(now.getMonth() + 1) + '-' + pad(now.getDate())
}

// 从后端返回的 time（可能是 YYYY-MM-DD 或旧版 YYYY-MM-DD HH:mm:ss）提取日期部分
function parseDatePart(t) {
  if (!t) return ''
  const m = String(t).match(/^\d{4}-\d{2}-\d{2}/)
  return m ? m[0] : ''
}

const templateFor = (g) => templateMap.value[g.type]
const usesBrandModel = (g) => {
  const t = templateFor(g)
  return !!(t && t.use_brand_model)
}
const fieldsFor = (g) => {
  const t = templateFor(g)
  return t ? t.fields || [] : []
}
const brandsForType = (type) => brands.value.filter((b) => b.type === type)
const brandNamesFor = (g) => brandsForType(g.type).map((b) => b.brand)
function modelNamesFor(g) {
  const group = brandsForType(g.type).find((b) => b.brand === g.brand)
  return group ? group.models : []
}

function emptyGoods(t) {
  const fieldValues = {}
  ;(t.fields || []).forEach((f) => {
    fieldValues[f.key] = ''
  })
  return {
    type: t.type,
    label: t.label,
    brand: '',
    model: '',
    quantityText: '',
    unitPriceText: '',
    remark: '',
    fieldValues
  }
}

function toGoodsUi(g) {
  const type = g.type_name || ''
  const t = templateMap.value[type]
  const fieldValues = {}
  if (t) {
    ;(t.fields || []).forEach((f) => {
      fieldValues[f.key] =
        g.fields && g.fields[f.key] != null ? String(g.fields[f.key]) : ''
    })
  } else if (g.fields) {
    Object.keys(g.fields).forEach((k) => {
      fieldValues[k] = g.fields[k] != null ? String(g.fields[k]) : ''
    })
  }
  return {
    type,
    label: g.label || (t ? t.label : type),
    brand: g.brand || '',
    model: g.model || '',
    quantityText: g.quantity != null ? String(g.quantity) : '',
    unitPriceText: g.unit_price != null ? String(g.unit_price) : '',
    remark: g.remark || '',
    fieldValues
  }
}

function toLegacyCurtainUi(c) {
  return {
    type: 'Curtain',
    label: '窗帘',
    brand: c.brand || '',
    model: c.model || '',
    quantityText: '',
    unitPriceText: c.unit_price != null ? String(c.unit_price) : '',
    remark: c.remark || '',
    fieldValues: {
      process: c.process || '',
      height: c.height != null ? String(c.height) : '',
      width: c.width != null ? String(c.width) : '',
      fabric: c.fabric || ''
    }
  }
}

function onStatusChange(e) {
  order.value.status = STATUS_KEYS[Number(e.detail.value)]
}
function onDateChange(e) {
  datePart.value = e.detail.value
}
function onTypeChange(idx, e) {
  const g = goods.value[idx]
  const t = templates.value[Number(e.detail.value)]
  if (!t) return
  g.type = t.type
  g.label = t.label
  g.brand = ''
  g.model = ''
  const fieldValues = {}
  ;(t.fields || []).forEach((f) => {
    fieldValues[f.key] = ''
  })
  g.fieldValues = fieldValues
}
function onBrandChange(idx, e) {
  const g = goods.value[idx]
  g.brand = brandNamesFor(g)[Number(e.detail.value)]
  g.model = ''
}
function onModelChange(idx, e) {
  const g = goods.value[idx]
  g.model = modelNamesFor(g)[Number(e.detail.value)]
}
function onFieldChange(idx, key, e) {
  const g = goods.value[idx]
  const f = fieldsFor(g).find((x) => x.key === key)
  if (f) {
    g.fieldValues[key] = f.options[Number(e.detail.value)]
  }
}

function addGoods() {
  if (!templates.value.length) {
    uni.showToast({ title: '请先在商品分类中添加商品类型', icon: 'none' })
    return
  }
  goods.value.push(emptyGoods(templates.value[0]))
}
function removeGoods(idx) {
  goods.value.splice(idx, 1)
}

async function loadTemplates() {
  try {
    templates.value = await listTemplates()
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

async function loadBrands() {
  try {
    brands.value = await listBrands()
  } catch (e) {
    // 品牌字典加载失败不影响手动填写
  }
}

async function loadEdit() {
  try {
    const detail = await getOrder(editId.value)
    order.value = {
      id: detail.id,
      customer: {
        name: detail.customer.name,
        phone: detail.customer.phone,
        address: detail.customer.address,
        remark: detail.customer.remark
      },
      status: detail.status,
      remark: detail.remark
    }
    datePart.value = parseDatePart(detail.time) || today()
    priceText.value = detail.price ? String(detail.price) : ''
    costText.value = detail.cost ? String(detail.cost) : ''
    goods.value = (detail.goods || [])
      .map((g) => {
        if (g.Curtain) return toLegacyCurtainUi(g.Curtain)
        return toGoodsUi(g)
      })
      .filter(Boolean)
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

async function load() {
  await loadTemplates()
  if (isEdit.value) {
    await loadEdit()
  } else {
    try {
      const res = await getNextOrderId()
      autoId.value = res.id
    } catch (e) {
      // 错误提示已在 request 中统一处理
    }
  }
  loadBrands()
}

function buildGoods() {
  return goods.value.map((g) => {
    const fields = {}
    Object.keys(g.fieldValues).forEach((k) => {
      const v = g.fieldValues[k]
      if (v !== '' && v !== null && v !== undefined) {
        fields[k] = v
      }
    })
    return {
      type_name: g.type,
      label: g.label,
      brand: g.brand,
      model: g.model,
      quantity: parseFloat(g.quantityText) || 0,
      unit_price: parseFloat(g.unitPriceText) || 0,
      remark: g.remark,
      fields
    }
  })
}

async function submit() {
  if (!order.value.customer.name.trim()) {
    uni.showToast({ title: '请填写客户姓名', icon: 'none' })
    return
  }
  const price = Math.max(0, Math.round(parseFloat(priceText.value) || 0))
  const cost = Math.max(0, Math.round(parseFloat(costText.value) || 0))
  const payload = {
    id: order.value.id.trim() || '',
    customer: { ...order.value.customer },
    status: order.value.status,
    time: datePart.value,
    price,
    cost,
    profit: price - cost,
    remark: order.value.remark,
    goods: buildGoods()
  }
  submitting.value = true
  try {
    const saved = isEdit.value
      ? await editOrder(payload)
      : await createOrder(payload)
    uni.showToast({ title: '保存成功', icon: 'success' })
    setTimeout(() => {
      uni.redirectTo({
        url: '/pages/order/detail/detail?id=' + encodeURIComponent(saved.id)
      })
    }, 600)
  } catch (e) {
    // 错误提示已在 request 中统一处理
  } finally {
    submitting.value = false
  }
}

onLoad((options) => {
  if (options && options.id) {
    isEdit.value = true
    editId.value = options.id
    uni.setNavigationBarTitle({ title: '编辑订单' })
  }
  datePart.value = today()
  load()
})
</script>

<style lang="scss" scoped>
.page {
  padding: 24rpx 24rpx 160rpx;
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
.title-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20rpx;
}
.add-goods {
  color: $primary-color;
  font-size: 26rpx;
}
.form-row {
  display: flex;
  align-items: center;
  padding: 12rpx 0;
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
.input[disabled] {
  color: $text-secondary;
}
.picker-value {
  flex: 1;
  height: 72rpx;
  line-height: 72rpx;
  background: $bg-color;
  border-radius: 8rpx;
  padding: 0 20rpx;
  font-size: 28rpx;
}
.auto-id {
  color: $text-secondary;
  font-size: 24rpx;
  margin-left: 16rpx;
}
.profit {
  flex: 1;
  font-size: 30rpx;
  font-weight: bold;
}
.profit.gain {
  color: $success-color;
}
.profit.loss {
  color: $danger-color;
}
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
.remove {
  color: $danger-color;
  font-size: 24rpx;
  font-weight: normal;
}
.bottom-bar {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  background: #fff;
  padding: 16rpx 24rpx;
  padding-bottom: calc(16rpx + env(safe-area-inset-bottom));
  box-shadow: 0 -4rpx 16rpx rgba(0, 0, 0, 0.06);
}
.btn.submit {
  border-radius: 10rpx;
  font-size: 30rpx;
}
</style>
