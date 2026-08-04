<template>
  <view class="page">
    <view class="section">
      <view class="section-head">
        <text class="section-title">商品类型</text>
        <text class="add-link" @tap="newType">＋ 新增类型</text>
      </view>

      <view v-if="loading" class="loading">加载中...</view>
      <view v-else-if="templates.length === 0" class="empty">暂无商品类型</view>
      <view v-else class="type-list">
        <view
          v-for="t in templates"
          :key="t.type"
          class="type-card"
          :class="{ active: selectedType === t.type }"
          @tap="selectType(t.type)"
        >
          <view class="type-main">
            <text class="type-name">{{ t.label }}</text>
            <text class="type-key">{{ t.type }}</text>
          </view>
          <view class="type-meta">
            <text class="type-count">{{ t.fields.length }} 个字段</text>
            <text class="type-edit" @tap.stop="editType(t)">编辑</text>
            <text class="type-del" @tap.stop="doDeleteType(t.type, t.label)">删除</text>
          </view>
        </view>
      </view>
    </view>

    <view v-if="editing" class="add-card">
      <view class="title">
        {{ editingIsNew ? '新增商品类型' : '编辑商品类型' }}
      </view>
      <view class="form-row">
        <text class="label">类型标识</text>
        <input
          v-model="editing.type"
          class="input"
          :disabled="!editingIsNew"
          placeholder="如：curtain"
        />
      </view>
      <view class="form-row">
        <text class="label">名称</text>
        <input v-model="editing.label" class="input" placeholder="如：窗帘" />
      </view>
      <view class="form-row">
        <text class="label">使用品牌型号</text>
        <switch
          :checked="editing.use_brand_model"
          color="#2b6cb0"
          @change="onUseBrandModelChange"
        />
      </view>

      <view class="fields-head">
        <text class="fields-title">字段</text>
        <text class="add-field" @tap="addField">＋ 添加字段</text>
      </view>

      <view
        v-for="(f, fidx) in editing.fields"
        :key="fidx"
        class="field-card"
      >
        <view class="field-row">
          <text class="field-label">字段标识</text>
          <input
            v-model="f.key"
            class="input"
            placeholder="如：process"
          />
        </view>
        <view class="field-row">
          <text class="field-label">显示名</text>
          <input v-model="f.label" class="input" placeholder="如：加工方式" />
        </view>
        <view class="field-row">
          <text class="field-label">类型</text>
          <picker :range="fieldTypeNames" @change="(e) => onFieldTypeChange(fidx, e)">
            <view class="picker-value">{{ fieldTypeLabel(f.field_type) }}</view>
          </picker>
        </view>
        <view v-if="f.field_type === 'select'" class="field-row">
          <text class="field-label">选项</text>
          <input
            v-model="f.optionsText"
            class="input"
            placeholder="逗号分隔，如：韩褶,打孔"
          />
        </view>
        <view class="field-del" @tap="removeField(fidx)">删除字段</view>
      </view>

      <button class="btn" type="primary" @tap="saveType">
        {{ editingIsNew ? '创建类型' : '保存类型' }}
      </button>
      <button class="btn cancel" @tap="editing = null">取消</button>
    </view>

    <view class="section">
      <view class="section-head">
        <text class="section-title">品牌/型号</text>
      </view>
      <view class="add-card">
        <view class="form-row">
          <text class="label">类型</text>
          <picker :range="typeLabels" :value="brandTypeIndex" @change="onBrandTypeChange">
            <view class="picker-value">
              {{ typeLabels[brandTypeIndex] || '请选择' }}
            </view>
          </picker>
        </view>
        <view class="form-row">
          <text class="label">品牌</text>
          <input v-model="brand" class="input" placeholder="品牌，如：好帘" />
        </view>
        <view class="form-row">
          <text class="label">型号</text>
          <input v-model="model" class="input" placeholder="型号，如：A1" />
        </view>
        <button class="btn" type="primary" @tap="submitBrand">提交</button>
      </view>

      <view v-if="brandLoading" class="loading">加载中...</view>
      <view v-else-if="filteredGroups.length === 0" class="empty">该类型暂无品牌</view>
      <view v-else class="groups">
        <view v-for="g in filteredGroups" :key="g.brand" class="group-card">
          <view class="group-head">
            <text class="group-brand">{{ g.brand }}</text>
            <text class="group-count">{{ g.models.length }} 款</text>
          </view>
          <view class="models">
            <view v-for="m in g.models" :key="m" class="model-tag">
              <text>{{ m }}</text>
              <text class="model-del" @tap.stop="doDeleteBrand(g.brand, m)">×</text>
            </view>
          </view>
        </view>
      </view>
    </view>
  </view>
