<template>
  <q-dialog
    :model-value="modelValue"
    position="right"
    full-height
    @update:model-value="emit('update:modelValue', $event)"
  >
    <q-card class="padi-drawer-card column full-height no-wrap padi-dialog-record">
      <div class="row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-surface shrink-0">
        <div class="row items-center q-gutter-x-sm">
          <div class="padi-icon-box-32 padi-badge-emerald">
            <i :class="editingRecordId ? 'fa-solid fa-pen' : 'fa-solid fa-plus'" class="text-caption"></i>
          </div>
          <div>
            <div class="text-subtitle2 text-weight-bolder text-padi-main">
              {{ editingRecordId ? `Edit ${collectionName} #${editingRecordId}` : `New ${collectionName} Record` }}
            </div>
            <div class="text-caption text-padi-muted font-mono text-caption-10">
              /api/{{ collectionName }}{{ editingRecordId ? '/' + editingRecordId : '' }}
            </div>
          </div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <q-form
        ref="recordFormRef"
        greedy
        autocomplete="off"
        class="col column no-wrap padi-form-col"
        @submit="handleSaveRecord"
        @reset="handleResetRecord"
      >
        <q-card-section class="col scroll q-gutter-y-md q-pa-lg">
          <div v-for="field in editableFields" :key="field.name">
            <div class="row items-center justify-between q-mb-xs">
              <label class="font-mono text-weight-bold text-padi-sec text-caption">
                {{ field.name }}
                <span v-if="field.required" class="text-rose">*</span>
              </label>
              <div class="row items-center no-wrap q-gutter-x-xs">
                <span
                  v-if="getRelationTargetTable(field)"
                  class="padi-badge-cyan font-mono badge-mini-6 rounded-borders text-caption-9"
                  title="Foreign key / relation table reference"
                >
                  <i class="fa-solid fa-link q-mr-xs text-caption-8"></i>
                  <span>{{ getRelationTargetTable(field) }}</span>
                </span>
                <span
                  class="font-mono text-uppercase badge-mini-6 rounded-borders text-caption-9"
                  :class="isBooleanField(field) ? 'padi-badge-emerald' : 'padi-badge-slate'"
                >
                  {{ getFieldTypeBadge(field) }}
                </span>
              </div>
            </div>

            <!-- 1. Relation Searchable Dropdown (#id - name) -->
            <q-select
              v-if="getRelationTargetTable(field)"
              v-model="recordForm[field.name]"
              :options="relationFilteredOptions[field.name] || relationOptions[field.name] || []"
              use-input
              hide-selected
              fill-input
              input-debounce="0"
              emit-value
              map-options
              outlined
              dense
              dark
              color="emerald"
              class="font-mono padi-quasar-input"
              :loading="loadingRelations[field.name]"
              :clearable="!field.required"
              :placeholder="!recordForm[field.name] ? `Search & select ${field.name} (${getRelationTargetTable(field)})...` : ''"
              :rules="getFieldRules(field)"
              lazy-rules
              @filter="(val, update) => filterRelationOptions(field.name, val, update)"
            >
              <template #no-option>
                <q-item dense>
                  <q-item-section class="text-padi-muted font-mono text-caption-11">
                    No records found in table "{{ getRelationTargetTable(field) }}"
                  </q-item-section>
                </q-item>
              </template>
              <template #option="scope">
                <q-item class="font-mono text-caption-11" v-bind="scope.itemProps" dense>
                  <q-item-section avatar class="min-w-32">
                    <span class="padi-badge-amber font-mono badge-mini-6 rounded-borders text-caption-10">#{{ scope.opt.id }}</span>
                  </q-item-section>
                  <q-item-section>
                    <q-item-label class="text-white text-weight-medium">{{ scope.opt.subLabel || scope.opt.label }}</q-item-label>
                  </q-item-section>
                </q-item>
              </template>
            </q-select>

            <!-- 2. JSON textarea -->
            <q-input
              v-else-if="String(field.field_type || field.type || '').toLowerCase() === 'json'"
              v-model="recordForm[field.name]"
              type="textarea"
              outlined
              dense
              dark
              color="emerald"
              rows="3"
              class="font-mono padi-quasar-input"
              :placeholder="`Enter JSON for ${field.name}...`"
              :rules="getFieldRules(field)"
              lazy-rules
            />

            <!-- 3. Boolean toggle switch -->
            <div
              v-else-if="isBooleanField(field)"
              class="row items-center justify-between q-px-md q-py-sm padi-bg-card padi-border cursor-pointer record-row-box rounded-borders"
              @click="recordForm[field.name] = !recordForm[field.name]"
            >
              <div class="row items-center q-gutter-x-sm">
                <i :class="recordForm[field.name] ? 'fa-solid fa-circle-check text-emerald' : 'fa-regular fa-circle text-padi-dim'" class="text-body2"></i>
                <span class="font-mono text-weight-bold text-caption-11" :class="recordForm[field.name] ? 'text-emerald' : 'text-padi-muted'">
                  {{ recordForm[field.name] ? 'TRUE (1 / Active)' : 'FALSE (0 / Inactive)' }}
                </span>
              </div>
              <q-toggle
                v-model="recordForm[field.name]"
                color="teal-5"
                dense
                @click.stop
              />
            </div>

            <!-- 4. Password input -->
            <q-input
              v-else-if="field.name === 'password'"
              v-model="recordForm[field.name]"
              :type="showPassword ? 'text' : 'password'"
              autocomplete="new-password"
              outlined
              dense
              dark
              color="emerald"
              class="font-mono padi-quasar-input"
              :placeholder="editingRecordId ? 'Leave blank to keep unchanged' : 'Enter password...'"
              :rules="getFieldRules(field)"
              lazy-rules
            >
              <template #append>
                <q-icon
                  :name="showPassword ? 'fa-regular fa-eye-slash' : 'fa-regular fa-eye'"
                  class="cursor-pointer text-padi-muted text-caption"
                  @click="showPassword = !showPassword"
                />
              </template>
            </q-input>

            <!-- 5. Number input -->
            <q-input
              v-else-if="isNumberField(field)"
              v-model="recordForm[field.name]"
              type="number"
              outlined
              dense
              dark
              color="emerald"
              class="font-mono padi-quasar-input"
              :placeholder="`Enter ${field.name}...`"
              :rules="getFieldRules(field)"
              lazy-rules
            />

            <!-- 6. Default Text input -->
            <q-input
              v-else
              v-model="recordForm[field.name]"
              type="text"
              autocomplete="off"
              outlined
              dense
              dark
              color="emerald"
              class="font-mono padi-quasar-input"
              :placeholder="`Enter ${field.name}...`"
              :rules="getFieldRules(field)"
              lazy-rules
            />
          </div>
        </q-card-section>

        <div class="row items-center justify-between q-px-lg q-py-md padi-border-t padi-bg-base shrink-0">
          <button type="button" class="padi-btn-outline" @click="handleResetRecord" title="Reset form to initial values">
            <i class="fa-solid fa-rotate-left text-caption-11"></i>
            <span>Reset</span>
          </button>
          <div class="row items-center q-gutter-x-sm">
            <button type="button" class="padi-btn-outline" @click="emit('update:modelValue', false)">Cancel</button>
            <button type="submit" class="padi-btn-emerald" :disabled="savingRecord">
              <i class="fa-solid fa-floppy-disk text-caption-11"></i>
              <span>{{ editingRecordId ? 'Save Changes' : 'Create Record' }}</span>
            </button>
          </div>
        </div>
      </q-form>
    </q-card>
  </q-dialog>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useQuasar } from 'quasar'
