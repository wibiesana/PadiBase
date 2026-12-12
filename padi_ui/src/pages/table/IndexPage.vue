<template>
  <div class="col min-width-0 row no-wrap overflow-hidden relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: DATABASE TABLES & COLLECTIONS ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <!-- Sub-Sidebar Header -->
      <div class="padi-sub-header">
        <div class="row items-center no-wrap q-gutter-x-sm q-mb-sm">
          <div class="row items-center justify-center padi-badge-emerald shrink-0 tables-icon-box rounded-borders">
            <i class="fa-solid fa-layer-group text-caption-11"></i>
          </div>
          <div class="ellipsis">
            <div class="row items-center no-wrap q-gutter-x-xs">
              <span class="text-weight-bolder text-uppercase text-padi-main tracking-sub text-caption-11">
                Tables
              </span>
              <span class="padi-badge-emerald font-mono badge-count rounded-borders text-caption-10">
                {{ store.collections.length }}
              </span>
            </div>
            <div class="text-padi-dim ellipsis text-caption-10">Database &amp; Tables</div>
          </div>
        </div>

        <div class="row items-center no-wrap q-gutter-x-xs q-mb-sm">
          <button class="padi-btn-outline shrink-0 btn-icon-pad rounded-borders" type="button" title="Sync Database Tables" @click="handleSyncTables">
            <i class="fa-solid fa-rotate text-caption-11" :class="{ 'fa-spin': syncing }"></i>
          </button>
          <button class="padi-btn-emerald col justify-center items-center no-wrap q-gutter-x-xs btn-new-pad rounded-borders text-caption-11" type="button" title="Create New Table" @click="openNewTableModal">
            <i class="fa-solid fa-plus text-caption-10"></i>
            <span>New</span>
          </button>
        </div>

        <!-- Search Filter Collections -->
        <div class="padi-search-wrap">
          <i class="fa-solid fa-magnifying-glass search-icon"></i>
          <input v-model="tableSearch" type="text" placeholder="Filter tables..." class="padi-input" />
        </div>
      </div>

      <!-- Collections List -->
      <nav class="col overflow-auto q-pa-sm">
        <div class="padi-sub-item" :class="{ 'padi-sub-item-active': store.activeCollection?.name === col.name }" v-for="col in filteredCollections" :key="col.name" @click="handleSelectCollection(col.name)">
          <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
            <span class="sub-item-icon">
              <i
                :class="
                  isAuthCollection(col)
                    ? 'fa-solid fa-user-shield text-amber'
                    : 'fa-solid fa-table text-padi-muted'
                "
              ></i>
            </span>
            <div class="ellipsis">
              <div class="sub-item-title font-mono ellipsis">{{ col.name }}</div>
              <div class="sub-item-sub text-padi-dim ellipsis text-caption-10">
                {{ (col.schema || []).length }} cols &bull; {{ col.description || (isAuthCollection(col) ? 'Auth Table' : 'Base Table') }}
              </div>
            </div>
          </div>
          <div class="row items-center no-wrap q-gutter-x-xs shrink-0">
            <span class="padi-badge-emerald font-mono badge-mini-5 rounded-borders text-caption-9" v-if="col.realtime !== false" title="Realtime SSE: ON">
              <i class="fa-solid fa-bolt"></i>
            </span>
            <span class="padi-badge-slate font-mono badge-mini-5 rounded-borders text-caption-9" v-else title="Realtime SSE: OFF">
              off
            </span>
            <span class="sub-item-badge" :class="isAuthCollection(col) ? 'sub-item-badge-auth' : 'sub-item-badge-base'">
              {{ isAuthCollection(col) ? 'auth' : (col.collection_type || col.type || 'base') }}
            </span>
          </div>
        </div>
      </nav>

      <!-- Sub-Sidebar Footer -->
      <div class="q-pa-sm padi-border-t padi-bg-sub">
        <button class="padi-btn-outline full-width justify-center btn-pad-10 rounded-borders text-caption-11" type="button" @click="handleSyncTables">
          <i class="fa-solid fa-database text-padi-dim text-caption-11"></i>
          <span>Sync from Database</span>
        </button>
      </div>
    </aside>

    <!-- ================= MAIN WORKSPACE: TABLE DATA & SCHEMA ================= -->
    <main v-if="store.activeCollection" class="col min-width-0 column no-wrap overflow-hidden padi-bg-surface">
      <div class="padi-sub-toggle-bar">
        <button
          type="button"
          class="padi-btn-outline rounded-borders text-caption-11"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-layer-group text-emerald"></i>
          <span>Tables ({{ store.collections.length }})</span>
        </button>
        <span class="font-mono text-caption text-weight-bold text-padi-main ellipsis">
          {{ store.activeCollection.name }}
        </span>
      </div>
      <!-- 1. Table Top Header Bar -->
      <header
        class="row items-center justify-between q-px-md q-py-sm padi-border-b padi-bg-surface padi-top-bar"
      >
        <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
          <div
            class="padi-icon-box-34 padi-bg-card padi-border text-padi-sec shrink-0"
          >
            <i :class="isAuthCollection(store.activeCollection) ? 'fa-solid fa-user-shield text-amber' : 'fa-solid fa-table text-emerald'" class="text-body2"></i>
          </div>

          <div class="ellipsis">
            <div class="row items-center no-wrap q-gutter-x-xs">
              <span class="text-weight-bolder font-mono text-padi-main ellipsis text-subtitle2">
                {{ store.activeCollection.name }}
              </span>
              <span class="sub-item-badge font-mono text-uppercase text-caption-9" :class="isAuthCollection(store.activeCollection) ? 'sub-item-badge-auth' : 'sub-item-badge-base'">
                {{ isAuthCollection(store.activeCollection) ? 'auth' : (store.activeCollection.collection_type || store.activeCollection.type || 'base') }}
              </span>
            </div>
            <div class="text-padi-muted ellipsis row items-center no-wrap q-gutter-x-xs text-caption-11">
              <span v-if="store.activeCollection.description" class="ellipsis text-padi-muted" :title="store.activeCollection.description">
                {{ store.activeCollection.description }}
              </span>
              <template v-else>
                <span class="font-mono text-padi-dim">{{ (store.activeCollection.schema || []).length }} columns</span>
                <span>&bull;</span>
                <span class="font-mono text-padi-dim">{{ store.totalRecords ?? store.records.length }} records</span>
                <span>&bull;</span>
                <span>{{ isAuthCollection(store.activeCollection) ? 'Auth &amp; User Table' : 'Base SQL Table' }}</span>
              </template>
            </div>
          </div>
        </div>

        <!-- Right Action Buttons -->
        <div class="row items-center q-gutter-x-xs shrink-0">
          <span class="font-mono row items-center no-wrap q-gutter-x-xs btn-pad-5 rounded-borders text-caption-11" :class="store.activeCollection.realtime !== false ? 'padi-badge-emerald' : 'padi-badge-slate'" title="SSE Realtime Broadcast Status">
            <span v-if="store.activeCollection.realtime !== false" class="padi-dot-realtime"></span>
            <span v-else class="padi-dot-offline"></span>
            <span>
              Realtime:
              <strong>{{ store.activeCollection.realtime !== false ? 'ON' : 'OFF' }}</strong>
            </span>
          </span>

          <button type="button" class="padi-btn-cyan" @click="openApiDrawer('resources')" title="API Endpoints, RBAC Rules & Settings">
            <i class="fa-solid fa-shield-halved text-caption-11"></i>
            <span>API &amp; Rules</span>
          </button>

          <button type="button" class="padi-btn-amber" @click="openEditSchemaModal" title="Table Structure & Schema Definition">
            <i class="fa-solid fa-table-columns text-caption-11"></i>
            <span>Structure</span>
          </button>

          <button type="button" class="padi-btn-emerald" @click="openCreateRecordDrawer" title="Insert a new record">
            <i class="fa-solid fa-plus text-caption-11"></i>
            <span>New Record</span>
          </button>
        </div>
      </header>

      <!-- 2. Search & Visual Query Filter Bar -->
      <div
        class="row items-center justify-between q-px-md q-py-xs padi-border-b padi-bg-sub padi-sub-bar"
      >
        <div
          class="col row items-center no-wrap q-px-sm padi-bg-card padi-border padi-filter-box"
        >
          <span class="text-emerald font-mono text-weight-bold q-mr-xs text-caption-11">filter:</span>
          <input
            v-model="store.filterQuery"
            type="text"
            placeholder="Search or enter SQL filter (e.g. status = 'active') — press Enter"
            class="col font-mono text-padi-main padi-filter-input"
            @keyup.enter="applyFilter"
          />
          <button
            v-if="store.filterQuery"
            type="button"
            class="text-padi-muted cursor-pointer q-mr-xs padi-btn-reset"
            @click="clearFilter"
          >
            <i class="fa-solid fa-xmark"></i>
          </button>
          <button class="padi-badge-slate font-mono cursor-pointer q-px-sm q-py-xs" type="button" @click="applyFilter">
            Search
          </button>
        </div>

        <div class="row items-center no-wrap q-gutter-x-xs shrink-0 q-ml-sm">
          <div class="row items-center no-wrap padi-badge-emerald font-mono cursor-pointer btn-sm-8 rounded-borders text-caption-11" v-if="store.sortField" title="Click to reset sorting" @click="store.clearSort()">
            <i :class="store.sortOrder === 'desc' ? 'fa-solid fa-arrow-down' : 'fa-solid fa-arrow-up'" class="q-mr-xs text-emerald text-caption-10"></i>
            <span>{{ store.sortOrder === 'desc' ? '-' : '+' }}{{ store.sortField }}</span>
            <i class="fa-solid fa-xmark q-ml-xs text-rose text-caption-10"></i>
          </div>

          <button class="padi-btn-outline btn-icon-pad rounded-borders" type="button" title="Reload data" @click="store.fetchRecords()">
            <i class="fa-solid fa-rotate text-caption-11" :class="{ 'fa-spin': store.loadingRecords }"></i>
          </button>
          <button class="padi-btn-outline btn-pad-10 rounded-borders" type="button" title="Export JSON" @click="exportCollectionJson">
            <i class="fa-solid fa-download text-emerald text-caption-11"></i>
            <span>Export JSON</span>
          </button>
        </div>
      </div>

      <!-- 3. Records Data Grid (Quasar Default Table & Pagination) -->
      <div class="col overflow-hidden padi-bg-sub">
        <q-table
          ref="tableRef"
          flat
          dark
          square
          class="col full-height padi-quasar-table"
          :rows="store.records"
          :columns="qColumns"
          row-key="id"
          v-model:pagination="pagination"
          :loading="store.loadingRecords"
          :rows-per-page-options="[10, 25, 50, 100, 250]"
          @request="onTableRequest"
          binary-state-sort
        >
          <template #header-cell-row_index="props">
            <q-th :props="props" class="text-center font-mono text-caption-11">
              <span>#</span>
            </q-th>
          </template>

          <template #header-cell-actions="props">
            <q-th :props="props">
              <span>ACTIONS</span>
            </q-th>
          </template>

          <template #header-cell-id="props">
            <q-th :props="props">
              <div class="row items-center no-wrap q-gutter-x-xs">
                <i class="fa-solid fa-key text-cyan text-caption-10"></i>
                <span>id</span>
              </div>
            </q-th>
          </template>

          <template #body-cell-row_index="props">
            <q-td :props="props" class="text-center font-mono text-caption-11 text-padi-dim">
              {{ (pagination.page - 1) * pagination.rowsPerPage + props.rowIndex + 1 }}
            </q-td>
          </template>

          <template #body-cell-actions="props">
            <q-td :props="props" class="col-w-150 no-wrap">
              <div class="row items-center no-wrap q-gutter-x-xs">
                <button type="button" class="safe-edit-btn" title="Edit record" @click="openEditRecordDrawer(props.row)">
                  <i class="fa-solid fa-pen-to-square text-caption-10"></i>
                  <span>Edit</span>
                </button>
                <button class="padi-btn-danger btn-row-action rounded-borders text-caption-11" type="button" title="Delete record" @click="confirmDeleteRecord(props.row)">
                  <i class="fa-regular fa-trash-can text-caption-10"></i>
                  <span>Delete</span>
                </button>
              </div>
            </q-td>
          </template>

          <template #body-cell-id="props">
            <q-td :props="props">
              <span
                class="padi-badge-cyan font-mono cursor-pointer row inline items-center no-wrap q-gutter-x-xs"
                title="Click to copy ID"
                @click="copyId(props.value)"
              >
                <span>#{{ props.value }}</span>
                <i class="fa-regular fa-copy text-cyan text-caption-9 opacity-85"></i>
              </span>
            </q-td>
          </template>

          <template v-for="col in dynamicDataColumns" :key="col" #[`body-cell-${col}`]="props">
            <q-td :props="props">
              <span v-if="isColBoolean(col)" class="font-mono row inline items-center no-wrap" :class="isTruthy(props.value) ? 'text-emerald text-weight-bold' : 'text-padi-dim'">
                <i :class="isTruthy(props.value) ? 'fa-solid fa-check text-emerald' : 'fa-solid fa-xmark text-padi-dim'" class="text-caption-10 q-mr-xs"></i>
                {{ isTruthy(props.value) ? 'true' : 'false' }}
              </span>
              <span
                v-else-if="typeof props.value === 'object' && props.value !== null"
                class="padi-badge-emerald font-mono"
              >
                {{ JSON.stringify(props.value) }}
              </span>
              <span v-else-if="props.value === null || props.value === undefined" class="text-padi-dim">
                NULL
              </span>
              <span v-else>{{ formatCell(props.value) }}</span>
            </q-td>
          </template>

          <template #no-data>
            <div class="full-width row items-center justify-center q-py-xl text-padi-muted">
              <span>No records found in</span>
              <code class="text-emerald q-ml-xs">{{ store.activeCollection?.name }}</code>
            </div>
          </template>

          <template #pagination="scope">
            <div class="row items-center q-gutter-x-xs font-mono">
              <button
                v-if="scope.pagesNumber > 2"
                class="padi-btn-outline btn-icon-pad rounded-borders cursor-pointer"
                type="button"
                title="First page"
                :disabled="scope.isFirstPage"
                @click="scope.firstPage"
              >
                <i class="fa-solid fa-angles-left text-caption-11"></i>
              </button>

              <button
                class="padi-btn-outline rounded-borders q-px-sm q-py-xs row items-center q-gutter-x-xs text-caption-11 cursor-pointer"
                type="button"
                title="Previous page"
                :disabled="scope.isFirstPage"
                @click="scope.prevPage"
              >
                <i class="fa-solid fa-chevron-left text-caption-10"></i>
                <span>Prev</span>
              </button>

              <div class="padi-badge-slate q-px-sm q-py-xs rounded-borders text-caption-11 text-weight-bold">
                {{ scope.pagination.page }} / {{ Math.max(1, scope.pagesNumber || Math.ceil((store.totalRecords || 0) / (store.perPage || 25))) }}
              </div>

              <button
                class="padi-btn-outline rounded-borders q-px-sm q-py-xs row items-center q-gutter-x-xs text-caption-11 cursor-pointer"
                type="button"
                title="Next page"
                :disabled="scope.pagination.page >= Math.max(1, scope.pagesNumber || Math.ceil((store.totalRecords || 0) / (store.perPage || 25)))"
                @click="scope.nextPage"
              >
                <span>Next</span>
                <i class="fa-solid fa-chevron-right text-caption-10"></i>
              </button>

              <button
                v-if="scope.pagesNumber > 2"
                class="padi-btn-outline btn-icon-pad rounded-borders cursor-pointer"
                type="button"
                title="Last page"
                :disabled="scope.isLastPage"
                @click="scope.lastPage"
              >
                <i class="fa-solid fa-angles-right text-caption-11"></i>
              </button>
            </div>
          </template>
        </q-table>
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
  </div>
