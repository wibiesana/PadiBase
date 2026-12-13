<template>
  <div class="col min-width-0 row no-wrap overflow-hidden relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: SETTINGS TABS ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <div class="padi-sub-header">
        <div class="row items-center justify-between q-mb-sm">
          <div class="row items-center no-wrap q-gutter-x-sm">
            <div class="settings-icon-box row items-center justify-center padi-badge-emerald rounded-borders">
              <i class="fa-solid fa-sliders text-caption-11"></i>
            </div>
            <div>
              <div class="row items-center no-wrap q-gutter-x-xs">
                <span class="settings-header-title text-weight-bolder text-uppercase text-padi-main text-caption-11">
                  Settings
                </span>
                <span class="tab-count-badge padi-badge-emerald font-mono rounded-borders text-caption-10">
                  {{ settingTabs.length }}
                </span>
              </div>
              <div class="text-padi-dim text-caption-10">System &amp; Configuration</div>
            </div>
          </div>
        </div>

        <div class="padi-search-wrap">
          <i class="fa-solid fa-magnifying-glass search-icon"></i>
          <input v-model="tabSearch" type="text" placeholder="Search settings..." class="padi-input rounded-borders" />
        </div>
      </div>

      <nav class="col overflow-auto q-pa-sm">
        <div
          v-for="t in filteredTabs"
          :key="t.id"
          class="padi-sub-item rounded-borders"
          :class="{ 'padi-sub-item-active': activeTab === t.id }"
          @click="activeTab = t.id; mobileSidebarOpen = false"
        >
          <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
            <span class="sub-item-icon">
              <i :class="t.icon"></i>
            </span>
            <div class="ellipsis">
              <div class="sub-item-title font-mono ellipsis">{{ t.title }}</div>
              <div class="sub-item-sub text-padi-dim ellipsis text-caption-10">
                {{ t.sub }}
              </div>
            </div>
          </div>
          <span class="sub-item-badge rounded-borders">{{ t.badge }}</span>
        </div>
      </nav>
    </aside>

    <!-- ================= SETTINGS MAIN CONTENT AREA ================= -->
    <main class="col min-width-0 column no-wrap overflow-hidden padi-bg-surface">
      <div class="padi-sub-toggle-bar">
        <button
          type="button"
          class="padi-btn-outline rounded-borders text-caption-11"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-sliders text-indigo"></i>
          <span>Settings Menu</span>
        </button>
        <span class="font-mono text-caption text-weight-bold text-padi-main ellipsis">
          {{ settingTabs.find((t) => t.id === activeTab)?.title || 'Settings' }}
        </span>
      </div>
      <div class="col overflow-auto q-pa-lg">
      <div class="settings-container q-mx-auto q-gutter-y-md" :class="{ 'settings-container-wide': activeTab === 'cron' }">
        <!-- 1. Application & DB -->
        <div v-if="activeTab === 'app'" class="q-gutter-y-md">
          <div class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
            <div class="text-subtitle2 text-weight-bolder text-padi-main q-pb-sm padi-border-b">
              Application Identity
            </div>

            <div class="row q-col-gutter-md q-row-gutter-md">
              <div class="col-12 col-md-6">
                <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">App Name</label>
                <input v-model="appSettings.app_name" class="padi-input full-width rounded-borders" />
              </div>
              <div class="col-12 col-md-6">
                <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                  App Public URL
                </label>
                <input v-model="appSettings.app_url" class="padi-input full-width font-mono rounded-borders" />
              </div>
            </div>

            <div class="row items-center justify-between q-pt-sm">
              <label class="row items-center no-wrap q-gutter-x-sm text-caption text-padi-sec cursor-pointer">
                <input v-model="appSettings.hide_controls" type="checkbox" />
                <span>Hide developer controls on public pages</span>
              </label>
              <button type="button" class="padi-btn-emerald rounded-borders" @click="saveSettings">
                Save App Settings
              </button>
            </div>
          </div>

          <div class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
            <div class="row items-center justify-between q-pb-sm padi-border-b">
              <div>
                <div class="text-subtitle2 text-weight-bolder text-padi-main">Active Database Engine</div>
                <div class="text-caption text-padi-muted">
                  Configured via environment variables (<code class="font-mono text-emerald">PADI_DATABASE_URL</code>).
                </div>
              </div>
              <span class="engine-badge padi-badge-amber font-mono text-uppercase rounded-borders text-caption-11">
                {{ collectionsStore.dbEngine || 'SQLITE' }}
              </span>
            </div>

            <div class="row items-center justify-between">
              <div>
                <div class="text-caption text-weight-bold text-padi-main">Schema Blueprint</div>
                <div class="text-caption text-padi-muted text-caption-11">
                  Export collection structures and field blueprints as JSON.
                </div>
              </div>
              <button type="button" class="padi-btn-outline rounded-borders" @click="exportSchemaJson">
                <i class="fa-solid fa-download text-emerald text-caption-11"></i>
                <span>Export schema.json</span>
              </button>
            </div>

            <div class="padi-border-t q-pt-md row items-center justify-between q-gutter-x-md">
              <div>
                <div class="text-caption text-weight-bold text-padi-main">API Client Collection</div>
                <div class="text-caption text-padi-muted text-caption-11">
                  Export all tables, custom APIs, auth &amp; storage endpoints for Postman, Insomnia, Thunder Client, Bruno &amp; other API clients.
                </div>
              </div>
              <button type="button" class="padi-btn-outline rounded-borders" @click="showExportApiModal = true">
                <i class="fa-solid fa-file-arrow-down text-indigo text-caption-11"></i>
                <span>Export All API</span>
              </button>
            </div>
          </div>

          <div v-if="runtimeEnv" class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
            <div class="row items-center justify-between q-pb-sm padi-border-b">
              <div>
                <div class="text-subtitle2 text-weight-bolder text-padi-main">Multi-Node &amp; Security (.env)</div>
                <div class="text-caption text-padi-muted text-caption-11">
                  Configured via <code class="font-mono text-cyan">.env</code> / environment variables. Edit <code class="font-mono text-cyan">.env</code> and restart <code class="font-mono text-emerald">padiBase</code> to apply changes.
                </div>
              </div>
              <span class="padi-badge-slate font-mono text-uppercase rounded-borders text-caption-10">
                READ-ONLY
              </span>
            </div>

            <div class="row q-col-gutter-sm q-row-gutter-sm">
              <div class="col-12 col-sm-6">
                <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 text-padi-muted font-mono">APP_ENV</div>
                  <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                    {{ runtimeEnv.app_env || 'development' }}
                  </div>
                </div>
              </div>
              <div class="col-12 col-sm-6">
                <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 text-padi-muted font-mono">ADMIN_UI_ENABLED / ADMIN_ALLOWED_IPS</div>
                  <div class="text-caption font-mono text-weight-bold q-mt-xs" :class="runtimeEnv.admin_ui_enabled ? 'text-emerald' : 'text-rose'">
                    {{ runtimeEnv.admin_ui_enabled ? 'UI Enabled' : 'UI Disabled (404)' }} •
                    <span class="text-padi-main">{{ runtimeEnv.admin_allowed_ips || 'All IPs (*)' }}</span>
                  </div>
                </div>
              </div>
              <div class="col-12 col-sm-6">
                <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 text-padi-muted font-mono">REALTIME_REDIS_URL</div>
                  <div class="text-caption font-mono text-weight-bold q-mt-xs" :class="runtimeEnv.realtime_redis_enabled ? 'text-emerald' : 'text-padi-main'">
                    {{ runtimeEnv.realtime_redis_enabled ? `Redis Pub/Sub (${runtimeEnv.realtime_redis_channel})` : 'In-Memory (Single-Node)' }}
                  </div>
                </div>
              </div>
              <div class="col-12 col-sm-6">
                <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 text-padi-muted font-mono">STORAGE_DRIVER / STORAGE_DIR</div>
                  <div class="text-caption font-mono text-weight-bold text-padi-main ellipsis q-mt-xs" :title="runtimeEnv.storage_dir">
                    <span class="text-emerald">{{ (runtimeEnv.storage_driver || 'local').toUpperCase() }}</span> •
                    {{ runtimeEnv.storage_driver === 's3' ? `${runtimeEnv.s3_bucket || '-'} (${runtimeEnv.s3_endpoint || '-'})` : runtimeEnv.storage_dir }}
                  </div>
                </div>
              </div>
              <div class="col-12 col-sm-6">
                <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 text-padi-muted font-mono">CRON_ENABLED / CRON_DISTRIBUTED_LOCK</div>
                  <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                    {{ runtimeEnv.cron_enabled ? 'Cron ON' : 'Cron OFF' }} •
                    {{ runtimeEnv.cron_distributed_lock ? 'Lock ON (_cron_locks)' : 'Lock OFF' }}
                  </div>
                </div>
              </div>
              <div class="col-12 col-sm-6">
                <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 text-padi-muted font-mono">SCHEMA_CACHE_TTL_SECS</div>
                  <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                    {{ runtimeEnv.schema_cache_ttl_secs > 0 ? `${runtimeEnv.schema_cache_ttl_secs}s` : 'Never expire (0s)' }}
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 2. Roles (RBAC) -->
        <div v-else-if="activeTab === 'roles'" class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
          <div class="row items-center justify-between q-pb-sm padi-border-b">
            <div>
              <div class="text-subtitle2 text-weight-bolder text-padi-main">
                User Roles &amp; RBAC Management
              </div>
              <div class="text-caption text-padi-muted text-caption-11">
                Roles recognized by PadiBase for API Rules authorization (<code class="text-emerald">@request.auth.role</code>).
              </div>
            </div>
            <span class="padi-badge-emerald font-mono rounded-borders">{{ roles.length }} active roles</span>
          </div>

          <div class="row q-gutter-sm q-pa-md padi-bg-surface padi-border rounded-borders">
            <span
              v-for="r in roles"
              :key="r"
              class="role-badge padi-badge-emerald font-mono row items-center no-wrap q-gutter-x-xs rounded-borders text-caption-11"
            >
              <span>{{ r }}</span>
              <i
                v-if="!['admin', 'user'].includes(r)"
                class="fa-solid fa-xmark cursor-pointer text-rose"
                @click="removeRole(r)"
              ></i>
            </span>
          </div>

          <div class="row items-center q-gutter-x-sm">
            <input
              v-model="newRole"
              placeholder="e.g. cashier, operator, vendor"
              class="new-role-input padi-input font-mono rounded-borders"
              @keyup.enter="addRole"
            />
            <button type="button" class="padi-btn-emerald rounded-borders" @click="addRole">
              <i class="fa-solid fa-plus text-caption-10"></i>
              <span>Add Role</span>
            </button>
          </div>
        </div>

        <!-- 3. Admin Accounts -->
        <div v-else-if="activeTab === 'admins'" class="q-gutter-y-md">
          <div class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
            <div class="text-subtitle2 text-weight-bolder text-padi-main q-pb-sm padi-border-b">
              Authorized Superusers
            </div>
            <table class="padi-spreadsheet-table">
              <thead>
                <tr>
                  <th>SUPERUSER EMAIL</th>
                  <th>CREATED AT</th>
                  <th class="text-right">ACTIONS</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="adm in admins" :key="adm.id || adm.email">
                  <td class="text-emerald font-mono">{{ adm.email }}</td>
                  <td>{{ adm.created_at || '-' }}</td>
                  <td class="text-right">
                    <button
                      type="button"
                      class="padi-btn-outline rounded-borders"
                      @click="openChangePasswordDialog(adm.email)"
                    >
                      <i class="fa-solid fa-key text-caption-10"></i>
                      <span>Change Password</span>
                    </button>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>

          <div class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
            <div class="text-caption text-weight-bolder text-uppercase text-padi-sec">
              Add New Superuser
            </div>
            <div class="row q-col-gutter-md q-row-gutter-md">
              <div class="col-12 col-md-6">
                <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Email</label>
                <input v-model="newAdminEmail" type="email" placeholder="ops@domain.local" class="padi-input full-width rounded-borders" />
              </div>
              <div class="col-12 col-md-6">
                <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Password</label>
                <input v-model="newAdminPassword" type="password" placeholder="Min 8 characters" class="padi-input full-width rounded-borders" />
              </div>
            </div>
            <div class="row justify-end">
              <button type="button" class="padi-btn-emerald rounded-borders" @click="createAdmin">Add Superuser</button>
            </div>
          </div>
        </div>

        <!-- 4. Backups & Restore -->
        <div v-else-if="activeTab === 'backups'" class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
          <div class="row items-center justify-between q-pb-sm padi-border-b q-gutter-sm">
            <div>
              <div class="text-subtitle2 text-weight-bolder text-padi-main">Unified Backups &amp; Restore</div>
              <div class="text-caption text-padi-muted text-caption-11">
                Point-in-time portable archives bundling database snapshot and physical file uploads.
              </div>
            </div>
            <div class="row items-center q-gutter-x-sm">
              <input
                ref="backupFileInput"
                type="file"
                accept=".zip,.db,.json"
                class="hidden"
                @change="handleBackupUpload"
              />
              <button
                type="button"
                class="padi-btn-outline rounded-borders"
                :disabled="loadingBackups"
                @click="loadBackups"
              >
                <i class="fa-solid fa-rotate text-caption-10" :class="{ 'fa-spin': loadingBackups }"></i>
                <span>Refresh</span>
              </button>
              <button
                type="button"
                class="padi-btn-outline rounded-borders"
                :disabled="uploadingBackup"
                @click="backupFileInput?.click()"
              >
                <i class="fa-solid fa-upload text-cyan text-caption-10"></i>
                <span>{{ uploadingBackup ? 'Uploading...' : 'Upload Backup' }}</span>
              </button>
              <button
                type="button"
                class="padi-btn-emerald rounded-borders"
                :disabled="creatingBackup"
                @click="createBackup"
              >
                <i class="fa-solid fa-plus text-caption-10"></i>
                <span>{{ creatingBackup ? 'Creating...' : 'Create Backup Now' }}</span>
              </button>
            </div>
          </div>

          <div class="backup-notice-box q-pa-md padi-badge-emerald rounded-borders text-weight-medium">
            <i class="fa-solid fa-shield-halved q-mr-xs"></i>
            <strong>Production Best Practice:</strong> Atomic WAL Flush &amp; Physical File Bundling into a portable
            <code>.zip</code> archive.
          </div>

          <div v-if="loadingBackups && backups.length === 0" class="text-caption text-padi-muted q-py-md">
            Loading backups...
          </div>
          <div v-else-if="backups.length === 0" class="text-caption text-padi-muted q-py-md">
            No backups found yet. Click <strong>Create Backup Now</strong> or <strong>Upload Backup</strong> (.zip, .db, .json).
          </div>
          <table v-else class="padi-spreadsheet-table">
            <thead>
              <tr>
                <th>BACKUP FILE</th>
                <th>SIZE</th>
                <th>STORAGE</th>
                <th>CREATED</th>
                <th class="text-right">ACTIONS</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="b in backups" :key="b.key">
                <td class="font-mono text-emerald">{{ b.key }}</td>
                <td class="font-mono">{{ formatBytes(b.size) }}</td>
                <td class="font-mono">
                  <span v-if="b.is_zip">{{ b.storage_files || 0 }} files</span>
                  <span v-else class="text-padi-dim">-</span>
                </td>
                <td class="text-padi-muted text-caption-11">{{ formatBackupDate(b.created) }}</td>
                <td class="text-right">
                  <div class="row items-center justify-end no-wrap q-gutter-x-xs">
                    <button
                      type="button"
                      class="padi-btn-outline rounded-borders text-caption-11"
                      title="Download backup"
                      @click="downloadBackup(b.key)"
                    >
                      <i class="fa-solid fa-download text-emerald"></i>
                    </button>
                    <button
                      type="button"
                      class="padi-btn-outline rounded-borders text-caption-11"
                      title="Restore backup"
                      :disabled="restoringKey === b.key"
                      @click="confirmRestoreBackup(b.key)"
                    >
                      <i class="fa-solid fa-clock-rotate-left text-amber"></i>
                      <span>Restore</span>
                    </button>
                    <button
                      type="button"
                      class="padi-btn-danger rounded-borders text-caption-11"
                      title="Delete backup"
                      @click="confirmDeleteBackup(b.key)"
                    >
                      <i class="fa-solid fa-trash"></i>
                    </button>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <!-- 5. Mail & SMTP (.env) -->
        <div v-else-if="activeTab === 'email'" class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
          <div class="row items-center justify-between q-pb-sm padi-border-b">
            <div>
              <div class="text-subtitle2 text-weight-bolder text-padi-main">Mail &amp; SMTP (.env)</div>
              <div class="text-caption text-padi-muted text-caption-11">
                Configured via <code class="font-mono text-cyan">.env</code> / environment variables (<code class="font-mono text-cyan">SMTP_*</code>). Edit <code class="font-mono text-cyan">.env</code> and restart <code class="font-mono text-emerald">padiBase</code> to apply changes.
              </div>
            </div>
            <span class="padi-badge-slate font-mono text-uppercase rounded-borders text-caption-10">
              READ-ONLY
            </span>
          </div>

          <div v-if="runtimeEnv?.smtp" class="row q-col-gutter-sm q-row-gutter-sm">
            <div class="col-12 col-sm-6">
              <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 text-padi-muted font-mono">SMTP_ENABLED</div>
                <div class="text-caption font-mono text-weight-bold q-mt-xs" :class="runtimeEnv.smtp.enabled ? 'text-emerald' : 'text-padi-muted'">
                  {{ runtimeEnv.smtp.enabled ? 'Enabled (true)' : 'Disabled (false)' }}
                </div>
              </div>
            </div>
            <div class="col-12 col-sm-6">
              <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 text-padi-muted font-mono">SMTP_HOST : SMTP_PORT</div>
                <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                  {{ runtimeEnv.smtp.host ? `${runtimeEnv.smtp.host}:${runtimeEnv.smtp.port}` : 'Not configured' }}
                </div>
              </div>
            </div>
            <div class="col-12 col-sm-6">
              <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 text-padi-muted font-mono">SMTP_FROM_NAME / SMTP_FROM_ADDRESS</div>
                <div class="text-caption font-mono text-weight-bold text-padi-main ellipsis q-mt-xs">
                  {{ runtimeEnv.smtp.from_name }} &lt;{{ runtimeEnv.smtp.from_address }}&gt;
                </div>
              </div>
            </div>
            <div class="col-12 col-sm-6">
              <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 text-padi-muted font-mono">SMTP_USERNAME / SMTP_PASSWORD</div>
                <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                  {{ runtimeEnv.smtp.username || '-' }} •
                  <span :class="runtimeEnv.smtp.password_configured ? 'text-emerald' : 'text-padi-muted'">
                    {{ runtimeEnv.smtp.password_configured ? 'Password set' : 'No password' }}
                  </span>
                </div>
              </div>
            </div>
            <div class="col-12 col-sm-6">
              <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 text-padi-muted font-mono">SMTP_ENCRYPTION / SMTP_AUTH_METHOD</div>
                <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                  {{ runtimeEnv.smtp.encryption }} • {{ runtimeEnv.smtp.auth_method }}
                </div>
              </div>
            </div>
            <div class="col-12 col-sm-6">
              <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 text-padi-muted font-mono">SMTP_EHLO_DOMAIN</div>
                <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                  {{ runtimeEnv.smtp.ehlo_domain || 'Default (localhost)' }}
                </div>
              </div>
            </div>
          </div>

          <div class="padi-border-t q-pt-md row items-center justify-end">
            <button
              type="button"
              class="padi-btn-outline rounded-borders"
              @click="openTestEmailDialog"
            >
              <i class="fa-regular fa-envelope text-emerald text-caption-11"></i>
              <span>Send test email</span>
            </button>
          </div>
        </div>

        <!-- 6. Cron & Scheduled Tasks -->
        <CronSettingsTab v-else-if="activeTab === 'cron'" />

        <!-- 7. Environment (.env) Overview -->
        <div v-else-if="activeTab === 'env'" class="q-gutter-y-md">
          <div class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
            <div class="row items-center justify-between q-pb-sm padi-border-b">
              <div>
                <div class="text-subtitle2 text-weight-bolder text-padi-main">Active Environment Configuration (.env)</div>
                <div class="text-caption text-padi-muted text-caption-11">
                  All runtime configuration loaded from <code class="font-mono text-cyan">.env</code> / environment variables. Edit <code class="font-mono text-cyan">.env</code> and restart <code class="font-mono text-emerald">padiBase</code> to apply changes.
                </div>
              </div>
              <span class="padi-badge-slate font-mono text-uppercase rounded-borders text-caption-10">
                READ-ONLY
              </span>
            </div>

            <div v-if="!runtimeEnv" class="text-caption text-padi-muted">Loading environment configuration...</div>
            <div v-else class="q-gutter-y-md">
              <!-- App & Database -->
              <div>
                <div class="text-caption-10 text-weight-bolder text-uppercase text-emerald q-mb-xs">Application &amp; Database</div>
                <div class="row q-col-gutter-sm q-row-gutter-sm">
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">APP_ENV / APP_DEBUG</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                        {{ runtimeEnv.app_env }} • debug={{ runtimeEnv.app_debug ? 'true' : 'false' }}
                      </div>
                    </div>
                  </div>
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">APP_HOST : APP_PORT</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                        {{ runtimeEnv.app_host }}:{{ runtimeEnv.app_port }}
                      </div>
                    </div>
                  </div>
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">DB_DRIVER / RESPONSE_FORMAT</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                        {{ runtimeEnv.db_driver }} • {{ runtimeEnv.response_format }}
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Security & Admin Access -->
              <div>
                <div class="text-caption-10 text-weight-bolder text-uppercase text-amber q-mb-xs">Security &amp; Admin Access</div>
                <div class="row q-col-gutter-sm q-row-gutter-sm">
                  <div class="col-12 col-sm-6">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">ADMIN_UI_ENABLED / ADMIN_ALLOWED_IPS</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                        {{ runtimeEnv.admin_ui_enabled ? 'Enabled' : 'Disabled' }} • {{ runtimeEnv.admin_allowed_ips || 'All IPs (*)' }}
                      </div>
                    </div>
                  </div>
                  <div class="col-12 col-sm-6">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">CORS_ALLOWED_ORIGINS</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main ellipsis q-mt-xs" :title="runtimeEnv.cors_allowed_origins">
                        {{ runtimeEnv.cors_allowed_origins || '*' }}
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Storage & S3 -->
              <div>
                <div class="text-caption-10 text-weight-bolder text-uppercase text-cyan q-mb-xs">Storage &amp; Object Storage (S3)</div>
                <div class="row q-col-gutter-sm q-row-gutter-sm">
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">STORAGE_DRIVER / MAX_UPLOAD_MB</div>
                      <div class="text-caption font-mono text-weight-bold q-mt-xs" :class="runtimeEnv.s3_configured ? 'text-emerald' : 'text-padi-main'">
                        {{ (runtimeEnv.storage_driver || 'local').toUpperCase() }} • {{ runtimeEnv.max_upload_mb }} MB
                      </div>
                    </div>
                  </div>
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">S3_ENDPOINT / S3_BUCKET</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main ellipsis q-mt-xs" :title="runtimeEnv.s3_endpoint">
                        {{ runtimeEnv.s3_endpoint ? `${runtimeEnv.s3_bucket || '-'} @ ${runtimeEnv.s3_endpoint}` : 'Not configured (Local)' }}
                      </div>
                    </div>
                  </div>
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">S3_REGION / PATH_STYLE / KEYS</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                        {{ runtimeEnv.s3_region }} • {{ runtimeEnv.s3_force_path_style ? 'path' : 'vhost' }} •
                        <span :class="runtimeEnv.s3_configured ? 'text-emerald' : 'text-padi-muted'">
                          {{ runtimeEnv.s3_configured ? 'Active' : 'Inactive' }}
                        </span>
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Multi-Node -->
              <div>
                <div class="text-caption-10 text-weight-bolder text-uppercase text-indigo q-mb-xs">Multi-Node Scaling</div>
                <div class="row q-col-gutter-sm q-row-gutter-sm">
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">REALTIME_REDIS_URL</div>
                      <div class="text-caption font-mono text-weight-bold q-mt-xs" :class="runtimeEnv.realtime_redis_enabled ? 'text-emerald' : 'text-padi-main'">
                        {{ runtimeEnv.realtime_redis_enabled ? `Redis (${runtimeEnv.realtime_redis_channel})` : 'In-Memory' }}
                      </div>
                    </div>
                  </div>
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">CRON_ENABLED / DISTRIBUTED_LOCK</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                        {{ runtimeEnv.cron_enabled ? 'ON' : 'OFF' }} • Lock {{ runtimeEnv.cron_distributed_lock ? 'ON' : 'OFF' }}
                      </div>
                    </div>
                  </div>
                  <div class="col-12 col-sm-4">
                    <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 text-padi-muted font-mono">SCHEMA_CACHE_TTL_SECS</div>
                      <div class="text-caption font-mono text-weight-bold text-padi-main q-mt-xs">
                        {{ runtimeEnv.schema_cache_ttl_secs > 0 ? `${runtimeEnv.schema_cache_ttl_secs}s` : 'Never expire (0s)' }}
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
      </div>
    </main>

    <ApiExportModal v-model="showExportApiModal" initial-scope="all" />

    <!-- Send Test Email Dialog -->
    <q-dialog v-model="showTestEmailDialog">
      <q-card dark class="padi-bg-card padi-border" style="width: 420px; max-width: 95vw; border-radius: 14px">
        <q-card-section class="row items-center justify-between padi-border-b">
          <div class="row items-center q-gutter-x-sm">
            <i class="fa-regular fa-envelope text-emerald"></i>
            <span class="text-subtitle2 text-weight-bold text-padi-main">Send Test Email</span>
          </div>
          <q-btn v-close-popup icon="close" flat round dense size="sm" />
        </q-card-section>

        <q-card-section class="q-gutter-y-md">
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Recipient Email <span class="text-rose">*</span>
            </label>
            <input
              v-model="testEmailForm.email"
              type="email"
              placeholder="you@example.com"
              class="padi-input full-width font-mono rounded-borders"
              @keyup.enter="sendTestEmail"
            />
          </div>
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Email Template
            </label>
            <select v-model="testEmailForm.template" class="padi-select full-width rounded-borders">
              <option value="test">SMTP Test Email</option>
              <option value="welcome">Welcome Email</option>
              <option value="forgot_password">Forgot Password</option>
              <option value="password_changed">Password Changed</option>
              <option value="admin_created">Admin Created</option>
            </select>
          </div>
        </q-card-section>

        <q-card-actions align="right" class="q-pa-md padi-border-t q-gutter-x-sm">
          <button v-close-popup type="button" class="padi-btn-outline rounded-borders">
            Cancel
          </button>
          <button
            type="button"
            class="padi-btn-emerald rounded-borders"
            :disabled="sendingTestEmail"
            @click="sendTestEmail"
          >
            <i class="fa-solid fa-paper-plane text-caption-10"></i>
            <span>{{ sendingTestEmail ? 'Sending...' : 'Send Test Email' }}</span>
          </button>
        </q-card-actions>
      </q-card>
    </q-dialog>

    <!-- Change Superuser Password Dialog -->
    <q-dialog v-model="showChangePasswordDialog">
      <q-card class="padi-bg-card padi-border" style="min-width: 400px; max-width: 92vw;">
        <q-card-section class="row items-center justify-between padi-border-b q-pb-sm">
          <div class="text-subtitle2 text-weight-bolder text-padi-main">Change Superuser Password</div>
          <button type="button" class="padi-btn-outline rounded-borders" @click="showChangePasswordDialog = false">
            <i class="fa-solid fa-xmark"></i>
          </button>
        </q-card-section>
        <q-card-section class="q-gutter-y-sm">
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Superuser Email</label>
            <input
              :value="changePasswordForm.email"
              type="email"
              readonly
              class="padi-input font-mono full-width rounded-borders opacity-70"
            />
          </div>
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">New Password</label>
            <input
              v-model="changePasswordForm.password"
              type="password"
              placeholder="Min 8 characters"
              class="padi-input full-width rounded-borders"
            />
          </div>
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Confirm New Password</label>
            <input
              v-model="changePasswordForm.confirmPassword"
              type="password"
              placeholder="Repeat new password"
              class="padi-input full-width rounded-borders"
              @keyup.enter="submitChangePassword"
            />
          </div>
          <div class="text-caption text-padi-muted text-caption-11">
            Updating a password rotates the account token key and signs out active sessions for that superuser.
          </div>
        </q-card-section>
        <q-card-actions align="right" class="padi-border-t q-pt-sm q-px-md q-pb-md">
          <button type="button" class="padi-btn-outline rounded-borders" @click="showChangePasswordDialog = false">
            Cancel
          </button>
          <button
            type="button"
            class="padi-btn-emerald rounded-borders"
            :disabled="changingPassword"
            @click="submitChangePassword"
          >
            {{ changingPassword ? 'Updating...' : 'Update Password' }}
          </button>
        </q-card-actions>
      </q-card>
    </q-dialog>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuasar } from 'quasar'
