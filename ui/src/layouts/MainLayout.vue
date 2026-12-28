<template>
  <div class="fullscreen is-flex is-flex-direction-row is-clipped padi-bg-sub">
    <!-- Mobile Backdrop -->
    <div
      v-if="mobileNavOpen"
      class="padi-sidebar-backdrop"
      @click="mobileNavOpen = false"
    ></div>

    <!-- ================= LEFT GLASS HOVER SIDEBAR ================= -->
    <div class="padi-sidebar-rail">
      <aside
        class="padi-glass-sidebar"
        :class="{ 'padi-glass-sidebar--mobile-open': mobileNavOpen }"
      >
        <!-- Brand Header -->
        <router-link
          to="/tables"
          class="padi-sidebar-brand"
          @click="mobileNavOpen = false"
        >
          <div class="padi-sidebar-icon-slot">
            <img src="/logo.webp" alt="PadiBase" class="brand-logo" />
          </div>
          <div class="padi-sidebar-expand-content is-flex is-align-items-center is-gap-2">
            <span class="has-text-weight-bold is-size-6 has-text-white">
              Padi<span class="padi-brand-text">Base</span>
            </span>
            <span class="padi-nav-studio-badge is-family-monospace">STUDIO v{{ appVersion }}</span>
          </div>
        </router-link>

        <!-- Primary Navigation -->
        <nav class="padi-sidebar-nav">
          <button
            v-for="item in navItems"
            :key="item.path"
            type="button"
            class="padi-sidebar-item"
            :class="{ 'padi-sidebar-item--active': isRouteActive(item.path) }"
            :title="item.label"
            @click="navigateTo(item.path)"
          >
            <div class="padi-sidebar-icon-slot">
              <i :class="[item.icon]"></i>
            </div>
            <div class="padi-sidebar-expand-content is-flex is-align-items-center is-justify-content-space-between is-flex-grow-1 min-width-0">
              <span class="ellipsis">{{ item.label }}</span>
              <span class="padi-sidebar-badge is-family-monospace">{{ item.badge }}</span>
            </div>
          </button>
        </nav>

        <!-- Bottom Utility Actions -->
        <div class="padi-sidebar-footer">
          <button
            type="button"
            class="padi-sidebar-item"
            title="Export All API (JSON)"
            @click="showExportApiModal = true; mobileNavOpen = false"
          >
            <div class="padi-sidebar-icon-slot">
              <i class="fa-solid fa-file-arrow-down"></i>
            </div>
            <div class="padi-sidebar-expand-content">
              <span class="ellipsis">Export API</span>
            </div>
          </button>

          <button
            type="button"
            class="padi-sidebar-item"
            title="Quick Guide"
            @click="showGuideDialog = true; mobileNavOpen = false"
          >
            <div class="padi-sidebar-icon-slot">
              <i class="fa-solid fa-circle-question"></i>
            </div>
            <div class="padi-sidebar-expand-content">
              <span class="ellipsis">Quick Guide</span>
            </div>
          </button>

          <button
            type="button"
            class="padi-sidebar-item padi-sidebar-item--danger"
            title="Sign Out (Logout)"
            @click="handleLogout"
          >
            <div class="padi-sidebar-icon-slot">
              <i class="fa-solid fa-right-from-bracket"></i>
            </div>
            <div class="padi-sidebar-expand-content">
              <span class="ellipsis">Sign Out</span>
            </div>
          </button>
        </div>
      </aside>
    </div>

    <!-- ================= RIGHT CONTENT SHELL ================= -->
    <div class="padi-main-shell-col is-flex-grow-1 is-flex is-flex-direction-column min-width-0 min-height-0">
      <!-- Slim Glass Topbar -->
      <header class="padi-slim-topbar is-flex is-align-items-center is-justify-content-space-between is-gap-2 px-4">
        <div class="is-flex is-align-items-center is-gap-2 min-width-0">
          <button
            type="button"
            class="padi-mobile-menu-btn is-flex-shrink-0"
            aria-label="Open navigation"
            @click="mobileNavOpen = !mobileNavOpen"
          >
            <i class="fa-solid fa-bars"></i>
          </button>

          <div class="padi-topbar-crumb is-flex is-align-items-center is-gap-2 min-width-0">
            <router-link
              to="/tables"
              class="is-flex is-align-items-center is-gap-2 is-flex-shrink-0"
              style="text-decoration: none"
            >
              <span class="has-text-weight-bold is-size-6 has-text-white">
                Padi<span class="padi-brand-text">Base</span>
              </span>
              <span class="padi-nav-studio-badge is-family-monospace is-hidden-mobile">STUDIO v{{ appVersion }}</span>
            </router-link>
            <span class="has-text-grey is-hidden-mobile">/</span>
            <span class="has-text-weight-semibold has-text-grey-lighter is-size-7 ellipsis">{{ currentPageTitle }}</span>
          </div>
        </div>

        <div class="is-flex is-align-items-center is-gap-2 is-flex-shrink-0">
          <a
            href="https://github.com/wibiesana/PadiBase"
            target="_blank"
            rel="noopener noreferrer"
            class="padi-icon-link-pill"
            title="GitHub Repository (wibiesana/PadiBase)"
            aria-label="Open PadiBase on GitHub"
          >
            <svg viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden="true">
              <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8Z" />
            </svg>
          </a>
          <span
            class="padi-env-pill is-family-monospace"
            :class="tablesStore.isProduction ? 'padi-env-pill--prod' : 'padi-env-pill--dev'"
            :title="`Server Environment: ${tablesStore.appEnv} · DB: ${tablesStore.dbEngine || 'SQLITE'}`"
          >
            <span class="env-dot" :class="tablesStore.isProduction ? 'env-dot--prod' : 'env-dot--dev'"></span>
            <span class="is-hidden-mobile">{{ tablesStore.isProduction ? 'PRODUCTION' : 'DEVELOPMENT' }}</span>
            <span class="is-hidden-tablet">{{ tablesStore.isProduction ? 'PROD' : 'DEV' }}</span>
            <span class="opacity-75">&bull;</span>
            <span>{{ (tablesStore.dbEngine || 'SQLITE').toUpperCase() }}</span>
          </span>

          <b-dropdown position="is-bottom-left" :mobile-modal="false" aria-role="menu">
            <template #trigger>
              <button type="button" class="padi-user-pill">
                <i class="fa-solid fa-circle-user has-text-primary"></i>
                <span class="is-hidden-mobile ellipsis padi-user-email">
                  {{ authStore.adminEmail || 'Superuser' }}
                </span>
                <i class="fa-solid fa-chevron-down is-size-7 opacity-75"></i>
              </button>
            </template>

            <b-dropdown-item aria-role="menuitem" @click="router.push('/settings')">
              <i class="fa-solid fa-user-shield mr-2"></i>
              <span>Manage Admins &amp; Settings</span>
            </b-dropdown-item>
            <hr class="dropdown-divider" />
            <b-dropdown-item aria-role="menuitem" @click="handleLogout">
              <i class="fa-solid fa-right-from-bracket has-text-danger mr-2"></i>
              <span class="has-text-danger has-text-weight-bold">Sign Out (Logout)</span>
            </b-dropdown-item>
          </b-dropdown>
        </div>
      </header>

      <!-- ================= MAIN WORKSPACE ROUTER VIEW ================= -->
      <div class="is-flex-grow-1 min-height-0 is-flex is-flex-wrap-nowrap is-clipped is-relative">
        <router-view v-slot="{ Component, route: currentRoute }">
          <Transition name="padi-page" mode="out-in">
            <component :is="Component" :key="currentRoute.path.split('/')[1] || 'root'" />
          </Transition>
        </router-view>
      </div>
    </div>

    <!-- Quick Guide Modal (Buefy) -->
    <b-modal v-model="showGuideDialog" has-modal-card :can-cancel="['escape', 'outside']">
      <div class="modal-card guide-modal">
        <header class="modal-card-head">
          <div class="is-flex is-align-items-center is-gap-2 is-flex-grow-1">
            <div class="guide-icon-box is-flex is-align-items-center is-justify-content-center tag is-primary is-light rounded-borders">
              <i class="fa-solid fa-book-open"></i>
            </div>
            <div>
              <div class="is-size-6 has-text-weight-bold">
                PadiBase Studio Quick Guide
                <span class="tag is-dark is-family-monospace is-size-7 ml-1">v{{ appVersion }}</span>
              </div>
              <div class="is-size-7 has-text-grey">High-Performance Rust &amp; Axum BaaS Reference</div>
            </div>
          </div>
          <button type="button" class="delete" aria-label="close" @click="showGuideDialog = false"></button>
        </header>

        <section class="modal-card-body is-flex is-flex-direction-column is-gap-2 is-size-7 has-text-grey-lighter">
          <div class="p-3 padi-bg-card padi-border rounded-borders">
            <div class="has-text-weight-bold has-text-primary mb-1">1. Tables &amp; Data (Auto REST API + No N+1)</div>
            <div>
              Create tables with auto-increment or UUID primary keys. Automatically
              exposes full CRUD endpoints <code class="has-text-primary">/api/{table}</code>
              with filter, sort, pagination, and single-query relation joins.
            </div>
          </div>

          <div class="p-3 padi-bg-card padi-border rounded-borders">
            <div class="has-text-weight-bold has-text-warning mb-1">2. API Functions &amp; Route Overrides</div>
            <div>
              Write hot-reloaded server-side JS Functions in <code class="has-text-info">padi_functions/</code>
              with Active Record (<code class="has-text-primary">ctx.table()</code>), auto-realtime SSE,
              paginated SQL (<code class="has-text-info">ctx.db.paginate()</code>), route overrides
              (<code class="has-text-warning">config.route</code>), and full AI IDE autocomplete (<code class="has-text-info">padibase.d.ts</code>).
            </div>
          </div>

          <div class="p-3 padi-bg-card padi-border rounded-borders">
            <div class="has-text-weight-bold has-text-info mb-1">3. Storage Buckets (Storage-First Architecture)</div>
            <div>
              Create dedicated media asset buckets (e.g. <code class="has-text-primary">avatar</code>,
              <code class="has-text-primary">banners</code>), upload files with optional auto-WebP optimization,
              and copy direct URLs <code class="has-text-warning">/api/storage/{bucket}/{file}</code> for use in your tables or apps.
            </div>
          </div>

          <div class="p-3 padi-bg-card padi-border rounded-borders">
            <div class="has-text-weight-bold has-text-link mb-1">4. Visual Query Builder (Active Record &amp; Raw SQL)</div>
            <div>
              Design multi-table <code class="has-text-info">JOIN</code>s, filters, aggregations, and atomic transactions
              visually without hand-writing boilerplate, then export directly as a live JS Function
              (<code class="has-text-primary">ctx.table()</code> or <code class="has-text-info">ctx.db.paginate()</code>).
            </div>
          </div>

          <div class="p-3 padi-bg-card padi-border rounded-borders">
            <div class="has-text-weight-bold has-text-success mb-1">5. Access Rules (RBAC) &amp; Auth Tables</div>
            <div>
              Secure every endpoint per-operation using expressions like <code class="has-text-success">public</code>,
              <code class="has-text-info">@request.auth.id != ""</code>, <code class="has-text-link">user_id = @request.auth.id</code>,
              or role checks via the <strong>Visual Rule Builder</strong>. Auth tables automatically expose login &amp; register JWT APIs.
            </div>
          </div>

          <div class="p-3 padi-bg-card padi-border rounded-borders">
            <div class="has-text-weight-bold has-text-primary mb-1">6. Backups, Cron Jobs, Realtime SSE &amp; API Export</div>
            <div>
              In <strong>Settings → Backups</strong>, SQLite creates an atomic <code>data.db</code> + <code>storage/</code> <code>.zip</code>
              (with 1-click Restore), while MySQL/MariaDB/Postgres create a streamed <code>database.json</code> + <code>storage/</code> archive
              (use <code>mysqldump</code> / <code>pg_dump</code> for native SQL restore). Always store backups off-site along with <code>.env</code> and <code>padi_functions/</code>,
              schedule <strong>Cron Jobs</strong>, and export endpoints via <strong>Export API</strong>.
            </div>
          </div>
        </section>

        <footer class="modal-card-foot is-justify-content-flex-end">
          <b-button type="is-primary" size="is-small" @click="showGuideDialog = false">Got It</b-button>
        </footer>
      </div>
    </b-modal>

    <!-- Export All API Modal -->
    <ApiExportModal v-model="showExportApiModal" initial-scope="all" />
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { useTablesStore } from '../stores/table'
import ApiExportModal from '../components/ApiExportModal.vue'

