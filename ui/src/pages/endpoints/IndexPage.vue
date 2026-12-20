<template>
  <div class="is-flex-grow-1 min-width-0 is-flex is-flex-wrap-nowrap is-clipped is-relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: JS FUNCTIONS LIST ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <!-- Sub-Sidebar Header -->
      <div class="padi-sub-header">
        <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap is-gap-1 mb-2">
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 min-width-0">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light is-flex-shrink-0 mode-icon-box rounded-borders">
              <i class="fa-solid fa-bolt is-size-7"></i>
            </div>
            <div class="ellipsis">
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                <span class="has-text-weight-bold is-uppercase is-size-7">
                  API Functions
                </span>
                <span class="tag is-primary is-light is-family-monospace rounded-borders px-1 is-size-7">
                  {{ jsFunctions.length }}
                </span>
              </div>
              <div class="has-text-grey ellipsis is-size-7">padi_functions/*.js &amp; Overrides</div>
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
          <button
            type="button"
            class="button is-dark is-outlined is-small is-flex-shrink-0 rounded-borders px-2 py-1"
            title="Refresh Functions"
            @click="loadJsFunctions"
          >
            <i class="fa-solid fa-rotate is-size-7" :class="{ 'fa-spin': loading }"></i>
          </button>
          <button
            type="button"
            class="button is-dark is-outlined is-small is-flex-shrink-0 rounded-borders px-2 py-1"
            title="Sync AI Context (padibase.d.ts & AGENTS.md)"
            :disabled="syncingTypes"
            @click="syncAiTypes"
          >
            <i class="fa-solid fa-wand-magic-sparkles has-text-info is-size-7" :class="{ 'fa-spin': syncingTypes }"></i>
          </button>
          <button
            type="button"
            class="button is-primary is-small is-flex-grow-1 is-justify-content-center is-align-items-center is-flex-wrap-nowrap is-gap-1 rounded-borders px-2 py-1"
            title="Create New JS Function"
            @click="startNewFunction"
          >
            <i class="fa-solid fa-plus is-size-7"></i>
            <span>New Function</span>
          </button>
        </div>

        <!-- Search Bar -->
        <div class="padi-search-wrap mb-1">
          <i class="fa-solid fa-magnifying-glass search-icon"></i>
          <input v-model="search" type="text" placeholder="Search functions or routes..." class="input is-small" />
          <i
            v-if="search"
            class="fa-solid fa-xmark is-clickable has-text-grey-light search-clear-icon"
            @click="search = ''"
          ></i>
        </div>

        <!-- Type Filter (ALL / OVERRIDE) -->
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 pt-1 mb-1">
          <button
            v-for="t in ['ALL', 'OVERRIDE']"
            :key="t"
            type="button"
            class="filter-chip is-clickable is-family-monospace"
            :class="{ 'filter-chip--active-emerald': typeFilter === t }"
            @click="typeFilter = t"
          >
            {{ t }}
          </button>
        </div>

        <!-- HTTP Method Filter Chips -->
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
          <button
            v-for="m in ['ALL', 'GET', 'POST', 'PUT', 'PATCH', 'DELETE']"
            :key="m"
            type="button"
            class="filter-chip is-clickable is-family-monospace"
            :class="{ 'filter-chip--active-cyan': methodFilter === m }"
            @click="methodFilter = m"
          >
            {{ m }}
          </button>
        </div>
      </div>

      <!-- JS Functions List -->
      <nav class="is-flex-grow-1 overflow-auto p-2">
        <div
          v-for="fn in filteredFunctions"
          :key="fn.name"
          class="padi-sub-item"
          :class="{ 'padi-sub-item-active': selectedFunctionName === fn.name }"
          @click="selectFunction(fn)"
        >
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis is-flex-grow-1">
            <span class="method-badge is-family-monospace has-text-weight-bold is-uppercase rounded-borders tag is-warning is-light">
              {{ (fn.methods && fn.methods[0]) || 'JS' }}
            </span>
            <div class="ellipsis is-flex-grow-1">
              <div class="sub-item-title is-family-monospace ellipsis is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                <span>{{ fn.name }}.js</span>
                <span v-if="fn.route" class="badge-override-mini is-family-monospace rounded-borders">
                  OVERRIDE
                </span>
              </div>
              <div class="sub-item-sub is-family-monospace ellipsis">
                {{ fn.route || fn.endpoint }}
              </div>
            </div>
          </div>
          <i class="fa-solid fa-chevron-right has-text-grey opacity-40 is-size-7"></i>
        </div>

        <div v-if="filteredFunctions.length === 0" class="is-flex is-flex-direction-column is-align-items-center is-justify-content-center p-5 has-text-centered">
          <i class="fa-solid fa-bolt is-size-4 has-text-grey opacity-40 mb-2"></i>
          <div class="is-size-7 has-text-grey">No JS functions found</div>
        </div>
      </nav>
    </aside>

    <!-- ================= MAIN WORKSPACE: JS FUNCTION EDITOR ================= -->
    <div class="is-flex-grow-1 min-width-0 is-flex is-flex-direction-column is-flex-wrap-nowrap is-clipped">
      <div class="padi-sub-toggle-bar">
        <button
          type="button"
          class="button is-primary is-light is-small rounded-borders text-caption-11 is-flex-shrink-0"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-list-ul"></i>
          <span>List API ({{ jsFunctions.length }})</span>
          <i class="fa-solid fa-chevron-right text-caption-10"></i>
        </button>
        <span class="is-family-monospace is-size-7 has-text-weight-bold ellipsis is-flex-grow-1 has-text-centered px-1">
          {{ selectedFunctionName ? `${selectedFunctionName}.js` : 'New Function' }}
        </span>
        <button
          type="button"
          class="button is-primary is-small rounded-borders text-caption-11 is-flex-shrink-0"
          title="Create New API Function"
          @click="startNewFunction"
        >
          <i class="fa-solid fa-plus"></i>
        </button>
      </div>
      <FunctionEditor
        ref="functionEditorRef"
        :function-name="selectedFunctionName"
        @created="handleFunctionSaved"
        @saved="handleFunctionSaved"
        @deleted="handleFunctionDeleted"
        @renamed="handleFunctionRenamed"
        @sync-types="syncAiTypes"
      />
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, nextTick } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useBuefyUi } from '@/utils/buefyUi'
import { apiFetch } from '../../utils/api'
import { useTablesStore } from '../../stores/table'
import FunctionEditor from './_functionEditor.vue'

const ui = useBuefyUi()
const route = useRoute()
const router = useRouter()
const tablesStore = useTablesStore()

const jsFunctions = ref([])
const selectedFunctionName = ref('')
const functionEditorRef = ref(null)
const mobileSidebarOpen = ref(false)

const loading = ref(false)
const syncingTypes = ref(false)
const search = ref('')
const typeFilter = ref('ALL')
const methodFilter = ref('ALL')

const filteredFunctions = computed(() => {
  const q = search.value.trim().toLowerCase()
  const tf = typeFilter.value
  const mf = methodFilter.value

  return jsFunctions.value.filter((fn) => {
    if (tf === 'OVERRIDE' && !fn.route) return false

    const methods = Array.isArray(fn.methods) ? fn.methods.map((m) => m.toUpperCase()) : []
    if (mf !== 'ALL' && !methods.includes(mf) && !methods.includes('*') && !methods.includes('ANY')) {
      return false
    }

    if (!q) return true
    return (
      String(fn.name || '').toLowerCase().includes(q) ||
      String(fn.endpoint || '').toLowerCase().includes(q) ||
      String(fn.route || '').toLowerCase().includes(q) ||
      String(fn.description || '').toLowerCase().includes(q)
    )
  })
})

async function loadJsFunctions() {
  loading.value = true
  try {
    const res = await apiFetch('/api/functions')
    jsFunctions.value = Array.isArray(res) ? res : res?.items || []
  } catch {
    jsFunctions.value = []
  } finally {
    loading.value = false
  }
}

async function syncAiTypes() {
  syncingTypes.value = true
  try {
    await apiFetch('/api/functions/sync-types', { method: 'POST' })
    ui.notify({ type: 'positive', message: 'Synced padibase.d.ts & AGENTS.md for AI & IDE autocomplete' })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to sync AI context' })
  } finally {
    syncingTypes.value = false
  }
}

function selectFunction(fn) {
  mobileSidebarOpen.value = false
  selectedFunctionName.value = fn.name
  router.replace(`/endpoints/fn/${fn.name}`)
}

async function startNewFunction() {
  mobileSidebarOpen.value = false
  selectedFunctionName.value = ''
  router.replace('/endpoints')
  await nextTick()
  functionEditorRef.value?.startNew()
}

async function handleFunctionSaved(name) {
  await loadJsFunctions()
  if (name) {
    selectedFunctionName.value = name
    router.replace(`/endpoints/fn/${name}`)
  }
}

async function handleFunctionRenamed(name) {
  await loadJsFunctions()
  if (name) {
    selectedFunctionName.value = name
    router.replace(`/endpoints/fn/${name}`)
  }
}

async function handleFunctionDeleted() {
  selectedFunctionName.value = ''
  router.replace('/endpoints')
  await loadJsFunctions()
}

function buildFunctionDraftFromQueryBuilder(q) {
  const rawSql = String(q.importSql || '').trim()
  const table = String(q.table || 'custom').trim().replace(/[^a-zA-Z0-9_]/g, '_')
  const op = String(q.op || 'SELECT').toUpperCase()
  const method = String(q.method || (op === 'SELECT' ? 'GET' : 'POST')).toUpperCase()
  const isOverride = q.mode === 'override'
  const routePath = String(q.routePath || '').trim()
  const singleRow = q.singleRow === '1'
  const useTx = q.transaction === '1'

  const cleanRoute = routePath
    ? (routePath.startsWith('/api/') ? routePath : `/api/${routePath.replace(/^\/+/, '')}`)
    : ''

  // Extract :param or {{param}} placeholders in order and replace with ?
  const paramNames = []
  const normalizedSql = rawSql
    .replace(/\{\{\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*\}\}/g, (_, name) => {
      paramNames.push(name)
      return '?'
    })
    .replace(/(^|[^:]):([a-zA-Z_][a-zA-Z0-9_]*)/g, (_, prefix, name) => {
      paramNames.push(name)
      return `${prefix}?`
    })

  const paramExtractors = paramNames.map((p) => {
    if (p === 'limit') return `Number(req.query.limit ?? req.body?.limit ?? 30)`
    if (p === 'offset') return `Number(req.query.offset ?? req.body?.offset ?? 0)`
    if (p === 'page') return `Number(req.query.page ?? req.body?.page ?? 1)`
    if (p === 'perPage' || p === 'per_page') return `Number(req.query.perPage ?? req.body?.perPage ?? 30)`
    return `req.params.${p} ?? req.query.${p} ?? req.body?.${p} ?? null`
  })

  const sqlLiteral = JSON.stringify(normalizedSql)
  const paramsArray = paramExtractors.length > 0 ? `[${paramExtractors.join(', ')}]` : '[]'

  const cfgLines = [
    `  methods: [${JSON.stringify(method)}],`,
    `  rule: '@request.auth.id != ""',`,
    `  timeoutMs: 10000,`,
  ]
  if (isOverride && cleanRoute) {
    cfgLines.push(`  route: ${JSON.stringify(cleanRoute)},`)
  }
  cfgLines.push(`  description: ${JSON.stringify(`Generated from Query Builder (${op} ${table})`)},`)

  let bodyCode
  if (op === 'SELECT') {
    if (singleRow) {
      bodyCode = `  const row = ctx.db.queryOne(${sqlLiteral}, ${paramsArray});\n  return row || ctx.error("Record not found", 404);`
    } else if (rawSql.toLowerCase().includes(':limit') && rawSql.toLowerCase().includes(':offset')) {
      bodyCode = `  return ctx.db.paginate(${sqlLiteral}, ${paramsArray}, {\n    page: Number(req.query.page || 1),\n    perPage: Number(req.query.perPage || 30),\n  });`
    } else {
      bodyCode = `  const items = ctx.db.query(${sqlLiteral}, ${paramsArray});\n  return ctx.json({ items });`
    }
  } else if (useTx) {
    bodyCode = `  return ctx.db.transaction((tx) => {\n    const res = tx.execute(${sqlLiteral}, ${paramsArray});\n    return { ok: true, rowsAffected: res.rowsAffected, lastInsertId: res.lastInsertId };\n  });`
  } else {
    bodyCode = `  const res = ctx.db.execute(${sqlLiteral}, ${paramsArray});\n  return ctx.json({ ok: true, rowsAffected: res.rowsAffected, lastInsertId: res.lastInsertId });`
  }

  const fnName = `${table}_${op.toLowerCase()}`
  const code = `export const config = {\n${cfgLines.join('\n')}\n};\n\n/**\n * @param {import('./padibase').PadiRequest} req\n * @param {import('./padibase').PadiContext} ctx\n */\nexport default function handler(req, ctx) {\n${bodyCode}\n}\n`

  return { name: fnName, code }
}

onMounted(async () => {
  await Promise.all([tablesStore.fetchTables(), loadJsFunctions()])

  if (route.query.fromQueryBuilder === '1') {
    const rawDraft = sessionStorage.getItem('padi_qb_draft')
    sessionStorage.removeItem('padi_qb_draft')
    if (rawDraft) {
      try {
        const draft = JSON.parse(rawDraft)
        selectedFunctionName.value = ''
        await nextTick()
        functionEditorRef.value?.startNewWithDraft(draft)
        router.replace('/endpoints')
        return
      } catch {
        // ignore invalid draft JSON
      }
    }
  }

  if (route.query.importSql) {
    const draft = buildFunctionDraftFromQueryBuilder(route.query)
    selectedFunctionName.value = ''
    await nextTick()
    functionEditorRef.value?.startNewWithDraft(draft)
    router.replace('/endpoints')
    return
  }

  const paramFn = route.params.fnName
  if (paramFn) {
    selectedFunctionName.value = Array.isArray(paramFn) ? paramFn.join('/') : String(paramFn)
  } else if (jsFunctions.value.length > 0 && !selectedFunctionName.value) {
    selectedFunctionName.value = jsFunctions.value[0].name
  }
})
</script>

<style scoped>
.mode-icon-box {
  width: 28px;
  height: 28px;
  border-radius: 8px;
}

.filter-chip {
  font-size: 10px;
  padding: 3px 8px;
  border-radius: 6px;
  border: 1px solid var(--padi-border, var(--bulma-border));
  background: var(--bulma-scheme-main);
  color: var(--bulma-text-weak);
  font-weight: 600;
  transition: all 0.15s ease;
  &--active-emerald {
    border-color: var(--bulma-primary);
    background: hsla(var(--bulma-primary-h), var(--bulma-primary-s), var(--bulma-primary-l), 0.14);
    color: var(--bulma-primary-on-scheme, var(--bulma-primary));
    font-weight: 700;
  }
  &--active-cyan {
    border-color: var(--bulma-info);
    background: hsla(var(--bulma-info-h), var(--bulma-info-s), var(--bulma-info-l), 0.14);
    color: var(--bulma-info-on-scheme, var(--bulma-info));
    font-weight: 700;
  }
}

.method-badge {
  font-size: 9px;
  padding: 2px 6px;
  border-radius: 5px;
  min-width: 38px;
  text-align: center;
}

.badge-override-mini {
  font-size: 8px;
  padding: 1px 4px;
  border-radius: 4px;
  background: hsla(var(--bulma-warning-h), var(--bulma-warning-s), var(--bulma-warning-l), 0.16);
  color: var(--bulma-warning-on-scheme, var(--bulma-warning));
  border: 1px solid hsla(var(--bulma-warning-h), var(--bulma-warning-s), var(--bulma-warning-l), 0.35);
}

.search-clear-icon {
  position: absolute;
  right: 8px;
  font-size: 10px;
  top: 50%;
  transform: translateY(-50%);
}

.opacity-40 {
  opacity: 0.4;
}
</style>
