<template>
  <AuthPageShell title="登录" subtitle="使用已有账号进入笔记">
    <form class="auth-form" @submit.prevent="handleLogin">
      <div class="field">
        <label for="username">用户名</label>
        <input
          id="username"
          v-model="formData.username"
          class="input"
          type="text"
          name="username"
          autocomplete="username"
          placeholder="用户名"
          required
          :aria-invalid="fieldError ? 'true' : 'false'"
        />
      </div>
      <div class="field">
        <label for="password">密码</label>
        <input
          id="password"
          v-model="formData.password"
          class="input"
          type="password"
          name="password"
          autocomplete="current-password"
          placeholder="密码"
          required
          :aria-invalid="fieldError ? 'true' : 'false'"
        />
      </div>
      <p v-if="fieldError" class="field-error" role="alert">{{ fieldError }}</p>
      <button type="submit" class="btn btn-primary btn-block" :disabled="isLoading">
        {{ isLoading ? '登录中…' : '登录' }}
      </button>
      <p class="footer-link">
        没有账号？
        <RouterLink to="/register">注册</RouterLink>
      </p>
    </form>
  </AuthPageShell>
</template>

<script setup lang="ts">
import { reactive, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AuthPageShell from '@/components/auth/AuthPageShell.vue'
import useLogin from '@/composables/useLogin'
import useToast from '@/composables/useToast'
import { safeRedirectPath } from '@/utils/safeRedirect'

const route = useRoute()
const router = useRouter()
const toast = useToast()

const formData = reactive({
  username: '',
  password: '',
})

const fieldError = ref('')

const { isLoading, login } = useLogin()

const handleLogin = async () => {
  fieldError.value = ''
  const result = await login(formData)
  if (result.ok) {
    toast.success('登录成功')
    const next = safeRedirectPath(route.query.redirect)
    await router.replace(next ?? '/me')
    return
  }
  fieldError.value = result.message
}
</script>

<style scoped lang="scss">
.auth-form {
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
}

.footer-link {
  font-size: 0.85rem;
  color: var(--color-text-label);
  text-align: center;

  a {
    color: var(--theme50);
    text-decoration: none;
    transition: color var(--duration-app) var(--ease-app);

    &:hover {
      text-decoration: underline;
    }
  }
}
</style>
