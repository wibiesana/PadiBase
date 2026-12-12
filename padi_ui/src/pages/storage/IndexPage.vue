<template>
  <div class="col min-width-0 row no-wrap overflow-hidden relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: BUCKETS LIST ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <div class="padi-sub-header">
        <div class="row items-center justify-between q-mb-sm">
          <div class="row items-center no-wrap q-gutter-x-sm">
            <div class="storage-icon-box row items-center justify-center padi-badge-emerald rounded-borders">
              <i class="fa-solid fa-box-archive text-caption-11"></i>
            </div>
            <div class="ellipsis">
              <div class="row items-center no-wrap q-gutter-x-xs">
                <span class="storage-title text-weight-bolder text-uppercase text-padi-main text-caption-11">
                  Storage
                </span>
                <span class="badge-count padi-badge-emerald font-mono rounded-borders text-caption-10">
                  {{ storage.buckets.length }}
                </span>
              </div>
              <div class="text-padi-dim ellipsis text-caption-10">Buckets &amp; Media Assets</div>
            </div>
          </div>

          <div class="row items-center q-gutter-x-xs">
            <button
              type="button"
              class="btn-icon-pad padi-btn-outline rounded-borders"
              title="Refresh Storage Data"
              @click="storage.fetchStorage()"
            >
              <i class="fa-solid fa-rotate text-caption-11" :class="{ 'fa-spin': storage.loading }"></i>
            </button>
            <button
              type="button"
              class="btn-new-pad padi-btn-emerald rounded-borders text-caption-11"
              title="Create New Bucket"
              @click="createBucketDialog = true"
            >
              <i class="fa-solid fa-plus text-caption-10"></i>
              <span>New</span>
            </button>
          </div>
        </div>

        <div class="padi-search-wrap">
          <i class="fa-solid fa-magnifying-glass search-icon"></i>
          <input
            v-model="storage.bucketSearch"
            type="text"
            placeholder="Search buckets..."
            class="padi-input rounded-borders"
          />
        </div>
      </div>

      <nav class="col overflow-auto q-pa-sm">
        <div
          class="padi-sub-item rounded-borders"
          :class="{ 'padi-sub-item-active': storage.selectedBucket === '__all__' }"
          @click="selectBucket('__all__')"
        >
          <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
            <span class="sub-item-icon">
              <i class="fa-solid fa-layer-group text-cyan"></i>
            </span>
            <div class="ellipsis">
              <div class="sub-item-title font-mono ellipsis">All Buckets</div>
              <div class="sub-item-sub text-padi-dim ellipsis text-caption-10">
                Combined media view
              </div>
            </div>
          </div>
          <span class="sub-item-badge rounded-borders">{{ storage.totalFiles }}</span>
        </div>

        <div v-if="storage.filteredBuckets.length === 0" class="text-center q-pa-md text-padi-muted">
          <div class="text-caption text-padi-muted q-mb-sm text-caption-11">
            No buckets created yet.
          </div>
          <button
            type="button"
            class="padi-btn-emerald rounded-borders text-caption-11 btn-new-pad"
            @click="createBucketDialog = true"
          >
            <i class="fa-solid fa-plus text-caption-9"></i>
            <span>Create First Bucket</span>
          </button>
        </div>

        <div
          v-for="b in storage.filteredBuckets"
          :key="b.name"
          class="padi-sub-item rounded-borders"
          :class="{ 'padi-sub-item-active': storage.selectedBucket === b.name }"
          @click="selectBucket(b.name)"
        >
          <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
            <span class="sub-item-icon">
              <i class="fa-solid fa-folder text-amber"></i>
            </span>
            <div class="ellipsis">
              <div class="sub-item-title font-mono ellipsis">{{ b.name }}</div>
              <div class="sub-item-sub text-padi-dim ellipsis text-caption-10">
                {{ b.file_count || 0 }} files
              </div>
            </div>
          </div>

          <div class="row items-center no-wrap q-gutter-x-xs">
            <span class="font-mono text-padi-dim text-caption-10">
              {{ formatBytes(b.total_bytes || 0) }}
            </span>
            <button
              type="button"
              class="bucket-del-btn text-padi-dim hover-rose"
              title="Delete bucket"
              @click.stop="openDeleteBucketConfirm(b)"
            >
              <i class="fa-solid fa-trash-can text-caption-10"></i>
            </button>
          </div>
        </div>
      </nav>

      <div class="padi-sub-header padi-border-t q-gutter-y-xs">
        <div class="row items-center justify-between text-caption-11">
          <span class="row items-center no-wrap q-gutter-x-xs text-weight-bold text-padi-sec">
            <i class="fa-solid fa-hard-drive text-emerald text-caption-10"></i>
            <span>Storage Usage</span>
          </span>
          <span class="padi-badge-emerald font-mono rounded-borders text-caption-10">
            {{ formatBytes(storage.totalBytes) }}
          </span>
        </div>
        <div class="row q-col-gutter-xs text-center">
          <div class="col-6">
            <div class="q-pa-xs padi-bg-card padi-border rounded-borders">
              <div class="text-padi-dim text-uppercase text-weight-bold text-caption-9">
                Total Files
              </div>
              <div class="text-padi-main text-weight-bolder font-mono text-caption">
                {{ storage.totalFiles }}
              </div>
            </div>
          </div>
          <div class="col-6">
            <div class="q-pa-xs padi-bg-card padi-border rounded-borders">
              <div class="text-padi-dim text-uppercase text-weight-bold text-caption-9">
                Buckets
              </div>
              <div class="text-padi-main text-weight-bolder font-mono text-caption">
                {{ storage.buckets.length }}
              </div>
            </div>
          </div>
        </div>
        <div class="row items-center justify-between text-padi-dim text-caption-10">
          <span><i class="fa-solid fa-shield-halved text-emerald q-mr-xs"></i>Traversal Safe</span>
          <span class="font-mono">Max: 50MB</span>
        </div>
      </div>
    </aside>

    <!-- ================= MAIN STORAGE CONTENT AREA ================= -->
    <main class="col min-width-0 column no-wrap overflow-hidden relative padi-bg-sub">
      <div class="padi-sub-toggle-bar">
        <button
          type="button"
          class="padi-btn-outline rounded-borders text-caption-11"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-box-archive text-emerald"></i>
          <span>Buckets ({{ storage.buckets.length }})</span>
        </button>
        <span class="font-mono text-caption text-weight-bold text-padi-main ellipsis">
          {{ storage.selectedBucket === '__all__' ? 'All Buckets' : storage.selectedBucket }}
        </span>
      </div>
      <header
        class="storage-main-header row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-surface"
      >
        <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
          <div class="storage-header-icon row items-center justify-center text-white shrink-0 rounded-borders">
            <i class="fa-solid fa-folder-open text-subtitle2"></i>
          </div>

          <div class="ellipsis">
            <div class="row items-center no-wrap q-gutter-x-xs">
              <span class="text-weight-bolder text-padi-main font-mono text-subtitle2">
                {{ storage.selectedBucket === '__all__' ? 'All Buckets' : storage.selectedBucket }}
              </span>
              <span class="padi-badge-slate font-mono rounded-borders">
                {{ storage.filteredFiles.length }} files
              </span>
              <button
                v-if="storage.selectedBucket !== '__all__'"
                type="button"
                class="btn-del-bucket padi-btn-danger rounded-borders text-caption-11"
                @click="openDeleteBucketConfirm({ name: storage.selectedBucket })"
              >
                <i class="fa-solid fa-trash-can text-caption-10"></i>
                <span>Delete Bucket</span>
              </button>
            </div>
            <div class="text-padi-muted ellipsis text-caption-11">
              Browse, preview, download, and manage storage assets.
            </div>
          </div>
        </div>

        <div class="row items-center no-wrap q-gutter-x-xs shrink-0">
          <div class="search-width-210 padi-search-wrap">
            <i class="fa-solid fa-magnifying-glass search-icon"></i>
            <input
              v-model="storage.fileSearch"
              type="text"
              placeholder="Search files or record ID..."
              class="padi-input rounded-borders"
            />
          </div>

          <select v-model="storage.typeFilter" class="padi-select rounded-borders">
            <option value="all">All File Types</option>
            <option value="image">Images</option>
            <option value="pdf">Documents / PDF</option>
            <option value="media">Video / Audio</option>
            <option value="other">Other Assets</option>
          </select>

          <div class="view-mode-group row items-center padi-bg-card padi-border rounded-borders">
            <button
              type="button"
              class="view-mode-btn cursor-pointer rounded-borders"
              :class="{ 'view-mode-btn--active': storage.viewMode === 'table' }"
              title="Table list view"
              @click="storage.viewMode = 'table'"
            >
              <i class="fa-solid fa-list text-caption-11"></i>
            </button>
            <button
              type="button"
              class="view-mode-btn cursor-pointer rounded-borders"
              :class="{ 'view-mode-btn--active': storage.viewMode === 'grid' }"
              title="Grid cards view"
              @click="storage.viewMode = 'grid'"
            >
              <i class="fa-solid fa-border-all text-caption-11"></i>
            </button>
          </div>

          <button
            type="button"
            class="padi-btn-cyan rounded-borders"
            title="View Storage API & URL Examples (JS SDK, JS Fetch, cURL)"
            @click="openApiPreview(null, 'get_file')"
          >
            <i class="fa-solid fa-code text-caption-11"></i>
            <span>API Preview</span>
          </button>

          <button type="button" class="padi-btn-emerald rounded-borders" @click="uploadDialogOpen = true">
            <i class="fa-solid fa-cloud-arrow-up text-caption-11"></i>
            <span>Upload File</span>
          </button>
        </div>
      </header>

      <div class="col overflow-auto q-pa-md padi-bg-sub">
        <div
          v-if="storage.filteredFiles.length === 0"
          class="column items-center justify-center q-py-xl text-center"
        >
          <div class="empty-icon-box row items-center justify-center padi-badge-emerald q-mb-md rounded-borders">
            <i class="fa-regular fa-folder-open"></i>
          </div>
          <div class="text-subtitle2 text-weight-bold text-padi-main">
            {{ storage.buckets.length === 0 ? 'No storage buckets created yet' : 'No files in this bucket' }}
          </div>
          <div class="max-w-360 text-caption text-padi-muted q-mt-xs q-mb-md">
            {{
              storage.buckets.length === 0
                ? 'Create a bucket (e.g. avatar, banners, documents) to start uploading files.'
                : 'Files uploaded to this bucket will appear here.'
            }}
          </div>
          <button
            type="button"
            class="padi-btn-outline rounded-borders"
            @click="storage.buckets.length === 0 ? (createBucketDialog = true) : (uploadDialogOpen = true)"
          >
            <i class="fa-solid fa-plus text-emerald text-caption-10"></i>
            <span>{{ storage.buckets.length === 0 ? 'Create First Bucket' : 'Upload First File' }}</span>
          </button>
        </div>

        <div
          v-else-if="storage.viewMode === 'table'"
          class="table-wrapper-card padi-border overflow-hidden rounded-borders"
        >
          <table class="padi-spreadsheet-table">
            <thead>
              <tr>
                <th class="th-preview text-center">PREVIEW</th>
                <th>FILE NAME</th>
                <th>BUCKET</th>
                <th>RECORD ID</th>
                <th>SIZE</th>
                <th>MIME TYPE</th>
                <th class="text-right">ACTIONS</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="file in storage.filteredFiles" :key="file.url">
                <td class="text-center">
                  <img v-if="file.is_image" :src="file.url" class="table-thumb rounded-borders" />
                  <i v-else class="fa-regular fa-file-lines text-padi-muted text-body2"></i>
                </td>
                <td class="text-weight-bold text-padi-main">{{ file.file_name }}</td>
                <td>
                  <span class="padi-badge-emerald font-mono rounded-borders">{{ file.collection }}</span>
                </td>
                <td>
                  <span class="padi-badge-slate font-mono rounded-borders">{{ file.record_id }}</span>
                </td>
                <td>{{ formatBytes(file.size_bytes) }}</td>
                <td class="text-padi-muted">{{ file.mime_type }}</td>
                <td class="text-right">
                  <div class="row items-center justify-end no-wrap q-gutter-x-xs">
                    <button
                      type="button"
                      class="btn-row-action padi-btn-outline rounded-borders"
                      title="View URL & Code Examples"
                      @click="openApiPreview(file, 'get_file')"
                    >
                      <i class="fa-solid fa-code text-cyan text-caption-11"></i>
                    </button>
                    <button
                      type="button"
                      class="btn-row-action padi-btn-outline rounded-borders"
                      title="Copy File URL"
                      @click="copyFileUrl(file.url)"
                    >
                      <i class="fa-regular fa-copy text-emerald text-caption-11"></i>
                    </button>
                    <a
                      :href="file.url"
                      target="_blank"
                      rel="noopener noreferrer"
                      class="btn-row-action padi-btn-outline rounded-borders text-no-decoration"
                      title="Open in new tab"
                    >
                      <i class="fa-solid fa-up-right-from-square text-cyan text-caption-10"></i>
                    </a>
                    <button
                      type="button"
                      class="btn-row-action padi-btn-danger rounded-borders"
                      title="Delete File"
                      @click="confirmDeleteFile(file)"
                    >
                      <i class="fa-regular fa-trash-can text-caption-11"></i>
                    </button>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <div v-else class="row q-col-gutter-md q-row-gutter-md">
          <div
            v-for="file in storage.filteredFiles"
            :key="file.url"
            class="col-6 col-sm-4 col-md-3 col-lg-2"
          >
            <div class="grid-file-card padi-bg-surface padi-border overflow-hidden rounded-borders">
              <div class="grid-thumb-box row items-center justify-center padi-bg-base overflow-hidden">
                <img
                  v-if="file.is_image"
                  :src="file.url"
                  class="grid-thumb-img full-width full-height"
                />
                <i v-else class="fa-regular fa-file-lines text-padi-dim icon-32"></i>
              </div>
              <div class="q-pa-sm">
                <div class="text-caption text-weight-bold text-padi-main font-mono ellipsis">
                  {{ file.file_name }}
                </div>
                <div class="row items-center justify-between q-mt-xs">
                  <span class="padi-badge-emerald font-mono rounded-borders text-caption-9">{{ file.collection }}</span>
                  <span class="text-padi-dim font-mono text-caption-10">
                    {{ formatBytes(file.size_bytes) }}
                  </span>
                </div>
                <div class="row items-center justify-end q-gutter-x-xs q-mt-sm">
                  <button
                    type="button"
                    class="btn-mini-pad padi-btn-outline rounded-borders"
                    title="View URL & Code Examples"
                    @click="openApiPreview(file, 'get_file')"
                  >
                    <i class="fa-solid fa-code text-cyan text-caption-10"></i>
                  </button>
                  <button
                    type="button"
                    class="btn-mini-pad padi-btn-outline rounded-borders"
                    @click="copyFileUrl(file.url)"
                  >
                    <i class="fa-regular fa-copy text-emerald text-caption-10"></i>
                  </button>
                  <button
                    type="button"
                    class="btn-mini-pad padi-btn-danger rounded-borders"
                    @click="confirmDeleteFile(file)"
                  >
                    <i class="fa-regular fa-trash-can text-caption-10"></i>
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </main>

    <!-- ================= MODALS ================= -->
    <CreateBucketModal v-model="createBucketDialog" />
    <DeleteBucketModal v-model="deleteBucketDialog" :bucket="bucketToDelete" />
    <UploadDrawerModal v-model="uploadDialogOpen" />
    <StorageApiPreviewModal
      v-model="apiPreviewOpen"
      :initial-file="apiPreviewFile"
      :initial-tab="apiPreviewTab"
    />
  </div>
