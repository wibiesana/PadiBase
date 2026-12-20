<template>
  <b-modal
    :model-value="modelValue"
    
    
    @update:model-value="emit('update:modelValue', $event)"
   has-modal-card :can-cancel="['escape', 'outside']" class="padi-buefy-drawer">
    <div class="padi-drawer-card is-flex is-flex-direction-column full-height is-flex-wrap-nowrap drawer-main-card">
      <!-- ================= DRAWER HEADER ================= -->
      <div
        class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-4 padi-border-b padi-bg-surface drawer-header-bar"
      >
        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center is-flex-shrink-0 drawer-sub-icon rounded-borders">
            <i class="fa-solid fa-code text-body2"></i>
          </div>
          <div class="ellipsis">
            <div class="has-text-weight-bold ellipsis is-size-6">
              Storage API &amp; URLs:
              <span class="is-family-monospace has-text-primary">{{ effectiveBucket }}</span>
            </div>
            <div class="has-text-grey-light ellipsis text-caption-11">
              Live REST endpoints, public file URLs, and SDK/cURL snippets.
            </div>
          </div>
        </div>

        <b-button outlined rounded size="is-small" type="is-dark" @click="emit('update:modelValue', false)"><i class="fa-solid fa-xmark"></i></b-button>
      </div>

      <!-- ================= DRAWER BODY: LEFT TABS + RIGHT CONTENT ================= -->
      <div class="padi-drawer-split-body is-flex-grow-1 min-height-0 is-flex is-flex-wrap-nowrap is-clipped">
        <!-- Left Sidebar Tabs -->
        <div class="padi-drawer-tabs-bar is-flex-shrink-0">
          <button
            type="button"
            class="padi-tabs-scroll-btn"
            :disabled="!canScrollTabsLeft"
            title="Scroll tabs left"
            @click="scrollMobileTabs(-180)"
          >
            <i class="fa-solid fa-chevron-left"></i>
          </button>

          <aside
            ref="tabsSidebarRef"
            class="padi-drawer-split-sidebar padi-bg-sub padi-border-r is-flex is-flex-direction-column is-flex-wrap-nowrap overflow-auto p-2 is-flex-shrink-0 w-215 gap-4"
            @wheel="onMobileTabsWheel"
            @scroll="updateTabScrollState"
          >
          <div
            class="padi-drawer-group-label px-1 pt-1 pb-1 has-text-grey has-text-weight-bold is-uppercase text-caption-10 tracking-wide"
          >
            Storage Endpoints
          </div>

          <button
            v-for="ep in endpointTabs"
            :key="ep.id"
            type="button"
            class="padi-drawer-tab"
            :class="{ 'padi-drawer-tab-active': activeTab === ep.id }"
            @click="activeTab = ep.id"
          >
            <i :class="[ep.icon, ep.color]"></i>
            <span>{{ ep.label }}</span>
          </button>
          </aside>

          <button
            type="button"
            class="padi-tabs-scroll-btn"
            :disabled="!canScrollTabsRight"
            title="Scroll tabs right"
            @click="scrollMobileTabs(180)"
          >
            <i class="fa-solid fa-chevron-right"></i>
          </button>
        </div>

        <!-- Right Content Area -->
        <div ref="contentScrollRef" class="padi-drawer-split-content is-flex-grow-1 min-width-0 min-height-0 overflow-auto p-5 padi-bg-surface pb-6">
          <div class="is-flex is-flex-direction-column is-flex-wrap-nowrap is-gap-3">
            <div>
              <div class="is-size-6 has-text-weight-bold">
                {{ currentDoc.title }}
              </div>
              <div class="has-text-grey-light is-size-7">
                {{ currentDoc.desc }}
              </div>
            </div>

            <!-- Method & URL Bar -->
            <div
              class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1 p-2 padi-bg-sub padi-border is-family-monospace rounded-borders border-emerald-glow"
            >
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 min-w-0">
                <span :class="currentDoc.badgeClass" class="badge-chip-10 rounded-borders text-caption-10 is-flex-shrink-0">
                  {{ currentDoc.method }}
                </span>
                <span class="has-text-weight-bold url-wrap is-size-7">
                  {{ currentDoc.path }}
                </span>
              </div>
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0">
                <button
                  type="button"
                  class="button is-dark is-outlined is-small badge-chip-11 rounded-borders text-caption-11"
                  @click="copyText(currentDoc.path)"
                >
                  <i class="fa-regular fa-copy text-caption-10"></i>
                  <span>Copy Path</span>
                </button>
                <button
                  type="button"
                  class="button is-primary is-small badge-chip-11 rounded-borders text-caption-11"
                  @click="copyText(baseUrl + currentDoc.path)"
                >
                  <i class="fa-solid fa-link text-caption-10"></i>
                  <span>Copy URL</span>
                </button>
              </div>
            </div>

            <!-- 1. Request Code Snippet (JS SDK / JS Fetch / cURL) -->
            <div>
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mb-1">
                <div class="is-flex is-flex-wrap-wrap is-align-items-center padi-bg-sub padi-border rounded-borders pad-3 gap-4">
                  <button
                    v-for="mode in snippetModes"
                    :key="mode.id"
                    type="button"
                    class="is-clickable"
                    :class="snippetMode === mode.id ? 'tab-btn--active-emerald' : 'tab-btn--inactive'"
                    @click="snippetMode = mode.id"
                  >
                    {{ mode.label }}
                  </button>
                </div>

                <button
                  type="button"
                  class="button is-dark is-outlined is-small badge-chip-10 rounded-borders text-caption-10"
                  @click="copyText(activeSnippetText)"
                >
                  <i class="fa-regular fa-copy text-caption-9"></i>
                  <span>Copy Snippet</span>
                </button>
              </div>

              <pre
                class="p-4 padi-bg-code padi-border is-family-monospace has-text-white overflow-auto my-0 code-box-260 code-wrap rounded-borders text-caption-11 lh-15"
              >{{ activeSnippetText }}</pre>
            </div>

            <!-- 2. Response Preview (Padi Framework) -->
            <div>
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mb-1">
                <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 has-text-info has-text-weight-bold is-uppercase text-caption-11">
                  <i class="fa-solid fa-code text-caption-10"></i>
                  <span>Response Preview (Padi Framework)</span>
                </div>
                <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                  <span class="is-family-monospace has-text-grey-light has-text-weight-bold text-caption-10">
                    {{ currentDoc.statusCode }}
                  </span>
                  <button
                    type="button"
                    class="button is-dark is-outlined is-small badge-mini-pad rounded-borders text-caption-10"
                    @click="copyText(currentDoc.responseJson)"
                  >
                    <i class="fa-regular fa-copy text-caption-9"></i>
                    <span>Copy</span>
                  </button>
                </div>
              </div>

              <pre
                class="p-4 padi-bg-code padi-border is-family-monospace has-text-info overflow-auto my-0 code-box-280 code-wrap rounded-borders text-caption-11 lh-15"
              >{{ currentDoc.responseJson }}</pre>
            </div>
          </div>
        </div>
      </div>

      <!-- ================= DRAWER FOOTER ================= -->
      <div class="is-flex is-flex-justify-content-flex-end px-5 py-2 padi-border-t padi-bg-base is-flex-shrink-0">
        <button type="button" class="button is-dark is-outlined is-small" @click="emit('update:modelValue', false)">
          Close
        </button>
      </div>
    </div>
  </b-modal>
