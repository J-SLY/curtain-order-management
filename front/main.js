// ============================================================================
// 应用入口文件（uni-app）
//
// uni-app 使用 Vue 3 的 createSSRApp 创建应用实例。
// 该文件是 H5/小程序/App 各端通用入口，不允许包含条件编译以外的业务逻辑。
// ============================================================================

// 引入 Vue 3 的 SSR 应用工厂函数
import { createSSRApp } from 'vue'
// 引入根组件（App.vue 定义全局生命周期与全局样式）
import App from './App.vue'

/**
 * 创建应用实例（uni-app 约定导出 createApp）。
 * @returns {{ app: import('vue').App }} 包含 app 实例的对象
 */
export function createApp() {
  const app = createSSRApp(App)
  return { app }
}