<template>
  <div class="fullscreen row items-center justify-center q-pa-md padi-bg-base overflow-auto">
    <div class="auth-card row full-width overflow-hidden shadow-24 rounded-borders">
      <!-- Left Showcase Panel (2/5 width on md+) -->
      <div class="col-12 col-md-5 padi-gradient q-pa-xl column justify-between text-white">
        <div>
          <div class="brand-pill row items-center q-gutter-x-sm q-px-md q-py-xs q-mb-lg">
            <img src="favicon.svg" alt="PadiBase Logo" class="brand-icon-20" />
            <span class="text-caption text-weight-bold tracking-wide">PadiBase Studio</span>
          </div>

          <h1 class="text-h5 text-weight-bolder q-mt-none q-mb-sm lh-tight">
            Manage Databases &amp; APIs with Ease
          </h1>
          <p class="text-caption text-emerald-light">
            PocketBase &amp; Supabase simplicity. High-performance Backend-as-a-Service powered by Rust &amp; Axum.
          </p>
        </div>

        <div class="feature-list q-gutter-y-sm q-my-lg text-caption">
          <div class="feature-item row items-center no-wrap q-gutter-x-sm q-pa-sm rounded-borders">
            <i class="fa-solid fa-table-cells text-amber feature-icon"></i>
            <span>Spreadsheet-like Table Editor &amp; Drawers</span>
          </div>
          <div class="feature-item row items-center no-wrap q-gutter-x-sm q-pa-sm rounded-borders">
            <i class="fa-solid fa-shield-halved text-emerald feature-icon"></i>
            <span>Visual Access Rules (Public, Auth, Roles)</span>
          </div>
          <div class="feature-item row items-center no-wrap q-gutter-x-sm q-pa-sm rounded-borders">
            <i class="fa-solid fa-database text-cyan feature-icon"></i>
            <span>Multi-DB: SQLite &bull; MySQL &bull; MariaDB &bull; Postgres</span>
          </div>
        </div>

        <div class="version-badge text-caption font-mono">
          v0.2 &bull; Padi Rust Ecosystem
        </div>
      </div>

      <!-- Right Login / Setup Form Panel (3/5 width on md+) -->
      <div class="col-12 col-md-7 q-pa-xl column justify-center padi-bg-surface">
        <div class="q-mb-lg">
          <div class="tagline-sub text-caption text-weight-bold text-emerald text-uppercase q-mb-xs">
            {{ auth.needsSetup ? 'FIRST SUPERUSER SETUP' : 'ADMIN AUTHENTICATION' }}
          </div>
          <h2 class="text-h5 text-weight-bolder text-padi-main q-my-none">
            {{ auth.needsSetup ? 'Create First Superuser' : 'Welcome to PadiBase' }}
          </h2>
          <p class="text-caption text-padi-muted q-mt-xs q-mb-none">
            {{
              auth.needsSetup
                ? 'Initialize your PadiBase Studio instance by creating your primary administrator account.'
                : 'Sign in with your superuser credentials to access Studio.'
            }}
          </p>
        </div>

        <div
          v-if="errorMsg"
          class="q-pa-sm q-mb-md text-caption text-weight-bold padi-badge-rose rounded-borders"
        >
          <i class="fa-solid fa-circle-exclamation q-mr-xs"></i>
          {{ errorMsg }}
        </div>

        <form @submit.prevent="handleSubmit" class="q-gutter-y-md">
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Admin Email
            </label>
            <input
              v-model="email"
              type="email"
              required
              placeholder="admin@padibase.local"
              class="auth-input padi-input full-width rounded-borders"
            />
          </div>

          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Password
            </label>
            <input
              v-model="password"
              type="password"
              required
              minlength="8"
              placeholder="••••••••••••"
              class="auth-input padi-input full-width rounded-borders"
            />
          </div>

          <div v-if="auth.needsSetup">
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Confirm Password
            </label>
            <input
              v-model="confirmPassword"
              type="password"
              required
              minlength="8"
              placeholder="••••••••••••"
              class="auth-input padi-input full-width rounded-borders"
            />
          </div>

          <label v-if="!auth.needsSetup" class="row items-center q-gutter-x-sm text-caption text-padi-sec cursor-pointer">
            <input v-model="rememberMe" type="checkbox" />
            <span>Remember me (stay signed in on this device)</span>
          </label>

          <div class="q-pt-xs">
            <button
              type="submit"
              :disabled="submitting"
              class="auth-submit-btn padi-btn-emerald full-width justify-center rounded-borders"
            >
              <span>{{ auth.needsSetup ? 'Create Superuser & Open Studio' : 'Sign In to Studio' }}</span>
              <i class="fa-solid fa-arrow-right text-caption"></i>
            </button>
          </div>
        </form>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useQuasar } from 'quasar'
import { useAuthStore } from '../../stores/auth'

const auth = useAuthStore()
const router = useRouter()
const $q = useQuasar()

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
      await auth.setupFirstAdmin(email.value, password.value, true)
      $q.notify({ type: 'positive', message: 'Superuser created successfully!' })
    } else {
      await auth.login(email.value, password.value, rememberMe.value)
      $q.notify({ type: 'positive', message: 'Logged in to PadiBase Studio successfully' })
    }
    router.replace('/')
  } catch (e) {
    errorMsg.value = e.message || 'Authentication failed'
  } finally {
    submitting.value = false
  }
}
</script>

<style scoped lang="scss">
.auth-card {
  max-width: 896px;
  border-radius: 24px;
  border: 1px solid rgba(16, 185, 129, 0.25);
  background-color: #0b1120;
}

.brand-pill {
  display: inline-flex;
  border-radius: 9999px;
  background: rgba(255, 255, 255, 0.08);
  border: 1px solid rgba(255, 255, 255, 0.16);
}

.brand-icon-20 {
  width: 20px;
  height: 20px;
}

.tracking-wide {
  letter-spacing: 0.04em;
}

.lh-tight {
  line-height: 1.25;
}

.text-emerald-light {
  color: rgba(167, 243, 208, 0.85);
  line-height: 1.6;
}

.feature-list {
  color: #ecfdf5;
}

.feature-item {
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.feature-icon {
  width: 18px;
  text-align: center;
}

.version-badge {
  font-size: 11px;
  color: rgba(110, 231, 183, 0.6);
}

.tagline-sub {
  letter-spacing: 0.08em;
  font-size: 11px;
}

.auth-input {
  padding: 10px 14px;
  font-size: 13px;
  border-radius: 12px;
}

.auth-submit-btn {
  padding: 11px 16px;
  font-size: 13px;
  border-radius: 12px;
}
</style>
