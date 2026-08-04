<!-- ======================================================================
  新建 / 编辑订单页
  功能：
    - 订单信息：订单号（留空自动编号）、状态、日期
    - 客户信息：姓名、电话、地址、备注
    - 金额：售价、成本（利润自动计算）
    - 商品列表：可增删商品，按模板选择类型/品牌/型号/数量/单价，
      以及模板自定义字段
    - 通过 URL 参数 ?id=xxx 进入编辑模式，否则为新建模式
====================================================================== -->
<template>
  <view class="page">
    <!-- ========== 订单信息 ========== -->
    <view class="card">
      <view class="title">订单信息</view>
      <!-- 订单号：编辑模式禁用，新建模式可留空自动编号 -->
      <view class="form-row">
        <text class="label">订单号</text>
        <input
          v-model="order.id"
          class="input"
          :disabled="isEdit"
          placeholder="留空自动编号"
        />
        <!-- 新建模式下展示即将使用的自动编号 -->
        <text v-if="!isEdit && autoId" class="auto-id">自动：{{ autoId }}</text>
      </view>
      <!-- 订单状态选择 -->
      <view class="form-row">
        <text class="label">状态</text>
        <picker :range="statusNames" @change="onStatusChange">
          <view class="picker-value">{{ statusName }}</view>
        </picker>
      </view>
      <!-- 下单日期选择 -->
      <view class="form-row">
        <text class="label">日期</text>
        <picker mode="date" :value="datePart" @change="onDateChange">
          <view class="picker-value">{{ datePart }}</view>
        </picker>
      </view>
    </view>

    <!-- ========== 客户信息 ========== -->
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

    <!-- ========== 金额（利润自动计算） ========== -->
    <view class="card">
      <view class="title">金额（利润自动计算）</view>
      <!-- 售价 -->
      <view class="form-row">
        <text class="label">售价</text>
        <input v-model="priceText" class="input" type="digit" placeholder="0.00" />
      </view>
      <!-- 成本 -->
      <view class="form-row">
        <text class="label">成本</text>
        <input v-model="costText" class="input" type="digit" placeholder="0.00" />
      </view>
      <!-- 利润（只读，自动计算；负数标红） -->
      <view class="form-row">
        <text class="label">利润</text>
        <text class="profit" :class="profit < 0 ? 'loss' : 'gain'">
          {{ profitText }}
        </text>
      </view>
      <!-- 订单备注 -->
      <view class="form-row">
        <text class="label">备注</text>
        <input v-model="order.remark" class="input" placeholder="订单备注" />
      </view>
    </view>

    <!-- ========== 商品列表 ========== -->
    <view class="card">
      <view class="title-row">
        <text class="title">商品列表</text>
        <text class="add-goods" @tap="addGoods">＋ 添加商品</text>
      </view>

      <!-- 逐个商品编辑卡片 -->
      <view v-for="(g, idx) in goods" :key="idx" class="goods-card">
        <view class="goods-head">
          <text>{{ g.label || '商品' }} #{{ idx + 1 }}</text>
          <text class="remove" @tap="removeGoods(idx)">删除</text>
        </view>
        <!-- 商品类型：有对应模板时用 picker，否则为只读输入 -->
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
        <!-- 品牌：模板启用品牌型号时用 picker，否则手动输入 -->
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
        <!-- 型号：选完品牌后按该品牌的型号列表选择 -->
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
        <!-- 数量 / 单价 / 备注 -->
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

        <!-- 模板自定义字段：下拉类型用 picker，其他类型用输入框 -->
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

    <!-- 底部固定提交栏 -->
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
// 引入 Vue 响应式 API 与页面生命周期钩子
import { ref, computed } from 'vue'
import { onLoad } from '@dcloudio/uni-app'
// 订单相关接口
import {
  getNextOrderId,
  createOrder,
  editOrder,
  getOrder
} from '../../../api/order.js'
// 品牌、模板接口
import { listBrands } from '../../../api/brand.js'
import { listTemplates } from '../../../api/template.js'
// 订单状态常量
import { ORDER_STATUS, STATUS_KEYS } from '../../../common/constants.js'

// 是否为编辑模式（通过 URL 参数 id 判断）
const isEdit = ref(false)
// 编辑模式的订单号
const editId = ref('')

// 订单表单数据（不含 goods，goods 单独管理）
const order = ref({
  id: '',
  customer: { name: '', phone: '', address: '', remark: '' },
  status: 'Pending',
  remark: ''
})
// 自动编号提示
const autoId = ref('')
// 下单日期（YYYY-MM-DD）
const datePart = ref('')
// 售价 / 成本输入文本
const priceText = ref('')
const costText = ref('')
// 商品列表（UI 结构，含文本字段用于输入）
const goods = ref([])
// 模板与品牌字典数据
const templates = ref([])
const brands = ref([])
// 是否正在提交
const submitting = ref(false)

// 状态选项：中文名称数组（供 picker 使用）
const statusNames = STATUS_KEYS.map((k) => ORDER_STATUS[k])
// 商品类型显示名数组（供 picker 使用）
const typeNames = computed(() => templates.value.map((t) => t.label))
// 类型标识 -> 模板对象 的映射
const templateMap = computed(() => {
  const m = {}
  templates.value.forEach((t) => {
    m[t.type] = t
  })
  return m
})

// 当前订单状态的中文显示
const statusName = computed(() => ORDER_STATUS[order.value.status] || order.value.status)

// 利润 = 售价 - 成本（四舍五入取整，负数下限为 0）
const profit = computed(() => {
  const p = Math.max(0, Math.round(parseFloat(priceText.value) || 0))
  const c = Math.max(0, Math.round(parseFloat(costText.value) || 0))
  return p - c
})
const profitText = computed(() => profit.value.toFixed(2))

