<template>
  <AuthPageShell title="注册" subtitle="创建账号后将自动登录">
    <form class="auth-form" @submit.prevent="handleRegister">
      <div class="field">
        <label for="reg-username">用户名</label>
        <input
          id="reg-username"
          v-model="formData.username"
          type="text"
          name="username"
          autocomplete="username"
          placeholder="用户名"
          required
          minlength="1"
          :aria-invalid="fieldError ? 'true' : 'false'"
        />
      </div>
      <div class="field">
        <label for="reg-nickname">昵称（可选）</label>
        <input
          id="reg-nickname"
          v-model="nickname"
          type="text"
          name="nickname"
          autocomplete="nickname"
          placeholder="默认与用户名相同"
        />
      </div>
      <div class="field">
        <label for="reg-password">密码</label>
        <input
          id="reg-password"
          v-model="formData.password"
          type="password"
          name="new-password"
          autocomplete="new-password"
          placeholder="密码"
          required
          minlength="1"
        />
      </div>
      <p v-if="fieldError" class="field-error" role="alert">{{ fieldError }}</p>
      <button type="submit" class="submit-btn" :disabled="isLoading">
        {{ isLoading ? '提交中…' : '注册并登录' }}
      </button>
      <p class="footer-link">
        已有账号？
        <RouterLink to="/login">登录</RouterLink>
      </p>
    </form>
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
})

const nickname = ref('')
const fieldError = ref('')

const handleRegister = async () => {
  fieldError.value = ''
  const payload = {
    username: formData.username.trim(),
    password: formData.password,
    nickname: nickname.value.trim() || undefined,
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

.field {
  display: flex;
  flex-direction: column;
  gap: 0.35rem;

  label {
    font-size: 0.8rem;
    color: var(--color-text-label);
  }

  input {
    padding: 0.55rem 0.65rem;
    border-radius: 0.5rem;
    border: 1px solid var(--color-border-panel);
    background: var(--color-bg-app);
    color: var(--color-text);
    font-size: 1rem;

    &:focus-visible {
      outline: 2px solid var(--theme45);
      outline-offset: 1px;
    }
  }
}

.field-error {
  font-size: 0.85rem;
  color: hsl(0 65% 40%);
}

.submit-btn {
  margin-top: 0.25rem;
  padding: 0.55rem 1rem;
  border-radius: 0.5rem;
  border: none;
  cursor: pointer;
  font-size: 1rem;
  font-weight: 500;
  color: var(--theme90);
  background: var(--theme40);
  transition: filter 0.15s ease;

  &:hover:not(:disabled) {
    filter: brightness(1.05);
  }

  &:disabled {
    opacity: 0.65;
    cursor: not-allowed;
  }

  &:focus-visible {
    outline: 2px solid var(--theme45);
    outline-offset: 2px;
  }
}

.footer-link {
  font-size: 0.85rem;
  color: var(--color-text-label);
  text-align: center;

  a {
    color: var(--theme50);
    text-decoration: none;

    &:hover {
      text-decoration: underline;
    }
  }
}
</style>
