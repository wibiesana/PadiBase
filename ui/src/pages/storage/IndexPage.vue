<template>
  <div class="is-flex-grow-1 min-width-0 is-flex is-flex-wrap-nowrap is-clipped is-relative padi-bg-surface">
    <div v-if="mobileSidebarOpen" class="padi-drawer-backdrop" @click="mobileSidebarOpen = false"></div>

    <!-- ================= LEFT SUB-SIDEBAR: BUCKETS LIST ================= -->
    <aside class="padi-sub-sidebar" :class="{ 'padi-sub-sidebar--open': mobileSidebarOpen }">
      <div class="padi-sub-header">
        <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap is-gap-1 mb-2">
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 min-width-0">
            <div class="storage-icon-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light rounded-borders is-flex-shrink-0">
              <i class="fa-solid fa-box-archive text-caption-11"></i>
            </div>
            <div class="ellipsis">
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                <span class="storage-title has-text-weight-bold is-uppercase text-caption-11">
                  Storage
                </span>
                <span class="badge-count tag is-primary is-light is-family-monospace rounded-borders text-caption-10">
                  {{ storage.buckets.length }}
                </span>
              </div>
              <div class="has-text-grey ellipsis text-caption-10">Buckets &amp; Media Assets</div>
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
            class="btn-icon-pad button is-dark is-outlined is-small is-flex-shrink-0 rounded-borders px-2 py-1"
            title="Refresh Storage Data"
            @click="storage.fetchStorage()"
          >
            <i class="fa-solid fa-rotate text-caption-11" :class="{ 'fa-spin': storage.loading }"></i>
          </button>
          <button
            type="button"
            class="button is-primary is-small is-flex-grow-1 is-justify-content-center is-align-items-center is-flex-wrap-nowrap is-gap-1 rounded-borders px-2 py-1"
            title="Create New Bucket"
            @click="createBucketDialog = true"
          >
            <i class="fa-solid fa-plus text-caption-10"></i>
            <span>New Bucket</span>
          </button>
        </div>

        <div class="padi-search-wrap">
          <i class="fa-solid fa-magnifying-glass search-icon"></i>
          <input
            v-model="storage.bucketSearch"
            type="text"
            placeholder="Search buckets..."
            class="input is-small rounded-borders"
          />
          <button
            v-if="storage.bucketSearch"
            type="button"
            class="search-clear-icon padi-btn-reset is-clickable has-text-grey"
            title="Clear search"
            @click="storage.bucketSearch = ''"
          >
            <i class="fa-solid fa-xmark"></i>
          </button>
        </div>
      </div>

      <nav class="is-flex-grow-1 overflow-auto p-2">
        <div
          class="padi-sub-item rounded-borders"
          :class="{ 'padi-sub-item-active': storage.selectedBucket === '__all__' }"
          @click="selectBucket('__all__')"
        >
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis">
            <span class="sub-item-icon">
              <i class="fa-solid fa-layer-group has-text-info"></i>
            </span>
            <div class="ellipsis">
              <div class="sub-item-title is-family-monospace ellipsis">All Buckets</div>
              <div class="sub-item-sub has-text-grey ellipsis text-caption-10">
                Combined media view
              </div>
            </div>
          </div>
          <span class="sub-item-badge rounded-borders">{{ storage.totalFiles }}</span>
        </div>

        <div v-if="storage.filteredBuckets.length === 0" class="has-text-centered p-4 has-text-grey-light">
          <div class="is-size-7 has-text-grey-light mb-2 text-caption-11">
            No buckets created yet.
          </div>
          <button
            type="button"
            class="button is-primary is-small rounded-borders text-caption-11 btn-new-pad"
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
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis">
            <span class="sub-item-icon">
              <i class="fa-solid fa-folder has-text-warning"></i>
            </span>
            <div class="ellipsis">
              <div class="sub-item-title is-family-monospace ellipsis">{{ b.name }}</div>
              <div class="sub-item-sub has-text-grey ellipsis text-caption-10">
                {{ b.file_count || 0 }} files
              </div>
            </div>
          </div>

          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
            <span class="is-family-monospace has-text-grey text-caption-10">
              {{ formatBytes(b.total_bytes || 0) }}
            </span>
            <button
              type="button"
              class="bucket-del-btn has-text-grey hover-rose"
              title="Delete bucket"
              @click.stop="openDeleteBucketConfirm(b)"
            >
              <i class="fa-solid fa-trash-can text-caption-10"></i>
            </button>
          </div>
        </div>
      </nav>

      <div class="padi-sub-header padi-border-t is-gap-1">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between text-caption-11">
          <span class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 has-text-weight-bold">
            <i class="fa-solid fa-hard-drive has-text-primary text-caption-10"></i>
            <span>Storage Usage</span>
          </span>
          <span class="tag is-primary is-light is-family-monospace rounded-borders text-caption-10">
            {{ formatBytes(storage.totalBytes) }}
          </span>
        </div>
        <div class="columns is-multiline is-variable is-2 has-text-centered">
          <div class="column is-6">
            <div class="p-1 padi-bg-card padi-border rounded-borders">
              <div class="has-text-grey is-uppercase has-text-weight-bold text-caption-9">
                Total Files
              </div>
              <div class="has-text-weight-bold is-family-monospace is-size-7">
                {{ storage.totalFiles }}
              </div>
            </div>
          </div>
          <div class="column is-6">
            <div class="p-1 padi-bg-card padi-border rounded-borders">
              <div class="has-text-grey is-uppercase has-text-weight-bold text-caption-9">
                Buckets
              </div>
              <div class="has-text-weight-bold is-family-monospace is-size-7">
                {{ storage.buckets.length }}
              </div>
            </div>
          </div>
        </div>
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between has-text-grey text-caption-10">
          <span><i class="fa-solid fa-shield-halved has-text-primary mr-1"></i>Traversal Safe</span>
          <span class="is-family-monospace">Max: 50MB</span>
        </div>
      </div>
    </aside>

    <!-- ================= MAIN STORAGE CONTENT AREA ================= -->
    <main class="is-flex-grow-1 min-width-0 is-flex is-flex-direction-column is-flex-wrap-nowrap is-clipped is-relative padi-bg-sub">
      <div class="padi-sub-toggle-bar">
        <button
          type="button"
          class="button is-primary is-light is-small rounded-borders text-caption-11 is-flex-shrink-0"
          @click="mobileSidebarOpen = !mobileSidebarOpen"
        >
          <i class="fa-solid fa-list-ul"></i>
          <span>Buckets ({{ storage.buckets.length }})</span>
          <i class="fa-solid fa-chevron-right text-caption-10"></i>
        </button>
        <span class="is-family-monospace is-size-7 has-text-weight-bold ellipsis is-flex-grow-1 has-text-centered px-1">
          {{ storage.selectedBucket === '__all__' ? 'All Buckets' : storage.selectedBucket }}
        </span>
        <button
          type="button"
          class="button is-primary is-small rounded-borders text-caption-11 is-flex-shrink-0"
          title="Create New Bucket"
          @click="createBucketDialog = true"
        >
          <i class="fa-solid fa-plus"></i>
        </button>
      </div>
      <header
        class="storage-main-header is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-3 px-4 py-3 padi-border-b padi-bg-surface"
      >
        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis">
          <div class="storage-header-icon is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center is-flex-shrink-0 rounded-borders">
            <i class="fa-solid fa-folder-open is-size-6"></i>
          </div>

          <div class="ellipsis">
            <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
              <span class="has-text-weight-bold is-family-monospace is-size-6">
                {{ storage.selectedBucket === '__all__' ? 'All Buckets' : storage.selectedBucket }}
              </span>
              <span class="tag is-light is-family-monospace rounded-borders">
                {{ storage.filteredFiles.length }} files
              </span>
              <button
                v-if="storage.selectedBucket !== '__all__'"
                type="button"
                class="btn-del-bucket button is-danger is-small rounded-borders text-caption-11"
                @click="openDeleteBucketConfirm({ name: storage.selectedBucket })"
              >
                <i class="fa-solid fa-trash-can text-caption-10"></i>
                <span>Delete Bucket</span>
              </button>
            </div>
            <div class="has-text-grey-light ellipsis text-caption-11">
              Browse, preview, download, and manage storage assets.
            </div>
          </div>
        </div>

        <div class="is-flex is-align-items-center is-flex-wrap-wrap is-gap-2 min-width-0">
          <div class="search-width-210 padi-search-wrap">
            <i class="fa-solid fa-magnifying-glass search-icon"></i>
            <input
              v-model="storage.fileSearch"
              type="text"
              placeholder="Search files or bucket..."
              class="input is-small rounded-borders"
              @keyup.enter="applyFileSearch"
            />
            <button
              v-if="storage.fileSearch"
              type="button"
              class="search-clear-icon padi-btn-reset is-clickable has-text-grey"
              title="Clear search"
              @click="clearFileSearch"
            >
              <i class="fa-solid fa-xmark"></i>
            </button>
          </div>

          <div class="select is-small">
            <select v-model="storage.typeFilter" class="rounded-borders">
              <option value="all">All File Types</option>
              <option value="image">Images</option>
              <option value="pdf">Documents / PDF</option>
              <option value="media">Video / Audio</option>
              <option value="other">Other Assets</option>
            </select>
          </div>

          <div class="view-mode-group is-flex is-flex-wrap-wrap is-align-items-center padi-bg-card padi-border rounded-borders">
            <button
              type="button"
              class="view-mode-btn is-clickable rounded-borders"
              :class="{ 'view-mode-btn--active': storage.viewMode === 'table' }"
              title="Table list view"
              @click="storage.viewMode = 'table'"
            >
              <i class="fa-solid fa-list text-caption-11"></i>
            </button>
            <button
              type="button"
              class="view-mode-btn is-clickable rounded-borders"
              :class="{ 'view-mode-btn--active': storage.viewMode === 'grid' }"
              title="Grid cards view"
              @click="storage.viewMode = 'grid'"
            >
              <i class="fa-solid fa-border-all text-caption-11"></i>
            </button>
          </div>

          <button
            type="button"
            class="button is-info is-small rounded-borders"
            title="View Storage API & URL Examples (JS SDK, JS Fetch, cURL)"
            @click="openApiPreview(null, 'get_file')"
          >
            <i class="fa-solid fa-code text-caption-11"></i>
            <span>API Preview</span>
          </button>

          <button type="button" class="button is-primary is-small rounded-borders" @click="uploadDialogOpen = true">
            <i class="fa-solid fa-cloud-arrow-up text-caption-11"></i>
            <span>Upload File</span>
          </button>
        </div>
      </header>

      <div class="is-flex-grow-1 overflow-auto p-4 padi-bg-sub">
        <div
          v-if="storage.filteredFiles.length === 0"
          class="is-flex is-flex-direction-column is-align-items-center is-justify-content-center py-6 has-text-centered"
        >
          <div class="empty-icon-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light mb-4 rounded-borders">
            <i class="fa-regular fa-folder-open"></i>
          </div>
          <div class="is-size-6 has-text-weight-bold">
            {{ storage.buckets.length === 0 ? 'No storage buckets created yet' : 'No files in this bucket' }}
          </div>
          <div class="max-w-360 is-size-7 has-text-grey-light mt-1 mb-4">
            {{
              storage.buckets.length === 0
                ? 'Create a bucket (e.g. avatar, banners, documents) to start uploading files.'
                : 'Files uploaded to this bucket will appear here.'
            }}
          </div>
          <button
            type="button"
            class="button is-dark is-outlined is-small rounded-borders"
            @click="storage.buckets.length === 0 ? (createBucketDialog = true) : (uploadDialogOpen = true)"
          >
            <i class="fa-solid fa-plus has-text-primary text-caption-10"></i>
            <span>{{ storage.buckets.length === 0 ? 'Create First Bucket' : 'Upload First File' }}</span>
          </button>
        </div>

        <b-table
          v-else-if="storage.viewMode === 'table'"
          :data="storage.filteredFiles"
          striped
          hoverable
          narrowed
          mobile-cards
          class="padi-buefy-table"
        >
          <b-table-column field="actions" label="ACTIONS" width="155" v-slot="props">
            <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
              <button
                type="button"
                class="btn-row-action button is-dark is-outlined is-small rounded-borders"
                title="View URL & Code Examples"
                @click="openApiPreview(props.row, 'get_file')"
              >
                <i class="fa-solid fa-code has-text-info text-caption-11"></i>
              </button>
              <button
                type="button"
                class="btn-row-action button is-dark is-outlined is-small rounded-borders"
                title="Copy File URL"
                @click="copyFileUrl(props.row.url)"
              >
                <i class="fa-regular fa-copy has-text-primary text-caption-11"></i>
              </button>
              <a
                :href="props.row.url"
                target="_blank"
                rel="noopener noreferrer"
                class="btn-row-action button is-dark is-outlined is-small rounded-borders text-no-decoration"
                title="Open in new tab"
              >
                <i class="fa-solid fa-up-right-from-square has-text-info text-caption-10"></i>
              </a>
              <button
                type="button"
                class="btn-row-action button is-danger is-small rounded-borders"
                title="Delete File"
                @click="confirmDeleteFile(props.row)"
              >
                <i class="fa-regular fa-trash-can text-caption-11"></i>
              </button>
            </div>
          </b-table-column>

          <b-table-column field="preview" label="PREVIEW" width="72" centered v-slot="props">
            <img v-if="props.row.is_image" :src="props.row.url" loading="lazy" decoding="async" class="table-thumb rounded-borders" />
            <i v-else class="fa-regular fa-file-lines has-text-grey-light text-body2"></i>
          </b-table-column>

          <b-table-column field="file_name" label="FILE NAME" v-slot="props">
            <span class="has-text-weight-bold">{{ props.row.file_name }}</span>
          </b-table-column>

          <b-table-column field="collection" label="BUCKET" v-slot="props">
            <span class="tag is-primary is-light is-family-monospace rounded-borders">{{ props.row.collection }}</span>
          </b-table-column>

          <b-table-column field="size_bytes" label="SIZE" v-slot="props">
            <span class="is-family-monospace">{{ formatBytes(props.row.size_bytes) }}</span>
          </b-table-column>

          <b-table-column field="mime_type" label="MIME TYPE" v-slot="props">
            <span class="has-text-grey-light">{{ props.row.mime_type }}</span>
          </b-table-column>
        </b-table>

        <div v-else class="columns is-multiline is-variable is-2">
          <div
            v-for="file in storage.filteredFiles"
            :key="file.url"
            class="column is-6 is-4-tablet is-3-tablet is-2-desktop"
          >
            <div class="grid-file-card padi-bg-surface padi-border is-clipped rounded-borders">
              <div class="grid-thumb-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center padi-bg-base is-clipped">
                <img
                  v-if="file.is_image"
                  :src="file.url"
                  loading="lazy"
                  decoding="async"
                  class="grid-thumb-img is-fullwidth full-height"
                />
                <i v-else class="fa-regular fa-file-lines has-text-grey icon-32"></i>
              </div>
              <div class="p-2">
                <div class="is-size-7 has-text-weight-bold is-family-monospace ellipsis">
                  {{ file.file_name }}
                </div>
                <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mt-1">
                  <span class="tag is-primary is-light is-family-monospace rounded-borders text-caption-9">{{ file.collection }}</span>
                  <span class="has-text-grey is-family-monospace text-caption-10">
                    {{ formatBytes(file.size_bytes) }}
                  </span>
                </div>
                <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-flex-end is-gap-1 mt-2">
                  <button
                    type="button"
                    class="btn-mini-pad button is-dark is-outlined is-small rounded-borders"
                    title="View URL & Code Examples"
                    @click="openApiPreview(file, 'get_file')"
                  >
                    <i class="fa-solid fa-code has-text-info text-caption-10"></i>
                  </button>
                  <button
                    type="button"
                    class="btn-mini-pad button is-dark is-outlined is-small rounded-borders"
                    @click="copyFileUrl(file.url)"
                  >
                    <i class="fa-regular fa-copy has-text-primary text-caption-10"></i>
                  </button>
                  <button
                    type="button"
                    class="btn-mini-pad button is-danger is-small rounded-borders"
                    @click="confirmDeleteFile(file)"
                  >
                    <i class="fa-regular fa-trash-can text-caption-10"></i>
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
        <!-- Server-Side Pagination Bar -->
        <div
          v-if="storage.totalPages > 1"
          class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mt-4 px-3 py-2 padi-bg-card padi-border rounded-borders is-gap-2"
        >
          <span class="is-size-7 has-text-grey-light is-family-monospace">
            Page {{ storage.page }} of {{ storage.totalPages }} &bull; {{ storage.filteredTotal }} files
          </span>
          <div class="is-flex is-align-items-center is-gap-1">
            <button
              type="button"
              class="button is-dark is-outlined is-small rounded-borders"
              :disabled="storage.page <= 1 || storage.loading"
              @click="storage.setPage(storage.page - 1)"
            >
              <i class="fa-solid fa-chevron-left text-caption-10"></i>
              <span>Prev</span>
            </button>
            <button
              type="button"
              class="button is-dark is-outlined is-small rounded-borders"
              :disabled="storage.page >= storage.totalPages || storage.loading"
              @click="storage.setPage(storage.page + 1)"
            >
              <span>Next</span>
              <i class="fa-solid fa-chevron-right text-caption-10"></i>
            </button>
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
import { ref, watch, onMounted, onBeforeUnmount } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useBuefyUi, copyToClipboard } from '@/utils/buefyUi'
import { useStorageStore } from '../../stores/storage'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import CreateBucketModal from './_createBucket.vue'
import DeleteBucketModal from './_deleteBucket.vue'
import UploadDrawerModal from './_upload.vue'
import StorageApiPreviewModal from './_apiPreview.vue'

