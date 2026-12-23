<template>
  <div class="is-flex-grow-1 min-width-0 is-flex is-flex-wrap-nowrap is-clipped is-relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: DATABASE TABLES & COLLECTIONS ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <!-- Sub-Sidebar Header -->
      <div class="padi-sub-header">
        <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap is-gap-1 mb-2">
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 min-width-0">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light is-flex-shrink-0 tables-icon-box rounded-borders">
              <i class="fa-solid fa-layer-group text-caption-11"></i>
            </div>
            <div class="ellipsis">
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                <span class="has-text-weight-bold is-uppercase tracking-sub text-caption-11">
                  Tables
                </span>
                <span class="tag is-primary is-light is-family-monospace badge-count rounded-borders text-caption-10">
                  {{ store.tables.length }}
                </span>
              </div>
              <div class="has-text-grey ellipsis text-caption-10">Database &amp; Tables</div>
            </div>
          </div>
          <button
            type="button"
            class="button is-dark is-outlined is-small rounded-borders padi-sub-close-btn is-flex-shrink-0"
            title="Close list"
            @click="mobileSidebarOpen = false"
          >
            <i class="fa-solid fa-xmark"></i>
          </button>
        </div>

        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 mb-2">
          <b-button size="is-small" outlined type="is-light" title="Refresh Tables" icon-left="rotate" :loading="store.loadingRecords" @click="store.fetchTables()" />
          <b-button size="is-small" outlined type="is-info" title="Sync from Database" icon-left="database" :loading="syncing" @click="handleSyncTables" />
          <b-button type="is-primary" size="is-small" expanded icon-left="plus" title="Create New Table" @click="openNewTableModal">
            New Table
          </b-button>
        </div>

        <!-- Search Filter Tables -->
        <div class="padi-search-wrap">
          <i class="fa-solid fa-magnifying-glass search-icon"></i>
          <input
            v-model="tableSearch"
            type="text"
            placeholder="Filter tables..."
            class="input is-small rounded-borders"
          />
          <button
            v-if="tableSearch"
            type="button"
            class="search-clear-icon padi-btn-reset is-clickable has-text-grey"
            title="Clear filter"
            @click="tableSearch = ''"
          >
            <i class="fa-solid fa-xmark"></i>
          </button>
        </div>
      </div>

      <!-- Collections List -->
      <nav class="is-flex-grow-1 overflow-auto p-2">
        <div class="padi-sub-item" :class="{ 'padi-sub-item-active': store.activeTable?.name === col.name }" v-for="col in filteredCollections" :key="col.name" @click="handleSelectTable(col.name)">
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis">
            <span class="sub-item-icon">
              <i
                :class="isAuthCollection(col) ? 'fa-solid fa-user-shield has-text-warning' : 'fa-solid fa-table has-text-grey'"
              ></i>
            </span>
            <div class="ellipsis">
              <div class="sub-item-title is-family-monospace ellipsis">{{ col.name }}</div>
              <div class="sub-item-sub has-text-grey ellipsis text-caption-10">
                {{ (col.schema || []).length }} cols &bull; {{ col.description || (isAuthCollection(col) ? 'Auth Table' : 'Base Table') }}
              </div>
            </div>
          </div>
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0">
            <span class="tag is-success is-light is-family-monospace badge-mini-5 rounded-borders text-caption-9" v-if="col.realtime !== false" title="Realtime SSE: ON">
              <i class="fa-solid fa-bolt"></i>
            </span>
            <span class="tag is-light is-family-monospace badge-mini-5 rounded-borders text-caption-9" v-else title="Realtime SSE: OFF">
              <i class="fa-solid fa-power-off has-text-grey"></i>
            </span>
            <span class="sub-item-badge" :class="isAuthCollection(col) ? 'sub-item-badge-auth' : 'sub-item-badge-base'">
              {{ isAuthCollection(col) ? 'auth' : (col.collection_type || col.type || 'base') }}
            </span>
            <button
              type="button"
              class="table-del-btn has-text-grey hover-rose"
              title="Drop table"
              @click.stop="openDeleteTableConfirm(col)"
            >
              <i class="fa-solid fa-trash-can text-caption-10"></i>
            </button>
          </div>
        </div>
      </nav>
    </aside>

    <!-- ================= MAIN WORKSPACE: TABLE DATA & SCHEMA ================= -->
    <main v-if="store.activeTable" class="is-flex-grow-1 min-width-0 is-flex is-flex-direction-column is-flex-wrap-nowrap is-clipped padi-bg-surface">
      <div class="padi-sub-toggle-bar">
        <button
          type="button"
          class="button is-primary is-light is-small rounded-borders text-caption-11 is-flex-shrink-0"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-list-ul"></i>
          <span>Tables ({{ store.tables.length }})</span>
          <i class="fa-solid fa-chevron-right text-caption-10"></i>
        </button>
        <span class="is-family-monospace is-size-7 has-text-weight-bold ellipsis is-flex-grow-1 has-text-centered px-1">
          {{ store.activeTable.name }}
        </span>
        <button
          type="button"
          class="button is-primary is-small rounded-borders text-caption-11 is-flex-shrink-0"
          title="Create New Table"
          @click="openNewTableModal"
        >
          <i class="fa-solid fa-plus"></i>
        </button>
      </div>
      <!-- 1. Table Top Header Bar -->
      <header
        class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-2 px-4 py-2 padi-border-b padi-bg-surface padi-top-bar"
      >
        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis">
          <div
            class="padi-icon-box-34 padi-bg-card padi-border is-flex-shrink-0"
          >
            <i :class="isAuthCollection(store.activeTable) ? 'fa-solid fa-user-shield has-text-warning' : 'fa-solid fa-table has-text-grey'" class="text-body2"></i>
          </div>

          <div class="ellipsis">
            <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
              <span class="has-text-weight-bold is-family-monospace ellipsis is-size-6">
                {{ store.activeTable.name }}
              </span>
              <span class="sub-item-badge is-family-monospace is-uppercase text-caption-9" :class="isAuthCollection(store.activeTable) ? 'sub-item-badge-auth' : 'sub-item-badge-base'">
                {{ isAuthCollection(store.activeTable) ? 'auth' : (store.activeTable.collection_type || store.activeTable.type || 'base') }}
              </span>
            </div>
            <div class="has-text-grey-light ellipsis is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 text-caption-11">
              <span v-if="store.activeTable.description" class="ellipsis has-text-grey-light" :title="store.activeTable.description">
                {{ store.activeTable.description }}
              </span>
              <template v-else>
                <span class="is-family-monospace has-text-grey">{{ (store.activeTable.schema || []).length }} columns</span>
                <span>&bull;</span>
                <span class="is-family-monospace has-text-grey">{{ store.totalRecords ?? store.records.length }} records</span>
                <span>&bull;</span>
                <span>{{ isAuthCollection(store.activeTable) ? 'Auth &amp; User Table' : 'Base SQL Table' }}</span>
              </template>
            </div>
          </div>
        </div>

        <!-- Right Action Buttons -->
        <div class="is-flex is-align-items-center is-flex-wrap-wrap is-gap-2 min-width-0">
          <b-tag
            :type="store.activeTable.realtime !== false ? 'is-success' : 'is-light'"
            class="is-family-monospace is-light"
            title="SSE Realtime Broadcast Status"
          >
            <span v-if="store.activeTable.realtime !== false" class="padi-dot-realtime mr-1"></span>
            <span v-else class="padi-dot-offline mr-1"></span>
            Realtime: <strong>{{ store.activeTable.realtime !== false ? 'ON' : 'OFF' }}</strong>
          </b-tag>

          <b-button size="is-small" type="is-info" outlined icon-left="shield-halved" title="API Endpoints, RBAC Rules & Settings" @click="openApiDrawer('resources')">
            API &amp; Rules
          </b-button>

          <b-button size="is-small" type="is-warning" outlined icon-left="table-columns" title="Table Structure & Schema Definition" @click="openEditSchemaModal">
            Structure
          </b-button>

          <b-button size="is-small" type="is-success" icon-left="plus" title="Insert a new record" @click="openCreateRecordDrawer">
            New Record
          </b-button>
        </div>
      </header>

      <!-- 2. Search & Visual Query Filter Bar -->
      <div
        class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-2 px-4 py-2 padi-border-b padi-bg-sub padi-sub-bar"
      >
        <div
          class="is-flex-grow-1 min-width-0 is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 px-2 padi-bg-card padi-border padi-filter-box"
        >
          <i class="fa-solid fa-magnifying-glass has-text-grey is-size-7"></i>
          <input
            v-model="store.filterQuery"
            type="text"
            class="is-flex-grow-1 is-family-monospace padi-filter-input"
            @keyup.enter="applyFilter"
          />
          <button
            v-if="store.filterQuery"
            type="button"
            class="padi-btn-reset is-clickable has-text-grey px-1"
            title="Clear filter"
            @click="clearFilter"
          >
            <i class="fa-solid fa-xmark"></i>
          </button>
        </div>

        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0">
          <b-tag
            v-if="store.sortField"
            type="is-primary"
            closable
            class="is-family-monospace is-clickable"
            title="Click to reset sorting"
            @close="store.clearSort()"
            @click="store.clearSort()"
          >
            {{ store.sortOrder === 'desc' ? '-' : '+' }}{{ store.sortField }}
          </b-tag>

          <b-button size="is-small" outlined type="is-light" icon-left="rotate" :loading="store.loadingRecords" title="Reload data" @click="store.fetchRecords()" />
          <b-button size="is-small" outlined type="is-light" icon-left="download" title="Export JSON" @click="exportCollectionJson">
            Export JSON
          </b-button>
        </div>
      </div>

      <!-- 3. Records Data Grid (Buefy Table) -->
      <div class="is-flex-grow-1 min-height-0 overflow-auto padi-bg-sub p-3">
        <b-table
          :data="store.records"
          :loading="store.loadingRecords"
          backend-sorting
          striped
          hoverable
          narrowed
          class="padi-buefy-table"
          @sort="onBuefySort"
        >
          <b-table-column field="row_index" label="#" centered width="50" v-slot="props">
            <span class="is-family-monospace is-size-7 has-text-grey">
              {{ (pagination.page - 1) * pagination.rowsPerPage + props.index + 1 }}
            </span>
          </b-table-column>

          <b-table-column field="actions" label="ACTIONS" width="150" v-slot="props">
            <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
              <b-button type="is-primary" outlined size="is-small" title="Edit record" @click="openEditRecordDrawer(props.row)">
                <i class="fa-solid fa-pen-to-square mr-1"></i>
                Edit
              </b-button>
              <b-button type="is-danger" outlined size="is-small" title="Delete record" @click="confirmDeleteRecord(props.row)">
                <i class="fa-regular fa-trash-can"></i>
              </b-button>
            </div>
          </b-table-column>

          <b-table-column field="id" label="id" sortable v-slot="props">
            <span
              class="tag is-info is-light is-family-monospace is-clickable"
              title="Click to copy ID"
              @click="copyId(props.row.id)"
            >
              <span>#{{ props.row.id }}</span>
              <i class="fa-regular fa-copy ml-1"></i>
            </span>
          </b-table-column>

          <b-table-column
            v-for="col in dynamicDataColumns"
            :key="col"
            :field="col"
            :label="col"
            sortable
            v-slot="props"
          >
            <span
              v-if="isColBoolean(col)"
              class="is-family-monospace is-inline-flex is-align-items-center"
              :class="isTruthy(props.row[col]) ? 'has-text-primary has-text-weight-bold' : 'has-text-grey'"
            >
              <i
                :class="isTruthy(props.row[col]) ? 'fa-solid fa-check has-text-primary' : 'fa-solid fa-xmark has-text-grey'"
                class="mr-1 is-size-7"
              ></i>
              {{ isTruthy(props.row[col]) ? 'true' : 'false' }}
            </span>
            <span
              v-else-if="typeof props.row[col] === 'object' && props.row[col] !== null"
              class="tag is-primary is-light is-family-monospace"
            >
              {{ JSON.stringify(props.row[col]) }}
            </span>
            <span v-else-if="props.row[col] === null || props.row[col] === undefined" class="has-text-grey">
              NULL
            </span>
            <span v-else>{{ formatCell(props.row[col]) }}</span>
          </b-table-column>

          <template #empty>
            <div class="is-flex is-align-items-center is-justify-content-center py-6 has-text-grey-light">
              <span>No records found in</span>
              <code class="has-text-primary ml-1">{{ store.activeTable?.name }}</code>
            </div>
          </template>
        </b-table>
      </div>

      <!-- 4. Bottom Pagination Bar -->
      <div class="padi-table-pagination-bar padi-border-t padi-bg-surface px-4 py-2 is-flex is-align-items-center is-justify-content-flex-end is-flex-wrap-wrap is-gap-3 is-flex-shrink-0">
        <b-field horizontal label="Records per page:" class="mb-0 is-align-items-center">
          <b-select
            :model-value="pagination.rowsPerPage"
            size="is-small"
            aria-label="Records per page"
            @update:model-value="onPerPageChange"
          >
            <option v-for="opt in perPageOptions" :key="opt" :value="opt">{{ opt }}</option>
          </b-select>
        </b-field>

        <div class="is-flex is-align-items-center is-gap-1 is-family-monospace">
          <b-button
            v-if="totalPages > 2"
            size="is-small"
            outlined type="is-light"
            icon-left="angles-left"
            title="First page"
            :disabled="pagination.page <= 1 || store.loadingRecords"
            @click="goToPage(1)"
          />

          <b-button
            size="is-small"
            outlined type="is-light"
            icon-left="chevron-left"
            title="Previous page"
            :disabled="pagination.page <= 1 || store.loadingRecords"
            @click="goToPage(pagination.page - 1)"
          >
            Prev
          </b-button>

          <b-tag type="is-light" class="is-family-monospace has-text-weight-bold px-3 padi-page-indicator">
            {{ pagination.page }} / {{ totalPages }}
          </b-tag>

          <b-button
            size="is-small"
            outlined type="is-light"
            icon-right="chevron-right"
            title="Next page"
            :disabled="pagination.page >= totalPages || store.loadingRecords"
            @click="goToPage(pagination.page + 1)"
          >
            Next
          </b-button>

          <b-button
            v-if="totalPages > 2"
            size="is-small"
            outlined type="is-light"
            icon-left="angles-right"
            title="Last page"
            :disabled="pagination.page >= totalPages || store.loadingRecords"
            @click="goToPage(totalPages)"
          />
        </div>
      </div>
    </main>

    <!-- ================= RECORD CREATE / EDIT RIGHT DRAWER ================= -->
    <RecordDrawerModal
      v-model="recordDrawerOpen"
      :editing-record-id="editingRecordId"
      :record-row="selectedRecordRow"
    />

    <!-- ================= STRUCTURE / SCHEMA RIGHT DRAWER ================= -->
    <StructureDrawerModal
      v-model="schemaModalOpen"
      :is-new-table="isNewTable"
    />

    <!-- ================= API ENDPOINTS, ACCESS RULES & RESOURCES DRAWER ================= -->
    <ApiEndpointsDrawer v-model="showApiModal" :initial-tab="apiDrawerInitialTab" />

    <!-- ================= DROP TABLE CONFIRM MODAL ================= -->
    <DeleteTableModal v-model="deleteTableDialog" :table="tableToDelete" />
  </div>