</template>

<script setup>
import { ref, watch, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuasar, copyToClipboard } from 'quasar'
import { useStorageStore } from '../../stores/storage'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import CreateBucketModal from './_createBucket.vue'
import DeleteBucketModal from './_deleteBucket.vue'
import UploadDrawerModal from './_upload.vue'
import StorageApiPreviewModal from './_apiPreview.vue'

const route = useRoute()
const router = useRouter()
const storage = useStorageStore()
const $q = useQuasar()

const mobileSidebarOpen = ref(false)

function selectBucket(name) {
  mobileSidebarOpen.value = false
  storage.selectedBucket = name
  if (!name || name === '__all__') {
    router.replace('/storage')
  } else {
    router.replace(`/storage/${encodeURIComponent(name)}`)
  }
}

watch(
  () => route.params.bucket,
  (bucket) => {
    storage.selectedBucket = bucket ? String(bucket) : '__all__'
  },
  { immediate: true }
)

const createBucketDialog = ref(false)
const deleteBucketDialog = ref(false)
const bucketToDelete = ref(null)
const uploadDialogOpen = ref(false)
const apiPreviewOpen = ref(false)
const apiPreviewFile = ref(null)
const apiPreviewTab = ref('get_file')

function openApiPreview(file = null, tab = 'get_file') {
  apiPreviewFile.value = file
  apiPreviewTab.value = tab
  apiPreviewOpen.value = true
}

