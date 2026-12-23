<template>
  <b-modal
    :model-value="modelValue"
    has-modal-card
    :can-cancel="['escape', 'outside']"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <div class="modal-w-460 padi-modal-card rounded-borders">
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b">
        <div class="is-flex is-align-items-center is-gap-1 min-width-0" style="flex: 1">
          <div class="modal-icon-34 is-flex is-align-items-center is-justify-content-center tag is-danger is-light rounded-borders is-flex-shrink-0">
            <i class="fa-solid fa-triangle-exclamation text-body2"></i>
          </div>
          <div class="is-size-6 has-text-weight-bold delete-table-title">
            Drop Table "{{ table?.name }}"
          </div>
        </div>
        <b-button outlined rounded size="is-small" type="is-dark" class="is-flex-shrink-0" @click="emit('update:modelValue', false)">
          <i class="fa-solid fa-xmark"></i>
        </b-button>
      </div>

      <section class="is-gap-2">
        <b-message type="is-danger" size="is-small" class="mb-0 delete-alert-msg">
          All records and schema definitions inside table <strong class="is-family-monospace">"{{ table?.name }}"</strong> will be permanently deleted and cannot be recovered!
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
            @keyup.enter="confirmDeleteTableSubmit"
          />
        </div>
      </section>

      <div class="is-flex is-flex-justify-content-flex-end is-gap-1 px-5 py-2 padi-border-t padi-bg-base">
        <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="emit('update:modelValue', false)">
          Cancel
        </button>
        <button
          type="button"
          class="button is-danger is-small rounded-borders"
          :disabled="deleteConfirmText.trim().toLowerCase() !== 'delete' || deleting"
          @click="confirmDeleteTableSubmit"
        >
          <i class="fa-solid fa-trash-can text-caption-11"></i>
          <span>Drop Table</span>
        </button>
      </div>
    </div>
  </b-modal>
</template>

<script setup>
import { ref, watch } from 'vue'
import { useBuefyUi } from '@/utils/buefyUi'
import { useTablesStore } from '../../stores/table'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  table: { type: Object, default: null },
})

const emit = defineEmits(['update:modelValue', 'deleted'])

const store = useTablesStore()
const ui = useBuefyUi()
const deleteConfirmText = ref('')
const deleting = ref(false)

watch(
  () => props.modelValue,
  (open) => {
    if (open) deleteConfirmText.value = ''
  }
)

async function confirmDeleteTableSubmit() {
  if (deleteConfirmText.value.trim().toLowerCase() !== 'delete' || !props.table?.name) {
    ui.notify({ type: 'warning', message: 'Must type "delete" to drop table' })
    return
  }
  deleting.value = true
  try {
    const name = props.table.name
    await store.deleteTable(name)
    emit('update:modelValue', false)
    emit('deleted', name)
    ui.notify({ type: 'positive', message: `Table "${name}" deleted successfully` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
  } finally {
    deleting.value = false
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

.text-caption-11 {
  font-size: 11px;
}

.delete-table-title {
  min-width: 0;
  overflow-wrap: anywhere;
}

.delete-alert-msg :deep(.message-body) {
  line-height: 1.5;
  overflow-wrap: anywhere;
}
</style>