</template>

<script setup>
import { ref, computed, watch, nextTick } from 'vue'
import { useBuefyUi, copyToClipboard } from '@/utils/buefyUi'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  bucket: { type: String, default: 'avatars' },
  sampleFile: { type: Object, default: null },
  initialTab: { type: String, default: 'get_file' },
})

const emit = defineEmits(['update:modelValue'])

const ui = useBuefyUi()
const baseUrl = window.location.origin

const activeTab = ref(props.initialTab || 'get_file')
const contentScrollRef = ref(null)

watch(activeTab, () => {
  nextTick(() => {
    contentScrollRef.value?.scrollTo({ top: 0, behavior: 'smooth' })
  })
})
const snippetMode = ref('sdk')

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      activeTab.value = props.initialTab || 'get_file'
    }
  }
)

watch(
  () => props.initialTab,
  (val) => {
    if (val) {
      activeTab.value = val
    }
  }
)

const snippetModes = [
  { id: 'sdk', label: 'JS SDK' },
  { id: 'js', label: 'JS Fetch' },
  { id: 'curl', label: 'cURL' },
]

const tabsSidebarRef = ref(null)
const canScrollTabsLeft = ref(false)
const canScrollTabsRight = ref(true)

function updateTabScrollState() {
  const el = tabsSidebarRef.value
  if (!el) return
  canScrollTabsLeft.value = el.scrollLeft > 2
  canScrollTabsRight.value = el.scrollLeft + el.clientWidth < el.scrollWidth - 2
}

