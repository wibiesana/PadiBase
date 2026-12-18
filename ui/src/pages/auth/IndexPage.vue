<template>
  <div class="fullscreen is-flex is-align-items-center is-justify-content-center p-4 padi-bg-sub overflow-auto">
    <div class="auth-card is-clipped">
      <!-- Left Showcase Panel -->
      <div class="padi-gradient p-6 is-flex is-flex-direction-column is-justify-content-space-between">
        <div>
          <div class="brand-pill is-flex is-flex-wrap-wrap is-align-items-center is-gap-2 px-3 py-1 mb-5">
            <img src="/logo.webp" alt="PadiBase Logo" class="brand-icon-24" />
            <span class="is-size-7 has-text-weight-bold tracking-wide">Padi<span class="has-text-primary">Base</span> Studio</span>
          </div>

          <div class="auth-logo-showcase mb-4">
            <img src="/logo.webp" alt="PadiBase" class="auth-logo-img" />
          </div>

          <h1 class="is-size-4 has-text-weight-bold mt-0 mb-2 lh-tight">
            Manage Databases &amp; APIs with Ease
          </h1>
          <p class="is-size-7 has-text-grey-light">
            High-performance Backend-as-a-Service powered by Rust &amp; Axum.
          </p>
        </div>

        <div class="feature-list is-flex is-flex-direction-column is-gap-2 my-5 is-size-7">
          <div class="feature-item is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 p-2 rounded-borders">
            <i class="fa-solid fa-table-cells has-text-warning feature-icon"></i>
            <span>Spreadsheet-like Table Editor &amp; Drawers</span>
          </div>
          <div class="feature-item is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 p-2 rounded-borders">
            <i class="fa-solid fa-shield-halved has-text-primary feature-icon"></i>
            <span>Visual Access Rules (Public, Auth, Roles)</span>
          </div>
          <div class="feature-item is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 p-2 rounded-borders">
            <i class="fa-solid fa-database has-text-info feature-icon"></i>
            <span>Multi-DB: SQLite &bull; MySQL &bull; MariaDB &bull; Postgres</span>
          </div>
        </div>

        <div class="version-badge is-size-7 is-family-monospace">
          v0.1.2 &bull; Padi Rust Ecosystem
        </div>
      </div>

      <!-- Right Login / Setup Form Panel -->
      <div class="p-6 is-flex is-flex-direction-column is-justify-content-center padi-bg-surface">
        <div class="mb-5">
          <div class="tagline-sub is-size-7 has-text-weight-bold has-text-primary is-uppercase mb-1">
            {{ auth.needsSetup ? 'FIRST SUPERUSER SETUP' : 'ADMIN AUTHENTICATION' }}
          </div>
          <h2 class="is-size-4 has-text-weight-bold my-0">
            {{ auth.needsSetup ? 'Create First Superuser' : 'Welcome to PadiBase' }}
          </h2>
          <p class="is-size-7 has-text-grey-light mt-1 mb-0">
            {{
              auth.needsSetup
                ? 'Initialize your PadiBase Studio instance by creating your primary administrator account.'
                : 'Sign in with your superuser credentials to access Studio.'
            }}
          </p>
        </div>

        <b-message v-if="errorMsg" type="is-danger" size="is-small" class="mb-4">
          {{ errorMsg }}
        </b-message>

        <form @submit.prevent="handleSubmit" class="is-flex is-flex-direction-column is-gap-3">
          <b-field label="Admin Email">
            <b-input
              v-model="email"
              type="email"
              required
              placeholder="admin@padibase.local"
            />
          </b-field>

          <b-field label="Password">
            <b-input
              v-model="password"
              type="password"
              password-reveal
              required
              minlength="8"
              placeholder="••••••••••••"
            />
          </b-field>

          <b-field v-if="auth.needsSetup" label="Confirm Password">
            <b-input
              v-model="confirmPassword"
              type="password"
              password-reveal
              required
              minlength="8"
              placeholder="••••••••••••"
            />
          </b-field>

          <b-checkbox v-if="!auth.needsSetup" v-model="rememberMe" type="is-primary" size="is-small">
            Remember me (stay signed in on this device)
          </b-checkbox>

          <div class="pt-1">
            <b-button
              native-type="submit"
              type="is-primary"
              expanded
              :loading="submitting"
              :disabled="submitting"
            >
              <span>{{ auth.needsSetup ? 'Create Superuser & Open Studio' : 'Sign In to Studio' }}</span>
              <i class="fa-solid fa-arrow-right ml-1"></i>
            </b-button>
          </div>
        </form>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useBuefyUi } from '@/utils/buefyUi'
import { useAuthStore } from '../../stores/auth'

const auth = useAuthStore()
const router = useRouter()
const ui = useBuefyUi()

const email = ref('')
const password = ref('')
const confirmPassword = ref('')
const rememberMe = ref(true)
const submitting = ref(false)
const errorMsg = ref('')

onMounted(async () => {
  await auth.checkAuthStatus()
  if (auth.isAuthenticated) {
    router.replace('/')
  }
})

async function handleSubmit() {
  errorMsg.value = ''
  if (auth.needsSetup && password.value !== confirmPassword.value) {
    errorMsg.value = 'Passwords do not match.'
    return
  }

  submitting.value = true
  try {
    if (auth.needsSetup) {
      await auth.setupFirstAdmin(email.value, password.value, rememberMe.value)
      ui.notify({ type: 'positive', message: 'Superuser created! Welcome to PadiBase Studio.' })
    } else {
      await auth.login(email.value, password.value, rememberMe.value)
      ui.notify({ type: 'positive', message: 'Signed in successfully.' })
    }
    router.replace('/')
  } catch (err) {
    errorMsg.value = err?.message || 'Authentication failed'
  } finally {
    submitting.value = false
  }
}
</script>

<style scoped>
.auth-card {
  width: 100%;
  max-width: 880px;
  margin: 0 auto;
  display: grid;
  grid-template-columns: 5fr 7fr;
  border: 1px solid var(--bulma-border);
  border-radius: 20px;
  box-shadow: 0 18px 48px rgba(0, 0, 0, 0.45);
}
@media (max-width: 768px) {
  .auth-card {
    grid-template-columns: 1fr;
  }
}
.brand-pill {
  display: inline-flex;
  border-radius: 9999px;
  background-color: hsla(var(--bulma-primary-h), var(--bulma-primary-s), var(--bulma-primary-l), 0.15);
  border: 1px solid hsla(var(--bulma-primary-h), var(--bulma-primary-s), var(--bulma-primary-l), 0.35);
}
.brand-icon-24 {
  width: 22px;
  height: 22px;
  border-radius: 5px;
  object-fit: cover;
}
.auth-logo-showcase {
  display: flex;
  justify-content: flex-start;
}
.auth-logo-img {
  width: 88px;
  height: 88px;
  border-radius: 16px;
  object-fit: cover;
  border: 1px solid rgba(251, 191, 36, 0.35);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
}
.feature-item {
  background-color: hsla(var(--bulma-scheme-main-h), var(--bulma-scheme-main-s), var(--bulma-scheme-main-l), 0.45);
  border: 1px solid var(--bulma-border);
}
.feature-icon {
  width: 18px;
  text-align: center;
}
.version-badge {
  opacity: 0.7;
}
.lh-tight {
  line-height: 1.25;
}
</style>