</template>

<script setup>
import { ref, computed, watch, onBeforeUnmount, defineAsyncComponent } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useBuefyUi, copyToClipboard } from '@/utils/buefyUi'
import { useTablesStore } from '../../stores/table'
import ConfirmDialog from '../../components/ConfirmDialog.vue'

const ApiEndpointsDrawer = defineAsyncComponent(() => import('../../components/ApiEndpointsDrawer.vue'))
const RecordDrawerModal = defineAsyncComponent(() => import('./_record.vue'))
const StructureDrawerModal = defineAsyncComponent(() => import('./_structure.vue'))
const DeleteTableModal = defineAsyncComponent(() => import('./_deleteTable.vue'))

const route = useRoute()
const router = useRouter()
const store = useTablesStore()
const ui = useBuefyUi()

const mobileSidebarOpen = ref(false)

function handleSelectTable(name) {
  mobileSidebarOpen.value = false
  store.selectTable(name)
  if (name) {
    router.replace(`/tables/${encodeURIComponent(name)}`)
  }
}

watch(
  () => [route.params.name, store.tables.length],
  ([paramName]) => {
    const target = paramName ? String(paramName) : ''
    if (target && store.tables.some((c) => c.name === target)) {
      if (store.activeTable?.name !== target) {
        store.selectTable(target)
      }
    }
  },
  { immediate: true }
)

