<template>
  <div class="col min-width-0 row no-wrap overflow-hidden relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: JS FUNCTIONS LIST ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <!-- Sub-Sidebar Header -->
      <div class="padi-sub-header">
        <div class="row items-center no-wrap q-gutter-x-sm q-mb-sm">
          <div class="row items-center justify-center padi-badge-amber shrink-0 mode-icon-box rounded-borders">
            <i class="fa-solid fa-bolt text-caption"></i>
          </div>
          <div class="ellipsis">
            <div class="row items-center no-wrap q-gutter-x-xs">
              <span class="text-weight-bolder text-uppercase text-padi-main text-caption">
                API Functions
              </span>
              <span class="padi-badge-amber font-mono rounded-borders q-px-xs text-caption">
                {{ jsFunctions.length }}
              </span>
            </div>
            <div class="text-padi-dim ellipsis text-caption">padi_functions/*.js &amp; Overrides</div>
          </div>
        </div>

        <div class="row items-center no-wrap q-gutter-x-xs q-mb-sm">
          <button
            type="button"
            class="padi-btn-outline shrink-0 rounded-borders q-px-sm q-py-xs"
            title="Refresh Functions"
            @click="loadJsFunctions"
          >
            <i class="fa-solid fa-rotate text-caption" :class="{ 'fa-spin': loading }"></i>
          </button>
          <button
            type="button"
            class="padi-btn-outline shrink-0 rounded-borders q-px-sm q-py-xs"
            title="Sync AI Context (padibase.d.ts & AGENTS.md)"
            :disabled="syncingTypes"
            @click="syncAiTypes"
          >
            <i class="fa-solid fa-wand-magic-sparkles text-cyan text-caption" :class="{ 'fa-spin': syncingTypes }"></i>
          </button>
          <button
            type="button"
            class="padi-btn-emerald col justify-center items-center no-wrap q-gutter-x-xs rounded-borders q-px-sm q-py-xs"
            title="Create New JS Function"
            @click="startNewFunction"
          >
            <i class="fa-solid fa-plus text-caption"></i>
            <span>New Function</span>
          </button>
        </div>

        <!-- Search Bar -->
        <div class="padi-search-wrap q-mb-xs">
          <i class="fa-solid fa-magnifying-glass search-icon"></i>
          <input v-model="search" type="text" placeholder="Search functions or routes..." class="padi-input" />
          <i
            v-if="search"
            class="fa-solid fa-xmark cursor-pointer text-padi-muted hover:text-white search-clear-icon"
            @click="search = ''"
          ></i>
        </div>

        <!-- Type Filter (ALL / OVERRIDE) -->
        <div class="row items-center q-gutter-xs q-pt-xs q-mb-xs">
          <button
            v-for="t in ['ALL', 'OVERRIDE']"
            :key="t"
            type="button"
            class="filter-chip cursor-pointer font-mono"
            :class="{ 'filter-chip--active-emerald': typeFilter === t }"
            @click="typeFilter = t"
          >
            {{ t }}
          </button>
        </div>

        <!-- HTTP Method Filter Chips -->
        <div class="row items-center q-gutter-xs">
          <button
            v-for="m in ['ALL', 'GET', 'POST', 'PUT', 'PATCH', 'DELETE']"
            :key="m"
            type="button"
            class="filter-chip cursor-pointer font-mono"
            :class="{ 'filter-chip--active-cyan': methodFilter === m }"
            @click="methodFilter = m"
          >
            {{ m }}
          </button>
        </div>
      </div>

      <!-- JS Functions List -->
      <nav class="col overflow-auto q-pa-sm">
        <div
          v-for="fn in filteredFunctions"
          :key="fn.name"
          class="padi-sub-item"
          :class="{ 'padi-sub-item-active': selectedFunctionName === fn.name }"
          @click="selectFunction(fn)"
        >
          <div class="row items-center no-wrap q-gutter-x-sm ellipsis col">
            <span class="method-badge font-mono text-weight-bolder text-uppercase rounded-borders padi-badge-amber">
              {{ (fn.methods && fn.methods[0]) || 'JS' }}
            </span>
            <div class="ellipsis col">
              <div class="sub-item-title font-mono ellipsis row items-center q-gutter-x-xs">
                <span>{{ fn.name }}.js</span>
                <span v-if="fn.route" class="badge-override-mini font-mono rounded-borders">
                  OVERRIDE
                </span>
              </div>
              <div class="sub-item-sub font-mono ellipsis">
                {{ fn.route || fn.endpoint }}
              </div>
            </div>
          </div>
          <i class="fa-solid fa-chevron-right text-padi-dim opacity-40 text-caption"></i>
        </div>

        <div v-if="filteredFunctions.length === 0" class="column items-center justify-center q-pa-lg text-center">
          <i class="fa-solid fa-bolt text-h5 text-padi-dim opacity-40 q-mb-sm"></i>
          <div class="text-caption text-padi-dim">No JS functions found</div>
        </div>
      </nav>
    </aside>

    <!-- ================= MAIN WORKSPACE: JS FUNCTION EDITOR ================= -->
    <div class="col min-width-0 column no-wrap overflow-hidden">
      <div class="padi-sub-toggle-bar">
        <button
          type="button"
          class="padi-btn-outline rounded-borders text-caption-11"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-bolt text-amber"></i>
          <span>Functions ({{ jsFunctions.length }})</span>
        </button>
        <span class="font-mono text-caption text-weight-bold text-padi-main ellipsis">
          {{ selectedFunctionName ? `${selectedFunctionName}.js` : 'New Function' }}
        </span>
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
import { useQuasar } from 'quasar'
import { apiFetch } from '../../utils/api'
import { useCollectionsStore } from '../../stores/collections'
import FunctionEditor from './_functionEditor.vue'

const $q = useQuasar()
const route = useRoute()
const router = useRouter()
const collectionsStore = useCollectionsStore()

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
    $q.notify({ type: 'positive', message: 'Synced padibase.d.ts & AGENTS.md for AI & IDE autocomplete' })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to sync AI context' })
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
  await Promise.all([collectionsStore.fetchCollections(), loadJsFunctions()])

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

<style scoped lang="scss">
.mode-icon-box {
  width: 28px;
  height: 28px;
  border-radius: 8px;
}

.filter-chip {
  font-size: 9px;
  padding: 2px 7px;
  border-radius: 6px;
  border: 1px solid var(--padi-border, #1e293b);
  background: transparent;
  color: #94a3b8;
  font-weight: 500;
  transition: all 0.15s ease;
  &--active-emerald {
    border-color: #10b981;
    background: rgba(16, 185, 129, 0.16);
    color: #34d399;
    font-weight: 700;
  }
  &--active-cyan {
    border-color: #0891b2;
    background: rgba(8, 145, 178, 0.2);
    color: #38bdf8;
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
  background: rgba(245, 158, 11, 0.15);
  color: #f59e0b;
  border: 1px solid rgba(245, 158, 11, 0.3);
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