import { useCollectionsStore } from '../../stores/collections'
import { apiFetch, getAdminToken } from '../../utils/api'
import ApiExportModal from '../../components/ApiExportModal.vue'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import CronSettingsTab from './_cron.vue'

const route = useRoute()
const router = useRouter()
const $q = useQuasar()
const collectionsStore = useCollectionsStore()

const settingTabs = [
  { id: 'app', title: 'Application & DB', sub: 'engine • tokens', badge: 'system', icon: 'fa-solid fa-server' },
  { id: 'roles', title: 'Roles (RBAC)', sub: 'permissions • access', badge: 'security', icon: 'fa-solid fa-shield-halved' },
  { id: 'admins', title: 'Admin Accounts', sub: 'manage • credentials', badge: 'admins', icon: 'fa-solid fa-user-shield' },
  { id: 'backups', title: 'Backups & Restore', sub: 'database • storage', badge: 'unified', icon: 'fa-solid fa-box-archive' },
  { id: 'email', title: 'Mail & SMTP', sub: 'notifications • alerts', badge: '.env', icon: 'fa-solid fa-envelope' },
  { id: 'cron', title: 'Cron & Tasks', sub: 'scheduler • sql • http', badge: 'cron', icon: 'fa-solid fa-clock' },
  { id: 'env', title: 'Environment (.env)', sub: 's3 • redis • security', badge: '.env', icon: 'fa-solid fa-sliders' },
]