import { useCollectionsStore } from '../../stores/collections'
import { apiFetch } from '../../utils/api'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  editingRecordId: { type: [String, Number], default: null },
  recordRow: { type: Object, default: null },
})

const emit = defineEmits(['update:modelValue'])

const store = useCollectionsStore()
const $q = useQuasar()

const recordFormRef = ref(null)
const recordForm = ref({})
const initialRecordForm = ref({})
const savingRecord = ref(false)
const showPassword = ref(false)
const relationOptions = ref({})
const relationFilteredOptions = ref({})
const loadingRelations = ref({})

const collectionName = computed(() => store.activeCollection?.name || '')

const SYSTEM_HIDDEN_FIELDS = new Set([
  'id',
  'created',
  'updated',
  'created_at',
  'updated_at',
  'created_by',
  'updated_by',
])

const AUTH_INTERNAL_FIELDS = new Set([
  'passwordhash',
  'password_hash',
  'tokenkey',
  'token_key',
  'remember_token',
  'last_login_at',
  'email_verified_at',
])

function isAuthCollection(col) {
  if (!col) return false
  const t = String(col.collection_type || col.type || '').toLowerCase()
  return t === 'auth' || String(col.name || '').toLowerCase() === 'users'
}

const editableFields = computed(() => {
  if (!store.activeCollection) return []
  const isAuth = isAuthCollection(store.activeCollection)
  const fields = (store.activeCollection.schema || [])
    .filter((f) => {
      const lower = String(f?.name || '').trim().toLowerCase()
      if (SYSTEM_HIDDEN_FIELDS.has(lower)) return false
      if (isAuth && AUTH_INTERNAL_FIELDS.has(lower)) return false
      return true
    })
    .map((f) => {
      if (isAuth && String(f?.name || '').toLowerCase() === 'password') {
        return { ...f, required: !props.editingRecordId }
      }
      return f
    })

  if (isAuth) {
    if (!fields.some((f) => String(f.name).toLowerCase() === 'email')) {
      fields.unshift({ name: 'email', field_type: 'TEXT', required: true })
    }
    if (!fields.some((f) => String(f.name).toLowerCase() === 'password')) {
      fields.push({ name: 'password', field_type: 'TEXT', required: !props.editingRecordId })
    }
  }
  return fields
})