function scrollMobileTabs(delta) {
  const el = tabsSidebarRef.value
  if (!el) return
  el.scrollBy({ left: delta, behavior: 'smooth' })
  setTimeout(updateTabScrollState, 220)
}

function onMobileTabsWheel(e) {
  const el = e.currentTarget
  if (!el || el.scrollWidth <= el.clientWidth) return
  if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
    el.scrollLeft += e.deltaY
    e.preventDefault()
    updateTabScrollState()
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) nextTick(() => setTimeout(updateTabScrollState, 80))
  }
)

const endpointTabs = [
  { id: 'get_file', label: 'GET File URL', icon: 'fa-solid fa-link', color: 'text-emerald' },
  { id: 'upload', label: 'POST Upload File', icon: 'fa-solid fa-cloud-arrow-up', color: 'text-cyan' },
  { id: 'list', label: 'GET List Files', icon: 'fa-solid fa-list', color: 'has-text-grey-light' },
  { id: 'delete_file', label: 'DELETE File', icon: 'fa-solid fa-trash', color: 'text-rose' },
  { id: 'create_bucket', label: 'POST Create Bucket', icon: 'fa-solid fa-folder-plus', color: 'text-amber' },
  { id: 'delete_bucket', label: 'DELETE Bucket', icon: 'fa-solid fa-folder-minus', color: 'text-rose' },
]

const effectiveBucket = computed(() => {
  if (props.sampleFile?.collection) return props.sampleFile.collection
  if (props.sampleFile?.bucket) return props.sampleFile.bucket
  if (props.bucket && props.bucket !== '__all__') return props.bucket
  return 'avatars'
})

const effectiveFilename = computed(() => {
  return props.sampleFile?.file_name || props.sampleFile?.name || 'photo.png'
})