</template>

<script setup>
import { ref, computed } from 'vue'
import { onShow } from '@dcloudio/uni-app'
import {
  listTemplates,
  saveTemplate,
  deleteTemplate
} from '../../api/template.js'
import { listBrands, newBrand, deleteBrand } from '../../api/brand.js'

const FIELD_TYPES = [
  { value: 'text', label: '文本' },
  { value: 'number', label: '数字' },
  { value: 'select', label: '下拉' }
]
const fieldTypeNames = FIELD_TYPES.map((f) => f.label)

const templates = ref([])
const loading = ref(false)
const selectedType = ref('')

const editing = ref(null)
const editingIsNew = ref(false)

const brandTypeIndex = ref(0)
const brand = ref('')
const model = ref('')
const allGroups = ref([])
const brandLoading = ref(false)

const typeLabels = computed(() => templates.value.map((t) => t.label))
const typeKeys = computed(() => templates.value.map((t) => t.type))
const brandType = computed(() => typeKeys.value[brandTypeIndex.value] || '')
const filteredGroups = computed(() =>
  allGroups.value.filter((g) => g.type === brandType.value)
)

const fieldTypeLabel = (v) => {
  const f = FIELD_TYPES.find((x) => x.value === v)
  return f ? f.label : '文本'
}

function newType() {
  editing.value = emptyTemplate()
  editingIsNew.value = true
}

function editType(t) {
  editing.value = JSON.parse(
    JSON.stringify({
      type: t.type,
      label: t.label,
      use_brand_model: !!t.use_brand_model,
      fields: (t.fields || []).map((f) => ({
        key: f.key,
        label: f.label,
        field_type: f.field_type || 'text',
        options: f.options || [],
        optionsText: (f.options || []).join(',')
      }))
    })
  )
  editingIsNew.value = false
}

function emptyTemplate() {
  return {
    type: '',
    label: '',
    use_brand_model: true,
    fields: []
  }
}

function onUseBrandModelChange(e) {
  editing.value.use_brand_model = e.detail.value
}

function addField() {
  editing.value.fields.push({
    key: '',
    label: '',
    field_type: 'text',
    options: [],
    optionsText: ''
  })
}

function removeField(fidx) {
  editing.value.fields.splice(fidx, 1)
}

function onFieldTypeChange(fidx, e) {
  editing.value.fields[fidx].field_type = FIELD_TYPES[Number(e.detail.value)].value
}

function onBrandTypeChange(e) {
  brandTypeIndex.value = Number(e.detail.value)
}

function buildTemplatePayload() {
  const t = editing.value
  const fields = (t.fields || [])
    .filter((f) => f.key && f.key.trim())
    .map((f) => {
      const field = {
        key: f.key.trim(),
        label: f.label.trim(),
        field_type: f.field_type || 'text'
      }
      if (field.field_type === 'select') {
        field.options = (f.optionsText || '')
          .split(/[,，]/)
          .map((s) => s.trim())
          .filter(Boolean)
      }
      return field
    })
  return {
    type: t.type.trim(),
    label: t.label.trim(),
    use_brand_model: !!t.use_brand_model,
    fields
  }
}

async function saveType() {
  const t = editing.value
  if (!t.type.trim()) {
    uni.showToast({ title: '请填写类型标识', icon: 'none' })
    return
  }
  if (!t.label.trim()) {
    uni.showToast({ title: '请填写名称', icon: 'none' })
    return
  }
  try {
    await saveTemplate(buildTemplatePayload())
    uni.showToast({ title: '保存成功', icon: 'success' })
    editing.value = null
    await loadTemplates()
  } catch (e) {
    // 错误提示已在 request 中统一处理
  }
}

function doDeleteType(type, label) {
  uni.showModal({
    title: '删除商品类型',
    content: '确定删除「' + label + '」吗？',
    confirmColor: '#e02e2e',
    success: async (r) => {
      if (!r.confirm) return
      try {
        await deleteTemplate(type)
        uni.showToast({ title: '已删除', icon: 'success' })
        if (selectedType.value === type) selectedType.value = ''
        await loadTemplates()
      } catch (e) {
        // 错误提示已在 request 中统一处理
      }
    }
  })
}

function selectType(type) {
  selectedType.value = type
}

async function loadTemplates() {
  loading.value = true
  try {
    templates.value = await listTemplates()
    if (brandTypeIndex.value >= templates.value.length) {
      brandTypeIndex.value = 0
    }
  } catch (e) {
    // 错误提示已在 request 中统一处理
  } finally {
    loading.value = false
  }
}

