import { createRouter, createWebHistory } from 'vue-router'
import { accessToken } from '@/utils/token'
import { devDebug } from '@/utils/devLog'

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

router.beforeEach((to, from) => {
  devDebug(`[Router] ${from.fullPath} => ${to.fullPath}`)

  if (to.meta?.requiresAuth && !accessToken.exists()) {
    return {
      name: 'Login',
      query: { redirect: to.fullPath },
    }
  }
  if ((to.name === 'Login' || to.name === 'Register') && accessToken.exists()) {
    return { name: 'Me' }
  }
})

export default router
