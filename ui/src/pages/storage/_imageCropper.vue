<template>
  <div class="cropper-panel rounded-borders padi-border padi-bg-card p-3">
    <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1 mb-2">
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
        <b-button
          v-for="preset in aspectPresets"
          :key="preset.label"
          size="is-small"
          :type="activeAspect === preset.value ? 'is-primary' : 'is-light'"
          :outlined="activeAspect !== preset.value"
          @click="setAspect(preset.value)"
        >
          {{ preset.label }}
        </b-button>
      </div>
      <div class="is-size-7 has-text-grey is-family-monospace">
        {{ outputWidth }} × {{ outputHeight }} px
      </div>
    </div>

    <div ref="stageRef" class="cropper-stage">
      <div ref="wrapRef" class="cropper-image-wrap">
        <img
          ref="imgRef"
          :src="imageUrl"
          alt="Crop preview"
          class="cropper-image"
          draggable="false"
          @load="onImageLoad"
        />

        <div
          v-if="imageLoaded"
          class="crop-box"
          :style="cropBoxStyle"
          @pointerdown.stop="startInteraction($event, 'move')"
        >
          <span class="crop-grid-v crop-grid-v1"></span>
          <span class="crop-grid-v crop-grid-v2"></span>
          <span class="crop-grid-h crop-grid-h1"></span>
          <span class="crop-grid-h crop-grid-h2"></span>

          <span
            class="crop-handle crop-handle-nw"
            @pointerdown.stop="startInteraction($event, 'nw')"
          ></span>
          <span
            class="crop-handle crop-handle-ne"
            @pointerdown.stop="startInteraction($event, 'ne')"
          ></span>
          <span
            class="crop-handle crop-handle-sw"
            @pointerdown.stop="startInteraction($event, 'sw')"
          ></span>
          <span
            class="crop-handle crop-handle-se"
            @pointerdown.stop="startInteraction($event, 'se')"
          ></span>
        </div>
      </div>
    </div>

    <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1 mt-3">
      <b-button size="is-small" type="is-light" outlined @click="resetCrop">
        <i class="fa-solid fa-rotate-left mr-1"></i>
        <span>Reset</span>
      </b-button>
      <div class="is-flex is-align-items-center is-gap-1">
        <b-button size="is-small" type="is-light" outlined @click="emit('cancel')">
          Cancel
        </b-button>
        <b-button
          size="is-small"
          type="is-primary"
          :loading="applying"
          :disabled="!imageLoaded || applying"
          @click="applyCrop"
        >
          <i class="fa-solid fa-check mr-1"></i>
          <span>Apply Crop</span>
        </b-button>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch, onBeforeUnmount } from 'vue'

const props = defineProps({
  file: { type: File, required: true },
})

const emit = defineEmits(['apply', 'cancel'])

const aspectPresets = [
  { label: 'Free', value: null },
  { label: '1:1', value: 1 },
  { label: '4:3', value: 4 / 3 },
  { label: '16:9', value: 16 / 9 },
  { label: '3:4', value: 3 / 4 },
]

const MIN_SIZE = 24

const imgRef = ref(null)
const wrapRef = ref(null)
const stageRef = ref(null)
const imageUrl = ref('')
const imageLoaded = ref(false)
const applying = ref(false)

const naturalWidth = ref(0)
const naturalHeight = ref(0)
const displayWidth = ref(0)
const displayHeight = ref(0)

const activeAspect = ref(null)
const crop = ref({ x: 0, y: 0, w: 0, h: 0 })

let activeDrag = null
let resizeObserver = null

function revokeUrl() {
  if (imageUrl.value) {
    URL.revokeObjectURL(imageUrl.value)
    imageUrl.value = ''
  }
}

watch(
  () => props.file,
  (nextFile) => {
    revokeUrl()
    imageLoaded.value = false
    if (nextFile) {
      imageUrl.value = URL.createObjectURL(nextFile)
    }
  },
  { immediate: true }
)

const scaleX = computed(() => (displayWidth.value ? naturalWidth.value / displayWidth.value : 1))
const scaleY = computed(() => (displayHeight.value ? naturalHeight.value / displayHeight.value : 1))

const outputWidth = computed(() => Math.max(1, Math.round(crop.value.w * scaleX.value)))
const outputHeight = computed(() => Math.max(1, Math.round(crop.value.h * scaleY.value)))

const cropBoxStyle = computed(() => ({
  left: `${crop.value.x}px`,
  top: `${crop.value.y}px`,
  width: `${crop.value.w}px`,
  height: `${crop.value.h}px`,
}))

