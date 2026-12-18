import { createRouter, createWebHistory } from 'vue-router'
import routes from './routes.js'
import { useAuthStore } from '../stores/auth.js'

const router = createRouter({
  scrollBehavior: () => ({ left: 0, top: 0 }),
  routes,
  history: createWebHistory(import.meta.env.BASE_URL),
})

router.beforeEach((to) => {
  const authStore = useAuthStore()
  if (to.path !== '/login' && !authStore.isAuthenticated) {
    return '/login'
  }
})

export default router