function isBooleanField(field) {
  if (!field) return false
  const ft = String(field.field_type || field.type || '').toUpperCase()
  if (['BOOL', 'BOOLEAN'].includes(ft)) return true
  const st = String(field.options?.sqlType || '').toUpperCase()
  if (st.includes('BOOLEAN') || st.includes('TINYINT(1)')) return true
  const n = String(field.name || '').toLowerCase()
  if (['verified', 'emailvisibility', 'email_visibility', 'active', 'enabled', 'is_admin'].includes(n)) return true
  if (n.startsWith('is_') || n.startsWith('has_') || n.startsWith('should_')) return true
  return false
}

function isNumberField(field) {
  if (!field || isBooleanField(field)) return false
  const ft = String(field.field_type || field.type || '').toUpperCase()
  return ['NUMBER', 'INTEGER', 'INT', 'REAL', 'FLOAT', 'DOUBLE', 'DECIMAL'].includes(ft)
}

function isTruthy(val) {
  return val === true || val === 1 || String(val) === '1' || String(val).toLowerCase() === 'true'
}

function getRelationTargetTable(field) {
  if (!field) return null

  if (field.options && typeof field.options === 'object') {
    const optTable = field.options.targetTable || field.options.table || field.options.relationTable
    if (optTable) return optTable
    if (field.options.collectionId) {
      const matchCol = store.collections.find(
        (c) => c.id === field.options.collectionId || c.name === field.options.collectionId
      )
      if (matchCol) return matchCol.name
      return field.options.collectionId
    }
  }

  const typeLower = String(field.field_type || field.type || '').toLowerCase()
  const isExplicitRelation = ['relation', 'fk', 'foreign_key'].includes(typeLower)

  const fieldNameLower = String(field.name || '').toLowerCase()
  const collections = store.collections || []
  const allTableNames = collections.map((c) => c.name)

  if (['parent', 'parent_id', 'id_parent'].includes(fieldNameLower) && store.activeCollection) {
    return store.activeCollection.name
  }

  if (
    ['created_by', 'updated_by', 'author', 'author_id', 'id_author', 'user', 'id_user', 'user_id'].includes(
      fieldNameLower
    )
  ) {
    const userTable =
      allTableNames.find(
        (t) => t.toLowerCase() === 'users' || t.toLowerCase() === 'user' || t.toLowerCase() === 'admins'
      ) || collections.find((c) => isAuthCollection(c))?.name
    if (userTable) return userTable
  }

  const exact = allTableNames.find((t) => t.toLowerCase() === fieldNameLower)
  if (exact) return exact

  let stripped = fieldNameLower
  if (stripped.startsWith('id_')) {
    stripped = stripped.slice(3)
  } else if (stripped.endsWith('_id')) {
    stripped = stripped.slice(0, -3)
  } else if (stripped.endsWith('id') && stripped.length > 2) {
    stripped = stripped.slice(0, -2)
  }

  if (stripped && stripped !== fieldNameLower) {
    const strippedMatch = allTableNames.find((t) => {
      const tl = t.toLowerCase()
      return (
        tl === stripped ||
        tl === stripped + 's' ||
        tl === stripped + 'es' ||
        (stripped.endsWith('y') && tl === stripped.slice(0, -1) + 'ies') ||
        (tl.endsWith('ies') && stripped === tl.slice(0, -3) + 'y')
      )
    })
    if (strippedMatch) return strippedMatch
  }

  const pluralMatch = allTableNames.find((t) => {
    const tl = t.toLowerCase()
    return (
      tl === fieldNameLower + 's' ||
      tl === fieldNameLower + 'es' ||
      (fieldNameLower.endsWith('y') && tl === fieldNameLower.slice(0, -1) + 'ies') ||
      (tl.endsWith('ies') && fieldNameLower === tl.slice(0, -3) + 'y')
    )
  })
  if (pluralMatch) return pluralMatch

  if (isExplicitRelation) {
    const subMatch = allTableNames.find((t) => fieldNameLower.includes(t.toLowerCase()))
    if (subMatch) return subMatch
  }

  return null
}