/** 数字补零辅助 */
function pad(x) {
  return x < 10 ? '0' + x : '' + x
}

/** 获取今天的日期字符串 YYYY-MM-DD */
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

// 根据商品类型标识取对应模板对象
const templateFor = (g) => templateMap.value[g.type]
// 判断该商品类型是否启用「品牌/型号」选择
const usesBrandModel = (g) => {
  const t = templateFor(g)
  return !!(t && t.use_brand_model)
}
// 获取该商品类型的自定义字段列表
const fieldsFor = (g) => {
  const t = templateFor(g)
  return t ? t.fields || [] : []
}
// 指定类型下的品牌分组
const brandsForType = (type) => brands.value.filter((b) => b.type === type)
// 指定商品可选品牌名列表
const brandNamesFor = (g) => brandsForType(g.type).map((b) => b.brand)
// 指定商品（已选品牌）的可选型号列表
function modelNamesFor(g) {
  const group = brandsForType(g.type).find((b) => b.brand === g.brand)
  return group ? group.models : []
}

/** 按模板构造一个空商品 UI 对象 */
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

/**
 * 将后端返回的商品（新格式 Good）转换为 UI 结构。
 * 将 fields 中的值转为字符串，放到 fieldValues 便于输入框绑定。
 */
function toGoodsUi(g) {
  const type = g.type_name || ''
  const t = templateMap.value[type]
  const fieldValues = {}
  if (t) {
    // 优先按模板字段初始化
    ;(t.fields || []).forEach((f) => {
      fieldValues[f.key] =
        g.fields && g.fields[f.key] != null ? String(g.fields[f.key]) : ''
    })
  } else if (g.fields) {
    // 模板不存在时原样保留所有字段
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

/** 将旧版「窗帘」商品（g.Curtain 对象）转换为 UI 结构，兼容历史订单 */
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

/** 订单状态选择变更 */
function onStatusChange(e) {
  order.value.status = STATUS_KEYS[Number(e.detail.value)]
}
/** 日期选择变更 */
function onDateChange(e) {
  datePart.value = e.detail.value
}
/** 商品类型变更：重置品牌/型号/字段值 */
function onTypeChange(idx, e) {
  const g = goods.value[idx]
  const t = templates.value[Number(e.detail.value)]
  if (!t) return
  g.type = t.type
  g.label = t.label
  g.brand = ''
  g.model = ''
  // 按新模板重新初始化字段值
  const fieldValues = {}
  ;(t.fields || []).forEach((f) => {
    fieldValues[f.key] = ''
  })
  g.fieldValues = fieldValues
}
/** 品牌变更：清空已选型号 */
function onBrandChange(idx, e) {
  const g = goods.value[idx]
  g.brand = brandNamesFor(g)[Number(e.detail.value)]
  g.model = ''
}
/** 型号变更 */
function onModelChange(idx, e) {
  const g = goods.value[idx]
  g.model = modelNamesFor(g)[Number(e.detail.value)]
}
/** 下拉字段变更 */
function onFieldChange(idx, key, e) {
  const g = goods.value[idx]
  const f = fieldsFor(g).find((x) => x.key === key)
  if (f) {
    g.fieldValues[key] = f.options[Number(e.detail.value)]
  }
}

/** 添加一个商品（使用第一个模板作为默认） */
function addGoods() {
  if (!templates.value.length) {
    uni.showToast({ title: '请先在商品分类中添加商品类型', icon: 'none' })
    return
  }
  goods.value.push(emptyGoods(templates.value[0]))
}
/** 删除指定商品 */
function removeGoods(idx) {
  goods.value.splice(idx, 1)
}

/** 加载商品类型模板 */
async function loadTemplates() {
  try {
    templates.value = await listTemplates()
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

/** 加载品牌字典 */
async function loadBrands() {
  try {
    brands.value = await listBrands()
  } catch (e) {
    // 品牌字典加载失败不影响手动填写
  }
}

/** 编辑模式：加载订单详情并填充表单 */
async function loadEdit() {
  try {
    const detail = await getOrder(editId.value)
    // 填充订单基础信息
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
    // 日期 / 金额
    datePart.value = parseDatePart(detail.time) || today()
    priceText.value = detail.price ? String(detail.price) : ''
    costText.value = detail.cost ? String(detail.cost) : ''
    // 商品：兼容旧版 Curtain 与新版 Good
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

/** 初始化加载：模板 + （编辑时订单详情 / 新建时自动编号） + 品牌字典 */
async function load() {
  await loadTemplates()
  if (isEdit.value) {
    await loadEdit()
  } else {
    // 新建模式：预取自动编号供提示
    try {
      const res = await getNextOrderId()
      autoId.value = res.id
    } catch (e) {
      // 错误提示已在 request 中统一处理
    }
  }
  loadBrands()
}

/** 将 UI 商品列表转换为提交给后端的数据结构 */
function buildGoods() {
  return goods.value.map((g) => {
    // 过滤空字段值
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

/** 提交订单（新建或编辑） */
async function submit() {
  // 客户姓名必填校验
  if (!order.value.customer.name.trim()) {
    uni.showToast({ title: '请填写客户姓名', icon: 'none' })
    return
  }
  // 金额取整并计算利润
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
    // 编辑调用更新接口，新建调用创建接口
    const saved = isEdit.value
      ? await editOrder(payload)
      : await createOrder(payload)
    uni.showToast({ title: '保存成功', icon: 'success' })
    // 保存成功后跳转到详情页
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

// 页面加载：解析 URL 参数，有 id 则进入编辑模式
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
/* 表单行 */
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
/* 利润展示：正绿负红 */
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
/* 单个商品卡片 */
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
/* 底部固定提交栏（考虑安全区） */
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