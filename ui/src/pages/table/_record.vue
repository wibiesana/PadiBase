<template>
  <b-modal
    :model-value="modelValue"
    
    
    @update:model-value="emit('update:modelValue', $event)"
   has-modal-card :can-cancel="['escape', 'outside']" class="padi-buefy-drawer">
    <div
      class="padi-drawer-card is-flex is-flex-direction-column full-height is-flex-wrap-nowrap padi-dialog-record"
      :class="{ 'padi-dialog-record--wide': editableFields.length > 6 }"
    >
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b padi-bg-surface is-flex-shrink-0">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
          <div class="padi-icon-box-32 tag is-primary is-light">
            <i :class="editingRecordId ? 'fa-solid fa-pen' : 'fa-solid fa-plus'" class="is-size-7"></i>
          </div>
          <div>
            <div class="is-size-6 has-text-weight-bold">
              {{ editingRecordId ? `Edit ${collectionName} #${editingRecordId}` : `New ${collectionName} Record` }}
            </div>
            <div class="is-size-7 has-text-grey-light is-family-monospace text-caption-10">
              /api/{{ collectionName }}{{ editingRecordId ? '/' + editingRecordId : '' }}
            </div>
          </div>
        </div>
        <b-button outlined rounded size="is-small" type="is-dark" @click="emit('update:modelValue', false)"><i class="fa-solid fa-xmark"></i></b-button>
      </div>

      <form
        ref="recordFormRef"
        novalidate
        autocomplete="off"
        class="is-flex-grow-1 is-flex is-flex-direction-column is-flex-wrap-nowrap min-height-0 is-clipped"
        @submit.prevent="handleSaveRecord"
        @reset.prevent="handleResetRecord"
      >
        <section class="is-flex-grow-1 scroll p-5">
          <div
            class="padi-record-grid"
            :class="{ 'padi-record-grid--2col': editableFields.length > 6 }"
          >
          <div
            v-for="field in editableFields"
            :key="field.name"
            class="min-width-0"
            :class="{ 'padi-record-field--full': isTextareaField(field) }"
          >
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mb-1">
              <label class="is-family-monospace has-text-weight-bold is-size-7">
                {{ field.name }}
                <span v-if="field.required" class="has-text-danger">*</span>
              </label>
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                <span
                  v-if="getRelationTargetTable(field)"
                  class="tag is-info is-light is-family-monospace badge-mini-6 rounded-borders text-caption-9"
                  title="Foreign key / relation table reference"
                >
                  <i class="fa-solid fa-link mr-1 text-caption-8"></i>
                  <span>{{ getRelationTargetTable(field) }}</span>
                </span>
                <span
                  class="is-family-monospace is-uppercase badge-mini-6 rounded-borders text-caption-9"
                  :class="isBooleanField(field) ? 'tag is-primary is-light' : 'tag is-light'"
                >
                  {{ getFieldTypeBadge(field) }}
                </span>
              </div>
            </div>

            <b-field
              :type="fieldErrors[field.name] ? 'is-danger' : ''"
              :message="fieldErrors[field.name] || ''"
              class="mb-0"
            >
            <!-- 1. Relation Dropdown (#id - name) -->
            <b-select
              v-if="getRelationTargetTable(field)"
              v-model="recordForm[field.name]"
              expanded
              size="is-small"
              :use-html5-validation="false"
              :loading="loadingRelations[field.name]"
              :required="!!field.required"
              custom-class="is-family-monospace"
              @update:model-value="clearFieldError(field.name)"
            >
              <option v-if="!field.required" :value="''">
                -- Select {{ field.name }} ({{ getRelationTargetTable(field) }}) --
              </option>
              <option
                v-for="opt in relationOptions[field.name] || []"
                :key="opt.value"
                :value="opt.value"
              >
                {{ opt.label }}
              </option>
            </b-select>

            <!-- 2. Select / Enum Dropdown -->
            <b-select
              v-else-if="isSelectField(field)"
              v-model="recordForm[field.name]"
              expanded
              size="is-small"
              :use-html5-validation="false"
              :required="!!field.required"
              custom-class="is-family-monospace"
              @update:model-value="clearFieldError(field.name)"
            >
              <option v-if="!field.required" :value="''">-- Select {{ field.name }} --</option>
              <option v-for="opt in getSelectOptions(field)" :key="opt" :value="opt">
                {{ opt }}
              </option>
            </b-select>

            <!-- 3. Datetime / Timestamp Picker (Buefy) -->
            <b-datetimepicker
              v-else-if="isDatetimeField(field)"
              v-model="recordForm[field.name]"
              icon="calendar"
              editable
              expanded
              size="is-small"
              :use-html5-validation="false"
              append-to-body
              :placeholder="`Select ${field.name}...`"
              :required="!!field.required"
              @update:model-value="clearFieldError(field.name)"
            />

            <!-- 4. Date Picker (Buefy) -->
            <b-datepicker
              v-else-if="isDateField(field)"
              v-model="recordForm[field.name]"
              icon="calendar"
              editable
              expanded
              size="is-small"
              :use-html5-validation="false"
              append-to-body
              :placeholder="`Select ${field.name}...`"
              :required="!!field.required"
              @update:model-value="clearFieldError(field.name)"
            />

            <!-- 5. Time Picker (Buefy) -->
            <b-timepicker
              v-else-if="isTimeField(field)"
              v-model="recordForm[field.name]"
              icon="clock"
              editable
              expanded
              size="is-small"
              :use-html5-validation="false"
              append-to-body
              :placeholder="`Select ${field.name}...`"
              :required="!!field.required"
              @update:model-value="clearFieldError(field.name)"
            />

            <!-- 6. JSON / Richtext textarea -->
            <b-input
              v-else-if="isTextareaField(field)"
              v-model="recordForm[field.name]"
              type="textarea"
              size="is-small"
              rows="3"
              :use-html5-validation="false"
              custom-class="is-family-monospace"
              :required="!!field.required"
              :placeholder="getFieldKind(field) === 'json' ? `Enter JSON for ${field.name}...` : `Enter ${field.name}...`"
              @update:model-value="clearFieldError(field.name)"
            />

            <!-- 7. Boolean toggle switch -->
            <div
              v-else-if="isBooleanField(field)"
              class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-4 py-2 padi-bg-card padi-border is-clickable record-row-box rounded-borders is-fullwidth"
              @click="recordForm[field.name] = !recordForm[field.name]; clearFieldError(field.name)"
            >
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                <i :class="recordForm[field.name] ? 'fa-solid fa-circle-check has-text-primary' : 'fa-regular fa-circle has-text-grey'" class="is-size-6"></i>
                <span class="is-family-monospace has-text-weight-bold text-caption-11" :class="recordForm[field.name] ? 'has-text-primary' : 'has-text-grey-light'">
                  {{ recordForm[field.name] ? 'TRUE (1 / Active)' : 'FALSE (0 / Inactive)' }}
                </span>
              </div>
              <b-switch
                v-model="recordForm[field.name]"
                type="is-primary"
                size="is-small"
                @click.stop
              />
            </div>

            <!-- 8. Password input (Buefy password-reveal) -->
            <b-input
              v-else-if="field.name === 'password' || getFieldKind(field) === 'password'"
              v-model="recordForm[field.name]"
              type="password"
              password-reveal
              autocomplete="new-password"
              size="is-small"
              :use-html5-validation="false"
              custom-class="is-family-monospace"
              :required="!!field.required && !editingRecordId"
              :placeholder="editingRecordId ? 'Leave blank to keep unchanged' : 'Enter password...'"
              @update:model-value="clearFieldError(field.name)"
            />

            <!-- 9. Number / Integer / Float input (Buefy b-numberinput) -->
            <b-numberinput
              v-else-if="isNumberField(field)"
              v-model="recordForm[field.name]"
              :step="isFloatField(field) ? 0.01 : 1"
              expanded
              size="is-small"
              controls-position="compact"
              :placeholder="`Enter ${field.name}...`"
              @update:model-value="clearFieldError(field.name)"
            />

            <!-- 10. Email input -->
            <b-input
              v-else-if="getFieldKind(field) === 'email' || field.name === 'email'"
              v-model="recordForm[field.name]"
              type="email"
              icon="envelope"
              size="is-small"
              :use-html5-validation="false"
              custom-class="is-family-monospace"
              :required="!!field.required"
              :maxlength="getFieldMaxLength(field)"
              :placeholder="`Enter ${field.name}...`"
              @update:model-value="clearFieldError(field.name)"
            />

            <!-- 11. URL input -->
            <b-input
              v-else-if="getFieldKind(field) === 'url'"
              v-model="recordForm[field.name]"
              type="url"
              icon="link"
              size="is-small"
              :use-html5-validation="false"
              custom-class="is-family-monospace"
              :required="!!field.required"
              :maxlength="getFieldMaxLength(field)"
              :placeholder="`https://...`"
              @update:model-value="clearFieldError(field.name)"
            />

            <!-- 12. Default Text input -->
            <b-input
              v-else
              v-model="recordForm[field.name]"
              type="text"
              autocomplete="off"
              size="is-small"
              :use-html5-validation="false"
              custom-class="is-family-monospace"
              :required="!!field.required"
              :maxlength="getFieldMaxLength(field)"
              :placeholder="`Enter ${field.name}...`"
              @update:model-value="clearFieldError(field.name)"
            />
            </b-field>
          </div>
          </div>
        </section>

        <footer class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-t padi-bg-base is-flex-shrink-0">
          <button type="button" class="button is-dark is-outlined is-small" @click="handleResetRecord" title="Reset form to initial values">
            <i class="fa-solid fa-rotate-left text-caption-11"></i>
            <span>Reset</span>
          </button>
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <button type="button" class="button is-dark is-outlined is-small" @click="emit('update:modelValue', false)">Cancel</button>
            <button type="submit" class="button is-primary is-small" :disabled="savingRecord">
              <i class="fa-solid fa-floppy-disk text-caption-11"></i>
              <span>{{ editingRecordId ? 'Save Changes' : 'Create Record' }}</span>
            </button>
          </div>
        </footer>
      </form>
    </div>
  </b-modal>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useBuefyUi } from '@/utils/buefyUi'