onMounted(() => {
  storage.fetchStorage()
})

function formatBytes(bytes) {
  if (!bytes || bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i]
}

function openDeleteBucketConfirm(bucket) {
  bucketToDelete.value = bucket
  deleteBucketDialog.value = true
}

async function copyFileUrl(url) {
  const fullUrl = window.location.origin + url
  await copyToClipboard(fullUrl)
  $q.notify({ type: 'positive', message: `URL copied: ${url}` })
}

function confirmDeleteFile(file) {
  $q.dialog({
    component: ConfirmDialog,
    componentProps: {
      title: 'Delete File',
      message: `Delete file "${file.file_name}" from bucket "${file.collection}"?`,
      warningNote: 'This file will be permanently deleted from storage.',
      variant: 'danger',
      okLabel: 'Delete',
      okColor: 'negative',
      okIcon: 'fa-solid fa-trash-can',
      cancelLabel: 'Cancel',
    },
  }).onOk(async () => {
    try {
      await storage.deleteFile(file)
      $q.notify({ type: 'positive', message: 'File deleted successfully' })
    } catch (e) {
      $q.notify({ type: 'negative', message: e.message })
    }
  })
}
</script>

<style scoped lang="scss">
.storage-icon-box {
  width: 28px;
  height: 28px;
  border-radius: 8px;
}