const validTabIds = new Set(settingTabs.map((t) => t.id))
const initialTab = route.params.tab && validTabIds.has(String(route.params.tab)) ? String(route.params.tab) : 'app'
const activeTab = ref(initialTab)
const tabSearch = ref('')
const showExportApiModal = ref(false)
const mobileSidebarOpen = ref(false)

const filteredTabs = computed(() => {
  const q = tabSearch.value.trim().toLowerCase()
  if (!q) return settingTabs
  return settingTabs.filter((t) => t.title.toLowerCase().includes(q) || t.sub.toLowerCase().includes(q))
})

const appSettings = ref({
  app_name: 'PadiBase Studio',
  app_url: window.location.origin,
  hide_controls: false,
})

const rawSettingsCache = ref({})
const runtimeEnv = ref(null)
const showTestEmailDialog = ref(false)
const sendingTestEmail = ref(false)
const testEmailForm = ref({
  email: '',
  template: 'test',
})

const roles = ref(['admin', 'user', 'editor', 'staff', 'manager'])
const newRole = ref('')

const admins = ref([])
const newAdminEmail = ref('')
const newAdminPassword = ref('')
const showChangePasswordDialog = ref(false)
const changingPassword = ref(false)
const changePasswordForm = ref({
  email: '',
  password: '',
  confirmPassword: '',
})

