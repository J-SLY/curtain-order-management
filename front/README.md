# 窗帘订单管理前端（Uni-App）

基于 Uni-App（Vue 3）开发的窗帘订单管理客户端，对接
[`curtain-order-management`](../curtain-order-management) 后端服务。

## 技术栈

- **框架**: Uni-App（Vue 3 + `<script setup>`）
- **项目类型**: HBuilderX 标准项目（无 npm 依赖，目录导入 HBuilderX 直接运行）
- **目标平台**: Android App（APK），同时支持 H5 / 小程序

## 功能页面

| 页面 | 说明 |
|---|---|
| 登录设置 | 首次启动引导：填写服务器地址（IP:端口）与 API Token |
| 订单列表 | 状态筛选、关键词搜索、下拉刷新、新建入口 |
| 新建/编辑订单 | 自动编号、客户信息、金额（利润自动计算）、动态商品类型（数量/单价 + 自定义字段），支持修改已有订单 |
| 订单详情 | 完整展示订单与商品明细（品牌型号、数量/单价、自定义字段），支持修改状态、编辑、删除 |
| 商品分类管理 | 商品类型模板（类型标识/名称/是否用品牌型号/自定义字段）的增删改，以及各类型品牌/型号的管理 |
| Token 管理 | 管理员签发 / 吊销 / 查看子 Token |
| 我的 | 修改服务器地址与 Token、连接测试、清空退出 |

## 运行步骤（HBuilderX）

1. 安装 [HBuilderX](https://www.dcloud.io/hbuilderx.html)（正式版 3.x，需支持 Vue 3）。
2. 启动后端服务：在 `curtain-order-management` 目录执行 `cargo run`（默认监听 `0.0.0.0:21888`，需配置 `ADMIN_TOKEN` 环境变量）。
3. 打开 HBuilderX → 文件 → 导入 → 从本地目录导入，选择本目录 `curtain-order-manegement-front-app`。
4. 运行：
   - **H5 预览**：菜单「运行 → 运行到浏览器」。
   - **真机调试**：菜单「运行 → 运行到手机或模拟器 → 运行到 Android App 基座」，手机与电脑连接同一 Wi-Fi。
   - **APK 打包**：菜单「发行 → 原生 App-云打包」，选择 Android，登录 DCloud 账号等待云打包产出 APK。

## 服务器地址配置

- 首次启动会进入「登录设置」页，需填写后端服务器地址（如 `192.168.1.100:21888`，支持省略 `http://`）与 API Token。
- 地址与 Token 均保存在本机（`uni.setStorageSync`），可在「我的」页随时修改，并可用「连接测试」校验。
- Token 说明：
  - **管理员 Token（ADMIN_TOKEN）**：可访问全部接口，含 Token 管理。
  - **子 Token**：通过后端 `/api/token/issue` 签发，仅可访问订单与品牌字典。
- H5 本地调试时可直接填 `localhost:21888`。

## APK 联网注意事项

- Android 9+ 默认禁止明文 HTTP。`manifest.json` 中已配置
  `app-plus.distribute.android.usesCleartextTraffic: true` 以允许访问 `http://<IP>:21888`。
  若云打包后仍无法访问，请在 HBuilderX 的 manifest 可视化界面确认「App 权限配置 / 网络」相关选项。
- 真机需与后端电脑处于同一局域网，地址填写后端电脑的局域网 IP。

## 目录结构

```
├── App.vue              # 根组件（onLaunch 校验登录态）
├── main.js              # Vue3 应用入口
├── manifest.json        # 应用配置（名称、Android 权限、明文 HTTP）
├── pages.json           # 页面路由 + tabBar
├── uni.scss             # 全局样式变量
├── common/
│   ├── config.js        # 服务器地址默认值 / 持久化
│   ├── constants.js     # 订单状态枚举与颜色
│   └── util.js          # Token、时间、金额工具
├── api/
│   ├── request.js       # uni.request 封装（注入 X-Api-Token、401 处理）
│   ├── order.js         # 订单接口
│   ├── brand.js         # 品牌/型号接口（按类型分组）
│   ├── template.js      # 商品类型模板接口
│   └── token.js         # Token 管理接口
└── pages/
    ├── login/login.vue        # 登录设置
    ├── index/index.vue        # 订单列表
    ├── catalog/catalog.vue    # 商品分类管理
    ├── token/token.vue        # Token 管理
    ├── mine/mine.vue          # 我的/设置
    ├── order/edit/edit.vue    # 新建订单
    └── order/detail/detail.vue# 订单详情
```
