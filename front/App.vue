<script>
import { getToken } from './common/util.js'

export default {
  onLaunch: function () {
    if (!getToken()) {
      uni.reLaunch({ url: '/pages/login/login' })
    }
  },
  onShow: function () {},
  onHide: function () {}
}
</script>

<style lang="scss">
page {
  background-color: $bg-color;
  font-size: 28rpx;
  color: $text-color;
  line-height: 1.5;
}
</style>