const backups = ref([])
const loadingBackups = ref(false)
const creatingBackup = ref(false)
const uploadingBackup = ref(false)
const restoringKey = ref('')
const backupFileInput = ref(null)

watch(
  () => route.params.tab,
  (tab) => {
    const t = tab ? String(tab) : 'app'
    if (validTabIds.has(t) && activeTab.value !== t) {
      activeTab.value = t
    }
  }
)

watch(activeTab, (tab) => {
  if (tab === 'backups') {
    loadBackups()
  }
  if (route.params.tab !== tab) {
    router.replace(`/settings/${tab}`)
  }
})

onMounted(async () => {
  try {
    const res = await apiFetch('/api/settings')
    if (res && typeof res === 'object') {
      rawSettingsCache.value = res
      Object.assign(appSettings.value, res)
      if (res.meta && typeof res.meta === 'object') {
        if (res.meta.appName) appSettings.value.app_name = res.meta.appName
        if (res.meta.appUrl) appSettings.value.app_url = res.meta.appUrl
        if (typeof res.meta.hideControls === 'boolean') appSettings.value.hide_controls = res.meta.hideControls
      }
      if (Array.isArray(res.roles)) roles.value = res.roles
      if (res.runtime_env && typeof res.runtime_env === 'object') {
        runtimeEnv.value = res.runtime_env
      }
    }
  } catch {
    // fallback
  }
  loadAdmins()
  loadBackups()
})

