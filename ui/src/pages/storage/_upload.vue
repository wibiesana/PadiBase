<template>
  <b-modal
    :model-value="modelValue"
    
    
    @update:model-value="emit('update:modelValue', $event)"
   has-modal-card :can-cancel="['escape', 'outside']" class="padi-buefy-drawer">
    <div class="drawer-w-620 padi-drawer-card is-flex is-flex-direction-column full-height is-flex-wrap-nowrap rounded-borders">
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b is-flex-shrink-0">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
          <div class="modal-icon-36 is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light rounded-borders">
            <i class="fa-solid fa-cloud-arrow-up text-body2"></i>
          </div>
          <div>
            <div class="is-size-6 has-text-weight-bold">Upload to Storage</div>
            <div class="is-size-7 has-text-grey-light text-caption-11">
              Upload files to a storage bucket and copy the link to save in your table.
            </div>
          </div>
        </div>
        <b-button outlined rounded size="is-small" type="is-dark" @click="emit('update:modelValue', false)"><i class="fa-solid fa-xmark"></i></b-button>
      </div>

      <section class="is-flex-grow-1 scroll is-gap-2 px-5 py-4">
        <div class="columns is-multiline is-variable is-2">
          <div class="column is-12 is-6-tablet">
            <b-field label="Select Bucket:">
              <b-select v-model="uploadBucketSelect" expanded size="is-small" custom-class="is-family-monospace">
                <option value="" disabled>-- Choose Bucket --</option>
                <option v-for="b in storage.buckets" :key="b.name" :value="b.name">
                  {{ b.name }}
                </option>
              </b-select>
            </b-field>
          </div>
          <div class="column is-12 is-6-tablet">
            <b-field label="Or New Bucket Name:">
              <b-input
                v-model="uploadNewBucketName"
                type="text"
                size="is-small"
                placeholder="e.g. avatar, media, banners..."
                custom-class="is-family-monospace"
              />
            </b-field>
          </div>
        </div>

        <b-message type="is-primary" size="is-small">
          <strong>Storage-First Architecture:</strong> Files are stored directly in user-created Storage
          Buckets (e.g. <code class="is-family-monospace">/api/storage/avatar/filename.png</code>). Copy the generated
          URL to use in your tables or apps.
        </b-message>

        <b-field label="Choose File:">
          <b-upload v-model="selectedFile" drag-drop expanded>
            <section class="section has-text-centered" style="padding: 2rem 1rem">
              <div class="content has-text-centered">
                <p>
                  <i class="fa-solid fa-cloud-arrow-up fa-2x has-text-primary"></i>
                </p>
                <p class="has-text-weight-bold">
                  {{ selectedFile ? selectedFile.name : 'Drop your file here or click to upload' }}
                </p>
                <p class="is-size-7 has-text-grey-light">
                  {{
                    selectedFile
                      ? formatBytes(selectedFile.size)
                      : 'Images, PDFs, media & documents up to 50MB'
                  }}
                </p>
              </div>
            </section>
          </b-upload>
        </b-field>

        <div v-if="selectedFile" class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between p-2 padi-bg-card padi-border rounded-borders mt-2">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 ellipsis">
            <b-tag type="is-primary" attached closable @close="selectedFile = null">
              {{ selectedFile.name }} ({{ formatBytes(selectedFile.size) }})
            </b-tag>
          </div>
        </div>

        <div class="mt-3">
          <b-checkbox v-model="optimizeWebp" type="is-primary" size="is-small">
            Optimize raster images (PNG/JPG) to WebP before upload (max 2048px)
          </b-checkbox>
        </div>
      </section>

      <div class="is-flex is-flex-justify-content-flex-end is-gap-1 px-5 py-4 padi-border-t padi-bg-base">
        <b-button type="is-light" outlined size="is-small" @click="emit('update:modelValue', false)">
          Cancel
        </b-button>
        <b-button
          type="is-primary"
          size="is-small"
          :loading="uploading"
          :disabled="uploading || !selectedFile"
          @click="submitUpload"
        >
          <i class="fa-solid fa-arrow-up-from-bracket mr-1"></i>
          <span>{{ uploading ? 'Uploading...' : 'Start Upload' }}</span>
        </b-button>
      </div>
    </div>
  </b-modal>
</template>

<script setup>
import { ref, watch } from 'vue'
import { useBuefyUi } from '@/utils/buefyUi'
import { useStorageStore } from '../../stores/storage'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
})

const emit = defineEmits(['update:modelValue'])

const storage = useStorageStore()
const ui = useBuefyUi()

const uploadBucketSelect = ref('')
const uploadNewBucketName = ref('')
const selectedFile = ref(null)
const uploading = ref(false)
const optimizeWebp = ref(true)

async function optimizeImageToWebp(file) {
  const optimizableTypes = ['image/png', 'image/jpeg', 'image/jpg', 'image/bmp']
  if (!optimizableTypes.includes((file.type || '').toLowerCase())) {
    return file
  }
  const objectUrl = URL.createObjectURL(file)
  try {
    const img = await new Promise((resolve, reject) => {
      const el = new Image()
      el.onload = () => resolve(el)
      el.onerror = reject
      el.src = objectUrl
    })
    const maxDim = 2048
    let width = img.naturalWidth || img.width
    let height = img.naturalHeight || img.height
    if (!width || !height) return file
    if (width > maxDim || height > maxDim) {
      const ratio = Math.min(maxDim / width, maxDim / height)
      width = Math.round(width * ratio)
      height = Math.round(height * ratio)
    }
    const canvas = document.createElement('canvas')
    canvas.width = width
    canvas.height = height
    const ctx = canvas.getContext('2d')
    if (!ctx) return file
    ctx.drawImage(img, 0, 0, width, height)
    const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/webp', 0.85))
    if (!blob || blob.size >= file.size) {
      return file
    }
    const baseName = file.name.replace(/\.[^.]+$/, '')
    return new File([blob], `${baseName}.webp`, { type: 'image/webp', lastModified: Date.now() })
  } catch {
    return file
  } finally {
    URL.revokeObjectURL(objectUrl)
  }
}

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

async function submitUpload() {
  const targetBucket = (uploadNewBucketName.value.trim() || uploadBucketSelect.value || '')
    .toLowerCase()
    .replace(/[^a-z0-9_-]/g, '_')
  if (!targetBucket) {
    ui.notify({ type: 'warning', message: 'Please select or enter a bucket name first.' })
    return
  }
  if (!selectedFile.value) return

  uploading.value = true
  try {
    if (uploadNewBucketName.value.trim()) {
      await storage.createBucket(targetBucket)
    }
    const fileToUpload = optimizeWebp.value
      ? await optimizeImageToWebp(selectedFile.value)
      : selectedFile.value
    await storage.uploadFile(targetBucket, fileToUpload)
    storage.selectedBucket = targetBucket
    emit('update:modelValue', false)
    ui.notify({ type: 'positive', message: `File uploaded successfully to bucket "${targetBucket}"` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
  } finally {
    uploading.value = false
  }
}
</script>

<style scoped>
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