function updateDisplaySize() {
  const img = imgRef.value
  if (!img) return
  const rect = img.getBoundingClientRect()
  if (!rect.width || !rect.height) return

  const prevW = displayWidth.value
  const prevH = displayHeight.value
  displayWidth.value = rect.width
  displayHeight.value = rect.height

  if (prevW > 0 && prevH > 0 && crop.value.w > 0 && crop.value.h > 0) {
    const rx = rect.width / prevW
    const ry = rect.height / prevH
    crop.value = {
      x: crop.value.x * rx,
      y: crop.value.y * ry,
      w: crop.value.w * rx,
      h: crop.value.h * ry,
    }
  }
}

function initCropForAspect(aspect) {
  const dw = displayWidth.value
  const dh = displayHeight.value
  if (!dw || !dh) return

  if (!aspect) {
    crop.value = { x: 0, y: 0, w: dw, h: dh }
    return
  }

  let w = dw
  let h = w / aspect
  if (h > dh) {
    h = dh
    w = h * aspect
  }
  crop.value = {
    x: (dw - w) / 2,
    y: (dh - h) / 2,
    w,
    h,
  }
}

function onImageLoad() {
  const img = imgRef.value
  if (!img) return
  naturalWidth.value = img.naturalWidth || 0
  naturalHeight.value = img.naturalHeight || 0
  updateDisplaySize()
  initCropForAspect(activeAspect.value)
  imageLoaded.value = true

  if (!resizeObserver && img.parentElement) {
    resizeObserver = new ResizeObserver(() => {
      if (imageLoaded.value) updateDisplaySize()
    })
    resizeObserver.observe(img)
  }
}

function setAspect(value) {
  activeAspect.value = value
  initCropForAspect(value)
}

function resetCrop() {
  activeAspect.value = null
  initCropForAspect(null)
}

function clamp(val, min, max) {
  return Math.max(min, Math.min(max, val))
}

function startInteraction(event, mode) {
  if (!imageLoaded.value || activeDrag) return
  event.preventDefault()
  activeDrag = {
    mode,
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    startCrop: { ...crop.value },
  }
  window.addEventListener('pointermove', onPointerMove)
  window.addEventListener('pointerup', stopInteraction)
  window.addEventListener('pointercancel', stopInteraction)
}

function onPointerMove(event) {
  if (!activeDrag || event.pointerId !== activeDrag.pointerId) return
  const dx = event.clientX - activeDrag.startX
  const dy = event.clientY - activeDrag.startY
  const s = activeDrag.startCrop
  const dw = displayWidth.value
  const dh = displayHeight.value
  const minS = Math.min(MIN_SIZE, dw, dh)
  const aspect = activeAspect.value

  if (activeDrag.mode === 'move') {
    crop.value = {
      x: clamp(s.x + dx, 0, dw - s.w),
      y: clamp(s.y + dy, 0, dh - s.h),
      w: s.w,
      h: s.h,
    }
    return
  }

  let { x, y, w, h } = s

  if (activeDrag.mode === 'se') {
    w = clamp(s.w + dx, minS, dw - s.x)
    h = aspect ? w / aspect : clamp(s.h + dy, minS, dh - s.y)
    if (aspect && s.y + h > dh) {
      h = dh - s.y
      w = h * aspect
    }
  } else if (activeDrag.mode === 'sw') {
    const right = s.x + s.w
    w = clamp(s.w - dx, minS, right)
    h = aspect ? w / aspect : clamp(s.h + dy, minS, dh - s.y)
    if (aspect && s.y + h > dh) {
      h = dh - s.y
      w = h * aspect
    }
    x = right - w
  } else if (activeDrag.mode === 'ne') {
    const bottom = s.y + s.h
    w = clamp(s.w + dx, minS, dw - s.x)
    h = aspect ? w / aspect : clamp(s.h - dy, minS, bottom)
    if (aspect && bottom - h < 0) {
      h = bottom
      w = h * aspect
    }
    y = bottom - h
  } else if (activeDrag.mode === 'nw') {
    const right = s.x + s.w
    const bottom = s.y + s.h
    w = clamp(s.w - dx, minS, right)
    h = aspect ? w / aspect : clamp(s.h - dy, minS, bottom)
    if (aspect && bottom - h < 0) {
      h = bottom
      w = h * aspect
    }
    x = right - w
    y = bottom - h
  }

  crop.value = { x, y, w, h }
}

function stopInteraction(event) {
  if (activeDrag && event && event.pointerId !== undefined && event.pointerId !== activeDrag.pointerId) {
    return
  }
  activeDrag = null
  window.removeEventListener('pointermove', onPointerMove)
  window.removeEventListener('pointerup', stopInteraction)
  window.removeEventListener('pointercancel', stopInteraction)
}

function getOutputMime(file) {
  const t = (file.type || '').toLowerCase()
  if (t === 'image/jpeg' || t === 'image/jpg') return 'image/jpeg'
  if (t === 'image/webp') return 'image/webp'
  return 'image/png'
}