const route = useRoute()
const router = useRouter()
const storage = useStorageStore()
const ui = useBuefyUi()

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

let searchDebounceTimer = null
let skipNextFileSearchWatch = false
let lastExecutedFileSearch = ''

watch(
  () => [storage.selectedBucket, storage.typeFilter],
  () => {
    if (searchDebounceTimer) {
      clearTimeout(searchDebounceTimer)
      searchDebounceTimer = null
    }
    lastExecutedFileSearch = String(storage.fileSearch || '').trim()
    storage.fetchStorage(true)
  }
)

watch(
  () => storage.fileSearch,
  (val) => {
    if (skipNextFileSearchWatch) {
      skipNextFileSearchWatch = false
      return
    }
    if (searchDebounceTimer) clearTimeout(searchDebounceTimer)
    const normalized = String(val || '').trim()
    if (normalized === lastExecutedFileSearch) return
    searchDebounceTimer = setTimeout(() => {
      searchDebounceTimer = null
      lastExecutedFileSearch = String(storage.fileSearch || '').trim()
      storage.fetchStorage(true)
    }, 600)
  }
)

function applyFileSearch() {
  if (searchDebounceTimer) {
    clearTimeout(searchDebounceTimer)
    searchDebounceTimer = null
  }
  const normalized = String(storage.fileSearch || '').trim()
  if (normalized === lastExecutedFileSearch) return
  lastExecutedFileSearch = normalized
  storage.fetchStorage(true)
}

function clearFileSearch() {
  if (searchDebounceTimer) {
    clearTimeout(searchDebounceTimer)
    searchDebounceTimer = null
  }
  lastExecutedFileSearch = ''
  skipNextFileSearchWatch = Boolean(storage.fileSearch)
  storage.fileSearch = ''
  storage.fetchStorage(true)
}

onBeforeUnmount(() => {
  if (searchDebounceTimer) {
    clearTimeout(searchDebounceTimer)
    searchDebounceTimer = null
  }
})

onMounted(() => {
  storage.fetchStorage(true)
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
  ui.notify({ type: 'positive', message: `URL copied: ${url}` })
}

function confirmDeleteFile(file) {
  ui.dialog({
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
      ui.notify({ type: 'positive', message: 'File deleted successfully' })
    } catch (e) {
      ui.notify({ type: 'negative', message: e.message })
    }
  })
}
</script>

<style scoped>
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
  background: rgba(245, 158, 11, 0.14);
  border: 1px solid rgba(251, 191, 36, 0.35);
  color: #fbbf24;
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
  color: var(--bulma-text-weak);
  transition: all 0.15s ease;
}
.view-mode-btn.view-mode-btn--active {
  background: var(--bulma-border);
  color: #ffffff;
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
