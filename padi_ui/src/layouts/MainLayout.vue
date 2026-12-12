<template>
  <div class="fullscreen row no-wrap overflow-hidden padi-bg-base padi-shell-root">
    <!-- ================= MOBILE / TABLET TOP BAR (< 1024px) ================= -->
    <header class="padi-mobile-topbar items-center justify-between q-px-sm padi-border-b padi-bg-surface">
      <div class="row items-center no-wrap q-gutter-x-sm min-width-0">
        <button
          type="button"
          class="padi-btn-outline rounded-borders q-px-sm q-py-xs shrink-0"
          aria-label="Open navigation menu"
          @click="mobileNavOpen = !mobileNavOpen"
        >
          <i class="fa-solid fa-bars text-caption"></i>
        </button>
        <img src="/_padibase/favicon.svg" alt="PadiBase" class="brand-logo shrink-0" />
        <span class="brand-title text-weight-bolder text-white shrink-0">PadiBase</span>
        <span class="padi-badge-emerald font-mono rounded-borders text-caption-10 ellipsis">
          {{ currentPageTitle }}
        </span>
        <span
          class="font-mono rounded-borders text-caption-10 text-weight-bold shrink-0"
          :class="collectionsStore.isProduction ? 'padi-badge-rose' : 'padi-badge-amber'"
          :title="`Server Environment: ${collectionsStore.appEnv}`"
        >
          {{ collectionsStore.isProduction ? 'PROD' : 'DEV' }}
        </span>
      </div>
      <div class="row items-center no-wrap q-gutter-x-xs shrink-0">
        <button
          type="button"
          class="padi-btn-outline rounded-borders q-px-sm q-py-xs"
          title="Export All API"
          @click="showExportApiModal = true"
        >
          <i class="fa-solid fa-file-arrow-down text-indigo text-caption-11"></i>
        </button>
        <button
          type="button"
          class="padi-btn-outline rounded-borders q-px-sm q-py-xs"
          title="Quick Guide"
          @click="showGuideDialog = true"
        >
          <i class="fa-regular fa-circle-question text-emerald text-caption-11"></i>
        </button>
      </div>
    </header>

    <!-- Backdrop for mobile main nav drawer -->
    <div v-if="mobileNavOpen" class="padi-drawer-backdrop" @click="mobileNavOpen = false"></div>

    <!-- ================= LEFT NAVIGATION RAIL (MAIN MENU) ================= -->
    <aside class="padi-left-rail" :class="{ 'padi-left-rail--open': mobileNavOpen }">
      <!-- Top Brand Header (56px height) -->
      <div class="brand-header row items-center justify-between q-px-md padi-border-b">
        <div class="row items-center no-wrap q-gutter-x-sm">
          <img
            src="/_padibase/favicon.svg"
            alt="PadiBase"
            class="brand-logo shadow-3"
          />
          <div class="row items-center no-wrap q-gutter-x-xs">
            <span class="brand-title text-weight-bolder text-white">
              PadiBase
            </span>
            <span class="brand-badge font-mono text-weight-bold">
              STUDIO
            </span>
          </div>
        </div>
        <button
          type="button"
          class="padi-mobile-only-close padi-btn-outline rounded-borders q-px-xs q-py-xs"
          aria-label="Close navigation menu"
          @click="mobileNavOpen = false"
        >
          <i class="fa-solid fa-xmark text-caption"></i>
        </button>
      </div>

      <!-- Main Navigation Menu Items -->
      <nav class="col q-pa-sm q-gutter-y-xs overflow-auto">
        <button
          v-for="item in navItems"
          :key="item.path"
          type="button"
          class="padi-nav-btn"
          :class="{ 'padi-nav-active': isRouteActive(item.path) }"
          @click="navigateTo(item.path)"
        >
          <div class="nav-left">
            <i :class="[item.icon, 'nav-icon', !isRouteActive(item.path) ? item.iconColor : '']"></i>
            <span class="ellipsis">{{ item.label }}</span>
          </div>
          <span class="nav-badge">{{ item.badge }}</span>
        </button>
      </nav>

      <!-- Bottom Rail: Engine Info, Quick Guide & Admin Profile -->
      <div class="bottom-rail q-pa-sm q-gutter-y-xs padi-border-t">
        <!-- Active Database Engine Button -->
        <button
          type="button"
          class="engine-btn full-width row items-center justify-between q-px-sm q-py-xs text-caption cursor-pointer rounded-borders"
          @click="navigateTo('/settings')"
        >
          <span class="row items-center no-wrap q-gutter-x-xs">
            <i class="fa-solid fa-database text-emerald text-caption-10"></i>
            <span>Engine:</span>
          </span>
          <span class="font-mono text-weight-bold text-amber text-uppercase text-caption-10">
            {{ collectionsStore.dbEngine || 'SQLITE' }}
          </span>
        </button>

        <!-- Binary Footprint & Auth Hashing Specs -->
        <div class="specs-box q-px-xs q-py-xs text-caption-10">
          <div class="row items-center justify-between q-mb-xs">
            <span>Server Mode</span>
            <span
              class="font-mono text-weight-bold text-uppercase"
              :class="collectionsStore.isProduction ? 'text-rose' : 'text-emerald'"
            >
              {{ collectionsStore.isProduction ? 'PRODUCTION' : 'DEVELOPMENT' }}
            </span>
          </div>
          <div class="row items-center justify-between q-mb-xs">
            <span>Binary Footprint</span>
            <span class="font-mono text-emerald">Single Executable</span>
          </div>
          <div class="row items-center justify-between">
            <span>Auth Hashing</span>
            <span class="font-mono text-amber">Argon2id + JWT</span>
          </div>
        </div>

        <!-- Export All API Button -->
        <button
          type="button"
          class="export-api-btn full-width row items-center justify-between no-wrap q-px-sm q-py-xs cursor-pointer rounded-borders"
          @click="showExportApiModal = true; mobileNavOpen = false"
        >
          <span class="row items-center no-wrap q-gutter-x-sm">
            <i class="fa-solid fa-file-arrow-down text-indigo icon-fixed-16"></i>
            <span>Export All API</span>
          </span>
          <span class="font-mono text-indigo text-caption-9">JSON</span>
        </button>

        <!-- Quick Guide Button -->
        <button
          type="button"
          class="quick-guide-btn full-width row items-center no-wrap q-gutter-x-sm q-px-sm q-py-xs cursor-pointer rounded-borders"
          @click="showGuideDialog = true; mobileNavOpen = false"
        >
          <i class="fa-regular fa-circle-question text-emerald icon-fixed-16"></i>
          <span>Quick Guide</span>
        </button>

        <!-- Admin Profile & Logout Menu -->
        <div class="admin-card row items-center justify-between no-wrap q-px-sm q-py-xs cursor-pointer rounded-borders">
          <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
            <span class="admin-avatar row items-center justify-center text-white text-weight-bold shrink-0">
              AD
            </span>
            <div class="ellipsis">
              <div class="admin-name text-white text-weight-bold ellipsis">
                Superuser
              </div>
              <div class="admin-email text-padi-muted font-mono ellipsis">
                {{ authStore.adminEmail || 'admin@local' }}
              </div>
            </div>
          </div>
          <i class="fa-solid fa-ellipsis-vertical text-padi-muted q-ml-xs text-caption-11"></i>

          <q-menu anchor="top right" self="bottom right" :offset="[0, 8]">
            <q-list dense class="menu-list q-py-xs">
              <q-item clickable v-close-popup @click="router.push('/settings')">
                <q-item-section avatar class="menu-avatar">
                  <i class="fa-solid fa-user-shield text-padi-muted menu-icon"></i>
                </q-item-section>
                <q-item-section class="text-caption text-weight-semibold text-padi-main">
                  Manage Admins
                </q-item-section>
              </q-item>
              <q-separator dark class="q-my-xs" />
              <q-item clickable v-close-popup @click="handleLogout">
                <q-item-section avatar class="menu-avatar">
                  <i class="fa-solid fa-right-from-bracket text-rose menu-icon"></i>
                </q-item-section>
                <q-item-section class="text-caption text-weight-bold text-rose">
                  Sign Out (Logout)
                </q-item-section>
              </q-item>
            </q-list>
          </q-menu>
        </div>
      </div>
    </aside>

    <!-- ================= MAIN WORKSPACE ROUTER VIEW ================= -->
    <div class="col min-width-0 column no-wrap overflow-hidden relative padi-bg-surface">
      <div
        class="env-status-bar row items-center justify-between q-px-md text-caption-10 font-mono shrink-0"
        :class="collectionsStore.isProduction ? 'env-status-bar--prod' : 'env-status-bar--dev'"
      >
        <div class="row items-center no-wrap q-gutter-x-xs">
          <span
            class="env-dot"
            :class="collectionsStore.isProduction ? 'env-dot--prod' : 'env-dot--dev'"
          ></span>
          <span class="text-weight-bold text-uppercase">
            {{ collectionsStore.isProduction ? 'PRODUCTION SERVER' : 'DEVELOPMENT SERVER' }}
          </span>
          <span class="text-padi-muted">({{ collectionsStore.appEnv }})</span>
        </div>
        <div class="row items-center no-wrap q-gutter-x-sm text-padi-muted">
          <span>DB: <strong class="text-amber">{{ collectionsStore.dbEngine || 'SQLITE' }}</strong></span>
        </div>
      </div>
      <div class="col min-height-0 row no-wrap overflow-hidden relative">
        <router-view />
      </div>
    </div>

    <!-- Quick Guide Modal -->
    <q-dialog v-model="showGuideDialog">
      <q-card class="guide-modal padi-modal-card rounded-borders">
        <div class="row items-center justify-between q-px-lg q-py-md padi-border-b">
          <div class="row items-center q-gutter-x-sm">
            <div class="guide-icon-box row items-center justify-center padi-badge-emerald rounded-borders">
              <i class="fa-solid fa-book-open text-body2"></i>
            </div>
            <div>
              <div class="text-subtitle2 text-weight-bolder text-padi-main">PadiBase Studio Quick Guide</div>
              <div class="text-caption text-padi-muted">
                High-Performance Rust &amp; Axum BaaS Reference
              </div>
            </div>
          </div>
          <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
        </div>

        <q-card-section class="q-gutter-y-md text-caption text-padi-sec">
          <div class="q-pa-md padi-bg-card padi-border rounded-borders">
            <div class="text-weight-bold text-emerald q-mb-xs">1. Tables &amp; Data (Auto REST API + No N+1)</div>
            <div>
              Create collections/tables with auto-increment or UUID primary keys. Automatically
              exposes full CRUD endpoints <code class="text-emerald">/api/collections/{table}</code>
              with filter, sort, pagination, and single-query relation joins.
            </div>
          </div>

          <div class="q-pa-md padi-bg-card padi-border rounded-borders">
            <div class="text-weight-bold text-amber q-mb-xs">2. API Functions &amp; Route Overrides</div>
            <div>
              Write hot-reloaded server-side JS Functions in <code class="text-cyan">padi_functions/</code>
              with Active Record (<code class="text-emerald">ctx.table()</code>), auto-realtime SSE,
              paginated SQL (<code class="text-cyan">ctx.db.paginate()</code>), route overrides
              (<code class="text-amber">config.route</code>), and full AI IDE autocomplete (<code class="text-cyan">padibase.d.ts</code>).
            </div>
          </div>

          <div class="q-pa-md padi-bg-card padi-border rounded-borders">
            <div class="text-weight-bold text-cyan q-mb-xs">3. Storage Buckets (Storage-First Architecture)</div>
            <div>
              Create dedicated media asset buckets (e.g. <code class="text-emerald">avatar</code>,
              <code class="text-emerald">banners</code>), upload files, and copy public URLs
              <code class="text-amber">/api/storage/{bucket}/{file}</code>.
            </div>
          </div>
        </q-card-section>

        <div class="row justify-end q-px-lg q-py-sm padi-border-t padi-bg-base">
          <button type="button" class="padi-btn-emerald rounded-borders" @click="showGuideDialog = false">Got It</button>
        </div>
      </q-card>
    </q-dialog>

    <!-- Export All API Modal -->
    <ApiExportModal v-model="showExportApiModal" initial-scope="all" />
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { useCollectionsStore } from '../stores/collections'
import ApiExportModal from '../components/ApiExportModal.vue'

