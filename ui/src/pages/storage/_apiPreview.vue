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
              Storage API &amp; URL Examples
            </div>
            <div class="has-text-grey-light ellipsis text-caption-11">
              Live file URLs, upload endpoints, and SDK / Fetch / cURL snippets for
              <span class="is-family-monospace has-text-primary">{{ effectiveBucket }}</span>.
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
          <div class="is-flex is-flex-direction-column is-flex-wrap-nowrap is-gap-2">
            <!-- Sample Context Bar -->
          <div class="p-2 padi-bg-sub padi-border rounded-borders">
            <div class="columns is-multiline is-variable is-2 is-align-items-flex-end">
              <div class="column is-12 is-5-tablet">
                <label class="is-block has-text-grey has-text-weight-bold text-caption-10 mb-1">
                  Bucket
                </label>
                <div class="is-flex is-flex-wrap-nowrap is-gap-1">
                  <input
                    v-model="sampleBucket"
                    type="text"
                    placeholder="avatar"
                    class="input is-small is-flex-grow-1 is-family-monospace rounded-borders text-caption-11"
                  />
                  <select
                    v-if="storage.buckets.length > 0"
                    :value="storage.buckets.some((b) => b.name === sampleBucket) ? sampleBucket : ''"
                    class="input is-small is-family-monospace rounded-borders text-caption-11 w-110"
                    @change="onBucketPick($event.target.value)"
                  >
                    <option value="" disabled>Pick...</option>
                    <option v-for="b in storage.buckets" :key="b.name" :value="b.name">
                      {{ b.name }}
                    </option>
                  </select>
                </div>
              </div>

              <div class="column is-12 is-7-tablet">
                <label class="is-block has-text-grey has-text-weight-bold text-caption-10 mb-1">
                  Filename
                </label>
                <input
                  v-model="sampleFilename"
                  type="text"
                  placeholder="example.png"
                  class="input is-small is-fullwidth is-family-monospace rounded-borders text-caption-11"
                />
              </div>
            </div>
          </div>

          <!-- Endpoint Title & Description -->
          <div class="pb-2 padi-border-b">
            <div class="is-size-6 has-text-weight-bold">
              {{ activeTab === 'access_rules' ? `Access Rules (${effectiveBucket})` : currentDoc.title }}
            </div>
            <div class="has-text-grey-light text-caption-11 mt-1">
              {{
                activeTab === 'access_rules'
                  ? 'Configure per-bucket access rules for viewing, uploading, listing, and deleting files.'
                  : currentDoc.desc
              }}
            </div>
          </div>

          <!-- Access Rules Settings Panel -->
          <template v-if="activeTab === 'access_rules'">
            <div class="is-flex is-flex-direction-column is-flex-wrap-nowrap is-gap-2">
              <div
                v-for="ruleItem in ruleFields"
                :key="ruleItem.key"
                class="p-4 padi-bg-sub padi-border rounded-borders is-gap-1"
              >
                <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1">
                  <div>
                    <div class="is-size-7 has-text-weight-bold">{{ ruleItem.label }}</div>
                    <div class="text-caption-10 is-family-monospace has-text-grey">{{ ruleItem.endpoint }}</div>
                  </div>
                  <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                    <button
                      type="button"
                      class="is-clickable rounded-borders px-1 text-caption-10 is-family-monospace"
                      :class="bucketRules[ruleItem.key] === 'public' ? 'tag is-primary is-light' : 'tag is-light'"
                      @click="bucketRules[ruleItem.key] = 'public'"
                    >
                      Public
                    </button>
                    <button
                      type="button"
                      class="is-clickable rounded-borders px-1 text-caption-10 is-family-monospace"
                      :class="bucketRules[ruleItem.key] === '@request.auth.id != &quot;&quot;' ? 'tag is-info is-light' : 'tag is-light'"
                      @click="bucketRules[ruleItem.key] = '@request.auth.id != &quot;&quot;'"
                    >
                      Require Auth
                    </button>
                    <button
                      type="button"
                      class="is-clickable rounded-borders px-1 text-caption-10 is-family-monospace"
                      :class="bucketRules[ruleItem.key] === 'admin' ? 'tag is-warning is-light' : 'tag is-light'"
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
                  class="input is-small is-fullwidth is-family-monospace rounded-borders px-2 text-caption-11"
                />
              </div>

              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pt-1">
                <span class="text-caption-11 has-text-grey-light">
                  Custom expressions supported, e.g. <code class="has-text-info">@request.auth.role = "staff"</code>
                </span>
                <button
                  type="button"
                  class="button is-primary is-small rounded-borders px-4 py-1 is-size-7"
                  :disabled="savingRules"
                  @click="saveBucketRules"
                >
                  <i class="fa-solid fa-floppy-disk mr-1"></i>
                  <span>{{ savingRules ? 'Saving...' : 'Save Access Rules' }}</span>
                </button>
              </div>
            </div>
          </template>

          <template v-else>
          <!-- Method & URL Bar -->
          <div
            class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-2 p-2 padi-bg-sub padi-border is-family-monospace rounded-borders"
          >
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-2 min-width-0">
              <span :class="currentDoc.badgeClass" class="tag is-family-monospace is-flex-shrink-0">
                {{ currentDoc.method }}
              </span>
              <span class="has-text-weight-bold url-wrap is-size-7">
                {{ currentDoc.path }}
              </span>
            </div>
            <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0">
              <button
                type="button"
                class="button is-dark is-outlined is-small"
                @click="copyText(currentDoc.path)"
              >
                <i class="fa-regular fa-copy mr-1"></i>
                <span>Copy Path</span>
              </button>
              <button
                type="button"
                class="button is-primary is-small"
                @click="copyText(baseUrl + currentDoc.path)"
              >
                <i class="fa-solid fa-link mr-1"></i>
                <span>Copy URL</span>
              </button>
            </div>
          </div>

          <!-- 1. Request Code Snippet (JS SDK / JS Fetch / cURL) -->
          <div>
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1 mb-2">
              <div class="is-flex is-align-items-center padi-bg-sub padi-border rounded-borders p-1 is-gap-1">
                <button
                  v-for="mode in snippetModes"
                  :key="mode.id"
                  type="button"
                  class="button is-small"
                  :class="snippetMode === mode.id ? 'is-primary' : 'is-ghost'"
                  @click="snippetMode = mode.id"
                >
                  {{ mode.label }}
                </button>
              </div>

              <button
                type="button"
                class="button is-dark is-outlined is-small"
                @click="copyText(activeSnippetText)"
              >
                <i class="fa-regular fa-copy mr-1"></i>
                <span>Copy Snippet</span>
              </button>
            </div>

            <pre
              class="p-3 padi-bg-code padi-border is-family-monospace has-text-white overflow-auto my-0 code-box-260 code-wrap rounded-borders is-size-7"
            >{{ activeSnippetText }}</pre>
          </div>

          <!-- 2. Response Preview -->
          <div>
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1 mb-2">
              <div
                class="is-flex is-align-items-center is-gap-1 has-text-info has-text-weight-bold is-uppercase is-size-7"
              >
                <i class="fa-solid fa-code"></i>
                <span>{{ currentDoc.responseLabel || 'JSON Response (Padi Framework)' }}</span>
              </div>
              <div class="is-flex is-align-items-center is-gap-1">
                <span class="is-family-monospace has-text-grey-light has-text-weight-bold is-size-7">
                  {{ currentDoc.statusCode }}
                </span>
                <button
                  type="button"
                  class="button is-dark is-outlined is-small"
                  @click="copyText(currentDoc.responseJson)"
                >
                  <i class="fa-regular fa-copy mr-1"></i>
                  <span>Copy</span>
                </button>
              </div>
            </div>

            <pre
              class="p-3 padi-bg-code padi-border is-family-monospace has-text-info overflow-auto my-0 code-box-220 code-wrap rounded-borders is-size-7"
            >{{ currentDoc.responseJson }}</pre>
          </div>
          </template>
          </div>
        </div>
      </div>

      <!-- ================= DRAWER FOOTER ================= -->
      <footer class="is-flex is-justify-content-flex-end px-4 py-2 padi-border-t padi-bg-base is-flex-shrink-0">
        <button type="button" class="button is-dark is-outlined is-small" @click="emit('update:modelValue', false)">
          Close
        </button>
      </footer>
    </div>
  </b-modal>
