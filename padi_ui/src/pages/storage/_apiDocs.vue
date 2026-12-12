<template>
  <q-dialog
    :model-value="modelValue"
    position="right"
    full-height
    @update:model-value="emit('update:modelValue', $event)"
  >
    <q-card class="padi-drawer-card column full-height no-wrap drawer-main-card">
      <!-- ================= DRAWER HEADER ================= -->
      <div
        class="row items-center justify-between q-px-md padi-border-b padi-bg-surface drawer-header-bar"
      >
        <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
          <div class="row items-center justify-center shrink-0 drawer-sub-icon rounded-borders">
            <i class="fa-solid fa-code text-body2"></i>
          </div>
          <div class="ellipsis">
            <div class="text-weight-bolder text-padi-main ellipsis text-subtitle2">
              Storage API &amp; URLs:
              <span class="font-mono text-emerald">{{ effectiveBucket }}</span>
            </div>
            <div class="text-padi-muted ellipsis text-caption-11">
              Live REST endpoints, public file URLs, and SDK/cURL snippets.
            </div>
          </div>
        </div>

        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <!-- ================= DRAWER BODY: LEFT TABS + RIGHT CONTENT ================= -->
      <div class="col row no-wrap overflow-hidden">
        <!-- Left Sidebar Tabs -->
        <aside
          class="padi-bg-sub padi-border-r column no-wrap overflow-auto q-pa-sm shrink-0 w-215 gap-4"
        >
          <div
            class="q-px-xs q-pt-xs q-pb-xs text-padi-dim text-weight-bolder text-uppercase text-caption-10 tracking-wide"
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

        <!-- Right Content Area -->
        <div class="col scroll-y q-pa-lg padi-bg-surface q-pb-xl min-w-0 min-h-0">
          <div class="column no-wrap q-gutter-y-lg">
            <div>
              <div class="text-subtitle2 text-weight-bolder text-padi-main">
                {{ currentDoc.title }}
              </div>
              <div class="text-padi-muted text-caption">
                {{ currentDoc.desc }}
              </div>
            </div>

            <!-- Method & URL Bar -->
            <div
              class="row wrap items-center justify-between q-gutter-sm q-pa-sm padi-bg-sub padi-border font-mono rounded-borders border-emerald-glow"
            >
              <div class="row wrap items-center q-gutter-x-sm min-w-0">
                <span :class="currentDoc.badgeClass" class="badge-chip-10 rounded-borders text-caption-10 shrink-0">
                  {{ currentDoc.method }}
                </span>
                <span class="text-white text-weight-bold url-wrap text-caption">
                  {{ currentDoc.path }}
                </span>
              </div>
              <div class="row items-center no-wrap q-gutter-x-xs shrink-0">
                <button
                  type="button"
                  class="padi-btn-outline badge-chip-11 rounded-borders text-caption-11"
                  @click="copyText(currentDoc.path)"
                >
                  <i class="fa-regular fa-copy text-caption-10"></i>
                  <span>Copy Path</span>
                </button>
                <button
                  type="button"
                  class="padi-btn-emerald badge-chip-11 rounded-borders text-caption-11"
                  @click="copyText(baseUrl + currentDoc.path)"
                >
                  <i class="fa-solid fa-link text-caption-10"></i>
                  <span>Copy URL</span>
                </button>
              </div>
            </div>

            <!-- 1. Request Code Snippet (JS SDK / JS Fetch / cURL) -->
            <div>
              <div class="row items-center justify-between q-mb-xs">
                <div class="row items-center padi-bg-sub padi-border rounded-borders pad-3 gap-4">
                  <button
                    v-for="mode in snippetModes"
                    :key="mode.id"
                    type="button"
                    class="cursor-pointer"
                    :class="snippetMode === mode.id ? 'tab-btn--active-emerald' : 'tab-btn--inactive'"
                    @click="snippetMode = mode.id"
                  >
                    {{ mode.label }}
                  </button>
                </div>

                <button
                  type="button"
                  class="padi-btn-outline badge-chip-10 rounded-borders text-caption-10"
                  @click="copyText(activeSnippetText)"
                >
                  <i class="fa-regular fa-copy text-caption-9"></i>
                  <span>Copy Snippet</span>
                </button>
              </div>

              <pre
                class="q-pa-md padi-bg-code padi-border font-mono text-emerald overflow-auto q-my-none code-box-260 code-wrap rounded-borders text-caption-11 lh-15"
              >{{ activeSnippetText }}</pre>
            </div>

            <!-- 2. Response Preview (Padi Framework) -->
            <div>
              <div class="row items-center justify-between q-mb-xs">
                <div class="row items-center q-gutter-x-xs text-cyan text-weight-bolder text-uppercase text-caption-11">
                  <i class="fa-solid fa-code text-caption-10"></i>
                  <span>Response Preview (Padi Framework)</span>
                </div>
                <div class="row items-center q-gutter-x-xs">
                  <span class="font-mono text-padi-muted text-weight-bold text-caption-10">
                    {{ currentDoc.statusCode }}
                  </span>
                  <button
                    type="button"
                    class="padi-btn-outline badge-mini-pad rounded-borders text-caption-10"
                    @click="copyText(currentDoc.responseJson)"
                  >
                    <i class="fa-regular fa-copy text-caption-9"></i>
                    <span>Copy</span>
                  </button>
                </div>
              </div>

              <pre
                class="q-pa-md padi-bg-code padi-border font-mono text-cyan overflow-auto q-my-none code-box-280 code-wrap rounded-borders text-caption-11 lh-15"
              >{{ currentDoc.responseJson }}</pre>
            </div>
          </div>
        </div>
      </div>

      <!-- ================= DRAWER FOOTER ================= -->
      <div class="row justify-end q-px-lg q-py-sm padi-border-t padi-bg-base no-shrink">
        <button type="button" class="padi-btn-outline" @click="emit('update:modelValue', false)">
          Close
        </button>
      </div>
    </q-card>
  </q-dialog>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useQuasar, copyToClipboard } from 'quasar'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  bucket: { type: String, default: 'avatars' },
  sampleFile: { type: Object, default: null },
  initialTab: { type: String, default: 'get_file' },
})

const emit = defineEmits(['update:modelValue'])

const $q = useQuasar()
const baseUrl = window.location.origin

const activeTab = ref(props.initialTab || 'get_file')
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

const endpointTabs = [
  { id: 'get_file', label: 'GET File URL', icon: 'fa-solid fa-link', color: 'text-emerald' },
  { id: 'upload', label: 'POST Upload File', icon: 'fa-solid fa-cloud-arrow-up', color: 'text-cyan' },
  { id: 'list', label: 'GET List Files', icon: 'fa-solid fa-list', color: 'text-padi-muted' },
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
  $q.notify({ type: 'positive', message: 'Copied to clipboard!' })
}
</script>

<style scoped lang="scss">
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
  border-color: rgba(16, 185, 129, 0.35) !important;
}

.tab-btn--active-emerald {
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 700;
  border-radius: 6px;
  border: none;
  background: #059669;
  color: #ffffff;
}

.tab-btn--inactive {
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 700;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: #94a3b8;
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
