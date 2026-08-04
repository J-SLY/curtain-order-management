<!-- ======================================================================
  品牌字典页
  功能：
    - 管理商品类型模板（新增/编辑/删除，含自定义字段配置）
    - 管理品牌/型号字典（按类型选择，新增/删除）
====================================================================== -->
<template>
  <view class="page">
    <!-- ========== 区块一：商品类型模板管理 ========== -->
    <view class="section">
      <view class="section-head">
        <text class="section-title">商品类型</text>
        <text class="add-link" @tap="newType">＋ 新增类型</text>
      </view>

      <!-- 类型列表 -->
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

    <!-- 新增/编辑类型的表单卡片（仅在 editing 非空时显示） -->
    <view v-if="editing" class="add-card">
      <view class="title">
        {{ editingIsNew ? '新增商品类型' : '编辑商品类型' }}
      </view>
      <!-- 类型标识（编辑模式下不可修改） -->
      <view class="form-row">
        <text class="label">类型标识</text>
        <input
          v-model="editing.type"
          class="input"
          :disabled="!editingIsNew"
          placeholder="如：curtain"
        />
      </view>
      <!-- 类型显示名 -->
      <view class="form-row">
        <text class="label">名称</text>
        <input v-model="editing.label" class="input" placeholder="如：窗帘" />
      </view>
      <!-- 是否使用品牌型号 -->
      <view class="form-row">
        <text class="label">使用品牌型号</text>
        <switch
          :checked="editing.use_brand_model"
          color="#2b6cb0"
          @change="onUseBrandModelChange"
        />
      </view>

      <!-- 自定义字段配置区域 -->
      <view class="fields-head">
        <text class="fields-title">字段</text>
        <text class="add-field" @tap="addField">＋ 添加字段</text>
      </view>

      <view
        v-for="(f, fidx) in editing.fields"
        :key="fidx"
        class="field-card"
      >
        <!-- 字段标识 -->
        <view class="field-row">
          <text class="field-label">字段标识</text>
          <input
            v-model="f.key"
            class="input"
            placeholder="如：process"
          />
        </view>
        <!-- 字段显示名 -->
        <view class="field-row">
          <text class="field-label">显示名</text>
          <input v-model="f.label" class="input" placeholder="如：加工方式" />
        </view>
        <!-- 字段类型（文本/数字/下拉） -->
        <view class="field-row">
          <text class="field-label">类型</text>
          <picker :range="fieldTypeNames" @change="(e) => onFieldTypeChange(fidx, e)">
            <view class="picker-value">{{ fieldTypeLabel(f.field_type) }}</view>
          </picker>
        </view>
        <!-- 下拉类型的选项（逗号分隔） -->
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

      <!-- 保存 / 取消按钮 -->
      <button class="btn" type="primary" @tap="saveType">
        {{ editingIsNew ? '创建类型' : '保存类型' }}
      </button>
      <button class="btn cancel" @tap="editing = null">取消</button>
    </view>

    <!-- ========== 区块二：品牌/型号字典管理 ========== -->
    <view class="section">
      <view class="section-head">
        <text class="section-title">品牌/型号</text>
      </view>

      <!-- 新增品牌/型号表单 -->
      <view class="add-card">
        <!-- 选择所属类型 -->
        <view class="form-row">
          <text class="label">类型</text>
          <picker :range="typeLabels" :value="brandTypeIndex" @change="onBrandTypeChange">
            <view class="picker-value">
              {{ typeLabels[brandTypeIndex] || '请选择' }}
            </view>
          </picker>
        </view>
        <!-- 品牌名 -->
        <view class="form-row">
          <text class="label">品牌</text>
          <input v-model="brand" class="input" placeholder="品牌，如：好帘" />
        </view>
        <!-- 型号 -->
        <view class="form-row">
          <text class="label">型号</text>
          <input v-model="model" class="input" placeholder="型号，如：A1" />
        </view>
        <button class="btn" type="primary" @tap="submitBrand">提交</button>
      </view>

      <!-- 品牌分组列表 -->
      <view v-if="brandLoading" class="loading">加载中...</view>
      <view v-else-if="filteredGroups.length === 0" class="empty">该类型暂无品牌</view>
      <view v-else class="groups">
        <view v-for="g in filteredGroups" :key="g.brand" class="group-card">
          <view class="group-head">
            <text class="group-brand">{{ g.brand }}</text>
            <text class="group-count">{{ g.models.length }} 款</text>
          </view>
          <!-- 该品牌下的型号标签，点击 × 可删除 -->
          <view class="models">
            <view v-for="m in g.models" :key="m" class="model-tag">
              <text>{{ m }}</text>
              <text class="model-del" @tap.stop="doDeleteBrand(g.brand, m)">×</text>
            </view>
          </view>
        </view>
      </view>
    </view>

    <!-- 底部导航（管理入口按权限渲染） -->
    <tab-bar current="catalog" />
  </view>
</template>

<script setup>
// 引入 Vue 响应式 API 与页面生命周期钩子
import { ref, computed } from 'vue'
import { onShow } from '@dcloudio/uni-app'
// 底部导航组件
import TabBar from '../../components/tab-bar.vue'
// 模板相关接口
import {
  listTemplates,
  saveTemplate,
  deleteTemplate
} from '../../api/template.js'
// 品牌相关接口
import { listBrands, newBrand, deleteBrand } from '../../api/brand.js'

