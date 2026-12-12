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
              Storage API &amp; URL Examples
            </div>
            <div class="text-padi-muted ellipsis text-caption-11">
              Live file URLs, upload endpoints, and SDK / Fetch / cURL snippets for
              <span class="font-mono text-emerald">{{ effectiveBucket }}</span>.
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
          <div class="column no-wrap q-gutter-y-md">
            <!-- Sample Context Bar -->
          <div class="q-pa-sm padi-bg-sub padi-border rounded-borders">
            <div class="row q-col-gutter-sm items-end">
              <div class="col-12 col-sm-5">
                <label class="block text-padi-dim text-weight-bold text-caption-10 q-mb-xs">
                  Bucket
                </label>
                <div class="row no-wrap q-gutter-x-xs">
                  <input
                    v-model="sampleBucket"
                    type="text"
                    placeholder="avatar"
                    class="padi-input col font-mono rounded-borders text-caption-11"
                  />
                  <select
                    v-if="storage.buckets.length > 0"
                    :value="storage.buckets.some((b) => b.name === sampleBucket) ? sampleBucket : ''"
                    class="padi-select font-mono rounded-borders text-caption-11 w-110"
                    @change="onBucketPick($event.target.value)"
                  >
                    <option value="" disabled>Pick...</option>
                    <option v-for="b in storage.buckets" :key="b.name" :value="b.name">
                      {{ b.name }}
                    </option>
                  </select>
                </div>
              </div>

              <div class="col-12 col-sm-7">
                <label class="block text-padi-dim text-weight-bold text-caption-10 q-mb-xs">
                  Filename
                  <span v-if="isRecordFile && sampleRecordId" class="text-cyan font-mono">
                    (record: {{ sampleRecordId }})
                  </span>
                </label>
                <input
                  v-model="sampleFilename"
                  type="text"
                  placeholder="example.png"
                  class="padi-input full-width font-mono rounded-borders text-caption-11"
                />
              </div>
            </div>
          </div>

          <!-- Endpoint Title & Description -->
          <div class="q-pb-sm padi-border-b">
            <div class="text-subtitle2 text-weight-bolder text-padi-main">
              {{ activeTab === 'access_rules' ? `Access Rules (${effectiveBucket})` : currentDoc.title }}
            </div>
            <div class="text-padi-muted text-caption-11 q-mt-xs">
              {{
                activeTab === 'access_rules'
                  ? 'Configure per-bucket access rules for viewing, uploading, listing, and deleting files.'
                  : currentDoc.desc
              }}
            </div>
          </div>

          <!-- Access Rules Settings Panel -->
          <template v-if="activeTab === 'access_rules'">
            <div class="column no-wrap q-gutter-y-md">
              <div
                v-for="ruleItem in ruleFields"
                :key="ruleItem.key"
                class="q-pa-md padi-bg-sub padi-border rounded-borders q-gutter-y-xs"
              >
                <div class="row wrap items-center justify-between q-gutter-xs">
                  <div>
                    <div class="text-caption text-weight-bold text-padi-main">{{ ruleItem.label }}</div>
                    <div class="text-caption-10 font-mono text-padi-dim">{{ ruleItem.endpoint }}</div>
                  </div>
                  <div class="row items-center q-gutter-x-xs">
                    <button
                      type="button"
                      class="cursor-pointer rounded-borders q-px-xs text-caption-10 font-mono"
                      :class="bucketRules[ruleItem.key] === 'public' ? 'padi-badge-emerald' : 'padi-badge-slate'"
                      @click="bucketRules[ruleItem.key] = 'public'"
                    >
                      Public
                    </button>
                    <button
                      type="button"
                      class="cursor-pointer rounded-borders q-px-xs text-caption-10 font-mono"
                      :class="
                        bucketRules[ruleItem.key] === '@request.auth.id != &quot;&quot;'
                          ? 'padi-badge-cyan'
                          : 'padi-badge-slate'
                      "
                      @click="bucketRules[ruleItem.key] = '@request.auth.id != &quot;&quot;'"
                    >
                      Require Auth
                    </button>
                    <button
                      type="button"
                      class="cursor-pointer rounded-borders q-px-xs text-caption-10 font-mono"
                      :class="bucketRules[ruleItem.key] === 'admin' ? 'padi-badge-amber' : 'padi-badge-slate'"
                      @click="bucketRules[ruleItem.key] = 'admin'"
                    >
                      Admin Only
                    </button>
                  </div>
                </div>
                <input
                  v-model="bucketRules[ruleItem.key]"
                  type="text"
                  :placeholder="ruleItem.placeholder"
                  class="padi-input full-width font-mono rounded-borders q-px-sm text-caption-11"
                />
              </div>

              <div class="row items-center justify-between q-pt-xs">
                <span class="text-caption-11 text-padi-muted">
                  Custom expressions supported, e.g. <code class="text-cyan">@request.auth.role = "staff"</code>
                </span>
                <button
                  type="button"
                  class="padi-btn-emerald rounded-borders q-px-md q-py-xs text-caption"
                  :disabled="savingRules"
                  @click="saveBucketRules"
                >
                  <i class="fa-solid fa-floppy-disk q-mr-xs"></i>
                  <span>{{ savingRules ? 'Saving...' : 'Save Access Rules' }}</span>
                </button>
              </div>
            </div>
          </template>

          <template v-else>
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
            <div class="row wrap items-center justify-between q-gutter-xs q-mb-xs">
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

          <!-- 2. Response Preview -->
          <div>
            <div class="row wrap items-center justify-between q-gutter-xs q-mb-xs">
              <div
                class="row items-center q-gutter-x-xs text-cyan text-weight-bolder text-uppercase text-caption-11"
              >
                <i class="fa-solid fa-code text-caption-10"></i>
                <span>{{ currentDoc.responseLabel || 'JSON Response (Padi Framework)' }}</span>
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
              class="q-pa-md padi-bg-code padi-border font-mono text-cyan overflow-auto q-my-none code-box-220 code-wrap rounded-borders text-caption-11 lh-15"
            >{{ currentDoc.responseJson }}</pre>
          </div>
          </template>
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
import { useStorageStore } from '../../stores/storage'
import { apiFetch } from '../../utils/api'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  initialFile: { type: Object, default: null },
  initialTab: { type: String, default: 'get_file' },
})

