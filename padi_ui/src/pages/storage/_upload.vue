<template>
  <q-dialog
    :model-value="modelValue"
    position="right"
    full-height
    @update:model-value="emit('update:modelValue', $event)"
  >
    <q-card class="drawer-w-620 padi-drawer-card column full-height no-wrap rounded-borders">
      <div class="row items-center justify-between q-px-lg q-py-md padi-border-b no-shrink">
        <div class="row items-center q-gutter-x-sm">
          <div class="modal-icon-36 row items-center justify-center padi-badge-emerald rounded-borders">
            <i class="fa-solid fa-cloud-arrow-up text-body2"></i>
          </div>
          <div>
            <div class="text-subtitle2 text-weight-bolder text-padi-main">Upload to Storage</div>
            <div class="text-caption text-padi-muted text-caption-11">
              Upload files to a storage bucket and copy the link to save in your table.
            </div>
          </div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <q-card-section class="col scroll q-gutter-y-md q-px-lg q-py-md">
        <div class="row q-col-gutter-md q-row-gutter-md">
          <div class="col-12 col-sm-6">
            <label class="block text-caption text-weight-bold text-padi-main q-mb-xs">Select Bucket:</label>
            <select v-model="uploadBucketSelect" class="padi-select full-width font-mono rounded-borders">
              <option value="" disabled>-- Choose Bucket --</option>
              <option v-for="b in storage.buckets" :key="b.name" :value="b.name">
                {{ b.name }}
              </option>
            </select>
          </div>
          <div class="col-12 col-sm-6">
            <label class="block text-caption text-weight-bold text-padi-main q-mb-xs">
              Or New Bucket Name:
            </label>
            <input
              v-model="uploadNewBucketName"
              type="text"
              placeholder="e.g. avatar, media, banners..."
              class="padi-input full-width font-mono rounded-borders"
            />
          </div>
        </div>

        <div class="storage-arch-box q-pa-md padi-badge-emerald row items-start no-wrap q-gutter-x-sm rounded-borders text-weight-medium lh-normal">
          <i class="fa-solid fa-circle-info q-mt-xs text-body2"></i>
          <div class="text-caption-11">
            <strong>Storage-First Architecture:</strong> Files are stored directly in user-created Storage
            Buckets (e.g.
            <code class="code-chip-dark q-px-xs font-mono rounded-borders">
              /api/storage/avatar/filename.png
            </code>
            ). Copy the generated URL to use in your tables or apps.
          </div>
        </div>

        <div>
          <label class="block text-caption text-weight-bold text-padi-main q-mb-xs">Choose File:</label>
          <input ref="fileInputRef" type="file" class="hidden" @change="onFileSelected" />
          <div
            class="padi-dropzone rounded-borders"
            :class="{ dragover: isDragging }"
            @click="fileInputRef?.click()"
            @dragover.prevent="isDragging = true"
            @dragleave.prevent="isDragging = false"
            @drop.prevent="onFileDrop"
          >
            <div class="dropzone-icon">
              <i class="fa-solid fa-cloud-arrow-up"></i>
            </div>
            <div class="dropzone-title">
              {{ selectedFile ? selectedFile.name : 'Click to browse or drag and drop file here' }}
            </div>
            <div class="dropzone-subtitle">
              {{
                selectedFile
                  ? formatBytes(selectedFile.size)
                  : 'Images, PDFs, media & documents up to 50MB'
              }}
            </div>
          </div>
        </div>
      </q-card-section>

      <div class="row justify-end q-gutter-x-sm q-px-lg q-py-md padi-border-t padi-bg-base">
        <button type="button" class="padi-btn-outline rounded-borders" @click="emit('update:modelValue', false)">Cancel</button>
        <button
          type="button"
          class="padi-btn-emerald rounded-borders"
          :disabled="uploading || !selectedFile"
          @click="submitUpload"
        >
          <i class="fa-solid fa-arrow-up-from-bracket text-caption-11"></i>
          <span>{{ uploading ? 'Uploading...' : 'Start Upload' }}</span>
        </button>
      </div>
    </q-card>
  </q-dialog>
</template>

<script setup>
import { ref, watch } from 'vue'
import { useQuasar } from 'quasar'
import { useStorageStore } from '../../stores/storage'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
})

const emit = defineEmits(['update:modelValue'])

const storage = useStorageStore()
const $q = useQuasar()

const fileInputRef = ref(null)
const uploadBucketSelect = ref('')
const uploadNewBucketName = ref('')
const selectedFile = ref(null)
const isDragging = ref(false)
const uploading = ref(false)

function formatBytes(bytes) {
  if (!bytes || bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i]
}

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return
    selectedFile.value = null
    uploadNewBucketName.value = ''
    if (storage.selectedBucket !== '__all__') {
      uploadBucketSelect.value = storage.selectedBucket
    } else if (storage.buckets.length > 0) {
      uploadBucketSelect.value = storage.buckets[0].name
    } else {
      uploadBucketSelect.value = ''
    }
  }
)

function onFileSelected(e) {
  if (e.target.files?.length) {
    selectedFile.value = e.target.files[0]
  }
}

function onFileDrop(e) {
  isDragging.value = false
  if (e.dataTransfer?.files?.length) {
    selectedFile.value = e.dataTransfer.files[0]
  }
}

async function submitUpload() {
  const targetBucket = (uploadNewBucketName.value.trim() || uploadBucketSelect.value || '')
    .toLowerCase()
    .replace(/[^a-z0-9_-]/g, '_')
  if (!targetBucket) {
    $q.notify({ type: 'warning', message: 'Please select or enter a bucket name first.' })
    return
  }
  if (!selectedFile.value) return

  uploading.value = true
  try {
    if (uploadNewBucketName.value.trim()) {
      await storage.createBucket(targetBucket)
    }
    await storage.uploadFile(targetBucket, selectedFile.value)
    storage.selectedBucket = targetBucket
    emit('update:modelValue', false)
    $q.notify({ type: 'positive', message: `File uploaded successfully to bucket "${targetBucket}"` })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  } finally {
    uploading.value = false
  }
}
</script>

<style scoped lang="scss">
.modal-icon-36 {
  width: 36px;
  height: 36px;
}

.drawer-w-620 {
  width: 620px;
  max-width: 95vw;
}

.no-shrink {
  flex-shrink: 0;
}

.lh-normal {
  line-height: 1.5;
}

.code-chip-dark {
  background: rgba(0, 0, 0, 0.35);
  border-radius: 4px;
  color: #ffffff;
}

.text-caption-11 {
  font-size: 11px;
}
</style>
