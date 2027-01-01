<template>
  <div class="auth-page fullscreen is-flex is-align-items-center is-justify-content-center p-4 padi-bg-sub overflow-auto">
    <div class="auth-card is-clipped">
      <!-- Left Showcase Panel -->
      <div class="auth-showcase padi-gradient p-6 is-flex is-flex-direction-column is-justify-content-space-between">
        <div class="auth-showcase-top">
          <div class="brand-pill is-flex is-flex-wrap-wrap is-align-items-center is-gap-2 px-3 py-1 mb-5">
            <img src="/logo.webp" alt="PadiBase Logo" class="brand-icon-24" />
            <span class="is-size-7 has-text-weight-bold tracking-wide">Padi<span class="has-text-primary">Base</span> Studio</span>
          </div>

          <div class="auth-logo-showcase mb-4">
            <img src="/logo.webp" alt="PadiBase" class="auth-logo-img" />
          </div>

          <h1 class="auth-headline is-size-4 has-text-weight-bold mt-0 mb-2 lh-tight">
            Manage Databases &amp; APIs with Ease
          </h1>
          <p class="auth-subline is-size-7 has-text-grey-light mb-0">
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
          v{{ appVersion }} &bull; Padi Rust Ecosystem
        </div>
      </div>

      <!-- Right Login / Setup Form Panel -->
      <div class="auth-form-panel p-6 is-flex is-flex-direction-column is-justify-content-center padi-bg-surface">
        <div class="mb-5">
          <div class="tagline-sub is-size-7 has-text-weight-bold has-text-primary is-uppercase mb-1">
            {{
              auth.needsSetup
                ? 'FIRST SUPERUSER SETUP'
                : mfaChallenge
                  ? 'TWO-FACTOR AUTHENTICATION'
                  : 'ADMIN AUTHENTICATION'
            }}
          </div>
          <h2 class="is-size-4 has-text-weight-bold my-0">
            {{
              auth.needsSetup
                ? 'Create First Superuser'
                : mfaChallenge
                  ? 'Enter Authenticator Code'
                  : 'Welcome to PadiBase'
            }}
          </h2>
          <p class="is-size-7 has-text-grey-light mt-1 mb-0">
            {{
              auth.needsSetup
                ? 'Initialize your PadiBase Studio instance by creating your primary administrator account.'
                : mfaChallenge
                  ? `Enter the 6-digit code from Google Authenticator for ${mfaChallenge.email}.`
                  : 'Sign in with your superuser credentials to access Studio.'
            }}
          </p>
        </div>

        <b-message v-if="errorMsg" type="is-danger" size="is-small" class="mb-4">
          {{ errorMsg }}
        </b-message>

        <form v-if="mfaChallenge" @submit.prevent="handleVerify2fa" class="is-flex is-flex-direction-column is-gap-3">
          <b-field label="6-Digit Authenticator Code">
            <b-input
              v-model="totpCode"
              type="text"
              inputmode="numeric"
              autocomplete="one-time-code"
              maxlength="6"
              required
              placeholder="123456"
            />
          </b-field>

          <div class="pt-1 is-flex is-flex-direction-column is-gap-2">
            <b-button
              native-type="submit"
              type="is-primary"
              expanded
              :loading="submitting"
              :disabled="submitting"
            >
              <span>Verify &amp; Sign In</span>
              <i class="fa-solid fa-shield-halved ml-1"></i>
            </b-button>
            <b-button
              type="is-dark"
              outlined
              expanded
              :disabled="submitting"
              @click="resetMfaChallenge"
            >
              Back to Sign In
            </b-button>
          </div>
        </form>

        <form v-else @submit.prevent="handleSubmit" class="is-flex is-flex-direction-column is-gap-3">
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

        <div class="is-hidden-tablet has-text-centered is-size-7 is-family-monospace has-text-grey mt-4">
          v{{ appVersion }} &bull; Padi Rust Ecosystem
        </div>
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
const appVersion = __APP_VERSION__

const email = ref('')
const password = ref('')
const confirmPassword = ref('')
const rememberMe = ref(true)
const submitting = ref(false)
const errorMsg = ref('')
const mfaChallenge = ref(null)
const totpCode = ref('')

onMounted(async () => {
  await auth.checkAuthStatus()
  if (auth.isAuthenticated) {
    router.replace('/')
  }
})

function resetMfaChallenge() {
  mfaChallenge.value = null
  totpCode.value = ''
  errorMsg.value = ''
}

async function handleVerify2fa() {
  if (!mfaChallenge.value?.mfaToken) return
  errorMsg.value = ''
  submitting.value = true
  try {
    await auth.verify2fa(mfaChallenge.value.mfaToken, totpCode.value, rememberMe.value)
    ui.notify({ type: 'positive', message: 'Signed in successfully.' })
    router.replace('/')
  } catch (err) {
    errorMsg.value = err?.message || 'Invalid authenticator code'
  } finally {
    submitting.value = false
  }
}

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
      const result = await auth.login(email.value, password.value, rememberMe.value)
      if (result?.requires2fa) {
        mfaChallenge.value = result
        totpCode.value = ''
        return
      }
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
.auth-page {
  height: 100vh;
  height: 100dvh;
  overflow-x: hidden;
  overflow-y: auto;
  -webkit-overflow-scrolling: touch;
}
.auth-card {
  width: 100%;
  max-width: 880px;
  margin: auto;
  display: grid;
  grid-template-columns: 5fr 7fr;
  border: 1px solid var(--bulma-border);
  border-radius: 20px;
  box-shadow: 0 18px 48px rgba(0, 0, 0, 0.45);
}
@media (max-width: 768px) {
  .auth-page {
    padding: 1rem !important;
    align-items: flex-start !important;
  }
  .auth-card {
    grid-template-columns: 1fr;
    max-width: 440px;
    border-radius: 16px;
    margin: auto 0;
  }
  .auth-showcase {
    padding: 1.25rem 1.25rem 1rem !important;
    border-bottom: 1px solid var(--bulma-border);
  }
  .auth-showcase .brand-pill {
    margin-bottom: 0.75rem !important;
  }
  .auth-logo-showcase {
    display: none;
  }
  .auth-headline {
    font-size: 1.125rem !important;
    margin-bottom: 0.25rem !important;
  }
  .auth-subline {
    font-size: 0.75rem !important;
  }
  .feature-list,
  .version-badge {
    display: none !important;
  }
  .auth-form-panel {
    padding: 1.5rem 1.25rem !important;
  }
  .auth-form-panel .mb-5 {
    margin-bottom: 1.25rem !important;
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
