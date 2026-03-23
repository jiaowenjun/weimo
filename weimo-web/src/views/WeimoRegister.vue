<template>
  <AuthPageShell title="注册" subtitle="创建账号后将自动登录">
    <NForm
      class="auth-form"
      :model="formData"
      :show-require-mark="false"
      @submit.prevent="handleRegister"
    >
      <NFormItem label="用户名" :validation-status="fieldError ? 'error' : undefined">
        <NInput
          id="reg-username"
          v-model:value="formData.username"
          placeholder="用户名"
          autocomplete="username"
          :input-props="{ name: 'username', 'aria-invalid': fieldError ? 'true' : 'false' }"
        />
      </NFormItem>
      <NFormItem label="昵称（可选）">
        <NInput
          id="reg-nickname"
          v-model:value="formData.nickname"
          placeholder="默认与用户名相同"
          autocomplete="nickname"
          :input-props="{ name: 'nickname' }"
        />
      </NFormItem>
      <NFormItem label="密码" :validation-status="fieldError ? 'error' : undefined">
        <NInput
          id="reg-password"
          v-model:value="formData.password"
          type="password"
          show-password-on="click"
          placeholder="密码"
          autocomplete="new-password"
          :input-props="{ name: 'new-password', 'aria-invalid': fieldError ? 'true' : 'false' }"
        />
      </NFormItem>
      <NAlert v-if="fieldError" type="error" role="alert" :show-icon="false" class="auth-alert">
        {{ fieldError }}
      </NAlert>
      <NButton type="primary" block attr-type="submit" :loading="isLoading" :disabled="isLoading">
        {{ isLoading ? '提交中…' : '注册并登录' }}
      </NButton>
      <p class="footer-link">
        已有账号？
        <RouterLink to="/login">登录</RouterLink>
      </p>
    </NForm>
  </AuthPageShell>
</template>

<script setup lang="ts">
import { reactive, ref } from 'vue'
import { useRouter } from 'vue-router'
import AuthPageShell from '@/components/auth/AuthPageShell.vue'
import { registerUser, login as loginApi } from '@/service/auth'
import useLoading from '@/composables/useLoading'
import useToast from '@/composables/useToast'
import { toUserMessage } from '@/utils/errorMessage'
import { accessToken } from '@/utils/token'

const router = useRouter()
const toast = useToast()
const { isLoading, withLoading } = useLoading()

const formData = reactive({
  username: '',
  password: '',
  nickname: '',
})

const fieldError = ref('')

const handleRegister = async () => {
  fieldError.value = ''
  if (!formData.username.trim() || !formData.password) {
    fieldError.value = '请填写用户名和密码'
    return
  }
  const payload = {
    username: formData.username.trim(),
    password: formData.password,
    nickname: formData.nickname.trim() || undefined,
  }
  try {
    await withLoading(async () => {
      await registerUser(payload)
      const token = await loginApi({
        username: payload.username,
        password: payload.password,
      })
      accessToken.set(token)
    })
    toast.success('注册成功')
    await router.replace('/me')
  } catch (e) {
    accessToken.remove()
    fieldError.value = toUserMessage(e, '注册失败')
  }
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