watch(
  () => store.activeTable?.name,
  (activeName) => {
    if (activeName && !route.params.name) {
      router.replace(`/tables/${encodeURIComponent(activeName)}`)
    }
  }
)

async function copyId(id) {
  const text = String(id)
  try {
    if (typeof copyToClipboard === 'function') {
      await copyToClipboard(text)
    } else if (navigator.clipboard) {
      await navigator.clipboard.writeText(text)
    } else {
      const el = document.createElement('textarea')
      el.value = text
      document.body.appendChild(el)
      el.select()
      document.execCommand('copy')
      document.body.removeChild(el)
    }
    ui.notify({
      type: 'positive',
      message: `ID #${text} copied to clipboard!`,
      icon: 'fa-regular fa-copy',
      timeout: 1200,
    })
  } catch (e) {
    ui.notify({
      type: 'warning',
      message: `Failed to copy ID: ${e.message}`,
      timeout: 2000,
    })
  }
}

const tableSearch = ref('')
const syncing = ref(false)
const showApiModal = ref(false)
const apiDrawerInitialTab = ref('list')

function openApiDrawer(tab = 'list') {
  apiDrawerInitialTab.value = tab
  showApiModal.value = true
}

const recordDrawerOpen = ref(false)
const editingRecordId = ref(null)
const selectedRecordRow = ref(null)

