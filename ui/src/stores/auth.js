import { defineStore } from 'pinia'
import { apiFetch, getAdminToken, setAdminToken, getAdminUser, setAdminUser, registerUnauthorizedHandler } from '../utils/api'

export const useAuthStore = defineStore('auth', {
  state: () => {
    const store = {
      token: getAdminToken(),
      admin: getAdminUser(),
      dbEngine: 'SQLITE',
      needsSetup: false,
      loading: false,
    }
    return store
  },

  getters: {
    isAuthenticated: (state) => !!state.token,
    adminEmail: (state) => state.admin?.email || 'admin@local',
  },

  actions: {
    async checkAuthStatus() {
      registerUnauthorizedHandler(() => {
        this.token = ''
        this.admin = null
      })
      this.token = getAdminToken()
      this.admin = getAdminUser()
      try {
        const res = await apiFetch('/api/admins/has-admins', { skipAuthRedirect: true })
        const hasAdmins = Boolean(res?.hasAdmins ?? res?.has_admins ?? res?.item?.hasAdmins ?? true)
        this.needsSetup = !hasAdmins
      } catch {
        this.needsSetup = false
      }
    },

    async login(email, password, remember = true) {
      this.loading = true
      try {
        const res = await apiFetch('/api/admins/auth-with-password', {
          method: 'POST',
          body: { identity: email.trim(), password, remember },
          skipAuthRedirect: true,
        })
        const token = res?.token || res?.item?.token || ''
        const admin = res?.admin || res?.item?.admin || { email: email.trim() }
        this.token = token
        this.admin = admin
        setAdminToken(token, remember)
        setAdminUser(admin, remember)
        return true
      } finally {
        this.loading = false
      }
    },

    async setupFirstAdmin(email, password, remember = true) {
      this.loading = true
      try {
        await apiFetch('/api/admins', {
          method: 'POST',
          body: { email: email.trim(), password },
          skipAuthRedirect: true,
        })
        this.needsSetup = false
        return await this.login(email, password, remember)
      } finally {
        this.loading = false
      }
    },

    logout() {
      this.token = ''
      this.admin = null
      setAdminToken('')
      setAdminUser('')
    },
  },
})
