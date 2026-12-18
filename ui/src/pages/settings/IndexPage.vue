<template>
  <div class="is-flex-grow-1 min-width-0 is-flex is-flex-wrap-nowrap is-clipped is-relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: SETTINGS TABS ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <div class="padi-sub-header">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mb-2">
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
            <div class="settings-icon-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light rounded-borders">
              <i class="fa-solid fa-sliders text-caption-11"></i>
            </div>
            <div>
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                <span class="settings-header-title has-text-weight-bold is-uppercase text-caption-11">
                  Settings
                </span>
                <span class="tab-count-badge tag is-primary is-light is-family-monospace rounded-borders text-caption-10">
                  {{ settingTabs.length }}
                </span>
              </div>
              <div class="has-text-grey text-caption-10">System &amp; Configuration</div>
            </div>
          </div>
        </div>

        <div class="padi-search-wrap">
          <i class="fa-solid fa-magnifying-glass search-icon"></i>
          <input v-model="tabSearch" type="text" placeholder="Search settings..." class="input is-small rounded-borders" />
        </div>
      </div>

      <nav class="is-flex-grow-1 overflow-auto p-2">
        <div
          v-for="t in filteredTabs"
          :key="t.id"
          class="padi-sub-item rounded-borders"
          :class="{ 'padi-sub-item-active': activeTab === t.id }"
          @click="activeTab = t.id; mobileSidebarOpen = false"
        >
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis">
            <span class="sub-item-icon">
              <i :class="t.icon"></i>
            </span>
            <div class="ellipsis">
              <div class="sub-item-title is-family-monospace ellipsis">{{ t.title }}</div>
              <div class="sub-item-sub has-text-grey ellipsis text-caption-10">
                {{ t.sub }}
              </div>
            </div>
          </div>
          <span class="sub-item-badge rounded-borders">{{ t.badge }}</span>
        </div>
      </nav>
    </aside>

    <!-- ================= SETTINGS MAIN CONTENT AREA ================= -->
    <main class="is-flex-grow-1 min-width-0 is-flex is-flex-direction-column is-flex-wrap-nowrap is-clipped padi-bg-surface">
      <div class="padi-sub-toggle-bar">
        <button
          type="button"
          class="button is-dark is-outlined is-small rounded-borders text-caption-11"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-sliders has-text-link"></i>
          <span>Settings Menu</span>
        </button>
        <span class="is-family-monospace is-size-7 has-text-weight-bold ellipsis">
          {{ settingTabs.find((t) => t.id === activeTab)?.title || 'Settings' }}
        </span>
      </div>
      <div ref="contentScrollRef" class="is-flex-grow-1 overflow-auto p-4">
      <div class="settings-container is-flex is-flex-direction-column is-gap-3" :class="{ 'settings-container-wide': activeTab === 'cron' }">
        <!-- 1. Application & DB -->
        <div v-if="activeTab === 'app'" class="is-flex is-flex-direction-column is-gap-3">
          <div class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
            <div class="is-size-6 has-text-weight-bold pb-2 padi-border-b">
              Application Identity
            </div>

            <div class="columns is-multiline is-variable is-2">
              <div class="column is-12 is-6-tablet">
                <label class="is-block is-size-7 has-text-weight-bold mb-1">App Name</label>
                <input v-model="appSettings.app_name" class="input is-small is-fullwidth rounded-borders" />
              </div>
              <div class="column is-12 is-6-tablet">
                <label class="is-block is-size-7 has-text-weight-bold mb-1">
                  App Public URL
                </label>
                <input v-model="appSettings.app_url" class="input is-small is-fullwidth is-family-monospace rounded-borders" />
              </div>
            </div>

            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pt-2">
              <label class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-size-7 is-clickable">
                <input v-model="appSettings.hide_controls" type="checkbox" />
                <span>Hide developer controls on public pages</span>
              </label>
              <button type="button" class="button is-link is-small rounded-borders" @click="saveSettings">
                Save App Settings
              </button>
            </div>
          </div>

          <div class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-2 padi-border-b">
              <div>
                <div class="is-size-6 has-text-weight-bold">Active Database Engine</div>
                <div class="is-size-7 has-text-grey-light">
                  Configured via environment variables (<code class="is-family-monospace has-text-primary">PADI_DATABASE_URL</code>).
                </div>
              </div>
              <span class="engine-badge tag is-warning is-light is-family-monospace is-uppercase rounded-borders text-caption-11">
                {{ collectionsStore.dbEngine || 'SQLITE' }}
              </span>
            </div>

            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between">
              <div>
                <div class="is-size-7 has-text-weight-bold">Schema Blueprint</div>
                <div class="is-size-7 has-text-grey-light text-caption-11">
                  Export table structures and field blueprints as JSON.
                </div>
              </div>
              <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="exportSchemaJson">
                <i class="fa-solid fa-download has-text-primary text-caption-11"></i>
                <span>Export schema.json</span>
              </button>
            </div>

            <div class="padi-border-t pt-4 is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-2">
              <div>
                <div class="is-size-7 has-text-weight-bold">API Client Collection</div>
                <div class="is-size-7 has-text-grey-light text-caption-11">
                  Export all tables, custom APIs, auth &amp; storage endpoints for Postman, Insomnia, Thunder Client, Bruno &amp; other API clients.
                </div>
              </div>
              <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="showExportApiModal = true">
                <i class="fa-solid fa-file-arrow-down has-text-link text-caption-11"></i>
                <span>Export All API</span>
              </button>
            </div>
          </div>

          <div v-if="runtimeEnv" class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-2 padi-border-b">
              <div>
                <div class="is-size-6 has-text-weight-bold">Multi-Node &amp; Security (.env)</div>
                <div class="is-size-7 has-text-grey-light text-caption-11">
                  Configured via <code class="is-family-monospace has-text-info">.env</code> / environment variables. Edit <code class="is-family-monospace has-text-info">.env</code> and restart <code class="is-family-monospace has-text-primary">padiBase</code> to apply changes.
                </div>
              </div>
              <span class="tag is-light is-family-monospace is-uppercase rounded-borders text-caption-10">
                READ-ONLY
              </span>
            </div>

            <div class="columns is-multiline is-variable is-2">
              <div class="column is-12 is-6-tablet">
                <div class="p-2 padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 has-text-grey-light is-family-monospace">APP_ENV</div>
                  <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                    {{ runtimeEnv.app_env || 'development' }}
                  </div>
                </div>
              </div>
              <div class="column is-12 is-6-tablet">
                <div class="p-2 padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 has-text-grey-light is-family-monospace">ADMIN_UI_ENABLED / ADMIN_ALLOWED_IPS</div>
                  <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1" :class="runtimeEnv.admin_ui_enabled ? 'has-text-primary' : 'has-text-danger'">
                    {{ runtimeEnv.admin_ui_enabled ? 'UI Enabled' : 'UI Disabled (404)' }} •
                    <span>{{ runtimeEnv.admin_allowed_ips || 'All IPs (*)' }}</span>
                  </div>
                </div>
              </div>
              <div class="column is-12 is-6-tablet">
                <div class="p-2 padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 has-text-grey-light is-family-monospace">REALTIME_REDIS_URL</div>
                  <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1" :class="runtimeEnv.realtime_redis_enabled ? 'has-text-primary' : ''">
                    {{ runtimeEnv.realtime_redis_enabled ? `Redis Pub/Sub (${runtimeEnv.realtime_redis_channel})` : 'In-Memory (Single-Node)' }}
                  </div>
                </div>
              </div>
              <div class="column is-12 is-6-tablet">
                <div class="p-2 padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 has-text-grey-light is-family-monospace">STORAGE_DRIVER / STORAGE_DIR</div>
                  <div class="is-size-7 is-family-monospace has-text-weight-bold ellipsis mt-1" :title="runtimeEnv.storage_dir">
                    <span class="has-text-primary">{{ (runtimeEnv.storage_driver || 'local').toUpperCase() }}</span> •
                    {{ runtimeEnv.storage_driver === 's3' ? `${runtimeEnv.s3_bucket || '-'} (${runtimeEnv.s3_endpoint || '-'})` : runtimeEnv.storage_dir }}
                  </div>
                </div>
              </div>
              <div class="column is-12 is-6-tablet">
                <div class="p-2 padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 has-text-grey-light is-family-monospace">CRON_ENABLED / CRON_DISTRIBUTED_LOCK</div>
                  <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                    {{ runtimeEnv.cron_enabled ? 'Cron ON' : 'Cron OFF' }} •
                    {{ runtimeEnv.cron_distributed_lock ? 'Lock ON (_cron_locks)' : 'Lock OFF' }}
                  </div>
                </div>
              </div>
              <div class="column is-12 is-6-tablet">
                <div class="p-2 padi-bg-surface padi-border rounded-borders">
                  <div class="text-caption-10 has-text-grey-light is-family-monospace">SCHEMA_CACHE_TTL_SECS</div>
                  <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                    {{ runtimeEnv.schema_cache_ttl_secs > 0 ? `${runtimeEnv.schema_cache_ttl_secs}s` : 'Never expire (0s)' }}
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 2. Roles (RBAC) -->
        <div v-else-if="activeTab === 'roles'" class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-2 padi-border-b">
            <div>
              <div class="is-size-6 has-text-weight-bold">
                User Roles &amp; RBAC Management
              </div>
              <div class="is-size-7 has-text-grey-light text-caption-11">
                Roles recognized by PadiBase for API Rules authorization (<code class="has-text-primary">@request.auth.role</code>).
              </div>
            </div>
            <span class="tag is-primary is-light is-family-monospace rounded-borders">{{ roles.length }} active roles</span>
          </div>

          <div class="is-flex is-flex-wrap-wrap is-gap-1 p-4 padi-bg-surface padi-border rounded-borders">
            <span
              v-for="r in roles"
              :key="r"
              class="role-badge tag is-primary is-light is-family-monospace is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 rounded-borders text-caption-11"
            >
              <span>{{ r }}</span>
              <i
                v-if="!['admin', 'user'].includes(r)"
                class="fa-solid fa-xmark is-clickable has-text-danger"
                @click="removeRole(r)"
              ></i>
            </span>
          </div>

          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <input
              v-model="newRole"
              placeholder="e.g. cashier, operator, vendor"
              class="new-role-input input is-small is-family-monospace rounded-borders"
              @keyup.enter="addRole"
            />
            <button type="button" class="button is-primary is-small rounded-borders" @click="addRole">
              <i class="fa-solid fa-plus text-caption-10"></i>
              <span>Add Role</span>
            </button>
          </div>
        </div>

        <!-- 3. Admin Accounts -->
        <div v-else-if="activeTab === 'admins'" class="is-gap-2">
          <div class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
            <div class="is-size-6 has-text-weight-bold pb-2 padi-border-b">
              Authorized Superusers
            </div>
            <table class="padi-spreadsheet-table">
              <thead>
                <tr>
                  <th>SUPERUSER EMAIL</th>
                  <th>CREATED AT</th>
                  <th class="has-text-right">ACTIONS</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="adm in admins" :key="adm.id || adm.email">
                  <td class="has-text-primary is-family-monospace">{{ adm.email }}</td>
                  <td>{{ adm.created_at || '-' }}</td>
                  <td class="has-text-right">
                    <button
                      type="button"
                      class="button is-dark is-outlined is-small rounded-borders"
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

          <div class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
            <div class="is-size-7 has-text-weight-bold is-uppercase">
              Add New Superuser
            </div>
            <div class="columns is-multiline is-variable is-2">
              <div class="column is-12 is-6-tablet">
                <label class="is-block is-size-7 has-text-weight-bold mb-1">Email</label>
                <input v-model="newAdminEmail" type="email" placeholder="ops@domain.local" class="input is-small is-fullwidth rounded-borders" />
              </div>
              <div class="column is-12 is-6-tablet">
                <label class="is-block is-size-7 has-text-weight-bold mb-1">Password</label>
                <input v-model="newAdminPassword" type="password" placeholder="Min 8 characters" class="input is-small is-fullwidth rounded-borders" />
              </div>
            </div>
            <div class="is-flex is-flex-justify-content-flex-end">
              <button type="button" class="button is-primary is-small rounded-borders" @click="createAdmin">Add Superuser</button>
            </div>
          </div>
        </div>

        <!-- 4. Backups & Restore -->
        <div v-else-if="activeTab === 'backups'" class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-3 mb-4 padi-border-b is-gap-2">
            <div>
              <div class="is-size-6 has-text-weight-bold">Unified Backups &amp; Restore</div>
              <div class="is-size-7 has-text-grey-light text-caption-11">
                Point-in-time portable archives bundling database snapshot and physical file uploads.
              </div>
            </div>
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
              <input
                ref="backupFileInput"
                type="file"
                accept=".zip,.db,.json"
                class="is-hidden"
                @change="handleBackupUpload"
              />
              <button
                type="button"
                class="button is-dark is-outlined is-small rounded-borders"
                :disabled="loadingBackups"
                @click="loadBackups"
              >
                <i class="fa-solid fa-rotate text-caption-10" :class="{ 'fa-spin': loadingBackups }"></i>
                <span>Refresh</span>
              </button>
              <button
                type="button"
                class="button is-dark is-outlined is-small rounded-borders"
                :disabled="uploadingBackup"
                @click="backupFileInput?.click()"
              >
                <i class="fa-solid fa-upload has-text-info text-caption-10"></i>
                <span>{{ uploadingBackup ? 'Uploading...' : 'Upload Backup' }}</span>
              </button>
              <button
                type="button"
                class="button is-primary is-small rounded-borders"
                :disabled="creatingBackup"
                @click="createBackup"
              >
                <i class="fa-solid fa-plus text-caption-10"></i>
                <span>{{ creatingBackup ? 'Creating...' : 'Create Backup Now' }}</span>
              </button>
            </div>
          </div>

          <div class="backup-notice-box p-3 mb-4 is-size-7 has-text-weight-medium rounded-borders">
            <i class="fa-solid fa-shield-halved mr-2"></i>
            <strong>Production Best Practice:</strong> Atomic WAL Flush &amp; Physical File Bundling into a portable
            <code>.zip</code> archive.
          </div>

          <div v-if="loadingBackups && backups.length === 0" class="is-size-7 has-text-grey-light py-4">
            Loading backups...
          </div>
          <div v-else-if="backups.length === 0" class="is-size-7 has-text-grey-light py-4">
            No backups found yet. Click <strong>Create Backup Now</strong> or <strong>Upload Backup</strong> (.zip, .db, .json).
          </div>
          <div v-else class="table-wrapper-card padi-border rounded-borders">
          <table class="padi-spreadsheet-table">
            <thead>
              <tr>
                <th>BACKUP FILE</th>
                <th>SIZE</th>
                <th>STORAGE</th>
                <th>CREATED</th>
                <th class="has-text-right">ACTIONS</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="b in backups" :key="b.key">
                <td class="is-family-monospace has-text-primary">{{ b.key }}</td>
                <td class="is-family-monospace">{{ formatBytes(b.size) }}</td>
                <td class="is-family-monospace">
                  <span v-if="b.is_zip">{{ b.storage_files || 0 }} files</span>
                  <span v-else class="has-text-grey">-</span>
                </td>
                <td class="has-text-grey-light text-caption-11">{{ formatBackupDate(b.created) }}</td>
                <td class="has-text-right">
                  <div class="is-flex is-align-items-center is-justify-content-flex-end is-flex-wrap-nowrap is-gap-1">
                    <button
                      type="button"
                      class="button is-dark is-outlined is-small rounded-borders text-caption-11"
                      title="Download backup"
                      @click="downloadBackup(b.key)"
                    >
                      <i class="fa-solid fa-download has-text-primary"></i>
                    </button>
                    <button
                      type="button"
                      class="button is-dark is-outlined is-small rounded-borders text-caption-11"
                      title="Restore backup"
                      :disabled="restoringKey === b.key"
                      @click="confirmRestoreBackup(b.key)"
                    >
                      <i class="fa-solid fa-clock-rotate-left has-text-warning"></i>
                      <span>Restore</span>
                    </button>
                    <button
                      type="button"
                      class="button is-danger is-small rounded-borders text-caption-11"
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
        </div>

        <!-- 5. Mail & SMTP (.env) -->
        <div v-else-if="activeTab === 'email'" class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-2 padi-border-b">
            <div>
              <div class="is-size-6 has-text-weight-bold">Mail &amp; SMTP (.env)</div>
              <div class="is-size-7 has-text-grey-light text-caption-11">
                Configured via <code class="is-family-monospace has-text-info">.env</code> / environment variables (<code class="is-family-monospace has-text-info">SMTP_*</code>). Edit <code class="is-family-monospace has-text-info">.env</code> and restart <code class="is-family-monospace has-text-primary">padiBase</code> to apply changes.
              </div>
            </div>
            <span class="tag is-light is-family-monospace is-uppercase rounded-borders text-caption-10">
              READ-ONLY
            </span>
          </div>

          <div v-if="runtimeEnv?.smtp" class="columns is-multiline is-variable is-2">
            <div class="column is-12 is-6-tablet">
              <div class="p-2 padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 has-text-grey-light is-family-monospace">SMTP_ENABLED</div>
                <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1" :class="runtimeEnv.smtp.enabled ? 'has-text-primary' : 'has-text-grey-light'">
                  {{ runtimeEnv.smtp.enabled ? 'Enabled (true)' : 'Disabled (false)' }}
                </div>
              </div>
            </div>
            <div class="column is-12 is-6-tablet">
              <div class="p-2 padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 has-text-grey-light is-family-monospace">SMTP_HOST : SMTP_PORT</div>
                <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                  {{ runtimeEnv.smtp.host ? `${runtimeEnv.smtp.host}:${runtimeEnv.smtp.port}` : 'Not configured' }}
                </div>
              </div>
            </div>
            <div class="column is-12 is-6-tablet">
              <div class="p-2 padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 has-text-grey-light is-family-monospace">SMTP_FROM_NAME / SMTP_FROM_ADDRESS</div>
                <div class="is-size-7 is-family-monospace has-text-weight-bold ellipsis mt-1">
                  {{ runtimeEnv.smtp.from_name }} &lt;{{ runtimeEnv.smtp.from_address }}&gt;
                </div>
              </div>
            </div>
            <div class="column is-12 is-6-tablet">
              <div class="p-2 padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 has-text-grey-light is-family-monospace">SMTP_USERNAME / SMTP_PASSWORD</div>
                <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                  {{ runtimeEnv.smtp.username || '-' }} •
                  <span :class="runtimeEnv.smtp.password_configured ? 'has-text-primary' : 'has-text-grey-light'">
                    {{ runtimeEnv.smtp.password_configured ? 'Password set' : 'No password' }}
                  </span>
                </div>
              </div>
            </div>
            <div class="column is-12 is-6-tablet">
              <div class="p-2 padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 has-text-grey-light is-family-monospace">SMTP_ENCRYPTION / SMTP_AUTH_METHOD</div>
                <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                  {{ runtimeEnv.smtp.encryption }} • {{ runtimeEnv.smtp.auth_method }}
                </div>
              </div>
            </div>
            <div class="column is-12 is-6-tablet">
              <div class="p-2 padi-bg-surface padi-border rounded-borders">
                <div class="text-caption-10 has-text-grey-light is-family-monospace">SMTP_EHLO_DOMAIN</div>
                <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                  {{ runtimeEnv.smtp.ehlo_domain || 'Default (localhost)' }}
                </div>
              </div>
            </div>
          </div>

          <div class="padi-border-t pt-4 is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-flex-end">
            <button
              type="button"
              class="button is-dark is-outlined is-small rounded-borders"
              @click="openTestEmailDialog"
            >
              <i class="fa-regular fa-envelope has-text-primary text-caption-11"></i>
              <span>Send test email</span>
            </button>
          </div>
        </div>

        <!-- 6. Cron & Scheduled Tasks -->
        <CronSettingsTab v-else-if="activeTab === 'cron'" />

        <!-- 7. Environment (.env) Overview -->
        <div v-else-if="activeTab === 'env'" class="is-gap-2">
          <div class="settings-card p-5 padi-bg-card padi-border is-gap-2 rounded-borders">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-2 padi-border-b">
              <div>
                <div class="is-size-6 has-text-weight-bold">Active Environment Configuration (.env)</div>
                <div class="is-size-7 has-text-grey-light text-caption-11">
                  All runtime configuration loaded from <code class="is-family-monospace has-text-info">.env</code> / environment variables. Edit <code class="is-family-monospace has-text-info">.env</code> and restart <code class="is-family-monospace has-text-primary">padiBase</code> to apply changes.
                </div>
              </div>
              <span class="tag is-light is-family-monospace is-uppercase rounded-borders text-caption-10">
                READ-ONLY
              </span>
            </div>

            <div v-if="!runtimeEnv" class="is-size-7 has-text-grey-light">Loading environment configuration...</div>
            <div v-else class="is-gap-2">
              <!-- App & Database -->
              <div>
                <div class="text-caption-10 has-text-weight-bold is-uppercase has-text-primary mb-1">Application &amp; Database</div>
                <div class="columns is-multiline is-variable is-2">
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">APP_ENV / APP_DEBUG</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                        {{ runtimeEnv.app_env }} • debug={{ runtimeEnv.app_debug ? 'true' : 'false' }}
                      </div>
                    </div>
                  </div>
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">APP_HOST : APP_PORT</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                        {{ runtimeEnv.app_host }}:{{ runtimeEnv.app_port }}
                      </div>
                    </div>
                  </div>
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">DB_DRIVER / RESPONSE_FORMAT</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                        {{ runtimeEnv.db_driver }} • {{ runtimeEnv.response_format }}
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Security & Admin Access -->
              <div>
                <div class="text-caption-10 has-text-weight-bold is-uppercase has-text-warning mb-1">Security &amp; Admin Access</div>
                <div class="columns is-multiline is-variable is-2">
                  <div class="column is-12 is-6-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">ADMIN_UI_ENABLED / ADMIN_ALLOWED_IPS</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                        {{ runtimeEnv.admin_ui_enabled ? 'Enabled' : 'Disabled' }} • {{ runtimeEnv.admin_allowed_ips || 'All IPs (*)' }}
                      </div>
                    </div>
                  </div>
                  <div class="column is-12 is-6-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">CORS_ALLOWED_ORIGINS</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold ellipsis mt-1" :title="runtimeEnv.cors_allowed_origins">
                        {{ runtimeEnv.cors_allowed_origins || '*' }}
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Storage & S3 -->
              <div>
                <div class="text-caption-10 has-text-weight-bold is-uppercase has-text-info mb-1">Storage &amp; Object Storage (S3)</div>
                <div class="columns is-multiline is-variable is-2">
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">STORAGE_DRIVER / MAX_UPLOAD_MB</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1" :class="runtimeEnv.s3_configured ? 'has-text-primary' : ''">
                        {{ (runtimeEnv.storage_driver || 'local').toUpperCase() }} • {{ runtimeEnv.max_upload_mb }} MB
                      </div>
                    </div>
                  </div>
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">S3_ENDPOINT / S3_BUCKET</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold ellipsis mt-1" :title="runtimeEnv.s3_endpoint">
                        {{ runtimeEnv.s3_endpoint ? `${runtimeEnv.s3_bucket || '-'} @ ${runtimeEnv.s3_endpoint}` : 'Not configured (Local)' }}
                      </div>
                    </div>
                  </div>
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">S3_REGION / PATH_STYLE / KEYS</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                        {{ runtimeEnv.s3_region }} • {{ runtimeEnv.s3_force_path_style ? 'path' : 'vhost' }} •
                        <span :class="runtimeEnv.s3_configured ? 'has-text-primary' : 'has-text-grey-light'">
                          {{ runtimeEnv.s3_configured ? 'Active' : 'Inactive' }}
                        </span>
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Multi-Node -->
              <div>
                <div class="text-caption-10 has-text-weight-bold is-uppercase has-text-link mb-1">Multi-Node Scaling</div>
                <div class="columns is-multiline is-variable is-2">
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">REALTIME_REDIS_URL</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1" :class="runtimeEnv.realtime_redis_enabled ? 'has-text-primary' : ''">
                        {{ runtimeEnv.realtime_redis_enabled ? `Redis (${runtimeEnv.realtime_redis_channel})` : 'In-Memory' }}
                      </div>
                    </div>
                  </div>
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">CRON_ENABLED / DISTRIBUTED_LOCK</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
                        {{ runtimeEnv.cron_enabled ? 'ON' : 'OFF' }} • Lock {{ runtimeEnv.cron_distributed_lock ? 'ON' : 'OFF' }}
                      </div>
                    </div>
                  </div>
                  <div class="column is-12 is-4-tablet">
                    <div class="p-2 padi-bg-surface padi-border rounded-borders">
                      <div class="text-caption-10 has-text-grey-light is-family-monospace">SCHEMA_CACHE_TTL_SECS</div>
                      <div class="is-size-7 is-family-monospace has-text-weight-bold mt-1">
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
    <b-modal v-model="showTestEmailDialog" has-modal-card :can-cancel="['escape', 'outside']">
      <div class="padi-modal-card" style="width: 440px; max-width: 95vw">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <i class="fa-regular fa-envelope has-text-primary"></i>
            <span class="is-size-6 has-text-weight-bold">Send Test Email</span>
          </div>
          <b-button outlined rounded size="is-small" type="is-dark" @click="showTestEmailDialog = false"><i class="fa-solid fa-xmark"></i></b-button>
        </div>

        <section class="p-5 is-gap-2">
          <div>
            <label class="is-block is-size-7 has-text-weight-bold mb-1">
              Recipient Email <span class="has-text-danger">*</span>
            </label>
            <input
              v-model="testEmailForm.email"
              type="email"
              placeholder="you@example.com"
              class="input is-small is-fullwidth is-family-monospace rounded-borders"
              @keyup.enter="sendTestEmail"
            />
          </div>
          <div>
            <label class="is-block is-size-7 has-text-weight-bold mb-1">
              Email Template
            </label>
            <select v-model="testEmailForm.template" class="input is-small is-fullwidth rounded-borders">
              <option value="test">SMTP Test Email</option>
              <option value="welcome">Welcome Email</option>
              <option value="forgot_password">Forgot Password</option>
              <option value="password_changed">Password Changed</option>
              <option value="admin_created">Admin Created</option>
            </select>
          </div>
        </section>

        <footer class="is-flex is-flex-justify-content-flex-end px-5 py-2 padi-border-t is-gap-1">
          <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="showTestEmailDialog = false">
            Cancel
          </button>
          <button
            type="button"
            class="button is-primary is-small rounded-borders"
            :disabled="sendingTestEmail"
            @click="sendTestEmail"
          >
            <i class="fa-solid fa-paper-plane text-caption-10"></i>
            <span>{{ sendingTestEmail ? 'Sending...' : 'Send Test Email' }}</span>
          </button>
        </footer>
      </div>
    </b-modal>

    <!-- Change Superuser Password Dialog -->
    <b-modal v-model="showChangePasswordDialog" has-modal-card :can-cancel="['escape', 'outside']">
      <div class="padi-modal-card" style="width: 440px; max-width: 95vw">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b">
          <div class="is-size-6 has-text-weight-bold">Change Superuser Password</div>
          <b-button outlined rounded size="is-small" type="is-dark" @click="showChangePasswordDialog = false">
            <i class="fa-solid fa-xmark"></i>
          </b-button>
        </div>
        <section class="p-5 is-gap-1">
          <div>
            <label class="is-block is-size-7 has-text-weight-bold mb-1">Superuser Email</label>
            <input
              :value="changePasswordForm.email"
              type="email"
              readonly
              class="input is-small is-family-monospace is-fullwidth rounded-borders opacity-70"
            />
          </div>
          <div>
            <label class="is-block is-size-7 has-text-weight-bold mb-1">New Password</label>
            <input
              v-model="changePasswordForm.password"
              type="password"
              placeholder="Min 8 characters"
              class="input is-small is-fullwidth rounded-borders"
            />
          </div>
          <div>
            <label class="is-block is-size-7 has-text-weight-bold mb-1">Confirm New Password</label>
            <input
              v-model="changePasswordForm.confirmPassword"
              type="password"
              placeholder="Repeat new password"
              class="input is-small is-fullwidth rounded-borders"
              @keyup.enter="submitChangePassword"
            />
          </div>
          <div class="is-size-7 has-text-grey-light text-caption-11">
            Updating a password rotates the account token key and signs out active sessions for that superuser.
          </div>
        </section>
        <footer class="is-flex is-flex-justify-content-flex-end px-5 py-2 padi-border-t is-gap-1">
          <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="showChangePasswordDialog = false">
            Cancel
          </button>
          <button
            type="button"
            class="button is-primary is-small rounded-borders"
            :disabled="changingPassword"
            @click="submitChangePassword"
          >
            {{ changingPassword ? 'Updating...' : 'Update Password' }}
          </button>
        </footer>
      </div>
    </b-modal>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, watch, nextTick } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useBuefyUi } from '@/utils/buefyUi'
