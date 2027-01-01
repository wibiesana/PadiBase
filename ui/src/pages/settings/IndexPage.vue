<template>
  <div class="is-flex-grow-1 min-width-0 is-flex is-flex-wrap-nowrap is-clipped is-relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: SETTINGS TABS ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <div class="padi-sub-header">
        <div class="is-flex is-flex-wrap-nowrap is-align-items-center is-justify-content-space-between is-gap-1 mb-2">
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 min-width-0">
            <div class="settings-icon-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light rounded-borders is-flex-shrink-0">
              <i class="fa-solid fa-sliders text-caption-11"></i>
            </div>
            <div class="ellipsis">
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                <span class="settings-header-title has-text-weight-bold is-uppercase text-caption-11">
                  Settings
                </span>
                <span class="tab-count-badge tag is-primary is-light is-family-monospace rounded-borders text-caption-10">
                  {{ settingTabs.length }}
                </span>
              </div>
              <div class="has-text-grey ellipsis text-caption-10">System &amp; Configuration</div>
            </div>
          </div>
          <button
            type="button"
            class="button is-dark is-outlined is-small rounded-borders padi-sub-close-btn is-flex-shrink-0"
            title="Close menu"
            @click="mobileSidebarOpen = false"
          >
            <i class="fa-solid fa-xmark"></i>
          </button>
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
          class="button is-primary is-light is-small rounded-borders text-caption-11 is-flex-shrink-0"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-list-ul"></i>
          <span>Settings ({{ settingTabs.length }})</span>
          <i class="fa-solid fa-chevron-right text-caption-10"></i>
        </button>
        <span class="is-family-monospace is-size-7 has-text-weight-bold ellipsis">
          {{ settingTabs.find((t) => t.id === activeTab)?.title || 'Settings' }}
        </span>
      </div>
      <div ref="contentScrollRef" class="is-flex-grow-1 overflow-auto p-5 settings-scroll-area">
      <div class="settings-container is-flex is-flex-direction-column">
        <!-- Active Section Hero Header -->
        <header v-if="currentTabMeta" class="settings-section-hero">
          <div class="is-flex is-align-items-center is-gap-3 min-width-0">
            <div class="settings-hero-icon is-flex-shrink-0">
              <i :class="currentTabMeta.icon"></i>
            </div>
            <div class="min-width-0">
              <div class="is-flex is-align-items-center is-flex-wrap-wrap is-gap-2">
                <h1 class="settings-hero-title">{{ currentTabMeta.title }}</h1>
                <span class="settings-hero-badge is-family-monospace">{{ currentTabMeta.badge }}</span>
              </div>
              <p class="settings-hero-sub">{{ currentTabMeta.sub }}</p>
            </div>
          </div>
          <div class="is-flex is-align-items-center is-gap-2 is-flex-shrink-0">
            <span v-if="activeTab === 'app'" class="settings-engine-pill is-family-monospace">
              <span class="settings-status-dot"></span>
              {{ tablesStore.dbEngine || 'SQLITE' }}
            </span>
            <span v-if="['env', 'email'].includes(activeTab)" class="settings-readonly-pill is-family-monospace">
              <i class="fa-solid fa-lock"></i> READ-ONLY
            </span>
          </div>
        </header>

        <!-- 1. Application & DB -->
        <div v-if="activeTab === 'app'" class="settings-stack">
          <div class="settings-card">
            <div class="settings-card-header">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--gold">
                  <i class="fa-solid fa-fingerprint"></i>
                </div>
                <div>
                  <div class="settings-card-title">Application Identity</div>
                  <div class="settings-card-sub">Public name, base URL, and dashboard visibility controls.</div>
                </div>
              </div>
            </div>

            <div class="columns is-multiline is-variable is-3 mb-0">
              <div class="column is-12 is-6-tablet">
                <label class="settings-field-label">App Name</label>
                <input v-model="appSettings.app_name" class="input is-small is-fullwidth rounded-borders" />
              </div>
              <div class="column is-12 is-6-tablet">
                <label class="settings-field-label">App Public URL</label>
                <input v-model="appSettings.app_url" class="input is-small is-fullwidth is-family-monospace rounded-borders" />
              </div>
            </div>

            <div class="settings-card-footer">
              <label class="is-flex is-align-items-center is-gap-2 is-size-7 is-clickable has-text-grey-lighter">
                <input v-model="appSettings.hide_controls" type="checkbox" />
                <span>Hide developer controls on public pages</span>
              </label>
              <button type="button" class="button is-primary is-small rounded-borders" @click="saveSettings">
                <i class="fa-solid fa-floppy-disk text-caption-10"></i>
                <span>Save App Settings</span>
              </button>
            </div>
          </div>

          <div class="settings-card">
            <div class="settings-card-header">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--cyan">
                  <i class="fa-solid fa-database"></i>
                </div>
                <div>
                  <div class="settings-card-title">Active Database Engine</div>
                  <div class="settings-card-sub">
                    Configured via environment variables (<code class="is-family-monospace has-text-primary">PADI_DATABASE_URL</code>).
                  </div>
                </div>
              </div>
              <span class="settings-engine-pill is-family-monospace is-uppercase">
                {{ tablesStore.dbEngine || 'SQLITE' }}
              </span>
            </div>

            <div class="settings-action-list">
              <div class="settings-action-row">
                <div>
                  <div class="is-size-7 has-text-weight-bold">Schema Blueprint</div>
                  <div class="settings-card-sub">Export table structures and field blueprints as JSON.</div>
                </div>
                <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="exportSchemaJson">
                  <i class="fa-solid fa-download has-text-primary text-caption-11"></i>
                  <span>Export schema.json</span>
                </button>
              </div>

              <div class="settings-action-row">
                <div>
                  <div class="is-size-7 has-text-weight-bold">API Client Collection</div>
                  <div class="settings-card-sub">
                    Export all tables, custom APIs, auth &amp; storage endpoints for Postman, Insomnia, Thunder Client, Bruno &amp; other API clients.
                  </div>
                </div>
                <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="showExportApiModal = true">
                  <i class="fa-solid fa-file-arrow-down has-text-info text-caption-11"></i>
                  <span>Export All API</span>
                </button>
              </div>
            </div>
          </div>

          <div v-if="runtimeEnv" class="settings-card">
            <div class="settings-card-header">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--blue">
                  <i class="fa-solid fa-shield-halved"></i>
                </div>
                <div>
                  <div class="settings-card-title">Multi-Node &amp; Security (.env)</div>
                  <div class="settings-card-sub">
                    Edit <code class="is-family-monospace has-text-info">.env</code> and restart <code class="is-family-monospace has-text-primary">padiBase</code> to apply changes.
                  </div>
                </div>
              </div>
              <span class="settings-readonly-pill is-family-monospace">READ-ONLY</span>
            </div>

            <div class="env-grid">
              <div class="env-tile">
                <div class="env-tile-key">APP_ENV</div>
                <div class="env-tile-val">{{ runtimeEnv.app_env || 'development' }}</div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">ADMIN_UI_ENABLED / ADMIN_ALLOWED_IPS</div>
                <div class="env-tile-val" :class="runtimeEnv.admin_ui_enabled ? 'has-text-primary' : 'has-text-danger'">
                  {{ runtimeEnv.admin_ui_enabled ? 'UI Enabled' : 'UI Disabled (404)' }} •
                  <span>{{ runtimeEnv.admin_allowed_ips || 'All IPs (*)' }}</span>
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">REALTIME_REDIS_URL</div>
                <div class="env-tile-val" :class="runtimeEnv.realtime_redis_enabled ? 'has-text-primary' : ''">
                  {{ runtimeEnv.realtime_redis_enabled ? `Redis Pub/Sub (${runtimeEnv.realtime_redis_channel})` : 'In-Memory (Single-Node)' }}
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">STORAGE_DRIVER / STORAGE_DIR</div>
                <div class="env-tile-val ellipsis" :title="runtimeEnv.storage_dir">
                  <span class="has-text-primary">{{ (runtimeEnv.storage_driver || 'local').toUpperCase() }}</span> •
                  {{ runtimeEnv.storage_driver === 's3' ? `${runtimeEnv.s3_bucket || '-'} (${runtimeEnv.s3_endpoint || '-'})` : runtimeEnv.storage_dir }}
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">CRON_ENABLED / CRON_DISTRIBUTED_LOCK</div>
                <div class="env-tile-val">
                  {{ runtimeEnv.cron_enabled ? 'Cron ON' : 'Cron OFF' }} •
                  {{ runtimeEnv.cron_distributed_lock ? 'Lock ON (_cron_locks)' : 'Lock OFF' }}
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">SCHEMA_CACHE_TTL_SECS</div>
                <div class="env-tile-val">
                  {{ runtimeEnv.schema_cache_ttl_secs > 0 ? `${runtimeEnv.schema_cache_ttl_secs}s` : 'Never expire (0s)' }}
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 2. Roles (RBAC) -->
        <div v-else-if="activeTab === 'roles'" class="settings-card">
          <div class="settings-card-header">
            <div class="settings-card-title-wrap">
              <div class="settings-card-icon settings-card-icon--gold">
                <i class="fa-solid fa-user-tag"></i>
              </div>
              <div>
                <div class="settings-card-title">User Roles &amp; RBAC Management</div>
                <div class="settings-card-sub">
                  Roles recognized by PadiBase for API Rules authorization (<code class="has-text-primary">@request.auth.role</code>).
                </div>
              </div>
            </div>
            <span class="settings-hero-badge is-family-monospace">{{ roles.length }} active</span>
          </div>

          <div class="settings-role-pool">
            <span
              v-for="r in roles"
              :key="r"
              class="settings-role-chip is-family-monospace"
            >
              <i class="fa-solid fa-shield text-caption-10"></i>
              <span>{{ r }}</span>
              <i
                v-if="!['admin', 'user'].includes(r)"
                class="fa-solid fa-xmark is-clickable has-text-danger ml-1"
                @click="removeRole(r)"
              ></i>
            </span>
          </div>

          <div class="settings-card-footer is-justify-content-flex-start">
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

        <!-- 3. Superusers -->
        <div v-else-if="activeTab === 'admins'" class="settings-stack">
          <div class="settings-card">
            <div class="settings-card-header">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--cyan">
                  <i class="fa-solid fa-user-shield"></i>
                </div>
                <div>
                  <div class="settings-card-title">Authorized Superusers</div>
                  <div class="settings-card-sub">Manage administrator accounts with full PadiBase Studio access.</div>
                </div>
              </div>
              <span class="settings-hero-badge is-family-monospace">{{ admins.length }} admin</span>
            </div>
            <b-table
              :data="admins"
              striped
              hoverable
              narrowed
              mobile-cards
              class="padi-buefy-table"
            >
              <b-table-column field="email" label="SUPERUSER EMAIL" v-slot="props">
                <span class="has-text-primary is-family-monospace">{{ props.row.email }}</span>
              </b-table-column>

              <b-table-column field="created_at" label="CREATED AT" v-slot="props">
                <span class="has-text-grey-light text-caption-11">{{ props.row.created_at || '-' }}</span>
              </b-table-column>

              <b-table-column field="actions" label="ACTIONS" v-slot="props">
                <div class="is-flex is-justify-content-flex-end">
                  <button
                    type="button"
                    class="button is-dark is-outlined is-small rounded-borders"
                    @click="openChangePasswordDialog(props.row.email)"
                  >
                    <i class="fa-solid fa-key text-caption-10"></i>
                    <span>Change Password</span>
                  </button>
                </div>
              </b-table-column>
            </b-table>
          </div>

          <div class="settings-card">
            <div class="settings-card-header">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--gold">
                  <i class="fa-solid fa-user-plus"></i>
                </div>
                <div>
                  <div class="settings-card-title">Add New Superuser</div>
                  <div class="settings-card-sub">Create a new administrator login (minimum 8 characters password).</div>
                </div>
              </div>
            </div>
            <div class="columns is-multiline is-variable is-3 mb-0">
              <div class="column is-12 is-6-tablet">
                <label class="settings-field-label">Email</label>
                <input v-model="newAdminEmail" type="email" placeholder="ops@domain.local" class="input is-small is-fullwidth rounded-borders" />
              </div>
              <div class="column is-12 is-6-tablet">
                <label class="settings-field-label">Password</label>
                <input v-model="newAdminPassword" type="password" placeholder="Min 8 characters" class="input is-small is-fullwidth rounded-borders" />
              </div>
            </div>
            <div class="mt-3 pt-3 padi-border-t">
              <div class="is-flex is-align-items-center is-justify-content-space-between">
                <div class="min-width-0 pr-3">
                  <div class="is-flex is-align-items-center is-gap-2">
                    <span class="is-size-7 has-text-weight-semibold">Send Superuser Created Email</span>
                    <span
                      :class="sendAdminCreatedEmail ? 'tag is-success is-light' : 'tag is-dark'"
                      class="is-family-monospace is-uppercase badge-mini-6 rounded-borders text-caption-9"
                    >
                      {{ sendAdminCreatedEmail ? 'ON' : 'OFF' }}
                    </span>
                  </div>
                  <div class="has-text-grey-light text-caption-11 lh-14">
                    Sends to the new superuser's email by default, or to a custom recipient below.
                    <span v-if="!runtimeEnv?.smtp?.enabled" class="has-text-warning">Ignored while SMTP is disabled in <code class="is-family-monospace">.env</code>.</span>
                  </div>
                </div>
                <b-switch v-model="sendAdminCreatedEmail" type="is-success" size="is-small" @update:model-value="saveAdminCreatedEmailToggle" />
              </div>

              <div v-if="sendAdminCreatedEmail" class="mt-2 is-flex is-align-items-center is-gap-2">
                <input
                  v-model="adminCreatedEmailTo"
                  type="email"
                  autocomplete="off"
                  placeholder="Optional recipient (leave empty = new superuser's email)"
                  class="input is-small is-fullwidth rounded-borders is-family-monospace"
                  @keyup.enter="saveAdminCreatedEmailToggle(sendAdminCreatedEmail)"
                />
                <button
                  type="button"
                  class="button is-dark is-outlined is-small rounded-borders is-flex-shrink-0"
                  @click="saveAdminCreatedEmailToggle(sendAdminCreatedEmail)"
                >
                  Save
                </button>
              </div>
            </div>

            <div class="settings-card-footer is-justify-content-flex-end">
              <button type="button" class="button is-primary is-small rounded-borders" @click="createAdmin">
                <i class="fa-solid fa-plus text-caption-10"></i>
                <span>Add Superuser</span>
              </button>
            </div>
          </div>

          <!-- Two-Factor Authentication (Google Authenticator / TOTP) -->
          <div class="settings-card">
            <div class="settings-card-header is-flex is-align-items-center is-justify-content-space-between is-gap-2">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--gold">
                  <i class="fa-solid fa-shield-halved"></i>
                </div>
                <div>
                  <div class="settings-card-title">Two-Factor Authentication (Google Authenticator)</div>
                  <div class="settings-card-sub">
                    Protect your Studio login with a 6-digit TOTP code. Skips 2FA on direct localhost access by default (set <code>ADMIN_2FA_SKIP_LOCAL=false</code> in <code>.env</code> to enforce locally).
                  </div>
                </div>
              </div>
              <span
                class="tag is-small has-text-weight-bold is-flex-shrink-0"
                :class="admin2fa.enabled ? 'is-success is-light' : 'is-dark'"
              >
                {{ admin2fa.enabled ? 'Enabled' : 'Disabled' }}
              </span>
            </div>

            <div class="settings-card-body">
              <template v-if="!admin2fa.enabled && !admin2fa.setup">
                <p class="is-size-7 has-text-grey mb-3">
                  Recommended for production servers exposed to the internet. Works offline with Google Authenticator, Authy, or 1Password.
                </p>
                <button
                  type="button"
                  class="button is-primary is-small rounded-borders"
                  :class="{ 'is-loading': admin2fa.loading }"
                  :disabled="admin2fa.loading"
                  @click="startAdmin2faSetup"
                >
                  <i class="fa-solid fa-key text-caption-10"></i>
                  <span>Enable Google Authenticator 2FA</span>
                </button>
              </template>

              <template v-else-if="!admin2fa.enabled && admin2fa.setup">
                <div class="is-size-7 mb-2">
                  Add this secret key manually in Google Authenticator (or copy the <code>otpauth://</code> URI). Secrets stay local and are never sent to external QR services.
                </div>
                <div class="mb-3">
                  <label class="settings-field-label">Secret Key (Base32)</label>
                  <div class="is-flex is-gap-2 is-align-items-center">
                    <input
                      class="input is-small is-family-monospace"
                      type="text"
                      readonly
                      :value="admin2fa.setup.secret"
                    />
                    <button type="button" class="button is-dark is-outlined is-small" @click="copy2faText(admin2fa.setup.secret, 'Secret key')">
                      Copy
                    </button>
                  </div>
                </div>
                <div class="mb-3">
                  <label class="settings-field-label">otpauth:// URI</label>
                  <div class="is-flex is-gap-2 is-align-items-center">
                    <input
                      class="input is-small is-family-monospace"
                      type="text"
                      readonly
                      :value="admin2fa.setup.otpauthUri"
                    />
                    <button type="button" class="button is-dark is-outlined is-small" @click="copy2faText(admin2fa.setup.otpauthUri, 'otpauth URI')">
                      Copy
                    </button>
                  </div>
                </div>
                <div class="is-flex is-gap-2 is-align-items-flex-end is-flex-wrap-wrap">
                  <div style="min-width: 180px;">
                    <label class="settings-field-label">6-Digit Code</label>
                    <input
                      v-model="admin2fa.code"
                      class="input is-small is-family-monospace"
                      type="text"
                      inputmode="numeric"
                      maxlength="6"
                      placeholder="123456"
                    />
                  </div>
                  <button
                    type="button"
                    class="button is-primary is-small rounded-borders"
                    :class="{ 'is-loading': admin2fa.loading }"
                    :disabled="admin2fa.loading"
                    @click="verifyEnableAdmin2fa"
                  >
                    Verify &amp; Activate
                  </button>
                  <button
                    type="button"
                    class="button is-dark is-outlined is-small rounded-borders"
                    :disabled="admin2fa.loading"
                    @click="admin2fa.setup = null; admin2fa.code = ''"
                  >
                    Cancel
                  </button>
                </div>
              </template>

              <template v-else>
                <p class="is-size-7 has-text-grey mb-3">
                  Google Authenticator 2FA is active for your account.
                  <span v-if="admin2fa.skipLocal">Direct localhost access skips 2FA (<code>ADMIN_2FA_SKIP_LOCAL=true</code>).</span>
                </p>
                <div class="is-flex is-gap-2 is-align-items-flex-end is-flex-wrap-wrap">
                  <div style="min-width: 220px;">
                    <label class="settings-field-label">Confirm Password to Disable</label>
                    <input
                      v-model="admin2fa.disablePassword"
                      class="input is-small"
                      type="password"
                      placeholder="Current admin password"
                    />
                  </div>
                  <button
                    type="button"
                    class="button is-danger is-outlined is-small rounded-borders"
                    :class="{ 'is-loading': admin2fa.loading }"
                    :disabled="admin2fa.loading || !admin2fa.disablePassword"
                    @click="disableAdmin2fa"
                  >
                    Disable 2FA
                  </button>
                </div>
              </template>
            </div>
          </div>
        </div>

        <!-- 4. Backups & Restore -->
        <div v-else-if="activeTab === 'backups'" class="settings-card">
          <div class="settings-card-header">
            <div class="settings-card-title-wrap">
              <div class="settings-card-icon settings-card-icon--gold">
                <i class="fa-solid fa-box-archive"></i>
              </div>
              <div>
                <div class="settings-card-title">Unified Backups &amp; Restore</div>
                <div class="settings-card-sub">Point-in-time portable archives bundling database snapshot and physical file uploads.</div>
              </div>
            </div>
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-2">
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

          <div class="backup-notice-box p-3 is-size-7 has-text-weight-medium rounded-borders">
            <i class="fa-solid fa-shield-halved mr-2"></i>
            <strong>Production Best Practice:</strong> Atomic WAL Flush &amp; Physical File Bundling into a portable
            <code>.zip</code> archive.
          </div>

          <div v-if="loadingBackups && backups.length === 0" class="settings-empty-state">
            <i class="fa-solid fa-spinner fa-spin mr-2"></i>Loading backups...
          </div>
          <div v-else-if="backups.length === 0" class="settings-empty-state">
            <i class="fa-solid fa-box-open mb-2 is-size-5 has-text-grey"></i>
            <div>No backups found yet. Click <strong>Create Backup Now</strong> or <strong>Upload Backup</strong> (.zip, .db, .json).</div>
          </div>
          <b-table
            v-else
            :data="backups"
            striped
            hoverable
            narrowed
            mobile-cards
            class="padi-buefy-table"
          >
            <b-table-column field="key" label="BACKUP FILE" v-slot="props">
              <span class="is-family-monospace has-text-primary">{{ props.row.key }}</span>
            </b-table-column>

            <b-table-column field="size" label="SIZE" v-slot="props">
              <span class="is-family-monospace">{{ formatBytes(props.row.size) }}</span>
            </b-table-column>

            <b-table-column field="storage_files" label="STORAGE" v-slot="props">
              <span v-if="props.row.is_zip" class="is-family-monospace">{{ props.row.storage_files || 0 }} files</span>
              <span v-else class="has-text-grey">-</span>
            </b-table-column>

            <b-table-column field="created" label="CREATED" v-slot="props">
              <span class="has-text-grey-light text-caption-11">{{ formatBackupDate(props.row.created) }}</span>
            </b-table-column>

            <b-table-column field="actions" label="ACTIONS" v-slot="props">
              <div class="is-flex is-align-items-center is-justify-content-flex-end is-flex-wrap-nowrap is-gap-1">
                <button
                  type="button"
                  class="button is-dark is-outlined is-small rounded-borders text-caption-11"
                  title="Download backup"
                  @click="downloadBackup(props.row.key)"
                >
                  <i class="fa-solid fa-download has-text-primary"></i>
                </button>
                <button
                  type="button"
                  class="button is-dark is-outlined is-small rounded-borders text-caption-11"
                  title="Restore backup"
                  :disabled="restoringKey === props.row.key"
                  @click="confirmRestoreBackup(props.row.key)"
                >
                  <i class="fa-solid fa-clock-rotate-left has-text-warning"></i>
                  <span>Restore</span>
                </button>
                <button
                  type="button"
                  class="button is-danger is-small rounded-borders text-caption-11"
                  title="Delete backup"
                  @click="confirmDeleteBackup(props.row.key)"
                >
                  <i class="fa-solid fa-trash"></i>
                </button>
              </div>
            </b-table-column>
          </b-table>
        </div>

        <!-- 5. Mail & SMTP (.env) -->
        <div v-else-if="activeTab === 'email'" class="settings-stack">
          <div class="settings-card">
            <div class="settings-card-header">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--cyan">
                  <i class="fa-regular fa-envelope"></i>
                </div>
                <div>
                  <div class="settings-card-title">Mail &amp; SMTP (.env)</div>
                  <div class="settings-card-sub">
                    Configured via <code class="is-family-monospace has-text-info">.env</code> (<code class="is-family-monospace has-text-info">SMTP_*</code>). Edit and restart <code class="is-family-monospace has-text-primary">padiBase</code> to apply changes.
                  </div>
                </div>
              </div>
              <span class="settings-readonly-pill is-family-monospace">READ-ONLY</span>
            </div>

            <div v-if="runtimeEnv?.smtp" class="env-grid">
              <div class="env-tile">
                <div class="env-tile-key">SMTP_ENABLED</div>
                <div class="env-tile-val" :class="runtimeEnv.smtp.enabled ? 'has-text-primary' : 'has-text-grey-light'">
                  {{ runtimeEnv.smtp.enabled ? 'Enabled (true)' : 'Disabled (false)' }}
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">SMTP_HOST : SMTP_PORT</div>
                <div class="env-tile-val">
                  {{ runtimeEnv.smtp.host ? `${runtimeEnv.smtp.host}:${runtimeEnv.smtp.port}` : 'Not configured' }}
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">SMTP_FROM_NAME / SMTP_FROM_ADDRESS</div>
                <div class="env-tile-val ellipsis">
                  {{ runtimeEnv.smtp.from_name }} &lt;{{ runtimeEnv.smtp.from_address }}&gt;
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">SMTP_USERNAME / SMTP_PASSWORD</div>
                <div class="env-tile-val">
                  {{ runtimeEnv.smtp.username || '-' }} •
                  <span :class="runtimeEnv.smtp.password_configured ? 'has-text-primary' : 'has-text-grey-light'">
                    {{ runtimeEnv.smtp.password_configured ? 'Password set' : 'No password' }}
                  </span>
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">SMTP_ENCRYPTION / SMTP_AUTH_METHOD</div>
                <div class="env-tile-val">
                  {{ runtimeEnv.smtp.encryption }} • {{ runtimeEnv.smtp.auth_method }}
                </div>
              </div>
              <div class="env-tile">
                <div class="env-tile-key">SMTP_EHLO_DOMAIN</div>
                <div class="env-tile-val">
                  {{ runtimeEnv.smtp.ehlo_domain || 'Default (localhost)' }}
                </div>
              </div>
            </div>

            <div class="settings-card-footer is-justify-content-flex-end">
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

          <!-- Email Templates Editor -->
          <div class="settings-card">
            <div class="settings-card-header">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--gold">
                  <i class="fa-solid fa-file-code"></i>
                </div>
                <div>
                  <div class="settings-card-title">Email Templates</div>
                  <div class="settings-card-sub">
                    Customize subject and HTML body saved in database (<code class="is-family-monospace has-text-info">email_templates</code>). Changes take effect immediately without restart.
                  </div>
                </div>
              </div>
              <span
                class="tag is-family-monospace text-caption-9"
                :class="isSelectedTemplateCustom ? 'is-info is-light' : 'is-dark'"
              >
                {{ isSelectedTemplateCustom ? 'CUSTOM' : 'DEFAULT' }}
              </span>
            </div>

            <div class="is-flex is-flex-wrap-wrap is-gap-2 mb-4">
              <button
                v-for="tpl in EMAIL_TEMPLATE_META"
                :key="tpl.key"
                type="button"
                class="button is-small rounded-borders"
                :class="selectedTemplateKey === tpl.key ? 'is-primary' : 'is-dark is-outlined'"
                @click="selectedTemplateKey = tpl.key"
              >
                <span>{{ tpl.label }}</span>
              </button>
            </div>

            <div class="mb-3">
              <label class="settings-field-label">Subject</label>
              <input
                v-model="emailTemplateDraft.subject"
                type="text"
                class="input is-small is-fullwidth rounded-borders is-family-monospace"
                :placeholder="currentTemplateDefault.subject"
              />
            </div>

            <div class="mb-3">
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-2 mb-1">
                <label class="settings-field-label mb-0">HTML Body</label>
                <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                  <span class="has-text-grey-light text-caption-10 mr-1">Insert variable:</span>
                  <button
                    v-for="v in activeTemplateMeta.vars"
                    :key="v"
                    type="button"
                    class="tag is-dark is-family-monospace text-caption-9 is-clickable"
                    style="border: 1px solid rgba(255,255,255,0.12);"
                    @click="insertTemplateVar(v)"
                  >
                    {{ v }}
                  </button>
                </div>
              </div>
              <CodeEditor
                ref="htmlEditorRef"
                v-model="emailTemplateDraft.body"
                lang="html"
                :rows="13"
                :placeholder="currentTemplateDefault.body"
              />
            </div>

            <div class="has-text-grey-light text-caption-11 mb-3">
              Templates are automatically wrapped in PadiBase's base HTML email layout (header, footer, and button styles). Leave empty or click <strong>Reset to Default</strong> to use the built-in template.
            </div>

            <div class="settings-card-footer is-justify-content-space-between">
              <div class="is-flex is-flex-wrap-wrap is-gap-2">
                <button
                  type="button"
                  class="button is-dark is-outlined is-small rounded-borders"
                  :disabled="savingEmailTemplates || !currentTemplateDefault.body"
                  @click="loadExampleEmailTemplate"
                >
                  <i class="fa-solid fa-wand-magic-sparkles text-caption-10"></i>
                  <span>Load Example</span>
                </button>
                <button
                  type="button"
                  class="button is-dark is-outlined is-small rounded-borders"
                  :disabled="savingEmailTemplates || !isSelectedTemplateCustom"
                  @click="resetSelectedEmailTemplate"
                >
                  <i class="fa-solid fa-rotate-left text-caption-10"></i>
                  <span>Reset to Default</span>
                </button>
              </div>
              <button
                type="button"
                class="button is-primary is-small rounded-borders"
                :disabled="savingEmailTemplates"
                @click="saveSelectedEmailTemplate"
              >
                <i class="fa-solid fa-floppy-disk text-caption-10"></i>
                <span>{{ savingEmailTemplates ? 'Saving...' : 'Save Template' }}</span>
              </button>
            </div>
          </div>
        </div>

        <!-- 6. Cron & Scheduled Tasks -->
        <CronSettingsTab v-else-if="activeTab === 'cron'" />

        <!-- 7. Environment (.env) Overview -->
        <div v-else-if="activeTab === 'env'" class="settings-stack">
          <div class="settings-card">
            <div class="settings-card-header">
              <div class="settings-card-title-wrap">
                <div class="settings-card-icon settings-card-icon--blue">
                  <i class="fa-solid fa-sliders"></i>
                </div>
                <div>
                  <div class="settings-card-title">Active Environment Configuration (.env)</div>
                  <div class="settings-card-sub">
                    All runtime configuration loaded from <code class="is-family-monospace has-text-info">.env</code> / environment variables. Restart <code class="is-family-monospace has-text-primary">padiBase</code> to apply changes.
                  </div>
                </div>
              </div>
              <span class="settings-readonly-pill is-family-monospace">READ-ONLY</span>
            </div>

            <div v-if="!runtimeEnv" class="settings-empty-state">
              <i class="fa-solid fa-spinner fa-spin mr-2"></i>Loading environment configuration...
            </div>
            <div v-else class="settings-stack">
              <!-- App & Database -->
              <div class="env-section">
                <div class="env-section-label has-text-primary">
                  <i class="fa-solid fa-cube"></i> Application &amp; Database
                </div>
                <div class="env-grid env-grid--3">
                  <div class="env-tile">
                    <div class="env-tile-key">APP_ENV / APP_DEBUG</div>
                    <div class="env-tile-val">{{ runtimeEnv.app_env }} • debug={{ runtimeEnv.app_debug ? 'true' : 'false' }}</div>
                  </div>
                  <div class="env-tile">
                    <div class="env-tile-key">APP_HOST : APP_PORT</div>
                    <div class="env-tile-val">{{ runtimeEnv.app_host }}:{{ runtimeEnv.app_port }}</div>
                  </div>
                  <div class="env-tile">
                    <div class="env-tile-key">DB_DRIVER / RESPONSE_FORMAT</div>
                    <div class="env-tile-val">{{ runtimeEnv.db_driver }} • {{ runtimeEnv.response_format }}</div>
                  </div>
                </div>
              </div>

              <!-- Security & Admin Access -->
              <div class="env-section">
                <div class="env-section-label has-text-warning">
                  <i class="fa-solid fa-lock"></i> Security &amp; Admin Access
                </div>
                <div class="env-grid">
                  <div class="env-tile">
                    <div class="env-tile-key">ADMIN_UI_ENABLED / ADMIN_ALLOWED_IPS</div>
                    <div class="env-tile-val">
                      {{ runtimeEnv.admin_ui_enabled ? 'Enabled' : 'Disabled' }} • {{ runtimeEnv.admin_allowed_ips || 'All IPs (*)' }}
                    </div>
                  </div>
                  <div class="env-tile">
                    <div class="env-tile-key">CORS_ALLOWED_ORIGINS</div>
                    <div class="env-tile-val ellipsis" :title="runtimeEnv.cors_allowed_origins">
                      {{ runtimeEnv.cors_allowed_origins || '*' }}
                    </div>
                  </div>
                </div>
              </div>

              <!-- Storage & S3 -->
              <div class="env-section">
                <div class="env-section-label has-text-info">
                  <i class="fa-solid fa-hard-drive"></i> Storage &amp; Object Storage (S3)
                </div>
                <div class="env-grid env-grid--3">
                  <div class="env-tile">
                    <div class="env-tile-key">STORAGE_DRIVER / MAX_UPLOAD_MB</div>
                    <div class="env-tile-val" :class="runtimeEnv.s3_configured ? 'has-text-primary' : ''">
                      {{ (runtimeEnv.storage_driver || 'local').toUpperCase() }} • {{ runtimeEnv.max_upload_mb }} MB
                    </div>
                  </div>
                  <div class="env-tile">
                    <div class="env-tile-key">S3_ENDPOINT / S3_BUCKET</div>
                    <div class="env-tile-val ellipsis" :title="runtimeEnv.s3_endpoint">
                      {{ runtimeEnv.s3_endpoint ? `${runtimeEnv.s3_bucket || '-'} @ ${runtimeEnv.s3_endpoint}` : 'Not configured (Local)' }}
                    </div>
                  </div>
                  <div class="env-tile">
                    <div class="env-tile-key">S3_REGION / PATH_STYLE / KEYS</div>
                    <div class="env-tile-val">
                      {{ runtimeEnv.s3_region }} • {{ runtimeEnv.s3_force_path_style ? 'path' : 'vhost' }} •
                      <span :class="runtimeEnv.s3_configured ? 'has-text-primary' : 'has-text-grey-light'">
                        {{ runtimeEnv.s3_configured ? 'Active' : 'Inactive' }}
                      </span>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Multi-Node -->
              <div class="env-section">
                <div class="env-section-label has-text-link">
                  <i class="fa-solid fa-network-wired"></i> Multi-Node Scaling
                </div>
                <div class="env-grid env-grid--3">
                  <div class="env-tile">
                    <div class="env-tile-key">REALTIME_REDIS_URL</div>
                    <div class="env-tile-val" :class="runtimeEnv.realtime_redis_enabled ? 'has-text-primary' : ''">
                      {{ runtimeEnv.realtime_redis_enabled ? `Redis (${runtimeEnv.realtime_redis_channel})` : 'In-Memory' }}
                    </div>
                  </div>
                  <div class="env-tile">
                    <div class="env-tile-key">CRON_ENABLED / DISTRIBUTED_LOCK</div>
                    <div class="env-tile-val">
                      {{ runtimeEnv.cron_enabled ? 'ON' : 'OFF' }} • Lock {{ runtimeEnv.cron_distributed_lock ? 'ON' : 'OFF' }}
                    </div>
                  </div>
                  <div class="env-tile">
                    <div class="env-tile-key">SCHEMA_CACHE_TTL_SECS</div>
                    <div class="env-tile-val">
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

        <section class="p-5 is-flex is-flex-direction-column is-gap-3">
          <div>
            <label class="settings-field-label">
              Recipient Email <span class="has-text-danger">*</span>
            </label>
            <input
              v-model="testEmailForm.email"
              name="test_recipient_email"
              type="email"
              autocomplete="off"
              placeholder="you@example.com"
              class="input is-small is-fullwidth is-family-monospace rounded-borders"
              @keyup.enter="sendTestEmail"
            />
          </div>
          <div>
            <label class="settings-field-label">
              Email Template
            </label>
            <select v-model="testEmailForm.template" class="input is-small is-fullwidth rounded-borders">
              <option value="test">SMTP Test Email</option>
              <option value="welcome">Welcome Email</option>
              <option value="verification">Email Verification</option>
              <option value="otp">Email OTP Code</option>
              <option value="forgot_password">Forgot Password</option>
              <option value="password_changed">Password Changed</option>
              <option value="admin_created">Superuser Created</option>
            </select>
          </div>
        </section>

        <footer class="is-flex is-justify-content-flex-end px-5 py-3 padi-border-t is-gap-2">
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
        <section class="p-5 is-flex is-flex-direction-column is-gap-3">
          <div>
            <label class="settings-field-label">Superuser Email</label>
            <input
              :value="changePasswordForm.email"
              type="email"
              readonly
              class="input is-small is-family-monospace is-fullwidth rounded-borders opacity-70"
            />
          </div>
          <div>
            <label class="settings-field-label">New Password</label>
            <input
              v-model="changePasswordForm.password"
              type="password"
              placeholder="Min 8 characters"
              class="input is-small is-fullwidth rounded-borders"
            />
          </div>
          <div>
            <label class="settings-field-label">Confirm New Password</label>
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
        <footer class="is-flex is-justify-content-flex-end px-5 py-3 padi-border-t is-gap-2">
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
import { useTablesStore } from '../../stores/table'
import { apiFetch, getAdminToken } from '../../utils/api'
import ApiExportModal from '../../components/ApiExportModal.vue'
import CodeEditor from '../../components/CodeEditor.vue'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import CronSettingsTab from './_cron.vue'

const route = useRoute()
const router = useRouter()
const ui = useBuefyUi()
const tablesStore = useTablesStore()

const settingTabs = [
  { id: 'app', title: 'Application & DB', sub: 'engine • tokens', badge: 'system', icon: 'fa-solid fa-server' },
  { id: 'roles', title: 'Roles (RBAC)', sub: 'permissions • access', badge: 'security', icon: 'fa-solid fa-shield-halved' },
  { id: 'admins', title: 'Superusers', sub: 'manage • credentials', badge: 'admins', icon: 'fa-solid fa-user-shield' },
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

const currentTabMeta = computed(() => settingTabs.find((t) => t.id === activeTab.value) || settingTabs[0])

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

const EMAIL_TEMPLATE_META = [
  { key: 'welcome', label: 'Welcome', vars: ['{appName}', '{appUrl}', '{name}', '{email}', '{collection}'] },
  { key: 'verification', label: 'Verification', vars: ['{appName}', '{appUrl}', '{email}', '{token}', '{verifyUrl}'] },
  { key: 'otp', label: 'OTP Code', vars: ['{APP_NAME}', '{EMAIL}', '{OTP_CODE}', '{EXPIRES_LABEL}'] },
  { key: 'forgot_password', label: 'Forgot Password', vars: ['{appName}', '{appUrl}', '{email}', '{token}'] },
  { key: 'password_changed', label: 'Password Changed', vars: ['{appName}', '{appUrl}', '{email}', '{date}'] },
  { key: 'admin_created', label: 'Superuser Created', vars: ['{appName}', '{appUrl}', '{email}'] },
]

const emailTemplates = ref({})
const selectedTemplateKey = ref('welcome')
const savingEmailTemplates = ref(false)
const emailTemplateDraft = ref({ subject: '', body: '' })
const htmlEditorRef = ref(null)

const activeTemplateMeta = computed(
  () => EMAIL_TEMPLATE_META.find((t) => t.key === selectedTemplateKey.value) || EMAIL_TEMPLATE_META[0]
)

const currentTemplateDefault = computed(() => {
  const def = runtimeEnv.value?.email_template_defaults?.[selectedTemplateKey.value]
  return {
    subject: def?.subject || '',
    body: def?.body || '',
  }
})

const isSelectedTemplateCustom = computed(() => {
  const saved = emailTemplates.value?.[selectedTemplateKey.value]
  return Boolean(saved && (String(saved.subject || '').trim() || String(saved.body || '').trim()))
})

function syncEmailTemplateDraft() {
  const saved = emailTemplates.value?.[selectedTemplateKey.value]
  const def = currentTemplateDefault.value
  if (saved && (String(saved.subject || '').trim() || String(saved.body || '').trim())) {
    emailTemplateDraft.value = {
      subject: saved.subject || '',
      body: saved.body || '',
    }
  } else {
    emailTemplateDraft.value = {
      subject: def.subject || '',
      body: def.body || '',
    }
  }
}

watch(selectedTemplateKey, syncEmailTemplateDraft)

function insertTemplateVar(variable) {
  if (htmlEditorRef.value?.insertAtCursor) {
    htmlEditorRef.value.insertAtCursor(variable)
  } else {
    emailTemplateDraft.value.body = `${emailTemplateDraft.value.body || ''}${variable}`
  }
}

function loadExampleEmailTemplate() {
  const def = currentTemplateDefault.value
  if (!def.subject && !def.body) return
  emailTemplateDraft.value = {
    subject: def.subject,
    body: def.body,
  }
  ui.notify({ type: 'info', message: `Loaded default ${activeTemplateMeta.value.label} example into editor` })
}

const roles = ref(['admin', 'user', 'editor', 'staff', 'manager'])
const newRole = ref('')

const admins = ref([])
const newAdminEmail = ref('')
const newAdminPassword = ref('')
const sendAdminCreatedEmail = ref(false)
const adminCreatedEmailTo = ref('')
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
  fetchAdmin2faStatus()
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
      if (res.email_events && typeof res.email_events === 'object') {
        sendAdminCreatedEmail.value = Boolean(res.email_events.admin_created)
        adminCreatedEmailTo.value = String(res.email_events.admin_created_to || '').trim()
      }
      if (res.email_templates && typeof res.email_templates === 'object') {
        emailTemplates.value = { ...res.email_templates }
      }
      syncEmailTemplateDraft()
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
  testEmailForm.value.email = ''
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

async function persistEmailTemplates(nextMap, successMessage) {
  savingEmailTemplates.value = true
  try {
    const current = await apiFetch('/api/settings')
    const payload = {
      ...current,
      email_templates: nextMap,
    }
    delete payload.runtime_env
    delete payload.smtp
    await apiFetch('/api/settings', {
      method: 'POST',
      body: JSON.stringify(payload),
    })
    emailTemplates.value = { ...nextMap }
    rawSettingsCache.value = payload
    syncEmailTemplateDraft()
    ui.notify({ type: 'positive', message: successMessage })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to save email template' })
  } finally {
    savingEmailTemplates.value = false
  }
}

async function saveSelectedEmailTemplate() {
  const key = selectedTemplateKey.value
  const subject = String(emailTemplateDraft.value.subject || '').trim()
  const body = String(emailTemplateDraft.value.body || '')
  const next = { ...emailTemplates.value }
  if (!subject && !body.trim()) {
    delete next[key]
  } else {
    next[key] = { subject, body }
  }
  await persistEmailTemplates(next, `${activeTemplateMeta.value.label} template saved`)
}

async function resetSelectedEmailTemplate() {
  const key = selectedTemplateKey.value
  const next = { ...emailTemplates.value }
  delete next[key]
  await persistEmailTemplates(next, `${activeTemplateMeta.value.label} template reset to default`)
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

async function saveAdminCreatedEmailToggle(val) {
  try {
    const current = await apiFetch('/api/settings')
    const payload = {
      ...current,
      email_events: {
        ...(current?.email_events && typeof current.email_events === 'object' ? current.email_events : {}),
        admin_created: Boolean(val),
        admin_created_to: String(adminCreatedEmailTo.value || '').trim(),
      },
    }
    delete payload.runtime_env
    delete payload.smtp
    await apiFetch('/api/settings', {
      method: 'POST',
      body: JSON.stringify(payload),
    })
    rawSettingsCache.value = payload
    ui.notify({ type: 'positive', message: `Superuser Created email ${val ? 'enabled' : 'disabled'}` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to update Superuser Created email setting' })
  }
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
  const blob = new Blob([JSON.stringify(tablesStore.tables, null, 2)], {
    type: 'application/json',
  })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = 'padi_schema.json'
  a.click()
  URL.revokeObjectURL(url)
}

const admin2fa = ref({
  enabled: false,
  skipLocal: false,
  loading: false,
  setup: null,
  code: '',
  disablePassword: '',
})

async function fetchAdmin2faStatus() {
  try {
    const res = await apiFetch('/api/admins/2fa/status')
    admin2fa.value.enabled = Boolean(res?.enabled)
    admin2fa.value.skipLocal = Boolean(res?.skipLocal)
  } catch {
    // Non-fatal if endpoint unavailable on older server
  }
}

async function startAdmin2faSetup() {
  admin2fa.value.loading = true
  try {
    const res = await apiFetch('/api/admins/2fa/setup', { method: 'POST' })
    admin2fa.value.setup = res
    admin2fa.value.code = ''
  } catch (err) {
    ui.notify({ type: 'negative', message: err?.message || 'Failed to start 2FA setup' })
  } finally {
    admin2fa.value.loading = false
  }
}

async function verifyEnableAdmin2fa() {
  if (!admin2fa.value.code.trim()) {
    ui.notify({ type: 'warning', message: 'Enter the 6-digit code from your authenticator app.' })
    return
  }
  admin2fa.value.loading = true
  try {
    await apiFetch('/api/admins/2fa/verify-enable', {
      method: 'POST',
      body: { code: admin2fa.value.code.trim() },
    })
    admin2fa.value.enabled = true
    admin2fa.value.setup = null
    admin2fa.value.code = ''
    ui.notify({ type: 'positive', message: 'Google Authenticator 2FA enabled.' })
  } catch (err) {
    ui.notify({ type: 'negative', message: err?.message || 'Invalid 6-digit code' })
  } finally {
    admin2fa.value.loading = false
  }
}

async function disableAdmin2fa() {
  admin2fa.value.loading = true
  try {
    await apiFetch('/api/admins/2fa/disable', {
      method: 'POST',
      body: { password: admin2fa.value.disablePassword },
    })
    admin2fa.value.enabled = false
    admin2fa.value.disablePassword = ''
    ui.notify({ type: 'positive', message: 'Google Authenticator 2FA disabled.' })
  } catch (err) {
    ui.notify({ type: 'negative', message: err?.message || 'Failed to disable 2FA' })
  } finally {
    admin2fa.value.loading = false
  }
}

async function copy2faText(text, label) {
  try {
    await navigator.clipboard.writeText(text)
    ui.notify({ type: 'positive', message: `${label} copied to clipboard.` })
  } catch {
    ui.notify({ type: 'negative', message: `Could not copy ${label}.` })
  }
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

.settings-scroll-area {
  background: radial-gradient(circle at top right, rgba(14, 165, 233, 0.06), transparent 42%),
    radial-gradient(circle at top left, rgba(245, 158, 11, 0.05), transparent 36%);
}

.settings-container {
  width: 100%;
  max-width: 100%;
  margin: 0 auto;
  gap: 18px;
}

.settings-section-hero {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 16px 20px;
  border-radius: 16px;
  background: linear-gradient(135deg, rgba(20, 34, 62, 0.85) 0%, rgba(12, 22, 42, 0.78) 100%);
  border: 1px solid rgba(255, 255, 255, 0.08);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.18);
}

.settings-hero-icon {
  width: 42px;
  height: 42px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 16px;
  background: rgba(245, 158, 11, 0.14);
  border: 1px solid rgba(251, 191, 36, 0.35);
  color: #fbbf24;
}

.settings-hero-title {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 700;
  letter-spacing: -0.01em;
  color: #f8fafc;
}

.settings-hero-sub {
  margin: 2px 0 0;
  font-size: 12px;
  color: #94a3b8;
}

.settings-hero-badge {
  font-size: 10px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  padding: 2px 8px;
  border-radius: 6px;
  background: rgba(56, 189, 248, 0.14);
  border: 1px solid rgba(56, 189, 248, 0.3);
  color: #7dd3fc;
}

.settings-engine-pill {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 5px 12px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 700;
  background: rgba(245, 158, 11, 0.14);
  border: 1px solid rgba(251, 191, 36, 0.35);
  color: #fcd34d;
}

.settings-status-dot {
  width: 7px;
  height: 7px;
  border-radius: 999px;
  background: #34d399;
  box-shadow: 0 0 8px rgba(52, 211, 153, 0.75);
}

.settings-readonly-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 4px 10px;
  border-radius: 999px;
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.04em;
  background: rgba(148, 163, 184, 0.12);
  border: 1px solid rgba(148, 163, 184, 0.25);
  color: #cbd5e1;
}

.settings-stack {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.settings-card {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 20px 22px;
  border-radius: 16px;
  background: rgba(16, 27, 49, 0.72);
  border: 1px solid rgba(255, 255, 255, 0.08);
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.16);
  transition: border-color 0.2s ease;
}

.settings-card:hover {
  border-color: rgba(148, 163, 184, 0.22);
}

.settings-card-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding-bottom: 14px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.07);
}

.settings-card-title-wrap {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.settings-card-icon {
  width: 34px;
  height: 34px;
  border-radius: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
  flex-shrink: 0;
}

.settings-card-icon--gold {
  background: rgba(245, 158, 11, 0.14);
  border: 1px solid rgba(251, 191, 36, 0.32);
  color: #fbbf24;
}

.settings-card-icon--cyan {
  background: rgba(14, 165, 233, 0.14);
  border: 1px solid rgba(56, 189, 248, 0.32);
  color: #38bdf8;
}

.settings-card-icon--blue {
  background: rgba(99, 102, 241, 0.16);
  border: 1px solid rgba(129, 140, 248, 0.32);
  color: #a5b4fc;
}

.settings-card-title {
  font-size: 0.92rem;
  font-weight: 700;
  color: #f1f5f9;
  line-height: 1.25;
}

.settings-card-sub {
  font-size: 11.5px;
  color: #94a3b8;
  margin-top: 2px;
}

.settings-field-label {
  display: block;
  font-size: 11px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.03em;
  color: #cbd5e1;
  margin-bottom: 6px;
}

.settings-card-footer {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding-top: 12px;
  border-top: 1px solid rgba(255, 255, 255, 0.06);
}

.settings-action-list {
  display: flex;
  flex-direction: column;
}

.settings-action-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 0;
}

.settings-action-row:first-child {
  padding-top: 0;
}

.settings-action-row:last-child {
  padding-bottom: 0;
}

.settings-action-row + .settings-action-row {
  border-top: 1px solid rgba(255, 255, 255, 0.06);
}

.env-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.env-section-label {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 10.5px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.env-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.env-grid--3 {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

@media (max-width: 768px) {
  .env-grid,
  .env-grid--3 {
    grid-template-columns: 1fr;
  }
}

.env-tile {
  padding: 12px 14px;
  border-radius: 12px;
  background: rgba(9, 17, 31, 0.65);
  border: 1px solid rgba(255, 255, 255, 0.06);
  min-width: 0;
  transition: border-color 0.15s ease, background 0.15s ease;
}

.env-tile:hover {
  border-color: rgba(56, 189, 248, 0.28);
  background: rgba(12, 22, 42, 0.85);
}

.env-tile-key {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 10px;
  letter-spacing: 0.02em;
  color: #64748b;
}

.env-tile-val {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12px;
  font-weight: 700;
  color: #e2e8f0;
  margin-top: 5px;
  word-break: break-word;
}

.settings-role-pool {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  padding: 14px;
  border-radius: 12px;
  background: rgba(9, 17, 31, 0.58);
  border: 1px solid rgba(255, 255, 255, 0.06);
}

.settings-role-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 11px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 700;
  background: rgba(245, 158, 11, 0.14);
  border: 1px solid rgba(251, 191, 36, 0.3);
  color: #fcd34d;
}

.new-role-input {
  width: 280px;
  max-width: 100%;
}

.backup-notice-box {
  background-color: rgba(245, 158, 11, 0.12);
  color: #fcd34d;
  border: 1px solid rgba(251, 191, 36, 0.3);
  border-radius: 12px;
  line-height: 1.5;
}

.settings-empty-state {
  text-align: center;
  padding: 28px 16px;
  font-size: 12px;
  color: #94a3b8;
  border-radius: 12px;
  background: rgba(9, 17, 31, 0.45);
  border: 1px dashed rgba(148, 163, 184, 0.2);
}

.table-wrapper-card {
  overflow-x: auto;
  background: rgba(9, 17, 31, 0.55);
}

.text-caption-11 {
  font-size: 11px;
}

.text-caption-10 {
  font-size: 10px;
}
</style>
