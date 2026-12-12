<template>
  <q-dialog :model-value="modelValue" @update:model-value="emit('update:modelValue', $event)">
    <q-card class="export-modal-card padi-modal-card rounded-borders">
      <!-- Header -->
      <div class="row items-center justify-between q-px-lg q-py-md padi-border-b">
        <div class="row items-center no-wrap q-gutter-x-sm">
          <div
            class="export-icon-box row items-center justify-center padi-badge-indigo rounded-borders"
          >
            <i class="fa-solid fa-file-code text-subtitle2"></i>
          </div>
          <div>
            <div class="text-subtitle2 text-weight-bolder text-padi-main">Export API Endpoints</div>
            <div class="text-caption text-padi-muted text-caption-11">
              Download ready-to-import collections for Postman, Insomnia &amp; API clients
            </div>
          </div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <q-card-section class="q-gutter-y-md">
        <!-- Live Summary Strip -->
        <div
          class="summary-strip row items-center justify-between q-px-md q-py-sm padi-bg-card padi-border rounded-borders"
        >
          <div class="row items-center q-gutter-xs wrap">
            <span class="stat-badge padi-badge-emerald font-mono rounded-borders text-caption-11">
              {{ collections.length }} Tables
            </span>
            <span class="stat-badge padi-badge-amber font-mono rounded-borders text-caption-11">
              {{ customEndpoints.length }} JS Functions
            </span>
            <span class="stat-badge padi-badge-cyan font-mono rounded-borders text-caption-11">
              {{ storageBuckets.length }} Buckets
            </span>
            <span class="stat-badge padi-badge-indigo font-mono rounded-borders text-caption-11">
              {{ canonicalSpec.totalEndpoints }} Endpoints
            </span>
          </div>

          <button
            type="button"
            class="btn-sm-11 padi-btn-outline rounded-borders"
            :disabled="loading"
            @click="loadLiveExportData"
          >
            <i class="fa-solid fa-rotate text-caption-10" :class="{ 'fa-spin': loading }"></i>
            <span>Refresh</span>
          </button>
        </div>

        <!-- Scope Switcher (if activeCollection is provided) -->
        <div v-if="activeCollection" class="row q-gutter-x-sm">
          <button
            type="button"
            class="col justify-center rounded-borders"
            :class="scope === 'all' ? 'padi-btn-emerald' : 'padi-btn-outline'"
            @click="scope = 'all'"
          >
            <i class="fa-solid fa-layer-group text-caption-11"></i>
            <span>All Tables + Custom APIs</span>
          </button>
          <button
            type="button"
            class="col justify-center rounded-borders"
            :class="scope === 'single' ? 'padi-btn-emerald' : 'padi-btn-outline'"
            @click="scope = 'single'"
          >
            <i class="fa-solid fa-table text-caption-11"></i>
            <span class="font-mono">Only Table: {{ activeCollection.name }}</span>
          </button>
        </div>

        <!-- Base URL & Included Groups -->
        <div class="q-pa-md padi-bg-card padi-border q-gutter-y-sm rounded-borders">
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Server Base URL (<code class="text-emerald font-mono">&#123;&#123;base_url&#125;&#125;</code>)
            </label>
            <input
              v-model="baseUrl"
              type="text"
              placeholder="http://127.0.0.1:8085"
              class="padi-input full-width font-mono rounded-borders"
            />
          </div>

          <div v-if="scope === 'all'" class="row q-col-gutter-sm q-row-gutter-sm q-pt-xs text-caption text-padi-sec">
            <div class="col-12 col-sm-6">
              <label class="row items-center no-wrap q-gutter-x-xs cursor-pointer">
                <input v-model="includeTables" type="checkbox" />
                <span>Database Tables &amp; Auth ({{ collections.length }})</span>
              </label>
            </div>
            <div class="col-12 col-sm-6">
              <label class="row items-center no-wrap q-gutter-x-xs cursor-pointer">
                <input v-model="includeCustomApis" type="checkbox" />
                <span>Custom SQL APIs ({{ customEndpoints.length }})</span>
              </label>
            </div>
            <div class="col-12 col-sm-6">
              <label class="row items-center no-wrap q-gutter-x-xs cursor-pointer">
                <input v-model="includeStorage" type="checkbox" />
                <span>Storage &amp; File Upload</span>
              </label>
            </div>
            <div class="col-12 col-sm-6">
              <label class="row items-center no-wrap q-gutter-x-xs cursor-pointer">
                <input v-model="includeSystem" type="checkbox" />
                <span>System, Admin, Schema, SQL &amp; Backups</span>
              </label>
            </div>
          </div>
        </div>

        <!-- Universal Format Action Card -->
        <div
          class="format-action-card row items-center justify-between q-pa-md padi-bg-card padi-border rounded-borders"
        >
          <div class="col">
            <div class="row items-center q-gutter-x-xs q-mb-xs">
              <i class="fa-solid fa-rocket text-emerald text-body2"></i>
              <span class="text-caption text-weight-bolder text-padi-main">
                Universal API Collection (Postman v2.1)
              </span>
              <span class="badge-mini-9 padi-badge-emerald rounded-borders">
                All API Clients
              </span>
            </div>
            <div class="text-caption text-padi-muted text-caption-11">
              Compatible with Postman, Insomnia, Thunder Client, Bruno, Hoppscotch &amp; Apidog
            </div>
          </div>

          <div class="row items-center no-wrap q-gutter-x-xs shrink-0">
            <button
              type="button"
              class="btn-action-outline padi-btn-outline rounded-borders"
              :disabled="loading || canonicalSpec.totalEndpoints === 0"
              @click="handleCopy('postman')"
            >
              <i class="fa-regular fa-copy text-caption-11"></i>
              <span>Copy JSON</span>
            </button>
            <button
              type="button"
              class="btn-action-emerald padi-btn-emerald rounded-borders"
              :disabled="loading || canonicalSpec.totalEndpoints === 0"
              @click="handleDownload('postman')"
            >
              <i class="fa-solid fa-download text-caption-11"></i>
              <span>Download .json</span>
            </button>
          </div>
        </div>
      </q-card-section>

      <div class="row justify-end q-px-lg q-py-sm padi-border-t padi-bg-base">
        <button type="button" class="padi-btn-outline rounded-borders" @click="emit('update:modelValue', false)">
          Close
        </button>
      </div>
    </q-card>
  </q-dialog>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useQuasar, copyToClipboard } from 'quasar'