// 字段类型定义：value 为存储值，label 为展示名
const FIELD_TYPES = [
  { value: 'text', label: '文本' },
  { value: 'number', label: '数字' },
  { value: 'select', label: '下拉' }
]
// 字段类型展示名数组（供 picker 使用）
const fieldTypeNames = FIELD_TYPES.map((f) => f.label)

// 商品类型模板列表及加载状态
const templates = ref([])
const loading = ref(false)
// 当前选中查看的类型
const selectedType = ref('')

// 正在编辑的模板（null 表示未在编辑）
const editing = ref(null)
// 当前编辑是否为「新增」模式
const editingIsNew = ref(false)

// 品牌表单：当前选中的类型索引、品牌、型号
const brandTypeIndex = ref(0)
const brand = ref('')
const model = ref('')
// 全部品牌分组（按品牌）
const allGroups = ref([])
const brandLoading = ref(false)

// 计算属性：类型显示名数组（供类型选择器使用）
const typeLabels = computed(() => templates.value.map((t) => t.label))
// 计算属性：类型标识数组（与 typeLabels 一一对应）
const typeKeys = computed(() => templates.value.map((t) => t.type))
// 当前选中的类型标识
const brandType = computed(() => typeKeys.value[brandTypeIndex.value] || '')
// 按当前选中类型过滤后的品牌分组
const filteredGroups = computed(() =>
  allGroups.value.filter((g) => g.type === brandType.value)
)

/** 字段类型 value -> label；未知类型按「文本」处理 */
const fieldTypeLabel = (v) => {
  const f = FIELD_TYPES.find((x) => x.value === v)
  return f ? f.label : '文本'
}

/** 打开「新增类型」表单 */
function newType() {
  editing.value = emptyTemplate()
  editingIsNew.value = true
}

/** 打开「编辑类型」表单（深拷贝数据，避免直接修改列表项） */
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
        // 将选项数组转成逗号分隔文本，方便输入框编辑
        optionsText: (f.options || []).join(',')
      }))
    })
  )
  editingIsNew.value = false
}

/** 构造一个空的模板对象 */
function emptyTemplate() {
  return {
    type: '',
    label: '',
    use_brand_model: true,
    fields: []
  }
}

/** 切换「使用品牌型号」开关 */
function onUseBrandModelChange(e) {
  editing.value.use_brand_model = e.detail.value
}

/** 添加一个空字段 */
function addField() {
  editing.value.fields.push({
    key: '',
    label: '',
    field_type: 'text',
    options: [],
    optionsText: ''
  })
}

/** 删除指定位置的字段 */
function removeField(fidx) {
  editing.value.fields.splice(fidx, 1)
}

/** 修改字段类型 */
function onFieldTypeChange(fidx, e) {
  editing.value.fields[fidx].field_type = FIELD_TYPES[Number(e.detail.value)].value
}

/** 切换品牌表单的类型选择 */
function onBrandTypeChange(e) {
  brandTypeIndex.value = Number(e.detail.value)
}

/**
 * 构建提交到后端的模板数据。
 * 过滤掉无 key 的字段，并将下拉字段的选项文本拆分、去空白、去空项。
 */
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
      // 下拉类型：解析选项文本（支持中英文逗号分隔）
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

/** 保存商品类型模板 */
async function saveType() {
  const t = editing.value
  // 表单校验：类型标识与名称必填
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

/** 删除商品类型（带确认弹窗） */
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
        // 若删除的正好是当前选中项，则清除选中状态
        if (selectedType.value === type) selectedType.value = ''
        await loadTemplates()
      } catch (e) {
        // 错误提示已在 request 中统一处理
      }
    }
  })
}

/** 选中一个类型 */
function selectType(type) {
  selectedType.value = type
}

/** 加载商品类型模板列表 */
async function loadTemplates() {
  loading.value = true
  try {
    templates.value = await listTemplates()
    // 若当前类型索引超出范围则复位到 0
    if (brandTypeIndex.value >= templates.value.length) {
      brandTypeIndex.value = 0
    }
  } catch (e) {
    // 错误提示已在 request 中统一处理
  } finally {
    loading.value = false
  }
}

/** 加载品牌分组列表 */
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

/** 提交新增品牌/型号 */
async function submitBrand() {
  // 校验：需先选择类型，且品牌、型号必填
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
    // 清空输入框并刷新品牌列表
    brand.value = ''
    model.value = ''
    loadBrands()
  } catch (e) {
    // 409 等错误提示已在 request 中统一处理
  }
}

/** 删除品牌下的指定型号（带确认弹窗） */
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

// 页面每次显示时加载模板与品牌数据
onShow(() => {
  loadTemplates()
  loadBrands()
})
</script>

<style lang="scss" scoped>
.page {
  padding: 24rpx 24rpx 160rpx; /* 底部预留导航栏空间 */
}
/* 区块容器 */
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
/* 表单卡片 */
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
/* 表单行：标签 + 输入控件 */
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
/* 禁用态输入框（如编辑模式的类型标识） */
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
/* 加载中 / 空态 */
.loading,
.empty {
  text-align: center;
  color: $text-secondary;
  padding: 60rpx 0;
  font-size: 26rpx;
}
/* 类型列表 */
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
/* 选中态：类型名高亮 */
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
/* 字段配置区 */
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
/* 品牌分组卡片 */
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
/* 型号标签容器（可换行） */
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