const router = useRouter()
const route = useRoute()
const authStore = useAuthStore()
const collectionsStore = useCollectionsStore()

const showGuideDialog = ref(false)
const showExportApiModal = ref(false)
const mobileNavOpen = ref(false)

function navigateTo(path) {
  mobileNavOpen.value = false
  router.push(path)
}

const navItems = [
  {
    path: '/tables',
    label: 'Tables & Data',
    icon: 'fa-solid fa-table-columns',
    iconColor: 'text-emerald',
    badge: 'No N+1',
  },
  {
    path: '/endpoints',
    label: 'API Functions',
    icon: 'fa-solid fa-bolt',
    iconColor: 'text-amber',
    badge: 'JS / Route',
  },
  {
    path: '/storage',
    label: 'Storage',
    icon: 'fa-solid fa-box-archive',
    iconColor: 'text-emerald',
    badge: 'Buckets',
  },
  {
    path: '/sqlbuilder',
    label: 'Visual Query Builder',
    icon: 'fa-solid fa-wand-magic-sparkles',
    iconColor: 'text-cyan',
    badge: 'SQL',
  },
  {
    path: '/realtime',
    label: 'Realtime Monitor',
    icon: 'fa-solid fa-wave-square',
    iconColor: 'text-cyan',
    badge: 'SSE Live',
  },
  {
    path: '/settings',
    label: 'Setting',
    icon: 'fa-solid fa-sliders',
    iconColor: 'text-indigo',
    badge: 'Config',
  },
]

