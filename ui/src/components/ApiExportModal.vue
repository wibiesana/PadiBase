<template>
  <b-modal
    :model-value="modelValue"
    has-modal-card
    :can-cancel="['escape', 'outside']"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <div class="modal-card export-modal-card">
      <header class="modal-card-head">
        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1" style="flex: 1">
          <div class="export-icon-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-link is-light rounded-borders">
            <i class="fa-solid fa-file-code is-size-6"></i>
          </div>
          <div>
            <div class="is-size-6 has-text-weight-bold">Export API Endpoints</div>
            <div class="is-size-7 has-text-grey-light text-caption-11">
              Download ready-to-import collections for Postman, Insomnia &amp; API clients
            </div>
          </div>
        </div>
        <button type="button" class="delete" aria-label="close" @click="emit('update:modelValue', false)"></button>
      </header>

      <section class="modal-card-body is-gap-2">
        <!-- Live Summary Strip -->
        <div class="summary-strip is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-4 py-2 padi-bg-card padi-border rounded-borders">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <b-tag type="is-primary" class="is-family-monospace">{{ collections.length }} Tables</b-tag>
            <b-tag type="is-warning" class="is-family-monospace">{{ customEndpoints.length }} JS Functions</b-tag>
            <b-tag type="is-info" class="is-family-monospace">{{ storageBuckets.length }} Buckets</b-tag>
            <b-tag type="is-link" class="is-family-monospace">{{ canonicalSpec.totalEndpoints }} Endpoints</b-tag>
          </div>

          <b-button type="is-light" outlined size="is-small" :loading="loading" @click="loadLiveExportData">
            <i class="fa-solid fa-rotate mr-1" :class="{ 'fa-spin': loading }"></i>
            Refresh
          </b-button>
        </div>

        <!-- Scope Switcher -->
        <div v-if="activeTable" class="is-flex is-flex-wrap-wrap is-gap-1">
          <b-button
            class="is-flex-grow-1"
            size="is-small"
            :type="scope === 'all' ? 'is-primary' : 'is-dark'"
            :outlined="scope !== 'all'"
            @click="scope = 'all'"
          >
            <i class="fa-solid fa-layer-group mr-1"></i>
            All Tables + Custom APIs
          </b-button>
          <b-button
            class="is-flex-grow-1"
            size="is-small"
            :type="scope === 'single' ? 'is-primary' : 'is-dark'"
            :outlined="scope !== 'single'"
            @click="scope = 'single'"
          >
            <i class="fa-solid fa-table mr-1"></i>
            <span class="is-family-monospace">Only Table: {{ activeTable.name }}</span>
          </b-button>
        </div>

        <!-- Base URL & Included Groups -->
        <div class="p-4 padi-bg-card padi-border is-gap-1 rounded-borders">
          <b-field label="Server Base URL ({{base_url}})">
            <b-input
              v-model="baseUrl"
              placeholder="http://127.0.0.1:8085"
              custom-class="is-family-monospace"
              size="is-small"
            />
          </b-field>

          <div v-if="scope === 'all'" class="columns is-multiline is-variable is-2 pt-1 is-size-7">
            <div class="column is-12 is-6-tablet">
              <b-checkbox v-model="includeTables" type="is-primary" size="is-small">
                Database Tables &amp; Auth ({{ collections.length }})
              </b-checkbox>
            </div>
            <div class="column is-12 is-6-tablet">
              <b-checkbox v-model="includeCustomApis" type="is-primary" size="is-small">
                Custom SQL APIs ({{ customEndpoints.length }})
              </b-checkbox>
            </div>
            <div class="column is-12 is-6-tablet">
              <b-checkbox v-model="includeStorage" type="is-primary" size="is-small">
                Storage &amp; File Upload
              </b-checkbox>
            </div>
          </div>
        </div>

        <!-- Universal Format Action Card -->
        <div class="format-action-card is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between p-4 padi-bg-card padi-border rounded-borders">
          <div class="is-flex-grow-1">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 mb-1">
              <i class="fa-solid fa-rocket has-text-primary"></i>
              <span class="is-size-7 has-text-weight-bold">
                Universal API Collection (Postman v2.1)
              </span>
              <b-tag type="is-primary" size="is-small">All API Clients</b-tag>
            </div>
            <div class="is-size-7 has-text-grey-light text-caption-11">
              Compatible with Postman, Insomnia, Thunder Client, Bruno, Hoppscotch &amp; Apidog
            </div>
          </div>

          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0">
            <b-button
              type="is-dark"
              outlined
              size="is-small"
              :disabled="loading || canonicalSpec.totalEndpoints === 0"
              @click="handleCopy('postman')"
            >
              <i class="fa-regular fa-copy mr-1"></i>
              Copy JSON
            </b-button>
            <b-button
              type="is-info"
              outlined
              size="is-small"
              :disabled="loading || canonicalSpec.totalEndpoints === 0"
              @click="handleDownload('postman_env')"
            >
              <i class="fa-solid fa-sliders mr-1"></i>
              Download Env
            </b-button>
            <b-button
              type="is-primary"
              size="is-small"
              :disabled="loading || canonicalSpec.totalEndpoints === 0"
              @click="handleDownload('postman')"
            >
              <i class="fa-solid fa-download mr-1"></i>
              Download .json
            </b-button>
          </div>
        </div>

        <!-- Insomnia v4 Workspace Card -->
        <div class="format-action-card is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between p-4 padi-bg-card padi-border rounded-borders">
          <div class="is-flex-grow-1">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 mb-1">
              <i class="fa-solid fa-moon has-text-link"></i>
              <span class="is-size-7 has-text-weight-bold">
                Insomnia v4 Workspace
              </span>
              <b-tag type="is-link" size="is-small">Includes Environment</b-tag>
            </div>
            <div class="is-size-7 has-text-grey-light text-caption-11">
              Native Insomnia export with Base Environment &amp; Development sub-environment (<code>base_url</code> &amp; <code>auth_token</code> pre-wired to all auth endpoints)
            </div>
          </div>

          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0">
            <b-button
              type="is-dark"
              outlined
              size="is-small"
              :disabled="loading || canonicalSpec.totalEndpoints === 0"
              @click="handleCopy('insomnia')"
            >
              <i class="fa-regular fa-copy mr-1"></i>
              Copy JSON
            </b-button>
            <b-button
              type="is-link"
              size="is-small"
              :disabled="loading || canonicalSpec.totalEndpoints === 0"
              @click="handleDownload('insomnia')"
            >
              <i class="fa-solid fa-download mr-1"></i>
              Download .json
            </b-button>
          </div>
        </div>
      </section>

      <footer class="modal-card-foot is-justify-content-flex-end">
        <b-button type="is-light" outlined size="is-small" @click="emit('update:modelValue', false)">
          Close
        </b-button>
      </footer>
    </div>
  </b-modal>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useBuefyUi, copyToClipboard } from '../utils/buefyUi'