const schemaModalOpen = ref(false)
const isNewTable = ref(false)
const deleteTableDialog = ref(false)
const tableToDelete = ref(null)

function openDeleteTableConfirm(table) {
  if (!table) return
  tableToDelete.value = table
  deleteTableDialog.value = true
}

const filteredCollections = computed(() => {
  const q = tableSearch.value.trim().toLowerCase()
  if (!q) return store.tables
  return store.tables.filter((c) => c.name.toLowerCase().includes(q))
})

const pagination = ref({
  sortBy: store.sortField || '',
  descending: store.sortOrder === 'desc',
  page: store.page || 1,
  rowsPerPage: store.perPage || 25,
  rowsNumber: store.totalRecords || 0,
})

watch(
  () => [store.totalRecords, store.page, store.perPage, store.sortField, store.sortOrder],
  () => {
    pagination.value.rowsNumber = store.totalRecords
    pagination.value.page = store.page
    pagination.value.rowsPerPage = store.perPage
    pagination.value.sortBy = store.sortField
    pagination.value.descending = store.sortOrder === 'desc'
  },
  { immediate: true }
)

async function onTableRequest(props) {
  const { page, rowsPerPage, sortBy, descending } = props.pagination
  store.page = page
  store.perPage = rowsPerPage
  store.sortField = sortBy || ''
  store.sortOrder = descending ? 'desc' : 'asc'
  await store.fetchRecords()
  pagination.value.page = store.page
  pagination.value.rowsPerPage = store.perPage
  pagination.value.rowsNumber = store.totalRecords
  pagination.value.sortBy = store.sortField
  pagination.value.descending = store.sortOrder === 'desc'
}