.storage-title {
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

.bucket-del-btn {
  background: transparent;
  border: none;
  padding: 2px 4px;
}

.storage-main-header {
  min-height: 58px;
  gap: 8px;
  flex-shrink: 0;
}

.storage-header-icon {
  width: 36px;
  height: 36px;
  border-radius: 10px;
  background: linear-gradient(135deg, #059669 0%, #10b981 100%);
}

.btn-del-bucket {
  padding: 2px 8px;
}

.search-width-210 {
  width: 210px;
}

.view-mode-group {
  border-radius: 10px;
  padding: 2px;
}

.view-mode-btn {
  padding: 4px 9px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: #64748b;
  transition: all 0.15s ease;
  &--active {
    background: #1e293b;
    color: #ffffff;
  }
}

.empty-icon-box {
  width: 60px;
  height: 60px;
  border-radius: 16px;
  font-size: 24px;
}

.max-w-360 {
  max-width: 360px;
}

.table-wrapper-card {
  border-radius: 16px;
}

.th-preview {
  width: 60px;
}

.table-thumb {
  width: 32px;
  height: 32px;
  object-fit: cover;
}

.btn-row-action {
  padding: 4px 8px;
}

.text-no-decoration {
  text-decoration: none;
}

.grid-file-card {
  border-radius: 14px;
}

.grid-thumb-box {
  height: 120px;
}

.grid-thumb-img {
  object-fit: cover;
}

.icon-32 {
  font-size: 32px;
}

.btn-mini-pad {
  padding: 3px 7px;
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