async function applyCrop() {
  const img = imgRef.value
  if (!img || !imageLoaded.value) return

  applying.value = true
  try {
    const sx = Math.max(0, Math.round(crop.value.x * scaleX.value))
    const sy = Math.max(0, Math.round(crop.value.y * scaleY.value))
    const sw = clamp(Math.round(crop.value.w * scaleX.value), 1, naturalWidth.value - sx)
    const sh = clamp(Math.round(crop.value.h * scaleY.value), 1, naturalHeight.value - sy)

    const canvas = document.createElement('canvas')
    canvas.width = sw
    canvas.height = sh
    const ctx = canvas.getContext('2d')
    if (!ctx) {
      emit('cancel')
      return
    }
    ctx.drawImage(img, sx, sy, sw, sh, 0, 0, sw, sh)

    const mime = getOutputMime(props.file)
    const quality = mime === 'image/png' ? undefined : 0.92
    const blob = await new Promise((resolve) => canvas.toBlob(resolve, mime, quality))
    if (!blob) {
      emit('cancel')
      return
    }

    const extMap = { 'image/jpeg': 'jpg', 'image/webp': 'webp', 'image/png': 'png' }
    const ext = extMap[mime] || 'png'
    const baseName = props.file.name.replace(/\.[^.]+$/, '')
    const croppedFile = new File([blob], `${baseName}.${ext}`, {
      type: mime,
      lastModified: Date.now(),
    })
    emit('apply', croppedFile)
  } finally {
    applying.value = false
  }
}

onBeforeUnmount(() => {
  stopInteraction()
  if (resizeObserver) {
    resizeObserver.disconnect()
    resizeObserver = null
  }
  revokeUrl()
})
</script>

<style scoped>
.cropper-stage {
  display: flex;
  justify-content: center;
  align-items: center;
  background: repeating-conic-gradient(rgba(128, 128, 128, 0.14) 0% 25%, transparent 0% 50%)
    50% / 16px 16px;
  border-radius: 6px;
  padding: 16px;
  overflow: hidden;
  user-select: none;
  touch-action: none;
}

.cropper-image-wrap {
  position: relative;
  display: inline-block;
  line-height: 0;
  max-width: 100%;
}

.cropper-image {
  display: block;
  max-width: 100%;
  max-height: min(360px, 46vh);
  width: auto;
  height: auto;
  pointer-events: none;
  user-select: none;
}

.crop-box {
  position: absolute;
  border: 2px solid #fff;
  box-shadow: 0 0 0 9999px rgba(0, 0, 0, 0.55);
  cursor: move;
  box-sizing: border-box;
  touch-action: none;
}

.crop-grid-v,
.crop-grid-h {
  position: absolute;
  pointer-events: none;
  background: rgba(255, 255, 255, 0.35);
}

.crop-grid-v {
  top: 0;
  bottom: 0;
  width: 1px;
}

.crop-grid-v1 {
  left: 33.333%;
}

.crop-grid-v2 {
  left: 66.666%;
}

.crop-grid-h {
  left: 0;
  right: 0;
  height: 1px;
}

.crop-grid-h1 {
  top: 33.333%;
}

.crop-grid-h2 {
  top: 66.666%;
}

.crop-handle {
  position: absolute;
  width: 14px;
  height: 14px;
  background: #fff;
  border: 2px solid #3273dc;
  border-radius: 2px;
  box-sizing: border-box;
  touch-action: none;
  z-index: 2;
}

.crop-handle::after {
  content: '';
  position: absolute;
  top: -12px;
  left: -12px;
  right: -12px;
  bottom: -12px;
}

.crop-handle-nw {
  top: -7px;
  left: -7px;
  cursor: nwse-resize;
}

.crop-handle-ne {
  top: -7px;
  right: -7px;
  cursor: nesw-resize;
}

.crop-handle-sw {
  bottom: -7px;
  left: -7px;
  cursor: nesw-resize;
}

.crop-handle-se {
  bottom: -7px;
  right: -7px;
  cursor: nwse-resize;
}

@media (pointer: coarse), (max-width: 640px) {
  .cropper-stage {
    padding: 18px;
  }

  .cropper-image {
    max-height: min(300px, 40vh);
  }

  .crop-handle {
    width: 18px;
    height: 18px;
    border-radius: 3px;
  }

  .crop-handle-nw {
    top: -9px;
    left: -9px;
  }

  .crop-handle-ne {
    top: -9px;
    right: -9px;
  }

  .crop-handle-sw {
    bottom: -9px;
    left: -9px;
  }

  .crop-handle-se {
    bottom: -9px;
    right: -9px;
  }
}
</style>