function isRouteActive(path) {
  if (
    path === '/tables' &&
    (route.path === '/' || route.path.startsWith('/tables') || route.path.startsWith('/collections'))
  ) {
    return true
  }
  if (path === '/realtime' && (route.path.startsWith('/realtime') || route.path.startsWith('/logs'))) {
    return true
  }
  return route.path.startsWith(path)
}

const currentPageTitle = computed(() => {
  const active = navItems.find((i) => isRouteActive(i.path))
  return active ? active.label : 'Studio'
})

onMounted(async () => {
  await authStore.checkAuthStatus()
  if (!authStore.isAuthenticated) {
    router.replace('/login')
    return
  }
  await collectionsStore.fetchCollections()
})

function handleLogout() {
  authStore.logout()
  router.replace('/login')
}
</script>

<style scoped lang="scss">
.brand-header {
  height: 56px;
  flex-shrink: 0;
}

.brand-logo {
  width: 32px;
  height: 32px;
  border-radius: 8px;
}

.brand-title {
  font-size: 14px;
  letter-spacing: -0.02em;
}

.brand-badge {
  font-size: 9px;
  padding: 2px 6px;
  border-radius: 5px;
  background-color: rgba(16, 185, 129, 0.2);
  color: #34d399;
  border: 1px solid rgba(16, 185, 129, 0.35);
}

