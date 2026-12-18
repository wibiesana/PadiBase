<template>
  <div ref="rootRef" class="padi-searchable-select is-relative">
    <button
      type="button"
      class="input is-small is-fullwidth is-family-monospace rounded-borders padi-ss-trigger"
      :class="{ 'has-text-weight-bold': bold, 'padi-ss-trigger--open': open }"
      @click="toggleOpen"
    >
      <span class="ellipsis">{{ selectedLabel || placeholder }}</span>
      <i class="fa-solid fa-chevron-down padi-ss-chevron" :class="{ 'padi-ss-chevron--open': open }"></i>
    </button>

    <div v-if="open" class="padi-ss-menu padi-bg-card padi-border rounded-borders">
      <div class="padi-ss-search-wrap p-1 padi-border-b">
        <div class="padi-search-wrap">
          <i class="fa-solid fa-magnifying-glass search-icon has-text-grey"></i>
          <input
            ref="searchInputRef"
            v-model="query"
            type="text"
            :placeholder="searchPlaceholder"
            class="input is-small is-family-monospace rounded-borders"
            @keydown.esc.stop="close"
            @keydown.enter.prevent="selectFirstMatch"
          />
          <i
            v-if="query"
            class="fa-solid fa-xmark is-clickable has-text-grey search-clear-icon"
            @click="query = ''"
          ></i>
        </div>
      </div>

      <div class="padi-ss-list overflow-auto">
        <button
          v-for="opt in filteredOptions"
          :key="opt.value"
          type="button"
          class="padi-ss-option is-family-monospace"
          :class="{ 'padi-ss-option--active': opt.value === modelValue }"
          @click="pick(opt.value)"
        >
          <span class="ellipsis">{{ opt.label }}</span>
          <i v-if="opt.value === modelValue" class="fa-solid fa-check has-text-primary text-caption-10"></i>
        </button>

        <div v-if="filteredOptions.length === 0" class="p-3 has-text-centered has-text-grey is-size-7">
          No matches
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick, onMounted, onBeforeUnmount } from 'vue'

interface OptionItem {
  label: string
  value: string
}

const props = withDefaults(
  defineProps<{
    modelValue: string
    options: Array<string | OptionItem>
    placeholder?: string
    searchPlaceholder?: string
    bold?: boolean
  }>(),
  {
    placeholder: 'Select...',
    searchPlaceholder: 'Search...',
    bold: false,
  }
)

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void
  (e: 'change', value: string): void
}>()

const rootRef = ref<HTMLElement | null>(null)
const searchInputRef = ref<HTMLInputElement | null>(null)
const open = ref(false)
const query = ref('')

const normalizedOptions = computed<OptionItem[]>(() =>
  props.options.map((o) => (typeof o === 'string' ? { label: o, value: o } : o))
)

const selectedLabel = computed(() => {
  const found = normalizedOptions.value.find((o) => o.value === props.modelValue)
  return found ? found.label : props.modelValue
})

const filteredOptions = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return normalizedOptions.value
  return normalizedOptions.value.filter(
    (o) => o.label.toLowerCase().includes(q) || o.value.toLowerCase().includes(q)
  )
})

function close() {
  open.value = false
  query.value = ''
}

function toggleOpen() {
  open.value = !open.value
  if (open.value) {
    query.value = ''
    nextTick(() => {
      searchInputRef.value?.focus()
    })
  }
}

function pick(val: string) {
  emit('update:modelValue', val)
  emit('change', val)
  close()
}

function selectFirstMatch() {
  const first = filteredOptions.value[0]
  if (first) {
    pick(first.value)
  }
}

function onDocClick(ev: MouseEvent) {
  if (!open.value) return
  if (rootRef.value && !rootRef.value.contains(ev.target as Node)) {
    close()
  }
}

watch(
  () => props.modelValue,
  () => {
    if (open.value) close()
  }
)

onMounted(() => {
  document.addEventListener('mousedown', onDocClick)
})

onBeforeUnmount(() => {
  document.removeEventListener('mousedown', onDocClick)
})
</script>

<style scoped>
.padi-searchable-select {
  min-width: 140px;
}

.padi-ss-trigger {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  min-height: 30px;
  cursor: pointer;
  text-align: left;
  padding-right: 10px !important;
}

.padi-ss-trigger:hover,
.padi-ss-trigger--open {
  border-color: var(--bulma-primary) !important;
}

.padi-ss-chevron {
  font-size: 10px;
  color: #94a3b8;
  transition: transform 0.16s ease, color 0.16s ease;
  flex-shrink: 0;
}

.padi-ss-trigger:hover .padi-ss-chevron,
.padi-ss-chevron--open {
  color: #fbbf24;
}

.padi-ss-chevron--open {
  transform: rotate(180deg);
}

.padi-ss-menu {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  min-width: 100%;
  width: max-content;
  max-width: min(360px, 85vw);
  z-index: 2200;
  box-shadow: 0 14px 32px rgba(0, 0, 0, 0.55);
  overflow: hidden;
}

.padi-ss-list {
  max-height: 220px;
  padding: 4px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.padi-ss-option {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 6px 8px;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: var(--bulma-text);
  font-size: 12px;
  text-align: left;
  cursor: pointer;
}

.padi-ss-option:hover:not(.padi-ss-option--active) {
  background-color: var(--bulma-scheme-main-ter);
  color: #ffffff;
}

.padi-ss-option--active {
  background-color: rgba(245, 158, 11, 0.16);
  color: #fcd34d;
  font-weight: 700;
}

.text-caption-10 {
  font-size: 10px;
}
</style>