async function loadAdmins() {
  try {
    const res = await apiFetch('/api/admins')
    admins.value = Array.isArray(res) ? res : res?.admins || []
  } catch {
    admins.value = []
  }
}

async function saveSettings() {
  try {
    const current = await apiFetch('/api/settings')
    const payload = {
      ...current,
      ...appSettings.value,
      meta: {
        ...(current?.meta || {}),
        appName: appSettings.value.app_name,
        appUrl: appSettings.value.app_url,
        hideControls: Boolean(appSettings.value.hide_controls),
      },
      roles: roles.value,
    }
    delete payload.runtime_env
    delete payload.smtp
    await apiFetch('/api/settings', {
      method: 'POST',
      body: JSON.stringify(payload),
    })
    rawSettingsCache.value = payload
    $q.notify({ type: 'positive', message: 'System settings saved successfully' })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  }
}

function openTestEmailDialog() {
  if (!testEmailForm.value.email) {
    testEmailForm.value.email = admins.value?.[0]?.email || ''
  }
  showTestEmailDialog.value = true
}

async function sendTestEmail() {
  const recipient = (testEmailForm.value.email || '').trim()
  if (!recipient || !recipient.includes('@')) {
    $q.notify({ type: 'warning', message: 'Please enter a valid recipient email address.' })
    return
  }
  if (!runtimeEnv.value?.smtp?.enabled) {
    $q.notify({ type: 'warning', message: 'Set SMTP_ENABLED=true in .env and restart padiBase before sending a test email.' })
    return
  }
  sendingTestEmail.value = true
  try {
    const res = await apiFetch('/api/settings/test-email', {
      method: 'POST',
      body: JSON.stringify({
        email: recipient,
        template: testEmailForm.value.template || 'test',
      }),
    })
    showTestEmailDialog.value = false
    $q.notify({ type: 'positive', message: res?.message || `Test email sent to ${recipient}!` })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to send test email' })
  } finally {
    sendingTestEmail.value = false
  }
}