</template>

<script setup>
import { ref, computed, watch, defineAsyncComponent } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuasar, copyToClipboard } from 'quasar'
import { useCollectionsStore } from '../../stores/collections'
import ConfirmDialog from '../../components/ConfirmDialog.vue'

const ApiEndpointsDrawer = defineAsyncComponent(() => import('../../components/ApiEndpointsDrawer.vue'))
const RecordDrawerModal = defineAsyncComponent(() => import('./_record.vue'))
const StructureDrawerModal = defineAsyncComponent(() => import('./_structure.vue'))

const route = useRoute()
const router = useRouter()
const store = useCollectionsStore()
const $q = useQuasar()

const mobileSidebarOpen = ref(false)

function handleSelectCollection(name) {
  mobileSidebarOpen.value = false
  store.selectCollection(name)
  if (name) {
    router.replace(`/tables/${encodeURIComponent(name)}`)
  }
}

watch(
  () => [route.params.name, store.collections.length],
  ([paramName]) => {
    const target = paramName ? String(paramName) : ''
    if (target && store.collections.some((c) => c.name === target)) {
      if (store.activeCollection?.name !== target) {
        store.selectCollection(target)
      }
    }
  },
  { immediate: true }
)

watch(
  () => store.activeCollection?.name,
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
    $q.notify({
      type: 'positive',
      message: `ID #${text} copied to clipboard!`,
      icon: 'fa-regular fa-copy',
      timeout: 1200,
    })
  } catch (e) {
    $q.notify({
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

const filteredCollections = computed(() => {
  const q = tableSearch.value.trim().toLowerCase()
  if (!q) return store.collections
  return store.collections.filter((c) => c.name.toLowerCase().includes(q))
})

const tableRef = ref(null)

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

const tableColumns = computed(() => {
  if (!store.activeCollection) return []
  const schemaCols = (store.activeCollection.schema || []).map((f) => f.name)
  const cols = new Set(['id', ...schemaCols])
  if (store.records.length > 0) {
    Object.keys(store.records[0]).forEach((k) => cols.add(k))
  }
  return Array.from(cols)
})

const dynamicDataColumns = computed(() => {
  return tableColumns.value.filter((col) => col !== 'id')
})

const qColumns = computed(() => {
  const cols = [
    {
      name: 'row_index',
      label: '#',
      field: 'row_index',
      align: 'center',
      style: 'width: 50px',
      headerStyle: 'width: 50px',
      sortable: false,
    },
    {
      name: 'actions',
      label: 'ACTIONS',
      field: 'actions',
      align: 'left',
      style: 'width: 150px',
      headerStyle: 'width: 150px',
      sortable: false,
    },
    {
      name: 'id',
      label: 'id',
      field: 'id',
      align: 'left',
      sortable: true,
    },
  ]

  dynamicDataColumns.value.forEach((colName) => {
    cols.push({
      name: colName,
      label: colName,
      field: colName,
      align: 'left',
      sortable: true,
    })
  })

  return cols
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
  const fld = (store.activeCollection?.schema || []).find((f) => f.name === colName)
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
    $q.notify({ type: 'positive', message: 'Database schema synchronized successfully' })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  } finally {
    syncing.value = false
  }
}

function applyFilter() {
  store.page = 1
  store.fetchRecords()
}

function clearFilter() {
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
  if (!store.activeCollection) return
  isNewTable.value = false
  schemaModalOpen.value = true
}

function confirmDeleteRecord(row) {
  $q.dialog({
    component: ConfirmDialog,
    componentProps: {
      title: 'Delete Record',
      message: `Delete record #${row.id} from table "${store.activeCollection.name}"?`,
      warningNote: 'This record will be permanently removed and cannot be recovered.',
      variant: 'danger',
      okLabel: 'Delete',
      okColor: 'negative',
      okIcon: 'fa-solid fa-trash-can',
      cancelLabel: 'Cancel',
    },
  }).onOk(async () => {
    try {
      await store.deleteRecord(store.activeCollection.name, row.id)
      $q.notify({ type: 'positive', message: `Record #${row.id} deleted` })
    } catch (e) {
      $q.notify({ type: 'negative', message: e.message })
    }
  })
}

function exportCollectionJson() {
  const blob = new Blob([JSON.stringify(store.records, null, 2)], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = `${store.activeCollection?.name || 'records'}.json`
  a.click()
  URL.revokeObjectURL(url)
}
</script>

<style scoped lang="scss">
.tables-icon-box {
  width: 28px;
  height: 28px;
  border-radius: 8px;
}

.tracking-sub {
  letter-spacing: 0.04em;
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
  background-color: #64748b;
  display: inline-block;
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
