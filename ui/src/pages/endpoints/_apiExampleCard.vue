<template>
  <div class="q-pa-md padi-bg-card padi-border rounded-borders q-gutter-y-sm min-width-0 overflow-hidden">
    <!-- Header Row -->
    <div class="row items-center justify-between q-gutter-sm">
      <div class="row items-center q-gutter-x-sm">
        <i class="fa-solid fa-link text-emerald"></i>
        <span class="text-caption text-weight-bolder text-padi-main">API Address &amp; Example Params</span>
        <span
          v-if="badgeText"
          class="font-mono rounded-borders q-px-xs text-caption-10"
          :class="badgeTone === 'amber' ? 'padi-badge-amber' : 'padi-badge-emerald'"
        >
          {{ badgeText }}
        </span>

        <!-- Method switcher when multiple methods are allowed -->
        <div v-if="normalizedMethods.length > 1" class="row items-center q-gutter-x-xs q-ml-xs">
          <button
            v-for="m in normalizedMethods"
            :key="m"
            type="button"
            class="rounded-borders font-mono text-caption-10"
            :class="activeMethod === m ? 'padi-btn-emerald' : 'padi-btn-outline'"
            style="padding: 2px 7px"
            @click="activeMethod = m"
          >
            {{ m }}
          </button>
        </div>
      </div>

      <!-- Tabs: Address / cURL / fetch / SDK -->
      <div class="row items-center q-gutter-x-xs">
        <button
          v-for="tab in availableTabs"
          :key="tab.id"
          type="button"
          class="rounded-borders font-mono text-caption-10"
          :class="activeTab === tab.id ? 'padi-btn-emerald' : 'padi-btn-outline'"
          style="padding: 2px 8px"
          @click="activeTab = tab.id"
        >
          {{ tab.label }}
        </button>
      </div>
    </div>

    <!-- Always-visible Full Example Address Bar -->
    <div class="row items-center justify-between no-wrap min-width-0 q-px-md q-py-sm padi-bg-code padi-border font-mono rounded-borders text-caption q-gutter-x-sm">
      <div class="row items-center no-wrap q-gutter-x-sm col min-width-0">
        <span
          class="rounded-borders q-px-xs text-caption-10 text-weight-bold shrink-0"
          :class="methodBadgeClass(activeMethod)"
        >
          {{ activeMethod }}
        </span>
        <span class="text-emerald text-weight-bold ellipsis" :title="resolvedUrl">
          {{ resolvedUrl }}
        </span>
      </div>
      <div class="row items-center q-gutter-x-xs no-wrap shrink-0">
        <button
          type="button"
          class="padi-btn-outline rounded-borders q-px-sm q-py-xs text-caption-10"
          @click="copyAddress"
        >
          <i class="fa-regular fa-copy text-emerald q-mr-xs"></i>
          <span>Copy URL</span>
        </button>
        <a
          v-if="activeMethod === 'GET' && !resolvedUrl.includes('[')"
          :href="resolvedUrl"
          target="_blank"
          class="padi-btn-outline inline-flex items-center no-wrap text-decoration-none rounded-borders q-px-sm q-py-xs text-caption-10"
          title="Open example URL in new tab"
        >
          <i class="fa-solid fa-arrow-up-right-from-square q-mr-xs"></i>
          <span>Open</span>
        </a>
      </div>
    </div>

    <!-- Tab 1: Overview (Headers, Query Params, Body Params) -->
    <div v-if="activeTab === 'overview'" class="q-gutter-y-sm q-pt-xs">
      <!-- Auth / Headers Row -->
      <div class="row items-center q-gutter-x-sm q-gutter-y-xs text-caption-11">
        <span class="text-padi-muted font-mono text-weight-bold">Headers:</span>
        <span
          v-if="requiresAuth"
          class="padi-badge-amber font-mono rounded-borders q-px-xs text-caption-10"
        >
          Authorization: Bearer &lt;YOUR_TOKEN&gt;
        </span>
        <span
          v-else
          class="padi-badge-emerald font-mono rounded-borders q-px-xs text-caption-10"
        >
          Public &mdash; No Auth Header Required
        </span>
        <span
          v-if="hasBody"
          class="padi-badge-cyan font-mono rounded-borders q-px-xs text-caption-10"
        >
          Content-Type: application/json
        </span>
      </div>

      <!-- Path Params -->
      <div v-if="pathParamEntries.length > 0" class="row items-center q-gutter-x-xs q-gutter-y-xs">
        <span class="text-padi-muted font-mono text-caption-11 text-weight-bold">Path Params:</span>
        <span
          v-for="[k, v] in pathParamEntries"
          :key="'path-' + k"
          class="padi-bg-code padi-border font-mono text-caption-10 rounded-borders q-px-xs q-py-none text-amber"
        >
          :{{ k }} = {{ formatParamVal(v) }}
        </span>
      </div>

      <!-- Query Params -->
      <div v-if="queryParamEntries.length > 0" class="row items-center q-gutter-x-xs q-gutter-y-xs">
        <span class="text-padi-muted font-mono text-caption-11 text-weight-bold">Query Params:</span>
        <span
          v-for="[k, v] in queryParamEntries"
          :key="'query-' + k"
          class="padi-bg-code padi-border font-mono text-caption-10 rounded-borders q-px-xs q-py-none text-cyan"
        >
          {{ k }}={{ formatParamVal(v) }}
        </span>
      </div>

      <!-- Body Params JSON -->
      <div v-if="hasBody" class="q-gutter-y-xs">
        <div class="row items-center justify-between">
          <span class="text-padi-muted font-mono text-caption-11 text-weight-bold">Body Params (JSON):</span>
          <button
            type="button"
            class="padi-btn-outline rounded-borders text-caption-10"
            style="padding: 1px 7px"
            @click="copyBodyJson"
          >
            <i class="fa-regular fa-copy text-emerald q-mr-xs"></i>
            <span>Copy JSON</span>
          </button>
        </div>
        <pre
          class="q-pa-sm padi-bg-code padi-border font-mono text-cyan text-caption-11 rounded-borders overflow-auto q-my-none"
          style="max-height: 160px; max-width: 100%; white-space: pre-wrap; overflow-wrap: anywhere"
        >{{ formattedBody }}</pre>
      </div>

      <div
        v-if="pathParamEntries.length === 0 && queryParamEntries.length === 0 && !hasBody"
        class="text-caption-11 text-padi-dim font-mono"
      >
        No query or body parameters detected for {{ activeMethod }}.
      </div>
    </div>

    <!-- Tab 2/3/4: Code Snippets (cURL / fetch / SDK) -->
    <div v-else class="relative-position q-pt-xs">
      <div class="row justify-end q-mb-xs">
        <button
          type="button"
          class="padi-btn-outline rounded-borders text-caption-10"
          style="padding: 2px 8px"
          @click="copyActiveSnippet"
        >
          <i class="fa-regular fa-copy text-emerald q-mr-xs"></i>
          <span>Copy {{ activeTabLabel }}</span>
        </button>
      </div>
      <pre
        class="q-pa-md padi-bg-code padi-border font-mono text-emerald text-caption-11 rounded-borders overflow-auto q-my-none"
        style="max-height: 220px; max-width: 100%; white-space: pre-wrap; overflow-wrap: anywhere"
      >{{ activeSnippet }}</pre>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useQuasar, copyToClipboard } from 'quasar'