const currentDoc = computed(() => {
  const b = effectiveBucket.value
  const f = effectiveFilename.value
  const filePath = `/api/storage/${b}/${f}`
  const fullFileUrl = `${baseUrl}${filePath}`

  const docsMap = {
    get_file: {
      title: `Get Public File URL (${b})`,
      desc: `Serve or download a stored file directly from bucket "${b}". Publicly accessible without an auth header.`,
      method: 'GET',
      badgeClass: 'padi-badge-emerald',
      path: filePath,
      statusCode: '200 OK (Binary / Inline)',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\n// 1. Inline preview URL (e.g. for <img src="...">)\nconst url = padi.storage.getUrl('${b}', '${f}');\nconsole.log(url);\n// -> '${fullFileUrl}'\n\n// 2. Force browser download\nconst downloadUrl = padi.storage.getUrl('${b}', '${f}', { download: 1 });`,
      js: `// Direct URL for <img>, <video>, or fetch()\nconst url = '${fullFileUrl}';\n\n// Or force download with ?download=1\nconst downloadUrl = '${fullFileUrl}?download=1';\n\nconst res = await fetch(url);\nconst blob = await res.blob();`,
      curl: `# Preview / fetch file\ncurl -X GET "${fullFileUrl}"\n\n# Download file to disk\ncurl -X GET "${fullFileUrl}?download=1" -o "${f}"`,
      responseJson: JSON.stringify(
        {
          url: fullFileUrl,
          download_url: `${fullFileUrl}?download=1`,
          content_type: props.sampleFile?.mime_type || props.sampleFile?.mime || 'image/png',
          content_disposition: `inline; filename="${f}"`,
          cache_control: 'public, max-age=3600, stale-while-revalidate=86400',
        },
        null,
        2
      ),
    },
    upload: {
      title: `Upload File to Bucket (${b})`,
      desc: `Upload one or more files into bucket "${b}" via multipart/form-data. Requires authentication.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/storage/${b}`,
      statusCode: '200 OK',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\n// Upload file from <input type="file">\nconst uploaded = await padi.storage.upload('${b}', fileInput.files[0]);\nconsole.log(uploaded.url); // Full file URL`,
      js: `const formData = new FormData();\nformData.append('file', fileInput.files[0]);\n\nconst res = await fetch('${baseUrl}/api/storage/${b}', {\n  method: 'POST',\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' },\n  body: formData\n});\nconst data = await res.json();\nconsole.log(data.url);`,
      curl: `curl -X POST "${baseUrl}/api/storage/${b}" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN" \\\n  -F "file=@./${f}"`,
      responseJson: JSON.stringify(
        {
          message: 'File(s) uploaded to storage successfully.',
          bucket: b,
          filename: f,
          original_name: f,
          key: `${b}/${f}`,
          path: filePath,
          url: filePath,
          size: props.sampleFile?.size_bytes || props.sampleFile?.size || 24576,
          mime: props.sampleFile?.mime_type || props.sampleFile?.mime || 'image/png',
        },
        null,
        2
      ),
    },
    list: {
      title: `List Storage Files (${b})`,
      desc: `Retrieve buckets and stored files, optionally filtered by bucket name or search query. Requires authentication.`,
      method: 'GET',
      badgeClass: 'padi-badge-emerald',
      path: `/api/storage?bucket=${b}`,
      statusCode: '200 OK',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\n// List all files in bucket '${b}'\nconst res = await padi.storage.list('${b}');\nconsole.log(res.files, res.buckets);`,
      js: `const res = await fetch('${baseUrl}/api/storage?bucket=${b}', {\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' }\n});\nconst data = await res.json();\nconsole.log(data.files);`,
      curl: `curl -X GET "${baseUrl}/api/storage?bucket=${b}" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN"`,
      responseJson: JSON.stringify(
        {
          total_files: 1,
          total_bytes: props.sampleFile?.size_bytes || props.sampleFile?.size || 24576,
          buckets: [{ name: b, file_count: 1, total_bytes: 24576 }],
          files: [
            {
              name: f,
              bucket: b,
              collection: b,
              record_id: '-',
              key: `${b}/${f}`,
              size: props.sampleFile?.size_bytes || props.sampleFile?.size || 24576,
              mime: props.sampleFile?.mime_type || props.sampleFile?.mime || 'image/png',
              url: filePath,
            },
          ],
        },
        null,
        2
      ),
    },
    delete_file: {
      title: `Delete File from Bucket (${b})`,
      desc: `Permanently delete "${f}" from bucket "${b}". Requires authentication.`,
      method: 'DELETE',
      badgeClass: 'padi-badge-rose',
      path: filePath,
      statusCode: '200 OK',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nawait padi.storage.delete('${b}', '${f}');`,
      js: `const res = await fetch('${fullFileUrl}', {\n  method: 'DELETE',\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' }\n});\nconst data = await res.json();\nconsole.log(data.success);`,
      curl: `curl -X DELETE "${fullFileUrl}" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN"`,
      responseJson: JSON.stringify(
        {
          success: true,
          message: `File '${f}' deleted from bucket '${b}' successfully.`,
        },
        null,
        2
      ),
    },
    create_bucket: {
      title: `Create Storage Bucket (${b})`,
      desc: `Create a new storage bucket directory. Bucket names allow lowercase letters, numbers, dashes, or underscores.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/storage/buckets`,
      statusCode: '201 Created',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst res = await padi.post('/api/storage/buckets', {\n  name: '${b}'\n});\nconsole.log(res);`,
      js: `const res = await fetch('${baseUrl}/api/storage/buckets', {\n  method: 'POST',\n  headers: {\n    'Content-Type': 'application/json',\n    'Authorization': 'Bearer YOUR_JWT_TOKEN'\n  },\n  body: JSON.stringify({ name: '${b}' })\n});\nconst data = await res.json();`,
      curl: `curl -X POST "${baseUrl}/api/storage/buckets" \\\n  -H "Content-Type: application/json" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN" \\\n  -d '{"name":"${b}"}'`,
      responseJson: JSON.stringify(
        {
          success: true,
          message: `Bucket '${b}' created successfully.`,
          bucket: b,
        },
        null,
        2
      ),
    },
    delete_bucket: {
      title: `Delete Storage Bucket (${b})`,
      desc: `Delete bucket "${b}" and all files inside it. Requires authentication.`,
      method: 'DELETE',
      badgeClass: 'padi-badge-rose',
      path: `/api/storage/buckets/${b}`,
      statusCode: '200 OK',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nawait padi.delete('/api/storage/buckets/${b}');`,
      js: `const res = await fetch('${baseUrl}/api/storage/buckets/${b}', {\n  method: 'DELETE',\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' }\n});\nconst data = await res.json();`,
      curl: `curl -X DELETE "${baseUrl}/api/storage/buckets/${b}" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN"`,
      responseJson: JSON.stringify(
        {
          success: true,
          message: `Bucket '${b}' deleted successfully.`,
        },
        null,
        2
      ),
    },
  }

  return docsMap[activeTab.value] || docsMap.get_file
})

const activeSnippetText = computed(() => {
  if (snippetMode.value === 'sdk') return currentDoc.value.sdk
  if (snippetMode.value === 'js') return currentDoc.value.js
  return currentDoc.value.curl
})

async function copyText(str) {
  await copyToClipboard(str)
  ui.notify({ type: 'positive', message: 'Copied to clipboard!' })
}
</script>

<style scoped>
.drawer-main-card {
  width: 1040px;
  max-width: 95vw;
}

.drawer-header-bar {
  height: 56px;
  flex-shrink: 0;
}

.drawer-sub-icon {
  width: 32px;
  height: 32px;
  background-color: rgba(99, 102, 241, 0.16);
  border: 1px solid rgba(99, 102, 241, 0.4);
}

.btn-tab-flat {
  background: transparent;
  border: none;
  padding: 4px 8px;
}

.w-215 {
  width: 215px;
}

.gap-4 {
  gap: 4px;
}

.pad-3 {
  padding: 3px;
}

.border-emerald-glow {
  border-color: rgba(245, 158, 11, 0.35) !important;
}

.tab-btn--active-emerald {
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 700;
  border-radius: 6px;
  border: none;
  background: var(--bulma-primary);
  color: var(--bulma-primary-invert);
}

.tab-btn--inactive {
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 700;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: var(--bulma-text-weak);
}

.badge-chip-10 {
  padding: 2px 8px;
}

.badge-chip-11 {
  padding: 4px 10px;
}

.badge-mini-pad {
  padding: 2px 7px;
}

.code-box-260 {
  max-height: 260px;
}

.code-box-280 {
  max-height: 280px;
}

.no-shrink {
  flex-shrink: 0;
}

.lh-15 {
  line-height: 1.5;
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

.min-w-0 {
  min-width: 0;
}

.min-h-0 {
  min-height: 0;
}

.url-wrap {
  word-break: break-all;
  overflow-wrap: anywhere;
}

.code-wrap {
  white-space: pre-wrap;
  word-break: break-word;
  overflow-wrap: anywhere;
}
</style>