const emit = defineEmits(['update:modelValue'])

const storage = useStorageStore()
const $q = useQuasar()

const baseUrl = window.location.origin

const activeTab = ref('get_file')
const snippetMode = ref('sdk')
const sampleBucket = ref('avatar')
const sampleFilename = ref('example.png')
const sampleRecordId = ref('')
const isRecordFile = ref(false)

const snippetModes = [
  { id: 'sdk', label: 'JS SDK' },
  { id: 'js', label: 'JS Fetch' },
  { id: 'curl', label: 'cURL' },
]

const endpointTabs = [
  { id: 'get_file', label: 'Get / View File URL', icon: 'fa-solid fa-link', color: 'text-emerald' },
  { id: 'upload', label: 'Upload File', icon: 'fa-solid fa-cloud-arrow-up', color: 'text-cyan' },
  { id: 'list', label: 'List Storage & Buckets', icon: 'fa-solid fa-folder-tree', color: 'text-emerald' },
  { id: 'delete_file', label: 'Delete File', icon: 'fa-solid fa-trash-can', color: 'text-rose' },
  { id: 'create_bucket', label: 'Create Bucket', icon: 'fa-solid fa-folder-plus', color: 'text-indigo' },
  { id: 'delete_bucket', label: 'Delete Bucket', icon: 'fa-solid fa-folder-minus', color: 'text-rose' },
  { id: 'access_rules', label: 'Access Rules', icon: 'fa-solid fa-shield-halved', color: 'text-indigo' },
]

const defaultBucketRules = () => ({
  view: 'public',
  upload: '@request.auth.id != ""',
  list: '@request.auth.id != ""',
  delete: '@request.auth.id != ""',
})

