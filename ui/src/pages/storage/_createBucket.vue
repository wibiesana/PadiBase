<template>
  <b-modal :model-value="modelValue" @update:model-value="emit('update:modelValue', $event)" has-modal-card :can-cancel="['escape', 'outside']" >
    <div class="modal-w-440 padi-modal-card rounded-borders">
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
          <div class="modal-icon-32 is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light rounded-borders">
            <i class="fa-solid fa-box-archive is-size-7"></i>
          </div>
          <div class="is-size-6 has-text-weight-bold">Create New Storage Bucket</div>
        </div>
        <b-button outlined rounded size="is-small" type="is-dark" @click="emit('update:modelValue', false)"><i class="fa-solid fa-xmark"></i></b-button>
      </div>

      <section class="is-gap-1">
        <div class="is-size-7 has-text-grey-light">
          Create a storage bucket to group media files (e.g.
          <code class="has-text-primary">avatar</code>, <code class="has-text-primary">banners</code>,
          <code class="has-text-primary">documents</code>).
        </div>
        <div>
          <label class="is-block is-size-7 has-text-weight-bold mb-1">Bucket Name:</label>
          <input
            v-model="newBucketNameInput"
            type="text"
            placeholder="e.g. avatar"
            class="input is-small is-fullwidth is-family-monospace rounded-borders"
            @keyup.enter="submitCreateBucket"
          />
        </div>
      </section>

      <div class="is-flex is-flex-justify-content-flex-end is-gap-1 px-5 py-2 padi-border-t padi-bg-base">
        <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="emit('update:modelValue', false)">Cancel</button>
        <button type="button" class="button is-primary is-small rounded-borders" @click="submitCreateBucket">Create Bucket</button>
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
    ui.notify({ type: 'positive', message: `Bucket "${clean}" created successfully!` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
  }
}
</script>

<style scoped>
.modal-w-440 {
  width: 440px;
  max-width: 94vw;
}

.modal-icon-32 {
  width: 32px;
  height: 32px;
}
</style>