import {
  buildCanonicalSpec,
  exportApiCollection,
  fetchAllExportData,
} from '../utils/apiExporter'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  initialScope: { type: String, default: 'all' },
  activeTable: { type: Object, default: null },
})

const emit = defineEmits(['update:modelValue'])
const ui = useBuefyUi()

const loading = ref(false)
const scope = ref('all')
const baseUrl = ref('http://127.0.0.1:8085')
const includeTables = ref(true)
const includeCustomApis = ref(true)
const includeStorage = ref(true)

const collections = ref([])
const customEndpoints = ref([])
const storageBuckets = ref([])

const exportOptions = computed(() => ({
  collections: collections.value,
  customEndpoints: customEndpoints.value,
  storageBuckets: storageBuckets.value,
  baseUrl: baseUrl.value,
  scope: scope.value,
  singleCollection: props.activeTable,
  includeSystem: false,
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
    scope.value = props.initialScope === 'single' && props.activeTable ? 'single' : 'all'
    if (typeof window !== 'undefined' && window.location?.origin) {
      baseUrl.value = window.location.origin
    }
    loadLiveExportData()
  }
)

function handleDownload(format) {
  const res = exportApiCollection({ ...exportOptions.value, format })
  ui.notify({
    type: 'positive',
    message:
      format === 'postman_env'
        ? `Downloaded ${res.filename} (${res.stats.variablesCount} environment variables)`
        : `Downloaded ${res.filename} (${res.stats.endpointsCount} endpoints)`,
  })
}

async function handleCopy(format) {
  const res = exportApiCollection({ ...exportOptions.value, format, dryRun: true })
  await copyToClipboard(JSON.stringify(res.content, null, 2))
  ui.notify({
    type: 'positive',
    message: `Copied ${format.toUpperCase()} JSON (${res.stats.endpointsCount} endpoints) to clipboard`,
  })
}
</script>

<style scoped>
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
.format-action-card {
  border-radius: 12px;
  gap: 12px;
}
.text-caption-11 {
  font-size: 11px;
}
</style>