const perPageOptions = [10, 25, 50, 100, 250]

const totalPages = computed(() => {
  const total = store.totalRecords || 0
  const perPage = pagination.value.rowsPerPage || store.perPage || 25
  return Math.max(1, Math.ceil(total / perPage))
})

async function goToPage(page) {
  const target = Math.min(Math.max(1, Number(page) || 1), totalPages.value)
  if (target === pagination.value.page) return
  await onTableRequest({
    pagination: {
      ...pagination.value,
      page: target,
    },
  })
}

async function onPerPageChange(newPerPage) {
  const rowsPerPage = Number(newPerPage) || 25
  await onTableRequest({
    pagination: {
      ...pagination.value,
      page: 1,
      rowsPerPage,
    },
  })
}

async function onBuefySort(field, order) {
  await onTableRequest({
    pagination: {
      ...pagination.value,
      page: 1,
      sortBy: field,
      descending: order === 'desc',
    },
  })
}

const tableColumns = computed(() => {
  if (!store.activeTable) return []
  const schemaCols = (store.activeTable.schema || []).map((f) => f.name)
  const cols = new Set(['id', ...schemaCols])
  if (store.records.length > 0) {
    Object.keys(store.records[0]).forEach((k) => cols.add(k))
  }
  return Array.from(cols)
})