const ruleFields = [
  {
    key: 'view',
    label: 'View / Download File',
    endpoint: 'GET /api/storage/{bucket}/{filename}',
    placeholder: 'public',
  },
  {
    key: 'upload',
    label: 'Upload File',
    endpoint: 'POST /api/storage/{bucket}',
    placeholder: '@request.auth.id != ""',
  },
  {
    key: 'list',
    label: 'List Bucket Files',
    endpoint: 'GET /api/storage?bucket={bucket}',
    placeholder: '@request.auth.id != ""',
  },
  {
    key: 'delete',
    label: 'Delete File',
    endpoint: 'DELETE /api/storage/{bucket}/{filename}',
    placeholder: '@request.auth.id != ""',
  },
]

const allStorageRules = ref({})
const bucketRules = ref(defaultBucketRules())
const savingRules = ref(false)

function syncBucketRulesForm() {
  const bucket = (sampleBucket.value || 'avatar').trim() || 'avatar'
  const saved = allStorageRules.value?.[bucket] || {}
  bucketRules.value = {
    ...defaultBucketRules(),
    ...saved,
  }
}

async function fetchStorageRules() {
  try {
    const res = await apiFetch('/api/settings')
    allStorageRules.value = res?.storage_rules && typeof res.storage_rules === 'object' ? res.storage_rules : {}
    syncBucketRulesForm()
  } catch {
    syncBucketRulesForm()
  }
}

async function saveBucketRules() {
  savingRules.value = true
  try {
    const bucket = (sampleBucket.value || 'avatar').trim() || 'avatar'
    const current = await apiFetch('/api/settings')
    const existingRules =
      current?.storage_rules && typeof current.storage_rules === 'object' ? current.storage_rules : {}
    const nextRules = {
      ...existingRules,
      [bucket]: {
        view: (bucketRules.value.view || 'public').trim(),
        upload: (bucketRules.value.upload || '@request.auth.id != ""').trim(),
        list: (bucketRules.value.list || '@request.auth.id != ""').trim(),
        delete: (bucketRules.value.delete || '@request.auth.id != ""').trim(),
      },
    }
    await apiFetch('/api/settings', {
      method: 'POST',
      body: {
        ...current,
        storage_rules: nextRules,
      },
    })
    allStorageRules.value = nextRules
    $q.notify({ type: 'positive', message: `Access rules saved for bucket "${bucket}"` })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to save access rules' })
  } finally {
    savingRules.value = false
  }
}

function initContext() {
  activeTab.value = props.initialTab || 'get_file'

  if (props.initialFile) {
    const f = props.initialFile
    sampleBucket.value = f.collection || f.bucket || 'avatar'
    sampleFilename.value = f.file_name || f.name || 'example.png'
    const recId = f.record_id && f.record_id !== '-' ? f.record_id : ''
    sampleRecordId.value = recId
    isRecordFile.value = Boolean(f.url?.startsWith('/api/files/') && recId)
    return
  }

  isRecordFile.value = false
  sampleRecordId.value = ''

  const pickedBucket =
    storage.selectedBucket !== '__all__'
      ? storage.selectedBucket
      : storage.buckets[0]?.name || 'avatar'
  sampleBucket.value = pickedBucket

  const firstFile =
    storage.files.find((f) => (f.collection || f.bucket) === pickedBucket) || storage.files[0]
  sampleFilename.value = firstFile?.file_name || firstFile?.name || 'example.png'
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      initContext()
      fetchStorageRules()
    }
  }
)

watch(sampleBucket, () => {
  syncBucketRulesForm()
})

watch(
  () => props.initialFile,
  () => {
    if (props.modelValue) initContext()
  }
)

function onBucketPick(bucketName) {
  if (!bucketName) return
  sampleBucket.value = bucketName
  isRecordFile.value = false
  sampleRecordId.value = ''
  const match = storage.files.find((f) => (f.collection || f.bucket) === bucketName)
  if (match) {
    sampleFilename.value = match.file_name || match.name || 'example.png'
  }
}

const effectiveBucket = computed(() => sampleBucket.value.trim() || 'avatar')
const effectiveFilename = computed(() => sampleFilename.value.trim() || 'example.png')