</template>

<script setup>
import { ref, computed, watch, nextTick } from 'vue'
import { useBuefyUi, copyToClipboard } from '@/utils/buefyUi'
import { useStorageStore } from '../../stores/storage'
import { apiFetch } from '../../utils/api'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  initialFile: { type: Object, default: null },
  initialTab: { type: String, default: 'get_file' },
})

const emit = defineEmits(['update:modelValue'])

const storage = useStorageStore()
const ui = useBuefyUi()

const baseUrl = window.location.origin

const activeTab = ref('get_file')
const contentScrollRef = ref(null)

watch(activeTab, () => {
  nextTick(() => {
    contentScrollRef.value?.scrollTo({ top: 0, behavior: 'smooth' })
  })
})
const snippetMode = ref('sdk')
const sampleBucket = ref('avatar')
const sampleFilename = ref('example.png')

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
    ui.notify({ type: 'positive', message: `Access rules saved for bucket "${bucket}"` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to save access rules' })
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
    return
  }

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

  const filePath = `/api/storage/${encBucket}/${encFile}`
  const sdkGetUrlCall = `padi.storage.getUrl('${bucket}', '${filename}')`
  const sdkDownloadCall = `padi.storage.getUrl('${bucket}', '${filename}', { download: 1 })`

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
  ui.notify({ type: 'positive', message: 'Disalin ke clipboard!' })
}
</script>

<style scoped>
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
  border-color: rgba(245, 158, 11, 0.35) !important;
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