async function loadBrands() {
  brandLoading.value = true
  try {
    allGroups.value = await listBrands()
  } catch (e) {
    // 错误提示已在 request 中统一处理
  } finally {
    brandLoading.value = false
  }
}

async function submitBrand() {
  if (!brandType.value) {
    uni.showToast({ title: '请先选择类型', icon: 'none' })
    return
  }
  if (!brand.value.trim() || !model.value.trim()) {
    uni.showToast({ title: '品牌和型号不能为空', icon: 'none' })
    return
  }
  try {
    await newBrand(brandType.value, brand.value.trim(), model.value.trim())
    uni.showToast({ title: '提交成功', icon: 'success' })
    brand.value = ''
    model.value = ''
    loadBrands()
  } catch (e) {
    // 409 等错误提示已在 request 中统一处理
  }
}

function doDeleteBrand(brandName, modelName) {
  uni.showModal({
    title: '删除品牌型号',
    content: '确定删除「' + brandName + ' / ' + modelName + '」吗？',
    confirmColor: '#e02e2e',
    success: async (r) => {
      if (!r.confirm) return
      try {
        await deleteBrand(brandType.value, brandName, modelName)
        uni.showToast({ title: '已删除', icon: 'success' })
        loadBrands()
      } catch (e) {
        // 错误提示已在 request 中统一处理
      }
    }
  })
}

onShow(() => {
  loadTemplates()
  loadBrands()
})
</script>

<style lang="scss" scoped>
.page {
  padding: 24rpx;
}
.section {
  margin-bottom: 24rpx;
}
.section-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16rpx;
}
.section-title {
  font-size: 30rpx;
  font-weight: bold;
}
.add-link {
  color: $primary-color;
  font-size: 26rpx;
}
.add-card {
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
  padding: 12rpx 0;
}
.form-row .label {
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
.btn {
  margin-top: 20rpx;
  border-radius: 10rpx;
  font-size: 28rpx;
}
.btn.cancel {
  margin-top: 12rpx;
  background: #fff;
  color: $text-secondary;
  border: 2rpx solid $border-color;
}
.loading,
.empty {
  text-align: center;
  color: $text-secondary;
  padding: 60rpx 0;
  font-size: 26rpx;
}
.type-list {
  background: #fff;
  border-radius: $card-radius;
  padding: 8rpx 24rpx;
}
.type-card {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 24rpx 0;
  border-bottom: 2rpx solid $border-color;
}
.type-card:last-child {
  border-bottom: none;
}
.type-card.active .type-name {
  color: $primary-color;
}
.type-main {
  display: flex;
  align-items: baseline;
}
.type-name {
  font-size: 30rpx;
  font-weight: bold;
  color: $text-color;
}
.type-key {
  margin-left: 16rpx;
  font-size: 24rpx;
  color: $text-secondary;
}
.type-meta {
  display: flex;
  align-items: center;
}
.type-count {
  font-size: 24rpx;
  color: $text-secondary;
  margin-right: 20rpx;
}
.type-edit {
  font-size: 24rpx;
  color: $primary-color;
  margin-right: 16rpx;
}
.type-del {
  font-size: 24rpx;
  color: $danger-color;
}
.fields-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin: 24rpx 0 12rpx;
}
.fields-title {
  font-size: 28rpx;
  font-weight: bold;
}
.add-field {
  color: $primary-color;
  font-size: 26rpx;
}
.field-card {
  border: 2rpx solid $border-color;
  border-radius: 12rpx;
  padding: 12rpx 16rpx;
  margin-bottom: 16rpx;
}
.field-row {
  display: flex;
  align-items: center;
  padding: 8rpx 0;
}
.field-label {
  width: 160rpx;
  color: $text-secondary;
  font-size: 26rpx;
}
.field-del {
  text-align: right;
  color: $danger-color;
  font-size: 24rpx;
  padding: 8rpx 0 0;
}
.group-card {
  background: #fff;
  border-radius: $card-radius;
  padding: 24rpx;
  margin-bottom: 20rpx;
}
.group-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16rpx;
}
.group-brand {
  font-size: 30rpx;
  font-weight: bold;
  color: $primary-color;
}
.group-count {
  font-size: 24rpx;
  color: $text-secondary;
}
.models {
  display: flex;
  flex-wrap: wrap;
}
.model-tag {
  display: flex;
  align-items: center;
  padding: 8rpx 12rpx 8rpx 20rpx;
  margin: 0 12rpx 12rpx 0;
  background: $bg-color;
  border-radius: 8rpx;
  font-size: 24rpx;
  color: $text-color;
}
.model-del {
  color: $danger-color;
  font-size: 28rpx;
  margin-left: 12rpx;
  padding: 0 4rpx;
}
</style>