const currentDoc = computed(() => {
  const bucket = effectiveBucket.value
  const filename = effectiveFilename.value
  const encBucket = encodeURIComponent(bucket)
  const encFile = encodeURIComponent(filename)
  const recId = sampleRecordId.value.trim()
  const useRecordPath = isRecordFile.value && recId

  const filePath = useRecordPath
    ? `/api/files/${encBucket}/${encodeURIComponent(recId)}/${encFile}`
    : `/api/storage/${encBucket}/${encFile}`

  const sdkGetUrlCall = useRecordPath
    ? `padi.storage.getUrl('${bucket}', '${recId}', '${filename}')`
    : `padi.storage.getUrl('${bucket}', '${filename}')`

  const sdkDownloadCall = useRecordPath
    ? `padi.storage.getUrl('${bucket}', '${recId}', '${filename}', { download: 1 })`
    : `padi.storage.getUrl('${bucket}', '${filename}', { download: 1 })`

  const docsMap = {
    get_file: {
      title: `Get / View File URL (${bucket})`,
      desc: `Serve or download a stored file inline, or force attachment download with ?download=1.`,
      method: 'GET',
      badgeClass: 'padi-badge-emerald',
      path: filePath,
      statusCode: '200 OK',
      responseLabel: 'Response / Usage Example',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\n// 1. Build public/inline file URL\nconst url = ${sdkGetUrlCall};\nconsole.log(url);\n\n// 2. Force download URL (?download=1)\nconst downloadUrl = ${sdkDownloadCall};\nconsole.log(downloadUrl);`,
      js: `// Direct URL (for <img src>, <a href>, or fetch)\nconst fileUrl = '${baseUrl}${filePath}';\n\nconst res = await fetch(fileUrl);\nconst blob = await res.blob();\nconsole.log(blob.type, blob.size);`,
      curl: `curl -X GET "${baseUrl}${filePath}" --output "${filename}"`,
      responseJson: JSON.stringify(
        {
          url: `${baseUrl}${filePath}`,
          download_url: `${baseUrl}${filePath}?download=1`,
          content_disposition: `inline; filename="${filename}"`,
        },
        null,
        2
      ),
    },
    upload: {
      title: `Upload File to Bucket (${bucket})`,
      desc: `Upload one or more files via multipart/form-data to bucket '${bucket}' and receive the public/relative URL.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/storage/${encBucket}`,
      statusCode: '200 OK',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\n// Upload file from <input type="file">\nconst uploaded = await padi.storage.upload('${bucket}', fileInput.files[0]);\nconsole.log('File URL:', uploaded.url);`,
      js: `const formData = new FormData();\nformData.append('file', fileInput.files[0]);\n\nconst res = await fetch('${baseUrl}/api/storage/${encBucket}', {\n  method: 'POST',\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' },\n  body: formData\n});\nconst data = await res.json();\nconsole.log(data.url);`,
      curl: `curl -X POST "${baseUrl}/api/storage/${encBucket}" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN" \\\n  -F "file=@./${filename}"`,
      responseJson: JSON.stringify(
        {
          message: 'File(s) uploaded to storage successfully.',
          bucket,
          filename,
          key: `${bucket}/${filename}`,
          path: `/api/storage/${encBucket}/${encFile}`,
          url: `/api/storage/${encBucket}/${encFile}`,
          size: 24576,
          mime: 'image/png',
        },
        null,
        2
      ),
    },
    list: {
      title: `List Storage Buckets & Files (${bucket})`,
      desc: `List all buckets and stored files, optionally filtered by bucket name and search query.`,
      method: 'GET',
      badgeClass: 'padi-badge-emerald',
      path: `/api/storage?bucket=${encBucket}`,
      statusCode: '200 OK',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst res = await padi.storage.list('${bucket}');\nconsole.log(res.buckets, res.files);`,
      js: `const res = await fetch('${baseUrl}/api/storage?bucket=${encBucket}', {\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' }\n});\nconst { buckets, files, total_files, total_bytes } = await res.json();\nconsole.log(buckets, files);`,
      curl: `curl -X GET "${baseUrl}/api/storage?bucket=${encBucket}" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN"`,
      responseJson: JSON.stringify(
        {
          total_files: 1,
          total_bytes: 24576,
          buckets: [{ name: bucket, file_count: 1, total_bytes: 24576 }],
          files: [
            {
              name: filename,
              bucket,
              key: `${bucket}/${filename}`,
              size: 24576,
              mime: 'image/png',
              url: `/api/storage/${encBucket}/${encFile}`,
            },
          ],
        },
        null,
        2
      ),
    },
    delete_file: {
      title: `Delete File from Bucket (${bucket})`,
      desc: `Permanently delete '${filename}' from storage bucket '${bucket}'.`,
      method: 'DELETE',
      badgeClass: 'padi-badge-rose',
      path: `/api/storage/${encBucket}/${encFile}`,
      statusCode: '200 OK',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nawait padi.storage.delete('${bucket}', '${filename}');`,
      js: `const res = await fetch('${baseUrl}/api/storage/${encBucket}/${encFile}', {\n  method: 'DELETE',\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' }\n});\nconst data = await res.json();`,
      curl: `curl -X DELETE "${baseUrl}/api/storage/${encBucket}/${encFile}" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN"`,
      responseJson: JSON.stringify(
        {
          success: true,
          message: `File '${filename}' deleted from bucket '${bucket}' successfully.`,
        },
        null,
        2
      ),
    },
    create_bucket: {
      title: `Create Storage Bucket (${bucket})`,
      desc: `Create a new storage bucket directory on the server.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/storage/buckets`,
      statusCode: '201 Created',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst res = await padi.post('/api/storage/buckets', {\n  name: '${bucket}'\n});\nconsole.log(res);`,
      js: `const res = await fetch('${baseUrl}/api/storage/buckets', {\n  method: 'POST',\n  headers: {\n    'Content-Type': 'application/json',\n    'Authorization': 'Bearer YOUR_JWT_TOKEN'\n  },\n  body: JSON.stringify({ name: '${bucket}' })\n});\nconst data = await res.json();`,
      curl: `curl -X POST "${baseUrl}/api/storage/buckets" \\\n  -H "Content-Type: application/json" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN" \\\n  -d '{"name":"${bucket}"}'`,
      responseJson: JSON.stringify(
        {
          success: true,
          message: `Bucket '${bucket}' created successfully.`,
          bucket,
        },
        null,
        2
      ),
    },
    delete_bucket: {
      title: `Delete Storage Bucket (${bucket})`,
      desc: `Permanently delete bucket '${bucket}' and all files inside it.`,
      method: 'DELETE',
      badgeClass: 'padi-badge-rose',
      path: `/api/storage/buckets/${encBucket}`,
      statusCode: '200 OK',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nawait padi.delete('/api/storage/buckets/${encBucket}');`,
      js: `const res = await fetch('${baseUrl}/api/storage/buckets/${encBucket}', {\n  method: 'DELETE',\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' }\n});\nconst data = await res.json();`,
      curl: `curl -X DELETE "${baseUrl}/api/storage/buckets/${encBucket}" \\\n  -H "Authorization: Bearer YOUR_JWT_TOKEN"`,
      responseJson: JSON.stringify(
        {
          success: true,
          message: `Bucket '${bucket}' deleted successfully.`,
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
  $q.notify({ type: 'positive', message: 'Disalin ke clipboard!' })
}
</script>

<style scoped lang="scss">
.drawer-main-card {
  width: 960px;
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

.w-215 {
  width: 215px;
}

.w-110 {
  width: 110px;
}

.pad-3 {
  padding: 3px;
}

.gap-4 {
  gap: 4px;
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

.border-emerald-glow {
  border-color: rgba(16, 185, 129, 0.35) !important;
}

.badge-chip-11 {
  padding: 4px 11px;
}

.badge-chip-10 {
  padding: 3px 10px;
}

.badge-mini-pad {
  padding: 2px 8px;
}

.code-box-260 {
  max-height: 280px;
}

.code-box-220 {
  max-height: 220px;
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

