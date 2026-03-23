<template>
  <div class="login">
    <!-- 登录表单, @submit.prevent 用于阻止表单默认提交 -->
    <form class="login-form" @submit.prevent="handleLogin">
      <div class="form-item">
        <label for="username">用户名</label>
        <input type="text" id="username" placeholder="请输入用户名" v-model="formData.username" />
      </div>
      <div class="form-item">
        <label for="password">密码</label>
        <input type="password" id="password" placeholder="请输入密码" v-model="formData.password" />
      </div>
      <button type="submit" class="login-button" :disabled="isLoading">登录</button>
    </form>
  </div>
</template>

<script setup lang="ts">
import { reactive } from 'vue'
import router from '@/router'
import useLogin from '@/composables/useLogin'

const formData = reactive({
  username: 'wenjun',
  password: 'fff',
})

const { isLoading, login } = useLogin()

// 处理登录
const handleLogin = async () => {
  const success = await login(formData)
  if (success) {
    router.push('/me')
  }
}
</script>

<style scoped lang="scss">
.login {
  margin-top: 1rem;

  .login-form {
    .form-item {
      display: flex;
      margin-bottom: 10px;

      label {
        width: 3.5rem;
      }
    }

    .login-button {
      font-size: 1rem;
    }
  }
}
</style>
