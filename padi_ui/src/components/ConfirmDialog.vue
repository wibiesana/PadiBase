<template>
  <q-dialog ref="dialogRef" :persistent="persistent" @hide="onDialogHide">
    <q-card class="padi-modal-card padi-confirm-dialog rounded-borders">
      <!-- Header -->
      <q-card-section class="row items-center justify-between q-px-lg q-py-md padi-border-b">
        <div class="row items-center q-gutter-x-sm no-wrap">
          <div class="modal-icon-34 row items-center justify-center rounded-borders" :class="badgeClass">
            <q-icon :name="resolvedIcon" size="18px" />
          </div>
          <div class="text-subtitle2 text-weight-bolder text-padi-main">
            {{ title }}
          </div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" @click="onDialogCancel" />
      </q-card-section>

      <!-- Body -->
      <q-card-section class="q-px-lg q-py-md q-gutter-y-md">
        <div class="text-body2 text-padi-sec lh-normal">
          {{ message }}
        </div>

        <div
          v-if="warningNote"
          class="q-pa-sm padi-badge-rose rounded-borders text-caption text-weight-medium lh-normal"
        >
          {{ warningNote }}
        </div>

        <div v-if="prompt">
          <q-input
            v-model="promptValue"
            dark
            outlined
            dense
            autofocus
            :placeholder="promptPlaceholder"
            input-class="font-mono"
            color="negative"
            @keyup.enter="handleConfirm"
          />
        </div>
      </q-card-section>

      <!-- Actions -->
      <q-card-actions align="right" class="q-px-lg q-py-sm q-gutter-x-sm padi-border-t padi-bg-base">
        <q-btn
          flat
          no-caps
          :label="cancelLabel"
          color="grey-4"
          class="padi-confirm-cancel-btn"
          @click="onDialogCancel"
        />
        <q-btn
          unelevated
          no-caps
          :label="okLabel"
          :color="okColor"
          :icon="resolvedOkIcon"
          :disable="isOkDisabled"
          class="text-weight-bold q-px-md"
          @click="handleConfirm"
        />
      </q-card-actions>
    </q-card>
  </q-dialog>
</template>

<script setup>
import { ref, computed } from 'vue'
import { useDialogPluginComponent } from 'quasar'

const props = defineProps({
  title: { type: String, default: 'Confirm Action' },
  message: { type: String, default: '' },
  warningNote: { type: String, default: '' },
  variant: {
    type: String,
    default: 'danger',
    validator: (v) => ['danger', 'warning', 'info'].includes(v),
  },
  icon: { type: String, default: '' },
  okLabel: { type: String, default: 'Confirm' },
  okColor: { type: String, default: 'negative' },
  okIcon: { type: String, default: '' },
  cancelLabel: { type: String, default: 'Cancel' },
  persistent: { type: Boolean, default: true },
  prompt: { type: Boolean, default: false },
  promptPlaceholder: { type: String, default: '' },
  confirmKeyword: { type: String, default: '' },
})

defineEmits([...useDialogPluginComponent.emits])

const { dialogRef, onDialogHide, onDialogOK, onDialogCancel } = useDialogPluginComponent()
const promptValue = ref('')

const badgeClass = computed(() => {
  if (props.variant === 'warning') return 'padi-badge-amber'
  if (props.variant === 'info') return 'padi-badge-emerald'
  return 'padi-badge-rose'
})

const resolvedIcon = computed(() => {
  if (props.icon) return props.icon
  if (props.variant === 'warning') return 'fa-solid fa-triangle-exclamation'
  if (props.variant === 'info') return 'fa-solid fa-circle-info'
  return 'fa-solid fa-trash-can'
})

const resolvedOkIcon = computed(() => {
  if (props.okIcon) return props.okIcon
  if (props.variant === 'danger') return 'fa-solid fa-trash-can'
  return undefined
})

const isOkDisabled = computed(() => {
  if (!props.prompt || !props.confirmKeyword) return false
  return promptValue.value.trim().toLowerCase() !== props.confirmKeyword.trim().toLowerCase()
})

function handleConfirm() {
  if (isOkDisabled.value) return
  onDialogOK(props.prompt ? promptValue.value : true)
}
</script>

<style scoped lang="scss">
.padi-confirm-dialog {
  width: 100%;
  max-width: 440px;
}

.padi-confirm-cancel-btn {
  border: 1px solid #1e293b;
  padding: 6px 14px;
}
</style>
