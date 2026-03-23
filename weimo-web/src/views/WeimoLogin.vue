<template>
  <AuthPageShell title="登录" subtitle="使用已有账号进入笔记">
    <NForm
      class="auth-form"
      :model="formData"
      :show-require-mark="false"
      @submit.prevent="handleLogin"
    >
      <NFormItem label="用户名" :validation-status="fieldError ? 'error' : undefined">
        <NInput
          id="username"
          v-model:value="formData.username"
          placeholder="用户名"
          autocomplete="username"
          :input-props="{ name: 'username', 'aria-invalid': fieldError ? 'true' : 'false' }"
        />
      </NFormItem>
      <NFormItem label="密码" :validation-status="fieldError ? 'error' : undefined">
        <NInput
          id="password"
          v-model:value="formData.password"
          type="password"
          show-password-on="click"
          placeholder="密码"
          autocomplete="current-password"
          :input-props="{ name: 'password', 'aria-invalid': fieldError ? 'true' : 'false' }"
        />
      </NFormItem>
      <NAlert v-if="fieldError" type="error" role="alert" :show-icon="false" class="auth-alert">
        {{ fieldError }}
      </NAlert>
      <NButton type="primary" block attr-type="submit" :loading="isLoading" :disabled="isLoading">
        {{ isLoading ? '登录中…' : '登录' }}
      </NButton>
      <p class="footer-link">
        没有账号？
        <RouterLink to="/register">注册</RouterLink>
      </p>
    </NForm>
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
  if (!formData.username.trim() || !formData.password) {
    fieldError.value = '请填写用户名和密码'
    return
  }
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
  gap: 0.75rem;
}

.auth-alert {
  margin-top: -0.15rem;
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