function addRole() {
  const clean = newRole.value.trim().toLowerCase().replace(/[^a-z0-9_-]/g, '_')
  if (!clean || roles.value.includes(clean)) return
  roles.value.push(clean)
  newRole.value = ''
  saveSettings()
}

function removeRole(r) {
  roles.value = roles.value.filter((x) => x !== r)
  saveSettings()
}

async function createAdmin() {
  if (!newAdminEmail.value || !newAdminPassword.value) return
  try {
    await apiFetch('/api/admins', {
      method: 'POST',
      body: JSON.stringify({ email: newAdminEmail.value, password: newAdminPassword.value }),
    })
    newAdminEmail.value = ''
    newAdminPassword.value = ''
    await loadAdmins()
    $q.notify({ type: 'positive', message: 'New superuser added successfully' })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  }
}

function openChangePasswordDialog(email) {
  changePasswordForm.value = {
    email,
    password: '',
    confirmPassword: '',
  }
  showChangePasswordDialog.value = true
}

async function submitChangePassword() {
  const email = changePasswordForm.value.email.trim()
  const password = changePasswordForm.value.password
  const confirm = changePasswordForm.value.confirmPassword
  if (!email) return
  if (password.length < 8) {
    $q.notify({ type: 'warning', message: 'Password must be at least 8 characters long' })
    return
  }
  if (password !== confirm) {
    $q.notify({ type: 'warning', message: 'Passwords do not match' })
    return
  }

  changingPassword.value = true
  try {
    await apiFetch('/api/admins', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    })
    showChangePasswordDialog.value = false
    changePasswordForm.value = { email: '', password: '', confirmPassword: '' }
    await loadAdmins()
    $q.notify({
      type: 'positive',
      message: 'Superuser password updated. Sign in again if you updated your own account.',
    })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to update password' })
  } finally {
    changingPassword.value = false
  }
}