const dynamicDataColumns = computed(() => {
  return tableColumns.value.filter((col) => col !== 'id')
})

function isAuthCollection(col) {
  if (!col) return false
  const t = String(col.collection_type || col.type || '').toLowerCase()
  return t === 'auth' || String(col.name || '').toLowerCase() === 'users'
}

function isBooleanField(field) {
  if (!field) return false
  const ft = String(field.field_type || field.type || '').toUpperCase()
  if (['BOOL', 'BOOLEAN'].includes(ft)) return true
  const st = String(field.options?.sqlType || '').toUpperCase()
  if (st.includes('BOOLEAN') || st.includes('TINYINT(1)')) return true
  const n = String(field.name || '').toLowerCase()
  if (['verified', 'emailvisibility', 'email_visibility', 'active', 'enabled', 'is_admin'].includes(n)) return true
  if (n.startsWith('is_') || n.startsWith('has_') || n.startsWith('should_')) return true
  return false
}

function isColBoolean(colName) {
  if (!colName) return false
  const fld = (store.activeTable?.schema || []).find((f) => f.name === colName)
  if (fld) return isBooleanField(fld)
  const n = colName.toLowerCase()
  return ['verified', 'emailvisibility', 'email_visibility', 'active', 'enabled'].includes(n) || n.startsWith('is_')
}

function isTruthy(val) {
  return val === true || val === 1 || String(val) === '1' || String(val).toLowerCase() === 'true'
}

function formatCell(val) {
  const str = String(val)
  return str.length > 72 ? str.slice(0, 72) + '...' : str
}

async function handleSyncTables() {
  syncing.value = true
  try {
    await store.syncDatabase()
    ui.notify({ type: 'positive', message: 'Database schema synchronized successfully' })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
  } finally {
    syncing.value = false
  }
}

let filterDebounceTimer = null
let skipNextFilterWatch = false
let lastExecutedFilter = ''

watch(
  () => store.activeTable?.name,
  () => {
    if (filterDebounceTimer) {
      clearTimeout(filterDebounceTimer)
      filterDebounceTimer = null
    }
    lastExecutedFilter = ''
    if (store.filterQuery) {
      skipNextFilterWatch = true
    }
  }
)