import { useTablesStore } from '../../stores/table'
import { apiFetch } from '../../utils/api'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  editingRecordId: { type: [String, Number], default: null },
  recordRow: { type: Object, default: null },
})

const emit = defineEmits(['update:modelValue'])

const store = useTablesStore()
const ui = useBuefyUi()

const recordFormRef = ref(null)
const recordForm = ref({})
const initialRecordForm = ref({})
const savingRecord = ref(false)
const showPassword = ref(false)
const relationOptions = ref({})
const relationFilteredOptions = ref({})
const loadingRelations = ref({})

const collectionName = computed(() => store.activeTable?.name || '')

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
  if (!store.activeTable) return []
  const isAuth = isAuthCollection(store.activeTable)
  const fields = (store.activeTable.schema || [])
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
    if (optTable) {
      const matchTable = store.tables.find(
        (t) => t.id === optTable || t.name === optTable || t.name.toLowerCase() === String(optTable).toLowerCase()
      )
      return matchTable ? matchTable.name : optTable
    }
  }

  const typeLower = String(field.field_type || field.type || '').toLowerCase()
  const isExplicitRelation = ['relation', 'fk', 'foreign_key'].includes(typeLower)

  const fieldNameLower = String(field.name || '').toLowerCase()
  const tables = store.tables || []
  const allTableNames = tables.map((c) => c.name)

  if (['parent', 'parent_id', 'id_parent'].includes(fieldNameLower) && store.activeTable) {
    return store.activeTable.name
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

function getFieldKind(field) {
  return String(field?.field_type || field?.type || 'text').toLowerCase()
}

function getSqlTypeUpper(field) {
  return String(field?.options?.sqlType || '').toUpperCase()
}

function getFieldMaxLength(field) {
  const optLen = Number(field?.options?.length)
  if (Number.isInteger(optLen) && optLen > 0) {
    return optLen
  }
  const sql = getSqlTypeUpper(field)
  const match = sql.match(/^(?:VARCHAR|CHAR|CHARACTER VARYING)\((\d+)\)/)
  if (match) {
    const parsed = Number(match[1])
    if (Number.isInteger(parsed) && parsed > 0) {
      return parsed
    }
  }
  return undefined
}

function isFloatField(field) {
  const k = getFieldKind(field)
  const sql = getSqlTypeUpper(field)
  return ['real', 'float', 'double', 'decimal', 'numeric'].includes(k) || sql.includes('REAL') || sql.includes('DOUBLE') || sql.includes('DECIMAL') || sql.includes('FLOAT')
}

function isDatetimeField(field) {
  const k = getFieldKind(field)
  const sql = getSqlTypeUpper(field)
  return k === 'datetime' || k === 'timestamp' || k === 'timestamptz' || sql.includes('DATETIME') || sql.includes('TIMESTAMP')
}

function isDateField(field) {
  const k = getFieldKind(field)
  const sql = getSqlTypeUpper(field)
  return !isDatetimeField(field) && (k === 'date' || sql === 'DATE')
}

function isTimeField(field) {
  const k = getFieldKind(field)
  const sql = getSqlTypeUpper(field)
  return k === 'time' || sql === 'TIME'
}

function isSelectField(field) {
  const k = getFieldKind(field)
  return k === 'select' && getSelectOptions(field).length > 0
}

function getSelectOptions(field) {
  const raw = field?.options?.values || field?.options?.choices || field?.options?.options
  if (Array.isArray(raw)) return raw
  if (typeof raw === 'string') return raw.split(',').map((s) => s.trim()).filter(Boolean)
  return []
}

function isTextareaField(field) {
  const k = getFieldKind(field)
  return ['json', 'jsonb', 'editor', 'richtext', 'longtext'].includes(k)
}

function parseDateValue(val) {
  if (!val) return null
  if (val instanceof Date) return isNaN(val.getTime()) ? null : val
  const str = String(val).trim()
  if (!str) return null
  // Handle HH:mm[:ss] for timepicker
  if (/^\d{2}:\d{2}(:\d{2})?$/.test(str)) {
    const [hh, mm, ss = '00'] = str.split(':')
    const d = new Date()
    d.setHours(Number(hh), Number(mm), Number(ss), 0)
    return d
  }
  const normalized = str.includes(' ') && !str.includes('T') ? str.replace(' ', 'T') : str
  const parsed = new Date(normalized)
  return isNaN(parsed.getTime()) ? null : parsed
}

function formatDateOnly(d) {
  if (!(d instanceof Date) || isNaN(d.getTime())) return ''
  const pad = (n) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
}

function formatDatetimeStr(d) {
  if (!(d instanceof Date) || isNaN(d.getTime())) return ''
  const pad = (n) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
}

function formatTimeOnly(d) {
  if (!(d instanceof Date) || isNaN(d.getTime())) return ''
  const pad = (n) => String(n).padStart(2, '0')
  return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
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
  () => store.activeTable?.name,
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
    const res = await apiFetch(`/api/${encodeURIComponent(targetTable)}?per_page=100`, {
      fullResponse: true,
    })
    if (seq !== relLoadSeq) return
    const items = Array.isArray(res) ? res : res?.items || res?.item || res?.data || res?.records || []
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

const fieldErrors = ref({})

function clearFieldError(name) {
  if (fieldErrors.value[name]) {
    delete fieldErrors.value[name]
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return
    fieldErrors.value = {}
    showPassword.value = false
    const form = {}
    const isAuth = isAuthCollection(store.activeTable)
    if (props.editingRecordId && props.recordRow) {
      editableFields.value.forEach((f) => {
        if (f.name === 'password') {
          form.password = ''
        } else if (isBooleanField(f)) {
          form[f.name] = isTruthy(props.recordRow[f.name])
        } else if (isDatetimeField(f) || isDateField(f) || isTimeField(f)) {
          form[f.name] = parseDateValue(props.recordRow[f.name])
        } else if (isNumberField(f) && !getRelationTargetTable(f)) {
          const raw = props.recordRow[f.name]
          form[f.name] = raw === null || raw === undefined || raw === '' ? null : Number(raw)
        } else {
          const val = props.recordRow[f.name]
          form[f.name] = typeof val === 'object' && val !== null ? JSON.stringify(val) : (val ?? '')
        }
      })
    } else {
      editableFields.value.forEach((f) => {
        if (isBooleanField(f)) {
          form[f.name] = false
        } else if (isDatetimeField(f) || isDateField(f) || isTimeField(f)) {
          form[f.name] = f.options?.default ? parseDateValue(f.options.default) : null
        } else if (isNumberField(f) && !getRelationTargetTable(f)) {
          form[f.name] = f.options?.default !== undefined && f.options?.default !== null && f.options?.default !== '' ? Number(f.options.default) : null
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
    loadAllRelationOptions()
  },
  { immediate: true }
)

function handleResetRecord() {
  fieldErrors.value = {}
  recordForm.value = { ...initialRecordForm.value }
}

function validateRecordForm() {
  const errors = {}
  editableFields.value.forEach((field) => {
    const val = recordForm.value[field.name]
    const isPassword = field.name === 'password' || getFieldKind(field) === 'password'
    const isReq = isPassword ? !!field.required && !props.editingRecordId : !!field.required
    if (isBooleanField(field)) return
    const isEmpty = val === undefined || val === null || String(val).trim() === ''
    if (isReq && isEmpty) {
      errors[field.name] = `${field.name} is required`
    } else if (
      (getFieldKind(field) === 'email' || field.name === 'email') &&
      !isEmpty &&
      !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(String(val).trim())
    ) {
      errors[field.name] = 'Invalid email format'
    }
  })
  fieldErrors.value = errors
  return Object.keys(errors).length === 0
}

function normalizeForCompare(val) {
  if (val instanceof Date) return isNaN(val.getTime()) ? null : val.getTime()
  if (val === undefined) return null
  if (typeof val === 'object' && val !== null) return JSON.stringify(val)
  return val
}

function hasRecordChanges() {
  return editableFields.value.some((field) => {
    const cur = normalizeForCompare(recordForm.value[field.name])
    const init = normalizeForCompare(initialRecordForm.value[field.name])
    return cur !== init
  })
}

async function handleSaveRecord() {
  if (props.editingRecordId && !hasRecordChanges()) {
    emit('update:modelValue', false)
    return
  }

  if (!validateRecordForm()) {
    ui.notify({ type: 'warning', message: 'Please complete all required fields' })
    return
  }

  savingRecord.value = true
  try {
    const payload = { ...recordForm.value }
    editableFields.value.forEach((field) => {
      const val = payload[field.name]
      const targetTable = getRelationTargetTable(field)
      if (isBooleanField(field)) {
        payload[field.name] = Boolean(val)
      } else if (isDatetimeField(field)) {
        payload[field.name] = val instanceof Date ? formatDatetimeStr(val) : val || null
      } else if (isDateField(field)) {
        payload[field.name] = val instanceof Date ? formatDateOnly(val) : val || null
      } else if (isTimeField(field)) {
        payload[field.name] = val instanceof Date ? formatTimeOnly(val) : val || null
      } else if (val !== undefined && val !== null && String(val).trim() !== '') {
        if (isNumberField(field) || (targetTable && /^\d+$/.test(String(val).trim()))) {
          payload[field.name] = String(val).includes('.') ? parseFloat(val) : parseInt(val, 10)
        } else if (getFieldKind(field) === 'json') {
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
      await store.updateRecord(store.activeTable.name, props.editingRecordId, payload)
      ui.notify({ type: 'positive', message: 'Record updated successfully' })
    } else {
      await store.createRecord(store.activeTable.name, payload)
      ui.notify({ type: 'positive', message: 'New record created successfully' })
    }
    emit('update:modelValue', false)
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
  } finally {
    savingRecord.value = false
  }
}
</script>

<style scoped>
.padi-record-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 14px;
}

.padi-record-grid--2col {
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px 18px;
}

.padi-record-field--full {
  grid-column: 1 / -1;
}

@media (max-width: 640px) {
  .padi-record-grid--2col {
    grid-template-columns: 1fr;
  }
}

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