async function loadBackups() {
  loadingBackups.value = true
  try {
    const res = await apiFetch('/api/backups')
    backups.value = Array.isArray(res) ? res : res?.items || []
  } catch {
    backups.value = []
  } finally {
    loadingBackups.value = false
  }
}

async function createBackup() {
  creatingBackup.value = true
  try {
    await apiFetch('/api/backups', { method: 'POST' })
    await loadBackups()
    $q.notify({ type: 'positive', message: 'Backup created successfully!' })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  } finally {
    creatingBackup.value = false
  }
}

async function handleBackupUpload(event) {
  const file = event?.target?.files?.[0]
  if (!file) return
  uploadingBackup.value = true
  try {
    const formData = new FormData()
    formData.append('file', file)
    await apiFetch('/api/backups/upload', {
      method: 'POST',
      body: formData,
    })
    await loadBackups()
    $q.notify({ type: 'positive', message: `Backup "${file.name}" uploaded successfully!` })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to upload backup' })
  } finally {
    uploadingBackup.value = false
    if (event?.target) event.target.value = ''
  }
}

async function downloadBackup(key) {
  try {
    const token = getAdminToken()
    const headers = token ? { Authorization: `Bearer ${token}` } : {}
    const res = await fetch(`/api/backups/${encodeURIComponent(key)}`, { headers })
    if (!res.ok) {
      throw new Error(`Download failed (${res.status})`)
    }
    const blob = await res.blob()
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = key
    a.click()
    URL.revokeObjectURL(url)
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to download backup' })
  }
}

