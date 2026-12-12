<template>
  <q-dialog :model-value="modelValue" @update:model-value="emit('update:modelValue', $event)">
    <q-card class="modal-w-440 padi-modal-card rounded-borders">
      <div class="row items-center justify-between q-px-lg q-py-md padi-border-b">
        <div class="row items-center q-gutter-x-sm">
          <div class="modal-icon-32 row items-center justify-center padi-badge-emerald rounded-borders">
            <i class="fa-solid fa-box-archive text-caption"></i>
          </div>
          <div class="text-subtitle2 text-weight-bolder text-padi-main">Create New Storage Bucket</div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <q-card-section class="q-gutter-y-sm">
        <div class="text-caption text-padi-muted">
          Create a storage bucket to group media files (e.g.
          <code class="text-emerald">avatar</code>, <code class="text-emerald">banners</code>,
          <code class="text-emerald">documents</code>).
        </div>
        <div>
          <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Bucket Name:</label>
          <input
            v-model="newBucketNameInput"
            type="text"
            placeholder="e.g. avatar"
            class="padi-input full-width font-mono rounded-borders"
            @keyup.enter="submitCreateBucket"
          />
        </div>
      </q-card-section>

      <div class="row justify-end q-gutter-x-sm q-px-lg q-py-sm padi-border-t padi-bg-base">
        <button type="button" class="padi-btn-outline rounded-borders" @click="emit('update:modelValue', false)">Cancel</button>
        <button type="button" class="padi-btn-emerald rounded-borders" @click="submitCreateBucket">Create Bucket</button>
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
const newBucketNameInput = ref('')

watch(
  () => props.modelValue,
  (open) => {
    if (open) newBucketNameInput.value = ''
  }
)

async function submitCreateBucket() {
  const clean = newBucketNameInput.value
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9_-]/g, '_')
  if (!clean) return
  try {
    await storage.createBucket(clean)
    storage.selectedBucket = clean
    emit('update:modelValue', false)
    $q.notify({ type: 'positive', message: `Bucket "${clean}" created successfully!` })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  }
}
</script>

<style scoped lang="scss">
.modal-w-440 {
  width: 440px;
  max-width: 94vw;
}

.modal-icon-32 {
  width: 32px;
  height: 32px;
}
</style>
