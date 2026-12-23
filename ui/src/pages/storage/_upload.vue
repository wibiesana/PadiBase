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
            <b-field
              label="Select Bucket:"
              :type="bucketError ? 'is-danger' : ''"
              :message="bucketError"
            >
              <b-select v-model="uploadBucketSelect" expanded size="is-small" custom-class="is-family-monospace">
                <option value="" disabled>-- Choose Bucket --</option>
                <option v-for="b in storage.buckets" :key="b.name" :value="b.name">
                  {{ b.name }}
                </option>
              </b-select>
            </b-field>
          </div>
          <div class="column is-12 is-6-tablet">
            <b-field
              label="Or New Bucket Name:"
              :type="bucketError ? 'is-danger' : ''"
            >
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

        <div v-if="showCropper && originalFile">
          <div class="is-flex is-align-items-center is-justify-content-space-between mb-2">
            <span class="is-size-7 has-text-weight-semibold">Crop Image</span>
            <span class="is-size-7 has-text-grey">Drag box or corners to adjust</span>
          </div>
          <ImageCropper
            :file="originalFile"
            @apply="onCropApplied"
            @cancel="showCropper = false"
          />
        </div>

        <template v-else>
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

          <div v-if="selectedFile" class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1 p-2 padi-bg-card padi-border rounded-borders mt-2">
            <div class="is-flex is-align-items-center is-gap-1 upload-file-meta">
              <img
                v-if="previewUrl && isCroppableImage"
                :src="previewUrl"
                alt="Preview"
                class="upload-preview-thumb rounded-borders"
              />
              <div class="is-flex is-flex-direction-column upload-file-text">
                <b-tag type="is-primary" attached closable class="upload-file-tag" @close="clearSelectedFile">
                  <span class="upload-file-name">{{ selectedFile.name }} ({{ formatBytes(selectedFile.size) }})</span>
                </b-tag>
                <span v-if="imageMeta" class="is-size-7 has-text-grey mt-1">
                  {{ imageMeta.width }} × {{ imageMeta.height }} px
                  <span v-if="isCropped" class="has-text-success ml-1">• Cropped</span>
                </span>
              </div>
            </div>

            <div v-if="isCroppableImage" class="is-flex is-align-items-center is-gap-1">
              <b-button
                v-if="isCropped"
                size="is-small"
                type="is-light"
                outlined
                @click="revertToOriginal"
              >
                <i class="fa-solid fa-rotate-left mr-1"></i>
                <span>Original</span>
              </b-button>
              <b-button
                size="is-small"
                type="is-info"
                outlined
                @click="openCropper"
              >
                <i class="fa-solid fa-crop mr-1"></i>
                <span>Crop</span>
              </b-button>
            </div>
          </div>
        </template>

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
          :disabled="uploading || !selectedFile || showCropper"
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
import { ref, computed, watch, onBeforeUnmount } from 'vue'
import { useBuefyUi } from '@/utils/buefyUi'
import { useStorageStore } from '../../stores/storage'
import ImageCropper from './_imageCropper.vue'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
})

const emit = defineEmits(['update:modelValue'])

const storage = useStorageStore()
const ui = useBuefyUi()

const uploadBucketSelect = ref('')
const uploadNewBucketName = ref('')
const bucketError = ref('')
const selectedFile = ref(null)
const originalFile = ref(null)
const isCropped = ref(false)
const showCropper = ref(false)
const previewUrl = ref('')
const imageMeta = ref(null)
const uploading = ref(false)
const optimizeWebp = ref(true)

const CROPPABLE_TYPES = ['image/png', 'image/jpeg', 'image/jpg', 'image/webp', 'image/bmp']

const isCroppableImage = computed(() => {
  if (!selectedFile.value) return false
  return CROPPABLE_TYPES.includes((selectedFile.value.type || '').toLowerCase())
})

let ignoreNextFileReset = false

function revokePreview() {
  if (previewUrl.value) {
    URL.revokeObjectURL(previewUrl.value)
    previewUrl.value = ''
  }
  imageMeta.value = null
}

function loadImagePreview(file) {
  revokePreview()
  if (!file || !CROPPABLE_TYPES.includes((file.type || '').toLowerCase())) return
  const url = URL.createObjectURL(file)
  previewUrl.value = url
  const img = new Image()
  img.onload = () => {
    if (previewUrl.value === url) {
      imageMeta.value = { width: img.naturalWidth, height: img.naturalHeight }
    }
  }
  img.src = url
}

function clearSelectedFile() {
  selectedFile.value = null
  originalFile.value = null
  isCropped.value = false
  showCropper.value = false
  revokePreview()
}

function openCropper() {
  if (!originalFile.value) originalFile.value = selectedFile.value
  showCropper.value = true
}

function onCropApplied(croppedFile) {
  ignoreNextFileReset = true
  selectedFile.value = croppedFile
  isCropped.value = true
  showCropper.value = false
  loadImagePreview(croppedFile)
}

function revertToOriginal() {
  if (!originalFile.value) return
  ignoreNextFileReset = true
  selectedFile.value = originalFile.value
  isCropped.value = false
  loadImagePreview(originalFile.value)
}

watch(selectedFile, (file) => {
  if (ignoreNextFileReset) {
    ignoreNextFileReset = false
    return
  }
  originalFile.value = file || null
  isCropped.value = false
  showCropper.value = false
  loadImagePreview(file)
})

onBeforeUnmount(() => {
  revokePreview()
})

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

watch(uploadBucketSelect, (selected) => {
  if (!selected) return
  if (uploadNewBucketName.value) uploadNewBucketName.value = ''
  if (bucketError.value) bucketError.value = ''
})

watch(uploadNewBucketName, (newName) => {
  if (!newName || !newName.trim()) return
  if (uploadBucketSelect.value) uploadBucketSelect.value = ''
  if (bucketError.value) bucketError.value = ''
})

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return
    clearSelectedFile()
    uploadNewBucketName.value = ''
    bucketError.value = ''
    if (storage.selectedBucket && storage.selectedBucket !== '__all__') {
      uploadBucketSelect.value = storage.selectedBucket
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
    bucketError.value = 'Bucket is required. Please select or enter a bucket name.'
    ui.notify({ type: 'warning', message: 'Please select or enter a bucket name first.' })
    return
  }
  bucketError.value = ''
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

.upload-preview-thumb {
  width: 44px;
  height: 44px;
  object-fit: cover;
  flex-shrink: 0;
  border: 1px solid rgba(128, 128, 128, 0.25);
}

.upload-file-meta {
  min-width: 0;
  flex: 1 1 200px;
}

.upload-file-text {
  min-width: 0;
  max-width: 100%;
}

.upload-file-tag {
  max-width: 100%;
}

.upload-file-name {
  display: inline-block;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
