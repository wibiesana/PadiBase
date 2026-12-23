<template>
  <b-modal :model-value="modelValue" @update:model-value="emit('update:modelValue', $event)" has-modal-card :can-cancel="['escape', 'outside']" >
    <div class="modal-w-460 padi-modal-card rounded-borders">
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
          <div class="modal-icon-34 is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-danger is-light rounded-borders">
            <i class="fa-solid fa-triangle-exclamation text-body2"></i>
          </div>
          <div class="is-size-6 has-text-weight-bold">
            Delete Bucket "{{ bucket?.name }}"
          </div>
        </div>
        <b-button outlined rounded size="is-small" type="is-dark" @click="emit('update:modelValue', false)"><i class="fa-solid fa-xmark"></i></b-button>
      </div>

      <section class="is-gap-2">
        <b-message type="is-danger" size="is-small" class="mb-0 delete-alert-msg">
          All files inside bucket <strong class="is-family-monospace">"{{ bucket?.name }}"</strong> will be permanently deleted and cannot be recovered!
        </b-message>

        <div>
          <label class="is-block is-size-7 mb-1">
            Type <code class="has-text-danger has-text-weight-bold">delete</code> below to confirm:
          </label>
          <input
            v-model="deleteConfirmText"
            type="text"
            placeholder="Type delete here..."
            class="input is-small is-fullwidth is-family-monospace rounded-borders"
            @keyup.enter="confirmDeleteBucketSubmit"
          />
        </div>
      </section>

      <div class="is-flex is-flex-justify-content-flex-end is-gap-1 px-5 py-2 padi-border-t padi-bg-base">
        <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="emit('update:modelValue', false)">Cancel</button>
        <button
          type="button"
          class="button is-danger is-small rounded-borders"
          :disabled="deleteConfirmText.trim().toLowerCase() !== 'delete'"
          @click="confirmDeleteBucketSubmit"
        >
          <i class="fa-solid fa-trash-can text-caption-11"></i>
          <span>Delete Permanently</span>
        </button>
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
  bucket: { type: Object, default: null },
})

const emit = defineEmits(['update:modelValue'])

const storage = useStorageStore()
const ui = useBuefyUi()
const deleteConfirmText = ref('')

watch(
  () => props.modelValue,
  (open) => {
    if (open) deleteConfirmText.value = ''
  }
)

async function confirmDeleteBucketSubmit() {
  if (deleteConfirmText.value.trim().toLowerCase() !== 'delete' || !props.bucket) {
    ui.notify({ type: 'warning', message: 'Must type "delete" to delete bucket' })
    return
  }
  try {
    const name = props.bucket.name
    await storage.deleteBucket(name)
    emit('update:modelValue', false)
    ui.notify({ type: 'positive', message: `Bucket "${name}" permanently deleted.` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
  }
}
</script>

<style scoped>
.modal-w-460 {
  width: 460px;
  max-width: 94vw;
}

.modal-icon-34 {
  width: 34px;
  height: 34px;
}

.lh-normal {
  line-height: 1.5;
}

.text-caption-11 {
  font-size: 11px;
}

.delete-alert-msg :deep(.message-body) {
  line-height: 1.5;
  overflow-wrap: anywhere;
}
</style>