import { useCollectionsStore } from '../../stores/table'
import { apiFetch, getAdminToken } from '../../utils/api'
import ApiExportModal from '../../components/ApiExportModal.vue'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import CronSettingsTab from './_cron.vue'

const route = useRoute()
const router = useRouter()
const ui = useBuefyUi()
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
const contentScrollRef = ref(null)

watch(activeTab, () => {
  nextTick(() => {
    contentScrollRef.value?.scrollTo({ top: 0, behavior: 'smooth' })
  })
})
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
        ...current?.meta,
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
    ui.notify({ type: 'positive', message: 'System settings saved successfully' })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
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
    ui.notify({ type: 'warning', message: 'Please enter a valid recipient email address.' })
    return
  }
  if (!runtimeEnv.value?.smtp?.enabled) {
    ui.notify({ type: 'warning', message: 'Set SMTP_ENABLED=true in .env and restart padiBase before sending a test email.' })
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
    ui.notify({ type: 'positive', message: res?.message || `Test email sent to ${recipient}!` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to send test email' })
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
    ui.notify({ type: 'positive', message: 'New superuser added successfully' })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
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
    ui.notify({ type: 'warning', message: 'Password must be at least 8 characters long' })
    return
  }
  if (password !== confirm) {
    ui.notify({ type: 'warning', message: 'Passwords do not match' })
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
    ui.notify({
      type: 'positive',
      message: 'Superuser password updated. Sign in again if you updated your own account.',
    })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to update password' })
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
    ui.notify({ type: 'positive', message: 'Backup created successfully!' })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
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
    ui.notify({ type: 'positive', message: `Backup "${file.name}" uploaded successfully!` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to upload backup' })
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
    ui.notify({ type: 'negative', message: e.message || 'Failed to download backup' })
  }
}

function confirmRestoreBackup(key) {
  ui.dialog({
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
    ui.notify({ type: 'positive', message: msg })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to restore backup' })
  } finally {
    restoringKey.value = ''
  }
}

function confirmDeleteBackup(key) {
  ui.dialog({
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
    ui.notify({ type: 'positive', message: `Backup "${key}" deleted` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to delete backup' })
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

<style scoped>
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
  width: 100%;
}

.settings-container-wide {
  width: 100%;
}

.settings-card {
  border-radius: 16px;
  display: flex;
  flex-direction: column;
  gap: 14px;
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
  background-color: rgba(245, 158, 11, 0.14);
  color: #fcd34d;
  border: 1px solid rgba(251, 191, 36, 0.35);
  border-radius: 10px;
  line-height: 1.5;
}

.text-caption-11 {
  font-size: 11px;
}

.text-caption-10 {
  font-size: 10px;
}
</style>