const props = defineProps({
  baseUrl: { type: String, required: true },
  methods: { type: Array, default: () => ['GET'] },
  queryParams: { type: Object, default: () => ({}) },
  bodyParams: { type: Object, default: () => ({}) },
  pathParams: { type: Object, default: () => ({}) },
  authRule: { type: String, default: '' },
  badgeText: { type: String, default: '' },
  badgeTone: { type: String, default: 'emerald' },
  sdkFnName: { type: String, default: '' },
})

const $q = useQuasar()

const normalizedMethods = computed(() => {
  const list = Array.isArray(props.methods)
    ? props.methods.map((m) => String(m || '').trim().toUpperCase()).filter(Boolean)
    : []
  return list.length > 0 ? list : ['GET']
})

const activeMethod = ref(normalizedMethods.value[0])
const activeTab = ref('overview')

watch(
  normalizedMethods,
  (list) => {
    if (!list.includes(activeMethod.value)) {
      activeMethod.value = list[0] || 'GET'
    }
  },
  { immediate: true }
)

const availableTabs = computed(() => {
  const tabs = [
    { id: 'overview', label: 'Address' },
    { id: 'curl', label: 'cURL' },
    { id: 'fetch', label: 'fetch' },
  ]
  if (props.sdkFnName) {
    tabs.push({ id: 'sdk', label: 'SDK' })
  }
  return tabs
})

const requiresAuth = computed(() => {
  const rule = String(props.authRule || '').trim().toLowerCase()
  return Boolean(rule && rule !== 'public' && rule !== '*')
})

const pathParamEntries = computed(() => {
  const obj = props.pathParams || {}
  return Object.entries(obj).filter(([, v]) => v !== undefined && v !== null)
})

const queryParamEntries = computed(() => {
  const obj = props.queryParams || {}
  return Object.entries(obj).filter(([, v]) => v !== undefined && v !== null)
})