function getFieldTypeBadge(field) {
  if (getRelationTargetTable(field)) return 'RELATION'
  if (isBooleanField(field)) return 'BOOL'
  if (isNumberField(field)) return 'NUMBER'
  return String(field.field_type || field.type || 'TEXT').toUpperCase()
}

function getRecordDisplayName(rec) {
  if (!rec || typeof rec !== 'object') return ''
  const candidates = [
    'name', 'nama', 'title', 'judul', 'username', 'email',
    'full_name', 'display_name', 'label', 'code', 'slug',
    'description', 'keterangan',
  ]
  for (const k of candidates) {
    if (rec[k] !== undefined && rec[k] !== null && String(rec[k]).trim() !== '') {
      return String(rec[k])
    }
  }
  for (const [k, v] of Object.entries(rec)) {
    if (
      !['id', 'password', 'password_hash', 'created', 'created_at', 'updated', 'updated_at'].includes(k) &&
      typeof v === 'string' &&
      v.trim() !== ''
    ) {
      return v
    }
  }
  return ''
}

let relLoadSeq = 0

watch(
  () => store.activeCollection?.name,
  () => {
    relLoadSeq++
    relationOptions.value = {}
    relationFilteredOptions.value = {}
    loadingRelations.value = {}
  }
)

async function loadRelationOptionsForField(field, seq = relLoadSeq) {
  const targetTable = getRelationTargetTable(field)
  if (!targetTable) return
  loadingRelations.value[field.name] = true
  try {
    const res = await apiFetch(`/api/${encodeURIComponent(targetTable)}?per_page=100`)
    if (seq !== relLoadSeq) return
    const items = Array.isArray(res) ? res : res?.items || res?.data || res?.records || []
    const opts = items.map((rec) => {
      const name = getRecordDisplayName(rec)
      const label = name ? `#${rec.id} - ${name}` : `#${rec.id}`
      return {
        label,
        value: rec.id,
        id: rec.id,
        subLabel: name,
      }
    })
    relationOptions.value[field.name] = opts
    relationFilteredOptions.value[field.name] = opts
  } catch (err) {
    if (seq === relLoadSeq) {
      console.warn(`Failed to load relation records for table "${targetTable}":`, err)
    }
  } finally {
    if (seq === relLoadSeq) {
      loadingRelations.value[field.name] = false
    }
  }
}

function loadAllRelationOptions() {
  const seq = ++relLoadSeq
  editableFields.value.forEach((field) => {
    if (getRelationTargetTable(field)) {
      loadRelationOptionsForField(field, seq)
    }
  })
}

function filterRelationOptions(fieldName, val, update) {
  update(() => {
    const all = relationOptions.value[fieldName] || []
    if (!val || !val.trim()) {
      relationFilteredOptions.value[fieldName] = all
      return
    }
    const currentVal = recordForm.value[fieldName]
    const currentOpt = all.find(
      (o) => String(o.id) === String(currentVal) || String(o.value) === String(currentVal)
    )
    if (currentOpt && (val === currentOpt.label || val === currentOpt.subLabel)) {
      relationFilteredOptions.value[fieldName] = all
      return
    }
    const needle = val.toLowerCase().trim()
    relationFilteredOptions.value[fieldName] = all.filter((opt) => {
      const idStr = String(opt.id).toLowerCase()
      const labelStr = String(opt.label).toLowerCase()
      const subStr = opt.subLabel ? String(opt.subLabel).toLowerCase() : ''
      return idStr.includes(needle) || labelStr.includes(needle) || subStr.includes(needle)
    })
  })
}