import {
  buildCanonicalSpec,
  exportApiCollection,
  fetchAllExportData,
} from '../utils/apiExporter'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  initialScope: { type: String, default: 'all' },
  activeCollection: { type: Object, default: null },
})

const emit = defineEmits(['update:modelValue'])
const $q = useQuasar()

const loading = ref(false)
const scope = ref('all')
const baseUrl = ref('http://127.0.0.1:8085')
const includeTables = ref(true)
const includeCustomApis = ref(true)
const includeStorage = ref(true)
const includeSystem = ref(true)

const collections = ref([])
const customEndpoints = ref([])
const storageBuckets = ref([])

const exportOptions = computed(() => ({
  collections: collections.value,
  customEndpoints: customEndpoints.value,
  storageBuckets: storageBuckets.value,
  baseUrl: baseUrl.value,
  scope: scope.value,
  singleCollection: props.activeCollection,
  includeSystem: includeSystem.value,
  includeTables: includeTables.value,
  includeCustomApis: includeCustomApis.value,
  includeStorage: includeStorage.value,
}))

const canonicalSpec = computed(() => buildCanonicalSpec(exportOptions.value))

async function loadLiveExportData() {
  loading.value = true
  try {
    const data = await fetchAllExportData()
    collections.value = data.collections
    customEndpoints.value = data.customEndpoints
    storageBuckets.value = data.storageBuckets
  } finally {
    loading.value = false
  }
}

watch(
  () => props.modelValue,
  (isOpen) => {
    if (!isOpen) return
    scope.value = props.initialScope === 'single' && props.activeCollection ? 'single' : 'all'
    if (typeof window !== 'undefined' && window.location?.origin) {
      baseUrl.value = window.location.origin
    }
    loadLiveExportData()
  }
)

function handleDownload(format) {
  const res = exportApiCollection({ ...exportOptions.value, format })
  $q.notify({
    type: 'positive',
    message: `Downloaded ${res.filename} (${res.stats.endpointsCount} endpoints)`,
  })
}

async function handleCopy(format) {
  const res = exportApiCollection({ ...exportOptions.value, format, dryRun: true })
  await copyToClipboard(JSON.stringify(res.content, null, 2))
  $q.notify({
    type: 'positive',
    message: `Copied ${format.toUpperCase()} JSON (${res.stats.endpointsCount} endpoints) to clipboard`,
  })
}
</script>

<style scoped lang="scss">
.export-modal-card {
  width: 680px;
  max-width: 95vw;
}

.export-icon-box {
  width: 36px;
  height: 36px;
  border-radius: 10px;
}

.summary-strip {
  border-radius: 12px;
  gap: 8px;
}

.stat-badge {
  padding: 3px 8px;
}

.btn-sm-11 {
  padding: 4px 10px;
  font-size: 11px;
}

.format-action-card {
  border-radius: 12px;
  gap: 12px;
}

.badge-mini-9 {
  font-size: 9px;
  padding: 1px 6px;
}

.btn-action-outline {
  padding: 6px 10px;
  font-size: 11px;
}

.btn-action-emerald {
  padding: 6px 12px;
  font-size: 11px;
}

.text-caption-11 {
  font-size: 11px;
}

.text-caption-10 {
  font-size: 10px;
}
</style>