const router = useRouter()
const route = useRoute()
const authStore = useAuthStore()
const tablesStore = useTablesStore()
const appVersion = __APP_VERSION__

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
    iconColorClass: 'nav-ico--emerald',
    activeClass: 'padi-nav-active--emerald',
    badge: 'No N+1',
  },
  {
    path: '/endpoints',
    label: 'API Functions',
    icon: 'fa-solid fa-bolt',
    iconColorClass: 'nav-ico--amber',
    activeClass: 'padi-nav-active--amber',
    badge: 'JS / Route',
  },
  {
    path: '/storage',
    label: 'Storage',
    icon: 'fa-solid fa-box-archive',
    iconColorClass: 'nav-ico--cyan',
    activeClass: 'padi-nav-active--cyan',
    badge: 'Buckets',
  },
  {
    path: '/sqlbuilder',
    label: 'Visual Query Builder',
    icon: 'fa-solid fa-wand-magic-sparkles',
    iconColorClass: 'nav-ico--purple',
    activeClass: 'padi-nav-active--purple',
    badge: 'SQL',
  },
  {
    path: '/settings',
    label: 'Setting',
    icon: 'fa-solid fa-sliders',
    iconColorClass: 'nav-ico--indigo',
    activeClass: 'padi-nav-active--indigo',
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
  await tablesStore.fetchTables()
})