function confirmRestoreBackup(key) {
  $q.dialog({
    component: ConfirmDialog,
    componentProps: {
      title: 'Restore Backup',
      message: `Restore database & storage from "${key}"? Current data will be overwritten. For SQLite, restart the server afterward.`,
      okLabel: 'Restore Now',
      variant: 'danger',
    },
  }).onOk(() => {
    restoreBackup(key)
  })
}

async function restoreBackup(key) {
  restoringKey.value = key
  try {
    const res = await apiFetch(`/api/backups/${encodeURIComponent(key)}/restore`, {
      method: 'POST',
    })
    const msg = res?.message || `Restored successfully from ${key}`
    $q.notify({ type: 'positive', message: msg })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to restore backup' })
  } finally {
    restoringKey.value = ''
  }
}

function confirmDeleteBackup(key) {
  $q.dialog({
    component: ConfirmDialog,
    componentProps: {
      title: 'Delete Backup',
      message: `Permanently delete backup "${key}"?`,
      okLabel: 'Delete',
      variant: 'danger',
    },
  }).onOk(() => {
    deleteBackup(key)
  })
}

async function deleteBackup(key) {
  try {
    await apiFetch(`/api/backups/${encodeURIComponent(key)}`, { method: 'DELETE' })
    await loadBackups()
    $q.notify({ type: 'positive', message: `Backup "${key}" deleted` })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to delete backup' })
  }
}

function formatBytes(bytes) {
  const n = Number(bytes) || 0
  if (n < 1024) return `${n} B`
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`
  if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(2)} MB`
  return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`
}

function formatBackupDate(iso) {
  if (!iso) return '-'
  const d = new Date(iso)
  return Number.isNaN(d.getTime()) ? iso : d.toLocaleString()
}

function exportSchemaJson() {
  const blob = new Blob([JSON.stringify(collectionsStore.collections, null, 2)], {
    type: 'application/json',
  })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = 'padi_schema.json'
  a.click()
  URL.revokeObjectURL(url)
}
</script>

<style scoped lang="scss">
.settings-icon-box {
  width: 28px;
  height: 28px;
  border-radius: 8px;
}

.settings-header-title {
  letter-spacing: 0.04em;
}

.tab-count-badge {
  padding: 1px 6px;
}

.settings-container {
  max-width: 820px;
}

.settings-container-wide {
  max-width: 1080px;
}

.settings-card {
  border-radius: 16px;
}

.engine-badge {
  padding: 4px 12px;
}

.role-badge {
  padding: 4px 10px;
}

.new-role-input {
  width: 260px;
}

.backup-notice-box {
  border-radius: 12px;
}

.text-caption-11 {
  font-size: 11px;
}

.text-caption-10 {
  font-size: 10px;
}
</style>