function getFieldRules(field) {
  const rules = []
  const targetTable = getRelationTargetTable(field)

  if (field.required && !isBooleanField(field) && !(field.name === 'password' && props.editingRecordId)) {
    rules.push((val) => {
      if (val === undefined || val === null || String(val).trim() === '') {
        return `${field.name} is required`
      }
      return true
    })
  }

  if (targetTable) {
    rules.push((val) => {
      if (val === undefined || val === null || String(val).trim() === '') {
        return true
      }
      const all = relationOptions.value[field.name] || []
      if (all.length > 0) {
        const found = all.some((opt) => String(opt.id) === String(val) || String(opt.value) === String(val))
        if (!found) {
          return `ID #${val} not found in relation table "${targetTable}"`
        }
      }
      return true
    })
  }

  if (field.name === 'email') {
    rules.push((val) => {
      if (!val) return true
      const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/
      return emailPattern.test(String(val).trim()) || 'Invalid email format (e.g. user@example.com)'
    })
  }

  if (isNumberField(field)) {
    rules.push((val) => {
      if (val === undefined || val === null || String(val).trim() === '') return true
      return !isNaN(Number(val)) || 'Must be a valid number'
    })
  }

  if (field.field_type === 'JSON' || field.type === 'json') {
    rules.push((val) => {
      if (val === undefined || val === null || String(val).trim() === '') return true
      try {
        JSON.parse(String(val))
        return true
      } catch {
        return 'Invalid JSON format (e.g. {"key": "val"})'
      }
    })
  }

  return rules
}

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return
    showPassword.value = false
    const form = {}
    const isAuth = isAuthCollection(store.activeCollection)
    if (props.editingRecordId && props.recordRow) {
      editableFields.value.forEach((f) => {
        if (f.name === 'password') {
          form.password = ''
        } else if (isBooleanField(f)) {
          form[f.name] = isTruthy(props.recordRow[f.name])
        } else {
          const val = props.recordRow[f.name]
          form[f.name] = typeof val === 'object' && val !== null ? JSON.stringify(val) : (val ?? '')
        }
      })
    } else {
      editableFields.value.forEach((f) => {
        if (isBooleanField(f)) {
          form[f.name] = false
        } else if (f.options?.default !== undefined && f.options?.default !== null) {
          form[f.name] = String(f.options.default)
        } else if (isAuth && f.name === 'role') {
          form[f.name] = 'user'
        } else if (isAuth && f.name === 'status') {
          form[f.name] = 'active'
        } else {
          form[f.name] = ''
        }
      })
    }
    recordForm.value = form
    initialRecordForm.value = { ...form }
    if (recordFormRef.value) {
      recordFormRef.value.resetValidation()
    }
    loadAllRelationOptions()
  }
)

function handleResetRecord() {
  recordForm.value = { ...initialRecordForm.value }
  if (recordFormRef.value) {
    recordFormRef.value.resetValidation()
  }
}

async function handleSaveRecord() {
  if (recordFormRef.value) {
    const valid = await recordFormRef.value.validate()
    if (!valid) {
      $q.notify({
        type: 'negative',
        message: 'Please check invalid fields highlighted in red',
        icon: 'fa-solid fa-circle-exclamation',
        timeout: 2500,
      })
      return
    }
  }

  savingRecord.value = true
  try {
    const payload = { ...recordForm.value }
    editableFields.value.forEach((field) => {
      const val = payload[field.name]
      const targetTable = getRelationTargetTable(field)
      if (isBooleanField(field)) {
        payload[field.name] = Boolean(val)
      } else if (val !== undefined && val !== null && String(val).trim() !== '') {
        if (isNumberField(field) || (targetTable && /^\d+$/.test(String(val).trim()))) {
          payload[field.name] = String(val).includes('.') ? parseFloat(val) : parseInt(val, 10)
        } else if (field.field_type === 'JSON' || field.type === 'json') {
          try {
            payload[field.name] = JSON.parse(val)
          } catch {
            // keep as string if parsing fails
          }
        }
      }
    })

    if (props.editingRecordId && !payload.password) {
      delete payload.password
    }
    if (props.editingRecordId) {
      await store.updateRecord(store.activeCollection.name, props.editingRecordId, payload)
      $q.notify({ type: 'positive', message: 'Record updated successfully' })
    } else {
      await store.createRecord(store.activeCollection.name, payload)
      $q.notify({ type: 'positive', message: 'New record created successfully' })
    }
    emit('update:modelValue', false)
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  } finally {
    savingRecord.value = false
  }
}
</script>

<style scoped lang="scss">
.badge-mini-6 {
  padding: 1px 6px;
}

.min-w-32 {
  min-width: 32px;
}

.record-row-box {
  min-height: 44px;
  transition: all 0.15s ease;
}

.text-caption-11 {
  font-size: 11px;
}

.text-caption-10 {
  font-size: 10px;
}

.text-caption-9 {
  font-size: 9px;
}

.text-caption-8 {
  font-size: 8px;
}
</style>