function handleLogout() {
  authStore.logout()
  router.replace('/login')
}
</script>

<style scoped>
/* Left Glass Hover Sidebar */
.padi-sidebar-rail {
  width: 62px;
  flex-shrink: 0;
  position: relative;
  z-index: 1600;
}

.padi-glass-sidebar {
  position: fixed;
  top: 0;
  left: 0;
  bottom: 0;
  width: 62px;
  display: flex;
  flex-direction: column;
  padding: 8px;
  overflow: hidden;
  background: linear-gradient(180deg, rgba(15, 27, 51, 0.86) 0%, rgba(9, 17, 31, 0.9) 100%);
  -webkit-backdrop-filter: blur(18px) saturate(145%);
  backdrop-filter: blur(18px) saturate(145%);
  border-right: 1px solid rgba(255, 255, 255, 0.14);
  box-shadow: 4px 0 24px rgba(0, 0, 0, 0.32), inset -1px 0 0 rgba(255, 255, 255, 0.08);
  transition: width 0.24s cubic-bezier(0.22, 1, 0.36, 1),
    background 0.24s ease,
    box-shadow 0.24s ease,
    border-color 0.24s ease;
  z-index: 1600;
}

@media (hover: hover) and (min-width: 1024px) {
  .padi-glass-sidebar:hover {
    width: 244px;
    background: linear-gradient(160deg, rgba(16, 30, 56, 0.82) 0%, rgba(9, 17, 31, 0.88) 100%);
    border-right-color: rgba(251, 191, 36, 0.35);
    box-shadow: 16px 0 48px rgba(0, 0, 0, 0.65), inset -1px 0 0 rgba(255, 255, 255, 0.16);
  }
}