.bottom-rail {
  background-color: rgba(2, 6, 23, 0.55);
}

.engine-btn {
  background-color: rgba(15, 23, 42, 0.8);
  border: 1px solid #1e293b;
  color: #94a3b8;
  font-size: 11px;
}

.specs-box {
  color: #64748b;
}

.export-api-btn {
  background: rgba(99, 102, 241, 0.12);
  border: 1px solid rgba(99, 102, 241, 0.35);
  color: #e2e8f0;
  font-size: 12px;
  font-weight: 600;
}

.quick-guide-btn {
  background: transparent;
  border: none;
  color: #94a3b8;
  font-size: 12px;
  font-weight: 600;
}

.admin-card {
  background-color: rgba(15, 23, 42, 0.9);
  border: 1px solid #1e293b;
}

.admin-avatar {
  width: 26px;
  height: 26px;
  border-radius: 7px;
  background-color: #059669;
  font-size: 10px;
}

.admin-name {
  font-size: 11px;
  line-height: 1.2;
}

.admin-email {
  font-size: 10px;
}

.menu-list {
  min-width: 190px;
}

.menu-avatar {
  min-width: 28px;
}

.menu-icon {
  font-size: 12px;
}

.guide-modal {
  width: 620px;
  max-width: 94vw;
}

.guide-icon-box {
  width: 34px;
  height: 34px;
}

.icon-fixed-16 {
  width: 16px;
  text-align: center;
}

.text-caption-11 {
  font-size: 11px;
}

.text-caption-10 {
  font-size: 10px;
}

.text-caption-9 {
  font-size: 9px;
}

.min-height-0 {
  min-height: 0;
}

.env-status-bar {
  height: 26px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.env-status-bar--dev {
  background: rgba(245, 158, 11, 0.1);
  color: #fbbf24;
}

.env-status-bar--prod {
  background: rgba(244, 63, 94, 0.14);
  color: #fb7185;
}

.env-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  display: inline-block;
}

.env-dot--dev {
  background: #fbbf24;
  box-shadow: 0 0 6px rgba(251, 191, 36, 0.8);
}

.env-dot--prod {
  background: #fb7185;
  box-shadow: 0 0 6px rgba(251, 113, 133, 0.8);
}
</style>
