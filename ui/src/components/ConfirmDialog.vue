<template>
  <b-modal
    :model-value="modelValue"
    :can-cancel="persistent ? false : ['escape', 'outside']"
    has-modal-card
    @update:model-value="emit('update:modelValue', $event)"
  >
    <div class="modal-card padi-confirm-dialog">
      <header class="modal-card-head">
        <div class="is-flex is-align-items-center is-gap-1 is-flex-wrap-nowrap min-width-0" style="flex: 1">
          <div class="modal-icon-34 is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center rounded-borders is-flex-shrink-0" :class="badgeClass">
            <i :class="resolvedIcon" style="font-size: 16px"></i>
          </div>
          <p class="modal-card-title is-size-6 has-text-weight-bold confirm-dialog-text">{{ title }}</p>
        </div>
        <button type="button" class="delete is-flex-shrink-0" aria-label="close" @click="handleCancel"></button>
      </header>

      <section class="modal-card-body is-gap-2">
        <div class="confirm-dialog-text" style="font-size: 13px; line-height: 1.5">
          {{ message }}
        </div>

        <div
          v-if="warningNote"
          class="padi-dialog-warning-note mt-0"
        >
          {{ warningNote }}
        </div>

        <b-field v-if="prompt">
          <b-input
            v-model="promptValue"
            autofocus
            :placeholder="promptPlaceholder"
            custom-class="is-family-monospace"
            @keyup.enter="handleConfirm"
          />
        </b-field>
      </section>

      <footer class="modal-card-foot is-justify-content-flex-end is-gap-1">
        <b-button type="is-light" outlined size="is-small" @click="handleCancel">
          {{ cancelLabel }}
        </b-button>
        <b-button
          :type="buefyOkType"
          size="is-small"
          :icon-left="resolvedOkIcon"
          :disabled="isOkDisabled"
          @click="handleConfirm"
        >
          {{ okLabel }}
        </b-button>
      </footer>
    </div>
  </b-modal>
</template>

<script setup>
import { ref, computed } from 'vue'

const props = defineProps({
  modelValue: { type: Boolean, default: true },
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

const emit = defineEmits(['update:modelValue', 'ok', 'cancel'])
const promptValue = ref('')

const badgeClass = computed(() => {
  if (props.variant === 'warning') return 'padi-badge-amber'
  if (props.variant === 'info') return 'padi-badge-emerald'
  return 'padi-badge-rose'
})

const buefyOkType = computed(() => {
  if (props.okColor === 'positive' || props.variant === 'info') return 'is-primary'
  if (props.okColor === 'warning' || props.variant === 'warning') return 'is-warning'
  return 'is-danger'
})

const resolvedIcon = computed(() => {
  if (props.icon) return props.icon
  if (props.variant === 'warning') return 'fa-solid fa-triangle-exclamation'
  if (props.variant === 'info') return 'fa-solid fa-circle-info'
  return 'fa-solid fa-trash-can'
})

const resolvedOkIcon = computed(() => {
  if (props.okIcon) return props.okIcon.replace(/^fa-\w+\s+fa-/, '')
  if (props.variant === 'danger') return 'trash-can'
  return ''
})

const isOkDisabled = computed(() => {
  if (!props.prompt || !props.confirmKeyword) return false
  return promptValue.value.trim().toLowerCase() !== props.confirmKeyword.trim().toLowerCase()
})

function handleConfirm() {
  if (isOkDisabled.value) return
  emit('ok', props.prompt ? promptValue.value : true)
  emit('update:modelValue', false)
}

function handleCancel() {
  emit('cancel')
  emit('update:modelValue', false)
}
</script>

<style scoped>
.padi-confirm-dialog {
  width: min(460px, 95vw);
  max-width: 95vw;
}

.confirm-dialog-text {
  min-width: 0;
  overflow-wrap: anywhere;
  word-break: break-word;
}
</style>