.padi-sidebar-brand {
  height: 44px;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 4px;
  margin-bottom: 10px;
  border-radius: 10px;
  text-decoration: none;
  flex-shrink: 0;
}

.padi-sidebar-icon-slot {
  width: 38px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  font-size: 14px;
}

.padi-sidebar-expand-content {
  opacity: 0;
  transform: translateX(-6px);
  white-space: nowrap;
  pointer-events: none;
  transition: opacity 0.18s ease, transform 0.18s ease;
}

.padi-glass-sidebar:hover .padi-sidebar-expand-content,
.padi-glass-sidebar--mobile-open .padi-sidebar-expand-content {
  opacity: 1;
  transform: translateX(0);
  pointer-events: auto;
}

.padi-sidebar-nav {
  flex: 1 1 0%;
  display: flex;
  flex-direction: column;
  gap: 6px;
  overflow-y: auto;
  overflow-x: hidden;
  padding-top: 4px;
}

.padi-sidebar-footer {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding-top: 10px;
  margin-top: 8px;
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  flex-shrink: 0;
}

.padi-sidebar-item {
  width: 100%;
  height: 40px;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 0 4px;
  border-radius: 10px;
  border: 1px solid transparent;
  background: transparent;
  color: #94a3b8;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
  text-align: left;
  transition: background-color 0.16s ease, color 0.16s ease, border-color 0.16s ease, box-shadow 0.16s ease;
}

