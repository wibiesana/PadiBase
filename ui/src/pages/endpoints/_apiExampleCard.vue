<template>
  <div class="p-4 padi-bg-card padi-border rounded-borders is-gap-1 min-width-0 is-clipped">
    <!-- Header Row -->
    <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1">
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
        <i class="fa-solid fa-link has-text-primary"></i>
        <span class="is-size-7 has-text-weight-bold">API Address &amp; Example Params</span>
        <span
          v-if="badgeText"
          class="is-family-monospace rounded-borders px-1 text-caption-10"
          :class="badgeTone === 'amber' ? 'tag is-warning is-light' : 'tag is-primary is-light'"
        >
          {{ badgeText }}
        </span>

        <!-- Method switcher when multiple methods are allowed -->
        <div v-if="normalizedMethods.length > 1" class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 ml-1">
          <button
            v-for="m in normalizedMethods"
            :key="m"
            type="button"
            class="rounded-borders is-family-monospace text-caption-10"
            :class="activeMethod === m ? 'button is-primary is-small' : 'button is-dark is-outlined is-small'"
            style="padding: 2px 7px"
            @click="activeMethod = m"
          >
            {{ m }}
          </button>
        </div>
      </div>

      <!-- Tabs: Address / cURL / fetch / SDK -->
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
        <button
          v-for="tab in availableTabs"
          :key="tab.id"
          type="button"
          class="rounded-borders is-family-monospace text-caption-10"
          :class="activeTab === tab.id ? 'button is-primary is-small' : 'button is-dark is-outlined is-small'"
          style="padding: 2px 8px"
          @click="activeTab = tab.id"
        >
          {{ tab.label }}
        </button>
      </div>
    </div>

    <!-- Always-visible Full Example Address Bar -->
    <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap min-width-0 px-4 py-2 padi-bg-code padi-border is-family-monospace rounded-borders is-size-7 is-gap-1">
      <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-grow-1 min-width-0">
        <span
          class="rounded-borders px-1 text-caption-10 has-text-weight-bold is-flex-shrink-0"
          :class="methodBadgeClass(activeMethod)"
        >
          {{ activeMethod }}
        </span>
        <span class="has-text-primary has-text-weight-bold ellipsis" :title="resolvedUrl">
          {{ resolvedUrl }}
        </span>
      </div>
      <div class="is-flex is-align-items-center is-gap-1 is-flex-wrap-nowrap is-flex-shrink-0">
        <button
          type="button"
          class="button is-dark is-outlined is-small rounded-borders px-2 py-1 text-caption-10"
          @click="copyAddress"
        >
          <i class="fa-regular fa-copy has-text-primary mr-1"></i>
          <span>Copy URL</span>
        </button>
        <a
          v-if="activeMethod === 'GET' && !resolvedUrl.includes('[')"
          :href="resolvedUrl"
          target="_blank"
          class="button is-dark is-outlined is-small inline-flex is-align-items-center is-flex-wrap-nowrap text-decoration-none rounded-borders px-2 py-1 text-caption-10"
          title="Open example URL in new tab"
        >
          <i class="fa-solid fa-arrow-up-right-from-square mr-1"></i>
          <span>Open</span>
        </a>
      </div>
    </div>

    <!-- Tab 1: Overview (Headers, Query Params, Body Params) -->
    <div v-if="activeTab === 'overview'" class="is-gap-1 pt-1">
      <!-- Auth / Headers Row -->
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 text-caption-11">
        <span class="has-text-grey-light is-family-monospace has-text-weight-bold">Headers:</span>
        <span
          v-if="requiresAuth"
          class="tag is-warning is-light is-family-monospace rounded-borders px-1 text-caption-10"
        >
          Authorization: Bearer &lt;YOUR_TOKEN&gt;
        </span>
        <span
          v-else
          class="tag is-primary is-light is-family-monospace rounded-borders px-1 text-caption-10"
        >
          Public &mdash; No Auth Header Required
        </span>
        <span
          v-if="hasBody"
          class="tag is-info is-light is-family-monospace rounded-borders px-1 text-caption-10"
        >
          Content-Type: application/json
        </span>
      </div>

      <!-- Path Params -->
      <div v-if="pathParamEntries.length > 0" class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
        <span class="has-text-grey-light is-family-monospace text-caption-11 has-text-weight-bold">Path Params:</span>
        <span
          v-for="[k, v] in pathParamEntries"
          :key="'path-' + k"
          class="padi-bg-code padi-border is-family-monospace is-size-7 rounded-borders px-1 py-0 has-text-warning"
        >
          :{{ k }} = {{ formatParamVal(v) }}
        </span>
      </div>

      <!-- Query Params -->
      <div v-if="queryParamEntries.length > 0" class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
        <span class="has-text-grey-light is-family-monospace text-caption-11 has-text-weight-bold">Query Params:</span>
        <span
          v-for="[k, v] in queryParamEntries"
          :key="'query-' + k"
          class="padi-bg-code padi-border is-family-monospace is-size-7 rounded-borders px-1 py-0 has-text-info"
        >
          {{ k }}={{ formatParamVal(v) }}
        </span>
      </div>

      <!-- Body Params JSON -->
      <div v-if="hasBody" class="is-gap-1">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between">
          <span class="has-text-grey-light is-family-monospace text-caption-11 has-text-weight-bold">Body Params (JSON):</span>
          <button
            type="button"
            class="button is-dark is-outlined is-small rounded-borders text-caption-10"
            style="padding: 1px 7px"
            @click="copyBodyJson"
          >
            <i class="fa-regular fa-copy has-text-primary mr-1"></i>
            <span>Copy JSON</span>
          </button>
        </div>
        <pre
          class="p-2 padi-bg-code padi-border is-family-monospace has-text-info text-caption-11 rounded-borders overflow-auto my-0"
          style="max-height: 160px; max-width: 100%; white-space: pre-wrap; overflow-wrap: anywhere"
        >{{ formattedBody }}</pre>
      </div>

      <div
        v-if="pathParamEntries.length === 0 && queryParamEntries.length === 0 && !hasBody"
        class="text-caption-11 has-text-grey is-family-monospace"
      >
        No query or body parameters detected for {{ activeMethod }}.
      </div>
    </div>

    <!-- Tab 2/3/4: Code Snippets (cURL / fetch / SDK) -->
    <div v-else class="is-relative pt-1">
      <div class="is-flex is-flex-justify-content-flex-end mb-1">
        <button
          type="button"
          class="button is-dark is-outlined is-small rounded-borders text-caption-10"
          style="padding: 2px 8px"
          @click="copyActiveSnippet"
        >
          <i class="fa-regular fa-copy has-text-primary mr-1"></i>
          <span>Copy {{ activeTabLabel }}</span>
        </button>
      </div>
      <pre
        class="p-4 padi-bg-code padi-border is-family-monospace has-text-primary text-caption-11 rounded-borders overflow-auto my-0"
        style="max-height: 220px; max-width: 100%; white-space: pre-wrap; overflow-wrap: anywhere"
      >{{ activeSnippet }}</pre>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useBuefyUi, copyToClipboard } from '@/utils/buefyUi'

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

const ui = useBuefyUi()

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
  ui.notify({ type: 'positive', message: 'Example API URL copied to clipboard!' })
}

async function copyActiveSnippet() {
  await copyToClipboard(activeSnippet.value)
  ui.notify({ type: 'positive', message: `${activeTabLabel.value} snippet copied to clipboard!` })
}

async function copyBodyJson() {
  await copyToClipboard(formattedBody.value)
  ui.notify({ type: 'positive', message: 'Body JSON copied to clipboard!' })
}
</script>
