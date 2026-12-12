<template>
  <q-dialog :model-value="modelValue" @update:model-value="emit('update:modelValue', $event)">
    <q-card class="modal-w-460 padi-modal-card rounded-borders">
      <div class="row items-center justify-between q-px-lg q-py-md padi-border-b">
        <div class="row items-center q-gutter-x-sm">
          <div class="modal-icon-34 row items-center justify-center padi-badge-rose rounded-borders">
            <i class="fa-solid fa-triangle-exclamation text-body2"></i>
          </div>
          <div class="text-subtitle2 text-weight-bolder text-padi-main">
            Delete Bucket "{{ bucket?.name }}"
          </div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <q-card-section class="q-gutter-y-md">
        <div class="badge-alert q-pa-sm padi-badge-rose rounded-borders text-caption text-weight-medium lh-normal">
          All files inside bucket <strong class="font-mono">"{{ bucket?.name }}"</strong> will be permanently deleted and cannot be recovered!
        </div>

        <div>
          <label class="block text-caption text-padi-sec q-mb-xs">
            Type <code class="text-rose text-weight-bolder">delete</code> below to confirm:
          </label>
          <input
            v-model="deleteConfirmText"
            type="text"
            placeholder="Type delete here..."
            class="padi-input full-width font-mono rounded-borders"
            @keyup.enter="confirmDeleteBucketSubmit"
          />
        </div>
      </q-card-section>

      <div class="row justify-end q-gutter-x-sm q-px-lg q-py-sm padi-border-t padi-bg-base">
        <button type="button" class="padi-btn-outline rounded-borders" @click="emit('update:modelValue', false)">Cancel</button>
        <button
          type="button"
          class="padi-btn-danger rounded-borders"
          :disabled="deleteConfirmText.trim().toLowerCase() !== 'delete'"
          @click="confirmDeleteBucketSubmit"
        >
          <i class="fa-solid fa-trash-can text-caption-11"></i>
          <span>Delete Permanently</span>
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
  bucket: { type: Object, default: null },
})

const emit = defineEmits(['update:modelValue'])

const storage = useStorageStore()
const $q = useQuasar()
const deleteConfirmText = ref('')

watch(
  () => props.modelValue,
  (open) => {
    if (open) deleteConfirmText.value = ''
  }
)

async function confirmDeleteBucketSubmit() {
  if (deleteConfirmText.value.trim().toLowerCase() !== 'delete' || !props.bucket) {
    $q.notify({ type: 'warning', message: 'Must type "delete" to delete bucket' })
    return
  }
  try {
    const name = props.bucket.name
    await storage.deleteBucket(name)
    emit('update:modelValue', false)
    $q.notify({ type: 'positive', message: `Bucket "${name}" permanently deleted.` })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  }
}
</script>

<style scoped lang="scss">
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
</style>