.padi-sidebar-item:hover:not(.padi-sidebar-item--active) {
  background-color: rgba(255, 255, 255, 0.07);
  color: #ffffff;
}

.padi-sidebar-item--active {
  background: linear-gradient(135deg, rgba(245, 158, 11, 0.22) 0%, rgba(14, 165, 233, 0.12) 100%);
  border-color: rgba(251, 191, 36, 0.45);
  color: #fcd34d;
  box-shadow: 0 4px 16px rgba(245, 158, 11, 0.16);
}

.padi-sidebar-item--danger:hover {
  background-color: rgba(248, 113, 113, 0.14) !important;
  color: #fca5a5 !important;
}

.padi-sidebar-badge {
  font-size: 9px;
  padding: 2px 6px;
  border-radius: 5px;
  background: rgba(255, 255, 255, 0.07);
  color: #cbd5e1;
  margin-right: 6px;
}

.padi-sidebar-item--active .padi-sidebar-badge {
  background: rgba(251, 191, 36, 0.2);
  color: #fde68a;
}

/* Slim Glass Topbar */
.padi-main-shell-col {
  width: 100%;
  max-width: 100%;
  overflow: hidden;
}

.padi-slim-topbar {
  height: 50px;
  min-width: 0;
  max-width: 100%;
  flex-shrink: 0;
  background: rgba(9, 17, 31, 0.72);
  -webkit-backdrop-filter: blur(16px);
  backdrop-filter: blur(16px);
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  z-index: 1400;
}

@media (max-width: 639px) {
  .padi-slim-topbar {
    padding-left: 10px !important;
    padding-right: 10px !important;
  }
  .padi-env-pill {
    font-size: 10px !important;
    padding: 3px 8px !important;
  }
  .padi-user-pill {
    padding: 5px 8px !important;
    gap: 5px !important;
  }
}

.padi-topbar-ws-chip {
  font-size: 10px;
  font-weight: 800;
  padding: 3px 7px;
  border-radius: 6px;
  background: rgba(245, 158, 11, 0.18);
  color: #fbbf24;
  border: 1px solid rgba(251, 191, 36, 0.35);
}

.padi-user-pill {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 5px 11px;
  border-radius: 9999px;
  background: rgba(21, 34, 56, 0.75);
  border: 1px solid rgba(255, 255, 255, 0.1);
  color: #e2e8f0;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: border-color 0.16s ease, background-color 0.16s ease;
}

.padi-user-pill:hover {
  background: rgba(21, 34, 56, 0.95);
  border-color: rgba(251, 191, 36, 0.4);
}

.padi-user-email {
  max-width: 160px;
}

.padi-mobile-menu-btn {
  display: none;
  width: 34px;
  height: 34px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: rgba(21, 34, 56, 0.75);
  color: #e2e8f0;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.padi-sidebar-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(6, 11, 22, 0.65);
  backdrop-filter: blur(4px);
  z-index: 1590;
}