watch(
  () => store.filterQuery,
  (val) => {
    if (skipNextFilterWatch) {
      skipNextFilterWatch = false
      return
    }
    if (filterDebounceTimer) clearTimeout(filterDebounceTimer)
    const normalized = String(val || '').trim()
    if (normalized === lastExecutedFilter) return
    filterDebounceTimer = setTimeout(() => {
      filterDebounceTimer = null
      if (!store.activeTable) return
      lastExecutedFilter = String(store.filterQuery || '').trim()
      store.page = 1
      store.fetchRecords()
    }, 600)
  }
)

onBeforeUnmount(() => {
  if (filterDebounceTimer) {
    clearTimeout(filterDebounceTimer)
    filterDebounceTimer = null
  }
})

function applyFilter() {
  if (filterDebounceTimer) {
    clearTimeout(filterDebounceTimer)
    filterDebounceTimer = null
  }
  const normalized = String(store.filterQuery || '').trim()
  if (normalized === lastExecutedFilter) return
  lastExecutedFilter = normalized
  store.page = 1
  store.fetchRecords()
}

function clearFilter() {
  if (filterDebounceTimer) {
    clearTimeout(filterDebounceTimer)
    filterDebounceTimer = null
  }
  lastExecutedFilter = ''
  skipNextFilterWatch = Boolean(store.filterQuery)
  store.filterQuery = ''
  store.page = 1
  store.fetchRecords()
}

function openCreateRecordDrawer() {
  editingRecordId.value = null
  selectedRecordRow.value = null
  recordDrawerOpen.value = true
}

function openEditRecordDrawer(row) {
  editingRecordId.value = row.id
  selectedRecordRow.value = row
  recordDrawerOpen.value = true
}

function openNewTableModal() {
  isNewTable.value = true
  schemaModalOpen.value = true
}

function openEditSchemaModal() {
  if (!store.activeTable) return
  isNewTable.value = false
  schemaModalOpen.value = true
}

function confirmDeleteRecord(row) {
  ui.dialog({
    component: ConfirmDialog,
    componentProps: {
      title: 'Delete Record',
      message: `Delete record #${row.id} from table "${store.activeTable.name}"?`,
      warningNote: 'This record will be permanently removed and cannot be recovered.',
      variant: 'danger',
      okLabel: 'Delete',
      okColor: 'negative',
      okIcon: 'fa-solid fa-trash-can',
      cancelLabel: 'Cancel',
    },
  }).onOk(async () => {
    try {
      await store.deleteRecord(store.activeTable.name, row.id)
      ui.notify({ type: 'positive', message: `Record #${row.id} deleted` })
    } catch (e) {
      ui.notify({ type: 'negative', message: e.message })
    }
  })
}

function exportCollectionJson() {
  const blob = new Blob([JSON.stringify(store.records, null, 2)], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = `${store.activeTable?.name || 'records'}.json`
  a.click()
  URL.revokeObjectURL(url)
}
</script>

<style scoped>
.tables-icon-box {
  width: 28px;
  height: 28px;
  border-radius: 8px;
}

.tracking-sub {
  letter-spacing: 0.04em;
}

.table-del-btn {
  background: transparent;
  border: none;
  padding: 2px 4px;
}

.badge-count {
  padding: 1px 6px;
}

.btn-icon-pad {
  padding: 6px 9px;
}

.btn-new-pad {
  padding: 6px 12px;
}

.badge-mini-5 {
  padding: 1px 5px;
}

.btn-pad-10 {
  padding: 6px 10px;
}

.btn-pad-5 {
  padding: 5px 10px;
}

.btn-sm-8 {
  padding: 4px 8px;
}

.col-w-150 {
  width: 150px;
}

.btn-row-action {
  padding: 3px 9px;
}

.opacity-85 {
  opacity: 0.85;
}

.padi-dot-offline {
  width: 6px;
  height: 6px;
  border-radius: 9999px;
  background-color: var(--bulma-text-weak);
  display: inline-block;
}

.padi-page-indicator {
  border: 1px solid var(--bulma-border);
  min-height: 28px;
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
</style>
