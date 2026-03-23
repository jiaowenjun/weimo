import { createRouter, createWebHistory } from 'vue-router'
import { accessToken } from '@/utils/token'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      name: 'Home',
      component: () => import('@/views/WeimoHome.vue'),
    },
    {
      path: '/login',
      name: 'Login',
      component: () => import('@/views/WeimoLogin.vue'),
    },
    {
      path: '/register',
      name: 'Register',
      component: () => import('@/views/WeimoRegister.vue'),
    },
    {
      path: '/me',
      name: 'Me',
      component: () => import('@/views/WeimoMe.vue'),
      meta: { requiresAuth: true },
    },
  ],
})

// 全局导航守卫
router.beforeEach((to, from, next) => {
  console.debug(`[Router] ${from.fullPath} => ${to.fullPath}`)

  // 这里不检查访问令牌是否过期，只要令牌在本地存在即为有效
  // 如果访问令牌过期，会通过刷新令牌自动获取新的访问令牌
  if (to.meta?.requiresAuth && !accessToken.exists()) {
    // 需要登录但token不存在，重定向到登录页
    next({ name: 'Login' })
  } else if (to.name === 'Login' && accessToken.exists()) {
    // 已登录用户访问登录页，重定向到用户主页
    next({ name: 'Me' })
  } else {
    next()
  }
})

export default router