@media (max-width: 1023px) {
  .padi-sidebar-rail {
    width: 0;
  }
  .padi-glass-sidebar {
    width: 244px;
    transform: translateX(-100%);
    transition: transform 0.24s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .padi-glass-sidebar.padi-glass-sidebar--mobile-open {
    transform: translateX(0);
  }
  .padi-mobile-menu-btn {
    display: inline-flex;
  }
}

.padi-brand-text {
  color: #fbbf24;
  letter-spacing: -0.02em;
}
.padi-nav-studio-badge {
  font-size: 9px;
  font-weight: 700;
  padding: 2px 6px;
  border-radius: 5px;
  background-color: rgba(14, 165, 233, 0.16);
  color: #7dd3fc;
  border: 1px solid rgba(56, 189, 248, 0.35);
}
.padi-icon-link-pill {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  border-radius: 9999px;
  background-color: rgba(21, 34, 56, 0.55);
  border: 1px solid var(--bulma-border);
  color: #cbd5e1;
  transition: background-color 0.15s ease, border-color 0.15s ease, color 0.15s ease;
}
.padi-icon-link-pill:hover {
  background-color: rgba(21, 34, 56, 0.95);
  border-color: rgba(251, 191, 36, 0.45);
  color: #ffffff;
}
.padi-version-pill {
  display: inline-flex;
  align-items: center;
  font-size: 11px;
  font-weight: 600;
  padding: 4px 9px;
  border-radius: 9999px;
  background-color: rgba(21, 34, 56, 0.55);
  border: 1px solid var(--bulma-border);
  color: #94a3b8;
}
.padi-env-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 11px;
  font-weight: 700;
  padding: 4px 10px;
  border-radius: 9999px;
  background-color: rgba(21, 34, 56, 0.8);
  border: 1px solid var(--bulma-border);
  color: #e2e8f0;
}
.padi-env-pill--prod {
  background-color: rgba(220, 38, 38, 0.22);
  border-color: rgba(248, 113, 113, 0.45);
  color: #fca5a5;
}
.brand-logo {
  width: 28px;
  height: 28px;
  border-radius: 7px;
  object-fit: cover;
}
.brand-title {
  font-size: 14px;
  letter-spacing: -0.02em;
}
.brand-badge {
  font-size: 9px;
  padding: 2px 6px;
  border-radius: 5px;
  background-color: hsla(var(--bulma-primary-h), var(--bulma-primary-s), var(--bulma-primary-l), 0.2);
  color: var(--bulma-primary);
  border: 1px solid hsla(var(--bulma-primary-h), var(--bulma-primary-s), var(--bulma-primary-l), 0.35);
}
.bottom-rail {
  background-color: var(--bulma-scheme-main-bis);
}
.engine-btn {
  background-color: var(--bulma-scheme-main-ter);
  border: 1px solid var(--bulma-border);
  color: var(--bulma-text-weak);
  font-size: 11px;
}
.specs-box {
  color: var(--bulma-text-weak);
}
.export-api-btn {
  width: 100%;
  background: hsla(var(--bulma-link-h), var(--bulma-link-s), var(--bulma-link-l), 0.1);
  border: 1px solid hsla(var(--bulma-link-h), var(--bulma-link-s), var(--bulma-link-l), 0.3);
  color: var(--bulma-text-strong);
  font-size: 12px;
  font-weight: 600;
}
.quick-guide-btn {
  width: 100%;
  background: transparent;
  border: none;
  color: var(--bulma-text-weak);
  font-size: 12px;
  font-weight: 600;
}
.admin-card {
  background-color: var(--bulma-scheme-main-ter);
  border: 1px solid var(--bulma-border);
}
.admin-avatar {
  width: 26px;
  height: 26px;
  border-radius: 7px;
  background-color: var(--bulma-primary);
  color: var(--bulma-primary-invert) !important;
  font-size: 10px;
}
.admin-name {
  font-size: 11px;
  line-height: 1.2;
}
.admin-email {
  font-size: 10px;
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
  border-bottom: 1px solid var(--bulma-border);
}
.env-status-bar--dev {
  background: hsla(var(--bulma-warning-h), var(--bulma-warning-s), var(--bulma-warning-l), 0.15);
  color: var(--bulma-warning-on-scheme, var(--bulma-warning));
}
.env-status-bar--prod {
  background: hsla(var(--bulma-danger-h), var(--bulma-danger-s), var(--bulma-danger-l), 0.14);
  color: var(--bulma-danger);
}
.env-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  display: inline-block;
}
.env-dot--dev {
  background: var(--bulma-warning);
}
.env-dot--prod {
  background: var(--bulma-danger);
}
</style>