const resolvedUrl = computed(() => {
  let url = String(props.baseUrl || '').trim()
  if (!url) return ''

  // Replace :param path placeholders only in the path portion (after origin)
  const protoIdx = url.indexOf('://')
  const pathStart = protoIdx >= 0 ? url.indexOf('/', protoIdx + 3) : 0
  if (pathStart >= 0) {
    const head = url.slice(0, pathStart)
    const tail = url.slice(pathStart).replace(/:([a-zA-Z_][a-zA-Z0-9_]*)/g, (_, key) => {
      const val = props.pathParams?.[key]
      return encodeURIComponent(val !== undefined && val !== null ? String(val) : '1')
    })
    url = head + tail
  }

  if (queryParamEntries.value.length > 0 && !url.includes('[')) {
    const qs = new URLSearchParams()
    for (const [k, v] of queryParamEntries.value) {
      qs.append(k, typeof v === 'object' ? JSON.stringify(v) : String(v))
    }
    const qsStr = qs.toString()
    if (qsStr) {
      url += (url.includes('?') ? '&' : '?') + qsStr
    }
  }
  return url
})

const hasBody = computed(() => {
  const body = props.bodyParams || {}
  return (
    ['POST', 'PUT', 'PATCH', 'DELETE'].includes(activeMethod.value) &&
    Object.keys(body).length > 0
  )
})

const formattedBody = computed(() => JSON.stringify(props.bodyParams || {}, null, 2))

const curlSnippet = computed(() => {
  const lines = [`curl -X ${activeMethod.value} "${resolvedUrl.value}"`]
  if (requiresAuth.value) {
    lines.push('  -H "Authorization: Bearer <YOUR_TOKEN>"')
  }
  if (hasBody.value) {
    lines.push('  -H "Content-Type: application/json"')
    lines.push(`  -d '${JSON.stringify(props.bodyParams)}'`)
  }
  return lines.join(' \\\n')
})

const fetchSnippet = computed(() => {
  const headers = {}
  if (requiresAuth.value) {
    headers.Authorization = 'Bearer <YOUR_TOKEN>'
  }
  if (hasBody.value) {
    headers['Content-Type'] = 'application/json'
  }

  const opts = { method: activeMethod.value }
  if (Object.keys(headers).length > 0) {
    opts.headers = headers
  }

  const optsLines = [`  method: "${activeMethod.value}"`]
  if (Object.keys(headers).length > 0) {
    optsLines.push(`  headers: ${JSON.stringify(headers, null, 4).replace(/\n/g, '\n  ')}`)
  }
  if (hasBody.value) {
    optsLines.push(`  body: JSON.stringify(${formattedBody.value.replace(/\n/g, '\n  ')})`)
  }

  return `const res = await fetch("${resolvedUrl.value}", {\n${optsLines.join(',\n')}\n});\nconst data = await res.json();`
})

const sdkSnippet = computed(() => {
  if (!props.sdkFnName) return ''
  const sdkOpts = { method: activeMethod.value }
  if (queryParamEntries.value.length > 0) {
    sdkOpts.query = Object.fromEntries(queryParamEntries.value)
  }
  if (hasBody.value) {
    sdkOpts.body = props.bodyParams
  }
  return `const data = await padi.fn("${props.sdkFnName}", ${JSON.stringify(sdkOpts, null, 2)});`
})

const activeSnippet = computed(() => {
  if (activeTab.value === 'curl') return curlSnippet.value
  if (activeTab.value === 'fetch') return fetchSnippet.value
  if (activeTab.value === 'sdk') return sdkSnippet.value
  return resolvedUrl.value
})

const activeTabLabel = computed(() => {
  const found = availableTabs.value.find((t) => t.id === activeTab.value)
  return found ? found.label : 'Snippet'
})

function methodBadgeClass(method) {
  if (method === 'GET') return 'padi-badge-emerald'
  if (method === 'POST') return 'padi-badge-cyan'
  if (method === 'PUT' || method === 'PATCH') return 'padi-badge-amber'
  if (method === 'DELETE') return 'padi-badge-rose'
  return 'padi-badge-emerald'
}

function formatParamVal(v) {
  return typeof v === 'object' ? JSON.stringify(v) : String(v)
}

async function copyAddress() {
  await copyToClipboard(resolvedUrl.value)
  $q.notify({ type: 'positive', message: 'Example API URL copied to clipboard!' })
}

async function copyActiveSnippet() {
  await copyToClipboard(activeSnippet.value)
  $q.notify({ type: 'positive', message: `${activeTabLabel.value} snippet copied to clipboard!` })
}

async function copyBodyJson() {
  await copyToClipboard(formattedBody.value)
  $q.notify({ type: 'positive', message: 'Body JSON copied to clipboard!' })
}
</script>
