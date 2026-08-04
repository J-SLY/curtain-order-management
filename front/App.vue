<script>
// ============================================================================
// 根组件 App.vue
//
// uni-app 的根组件，不渲染模板（template 为空），仅承担两件事：
//   1. 定义应用级生命周期钩子（onLaunch / onShow / onHide）
//   2. 定义全局样式（<style lang="scss"> 未加 scoped，作用于所有页面）
// ============================================================================

// 引入 Token 读取工具，用于判断登录状态
import { getToken } from './common/util.js'
// 引入权限刷新工具，用于应用启动时同步当前 Token 的权限
import { refreshMe } from './api/token.js'

export default {
  /**
   * 应用初始化时触发（整个应用生命周期仅执行一次）。
   * 若无本地 Token，则直接重定向到登录页，防止未登录直接进入首页。
   */
  onLaunch: function () {
    // 说明：不在此处做同步 reLaunch 跳转登录页——App 启动阶段同步跳转在 App 端（vue3）
    // 存在黑屏/白屏兼容问题（首页尚未就绪）。改为在首页 pages/index/index.vue 的
    // onLoad 中统一做登录态判断与跳转，将首页作为中转页。
    if (getToken()) {
      // 已登录：同步当前 Token 的权限，供底部导航等按权限渲染
      refreshMe().catch(() => {})
    }
  },
  /** 应用从后台进入前台时触发（预留扩展点） */
  onShow: function () {},
  /** 应用从前台退到后台时触发（预留扩展点） */
  onHide: function () {}
}
</script>

<!-- 全局样式：定义页面基础排版，所有页面共享 -->
<style lang="scss">
page {
  background-color: $bg-color;
  font-size: 28rpx;
  color: $text-color;
  line-height: 1.5;
}
</style>