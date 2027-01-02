<template>
  <b-modal
    :model-value="modelValue"
    
    
    @update:model-value="emit('update:modelValue', $event)"
   has-modal-card :can-cancel="['escape', 'outside']" class="padi-buefy-drawer">
    <div class="padi-drawer-card is-flex is-flex-direction-column full-height is-flex-wrap-nowrap padi-dialog-structure">
      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b padi-bg-surface is-flex-shrink-0">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
          <div class="padi-icon-box-34 tag is-primary is-light">
            <i class="fa-solid fa-table-columns text-body2"></i>
          </div>
          <div>
            <div class="is-size-6 has-text-weight-bold">
              {{ isNewTable ? 'Create New Table' : `Table Structure: ${schemaForm.name}` }}
            </div>
            <div class="is-size-7 has-text-grey-light text-caption-11">
              Configure columns, types, and API access rules
            </div>
          </div>
        </div>
        <b-button outlined rounded size="is-small" type="is-dark" @click="emit('update:modelValue', false)"><i class="fa-solid fa-xmark"></i></b-button>
      </div>

      <section class="is-flex-grow-1 scroll is-gap-2 p-5">
        <div class="padi-header-fields-grid mb-4">
          <div class="min-width-0">
            <label class="is-block is-size-7 has-text-weight-bold mb-1">Table Name</label>
            <input
              v-model="schemaForm.name"
              type="text"
              :disabled="!isNewTable"
              placeholder="e.g. products, orders"
              class="input is-small is-fullwidth is-family-monospace"
            />
          </div>
          <div class="min-width-0">
            <label class="is-block is-size-7 has-text-weight-bold mb-1">Table Type</label>
            <select v-model="schemaForm.collection_type" class="input is-small is-fullwidth is-family-monospace">
              <option value="base">base</option>
              <option value="auth">auth</option>
            </select>
          </div>
          <div class="min-width-0">
            <label class="is-block is-size-7 has-text-weight-bold mb-1">Description (Optional)</label>
            <input
              v-model="schemaForm.description"
              type="text"
              placeholder="e.g. Chapter likes and reactions"
              class="input is-small is-fullwidth"
            />
          </div>
        </div>

        <!-- System Managed Fields Card -->
        <div class="padi-sys-fields-card mb-4">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mb-1">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
              <i class="fa-solid fa-server has-text-primary text-caption-11"></i>
              <span class="is-size-7 has-text-weight-bold is-uppercase">
                System Fields
              </span>
            </div>
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 has-text-grey is-size-7 text-caption-10">
              <i class="fa-solid fa-lock text-caption-9"></i>
              <span>Managed automatically by PadiBase</span>
            </div>
          </div>
          <div class="has-text-grey-light is-size-7 mb-2 text-caption-11">
            Primary key and audit fields are automatically generated and maintained. You do not need to add them manually.
          </div>
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 flex-wrap is-family-monospace">
            <div class="padi-sys-field-item">
              <i class="fa-solid fa-key has-text-warning text-caption-10"></i>
              <span class="has-text-weight-bold">id</span>
              <span class="has-text-grey text-caption-10">(PK)</span>
            </div>
            <div class="padi-sys-field-item">
              <i class="fa-regular fa-clock has-text-primary text-caption-10"></i>
              <span class="has-text-weight-bold">created_at</span>
            </div>
            <div class="padi-sys-field-item">
              <i class="fa-regular fa-clock has-text-primary text-caption-10"></i>
              <span class="has-text-weight-bold">updated_at</span>
            </div>
            <div class="padi-sys-field-item">
              <i class="fa-regular fa-user has-text-info text-caption-10"></i>
              <span class="has-text-weight-bold">created_by</span>
            </div>
            <div class="padi-sys-field-item">
              <i class="fa-regular fa-user has-text-info text-caption-10"></i>
              <span class="has-text-weight-bold">updated_by</span>
            </div>
          </div>
        </div>

        <!-- Columns List -->
        <div class="padi-bg-card padi-border p-4 padi-card-rounded">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mb-4">
            <div>
              <span class="is-size-7 has-text-weight-bold is-uppercase is-block">
                Schema Columns
              </span>
              <span class="is-size-7 has-text-grey text-caption-11">
                Configure field names, data types, and foreign key relations
              </span>
            </div>
            <span class="tag is-light is-family-monospace text-caption-10">
              {{ schemaForm.schema.length }} column{{ schemaForm.schema.length !== 1 ? 's' : '' }}
            </span>
          </div>

          <div v-if="schemaForm.schema.length === 0" class="padi-empty-columns mb-4">
            <i class="fa-solid fa-layer-group mr-1 has-text-grey"></i>
            <span>No columns added yet. Click one of the data type buttons below to add columns.</span>
          </div>

          <div v-else class="mb-4">
            <div
              v-for="(fld, idx) in schemaForm.schema"
              :key="fld._uid || idx"
              class="padi-col-builder-card"
              :class="{ 'padi-col-builder-card--relation': isRelationField(fld), 'padi-col-builder-card--dragging': draggedFieldIdx === idx, 'padi-col-builder-card--dragover': dragOverFieldIdx === idx && draggedFieldIdx !== idx }"
              @dragover.prevent="onFieldDragOver(idx, $event)"
              @dragleave="onFieldDragLeave(idx)"
              @drop="onFieldDrop(idx, $event)"
            >
              <!-- Relation Reference Banner -->
              <div v-if="isRelationField(fld)" class="padi-col-ref-banner">
                <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                  <span class="has-text-weight-bold has-text-info is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                    <i class="fa-solid fa-diagram-project"></i>
                    <span>References:</span>
                  </span>
                  <select
                    :value="fld.options?.targetTable || ''"
                    class="padi-col-ref-select"
                    @change="(e) => onRelationTargetTableChange(fld, e.target.value, idx)"
                  >
                    <option value="">-- Target Table --</option>
                    <option
                      v-if="fld.options?.targetTable && !hasTableByName(fld.options.targetTable)"
                      :value="fld.options.targetTable"
                    >
                      {{ fld.options.targetTable }} (not found)
                    </option>
                    <option v-for="t in store.tables" :key="t.name" :value="t.name">
                      {{ t.name }}
                    </option>
                  </select>
                  <span class="has-text-info font-weight-bold">.</span>
                  <select
                    :value="fld.options?.targetField || fld.options?.target_field || 'id'"
                    class="padi-col-ref-select"
                    @change="(e) => fld.options = { ...fld.options, targetField: e.target.value }"
                  >
                    <option value="id">id</option>
                    <option
                      v-for="colName in getTargetTableColumns(fld.options?.targetTable)"
                      :key="colName"
                      :value="colName"
                    >
                      {{ colName }}
                    </option>
                  </select>
                </div>
                <span class="tag is-info is-light is-family-monospace badge-mini-6 rounded-borders text-caption-9">
                  <i class="fa-solid fa-link mr-1"></i>Auto Foreign Key
                </span>
              </div>

              <!-- Main Column Controls Row -->
              <div class="is-flex is-align-items-center is-gap-1 is-flex-wrap-nowrap">
                <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0 mr-1">
                  <div
                    class="padi-col-drag-handle"
                    title="Drag to reorder column"
                    draggable="true"
                    @dragstart="onFieldDragStart(idx, $event)"
                    @dragend="onFieldDragEnd"
                  >
                    <i class="fa-solid fa-grip-vertical has-text-grey text-caption-11"></i>
                  </div>

                  <div class="is-flex is-flex-direction-column is-flex-wrap-nowrap is-justify-content-center is-gap-1">
                    <button
                      type="button"
                      class="padi-btn-reorder"
                      :disabled="idx === 0"
                      title="Move column up"
                      @click="moveSchemaField(idx, -1)"
                    >
                      <i class="fa-solid fa-chevron-up text-caption-8"></i>
                    </button>
                    <button
                      type="button"
                      class="padi-btn-reorder"
                      :disabled="idx === schemaForm.schema.length - 1"
                      title="Move column down"
                      @click="moveSchemaField(idx, 1)"
                    >
                      <i class="fa-solid fa-chevron-down text-caption-8"></i>
                    </button>
                  </div>

                  <span class="padi-col-idx-badge is-family-monospace" :title="`Position #${idx + 1}`">
                    {{ idx + 1 }}
                  </span>
                </div>

                <div class="is-flex-shrink-0">
                  <select
                    class="input is-small is-family-monospace field-input-type rounded-borders text-caption-11 has-text-weight-bold"
                    :value="fld.field_type"
                    @change="(e) => onFieldTypeChange(fld, e.target.value, idx)"
                  >
                    <option
                      v-for="t in currentDbTypes"
                      :key="t.type + (t.sqlType ? ':' + t.sqlType : '')"
                      :value="t.type"
                    >
                      {{ t.label }} ({{ t.sub }})
                    </option>
                  </select>
                </div>

                <div class="is-flex-grow-1">
                  <input
                    v-model="fld.name"
                    class="input is-small is-fullwidth is-family-monospace field-input-sm rounded-borders text-caption-11"
                    placeholder="column_name"
                  />
                </div>

                <div v-if="isVarcharField(fld)" class="padi-col-len-box" title="Character Length">
                  <span class="has-text-grey is-size-7 is-uppercase text-caption-9">Len:</span>
                  <input
                    type="number"
                    :value="fld.options?.length || 255"
                    min="1"
                    max="65535"
                    class="padi-col-len-input is-family-monospace"
                    @input="(e) => updateVarcharLength(fld, e.target.value)"
                  />
                </div>

                <div class="padi-col-sql-badge is-family-monospace" :title="'SQL data type: ' + getSqlTypeDisplay(fld)">
                  SQL: {{ getSqlTypeDisplay(fld) }}
                </div>

                <label class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-size-7 is-clickable is-flex-shrink-0 px-1" title="Required (NOT NULL)">
                  <input v-model="fld.required" type="checkbox" />
                  <span class="text-caption-11">Req</span>
                </label>

                <label class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-size-7 is-clickable is-flex-shrink-0 px-1" title="Unique constraint">
                  <input v-model="fld.unique" type="checkbox" />
                  <span class="text-caption-11">Uniq</span>
                </label>

                <span
                  v-if="getColumnIndexes(fld.name).length > 0"
                  class="tag is-info is-light is-small is-flex-shrink-0 text-caption-10 has-text-weight-semibold"
                  :title="`Indexed by: ${getColumnIndexes(fld.name).join(', ')}`"
                >
                  <i class="fa-solid fa-bolt-lightning mr-1"></i>
                  Idx
                </span>

                <div class="is-flex-shrink-0 has-text-right">
                  <button
                    class="button is-danger is-small btn-del-sm rounded-borders"
                    type="button"
                    title="Remove column"
                    @click="schemaForm.schema.splice(idx, 1)"
                  >
                    <i class="fa-solid fa-trash-can text-caption-10"></i>
                  </button>
                </div>
              </div>
            </div>
          </div>

          <!-- Database Engine Indicator & Quick Add Data Type Buttons Row -->
          <div class="padi-border-t pt-2">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mb-2 flex-wrap is-gap-1">
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                <span class="is-size-7 has-text-weight-bold is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                  <i class="fa-solid fa-database has-text-primary"></i>
                  <span>Database Engine:</span>
                </span>
                <div class="tag is-primary is-light is-family-monospace has-text-weight-bold is-uppercase is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 badge-sm-6 rounded-borders text-caption-11">
                  <span class="padi-dot-realtime"></span>
                  <span>{{ activeEngineName }}</span>
                </div>
              </div>
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 has-text-grey is-size-7 text-caption-10">
                <i class="fa-solid fa-lock has-text-primary text-caption-10"></i>
                <span>Locked to active database ({{ activeEngineName }})</span>
              </div>
            </div>

            <div class="mb-1 is-size-7 has-text-grey text-caption-10">
              Click a type to instantly append a column:
            </div>

            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 flex-wrap">
              <button
                v-for="t in currentDbTypes"
                :key="t.type + ':' + t.sqlType"
                type="button"
                class="padi-type-btn"
                :class="{ 'padi-type-btn--relation': t.type === 'relation' }"
                :title="`Add ${t.label} column (${t.sub}) for ${activeEngineName}`"
                @click="addSchemaFieldByType(t)"
              >
                <i :class="[t.icon, t.type === 'relation' ? 'has-text-info' : 'has-text-primary']" class="text-caption-10"></i>
                <span>{{ t.label }}</span>
                <span class="padi-type-sub is-family-monospace">{{ t.sub }}</span>
              </button>
            </div>
          </div>
        </div>

        <!-- Database Indexes (Read-Only Introspection) -->
        <div v-if="!props.isNewTable && schemaForm.name" class="padi-bg-card padi-border p-4 padi-card-rounded">
          <div class="is-flex is-align-items-center is-justify-content-space-between is-gap-2 mb-2">
            <div class="is-size-7 has-text-weight-bold is-uppercase">
              <i class="fa-solid fa-bolt-lightning has-text-info mr-1"></i>
              Database Indexes
              <span class="tag is-dark is-small ml-1">{{ tableIndexes.length }}</span>
            </div>
            <button
              type="button"
              class="button is-dark is-outlined is-small"
              :class="{ 'is-loading': loadingIndexes }"
              :disabled="loadingIndexes"
              title="Refresh indexes from database"
              @click="fetchTableIndexes(schemaForm.name)"
            >
              <i class="fa-solid fa-rotate text-caption-10"></i>
              <span>Refresh</span>
            </button>
          </div>
          <div v-if="loadingIndexes && tableIndexes.length === 0" class="is-size-7 has-text-grey">
            Loading indexes...
          </div>
          <div v-else-if="indexesError" class="is-size-7 has-text-danger">
            {{ indexesError }}
          </div>
          <div v-else-if="tableIndexes.length === 0" class="is-size-7 has-text-grey">
            No indexes found on this table.
          </div>
          <div v-else class="is-flex is-flex-direction-column is-gap-1">
            <div
              v-for="idx in tableIndexes"
              :key="idx.name"
              class="p-2 padi-bg-surface padi-border rounded-borders is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-wrap is-gap-2"
            >
              <div class="is-flex is-align-items-center is-gap-2 min-width-0">
                <span
                  class="tag is-small has-text-weight-bold is-flex-shrink-0"
                  :class="idx.primary ? 'is-warning is-light' : idx.unique ? 'is-info is-light' : 'is-dark'"
                >
                  {{ idx.primary ? 'PRIMARY' : idx.unique ? 'UNIQUE' : 'INDEX' }}
                </span>
                <span class="is-size-7 is-family-monospace has-text-weight-semibold">{{ idx.name }}</span>
              </div>
              <div class="is-flex is-align-items-center is-flex-wrap-wrap is-gap-1">
                <span
                  v-for="colName in idx.columns"
                  :key="colName"
                  class="tag is-dark is-small is-family-monospace"
                >
                  {{ colName }}
                </span>
              </div>
            </div>
          </div>
        </div>

        <!-- Table Options (Realtime & Blameable) -->
        <div class="padi-bg-card padi-border p-4 padi-card-rounded">
          <div class="is-size-7 has-text-weight-bold is-uppercase mb-2">
            <i class="fa-solid fa-sliders has-text-primary mr-1"></i>
            Table Options
          </div>
          <div class="padi-options-grid">
            <div class="min-width-0">
              <div class="p-2 padi-bg-surface padi-border full-height rounded-borders">
                <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap mb-1">
                  <span class="is-size-7 has-text-weight-bold is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                    <i class="fa-solid fa-bolt has-text-primary"></i>
                    <span>Realtime Stream (SSE)</span>
                  </span>
                  <b-switch v-model="schemaForm.realtime" type="is-primary" size="is-small"  />
                </div>
                <div class="is-size-7 has-text-grey-light text-caption-11 lh-14">
                  Broadcast create, update, and delete events via
                  <code class="has-text-primary is-family-monospace">/api/realtime</code>.
                </div>
              </div>
            </div>

            <div class="min-width-0">
              <div class="p-2 padi-bg-surface padi-border full-height rounded-borders">
                <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap mb-1">
                  <span class="is-size-7 has-text-weight-bold is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                    <i class="fa-solid fa-user-shield has-text-link"></i>
                    <span>Blameable Behaviour</span>
                  </span>
                  <b-switch v-model="schemaForm.blameable" color="indigo-4" size="is-small"  type="is-primary" />
                </div>
                <div class="is-size-7 has-text-grey-light text-caption-11 lh-14">
                  Automatically track <code class="is-family-monospace has-text-info">created_by</code> and
                  <code class="is-family-monospace has-text-info">updated_by</code> user IDs on mutations.
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- API Access Rules -->
        <div class="padi-bg-card padi-border p-4 padi-card-rounded">
          <div class="is-size-7 has-text-weight-bold is-uppercase mb-2">
            <i class="fa-solid fa-shield-halved has-text-primary mr-1"></i>
            API Access Rules
          </div>
          <div class="padi-options-grid mb-2">
            <div class="min-width-0">
              <label class="is-block is-size-7 has-text-grey-light mb-1">List Rule</label>
              <input v-model="schemaForm.list_rule" class="input is-small is-fullwidth is-family-monospace" />
            </div>
            <div class="min-width-0">
              <label class="is-block is-size-7 has-text-grey-light mb-1">View Rule</label>
              <input v-model="schemaForm.view_rule" class="input is-small is-fullwidth is-family-monospace" />
            </div>
          </div>
          <div class="padi-rules-grid-3">
            <div class="min-width-0">
              <label class="is-block is-size-7 has-text-grey-light mb-1">Create Rule</label>
              <input v-model="schemaForm.create_rule" class="input is-small is-fullwidth is-family-monospace" />
            </div>
            <div class="min-width-0">
              <label class="is-block is-size-7 has-text-grey-light mb-1">Update Rule</label>
              <input v-model="schemaForm.update_rule" class="input is-small is-fullwidth is-family-monospace" />
            </div>
            <div class="min-width-0">
              <label class="is-block is-size-7 has-text-grey-light mb-1">Delete Rule</label>
              <input v-model="schemaForm.delete_rule" class="input is-small is-fullwidth is-family-monospace" />
            </div>
          </div>
        </div>
      </section>

      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-t padi-bg-base">
        <div>
          <button
            v-if="!isNewTable"
            type="button"
            class="button is-danger is-small"
            @click="confirmDeleteTable"
          >
            <i class="fa-solid fa-trash-can text-caption-11"></i>
            <span>Drop Table</span>
          </button>
        </div>
        <div class="is-flex is-flex-wrap-wrap is-gap-1">
          <button type="button" class="button is-dark is-outlined is-small" @click="emit('update:modelValue', false)">Cancel</button>
          <button type="button" class="button is-primary is-small" @click="handleSaveSchema">
            <i class="fa-solid fa-floppy-disk text-caption-11"></i>
            <span>Save Table Structure</span>
          </button>
        </div>
      </div>
    </div>
  </b-modal>

  <DeleteTableModal
    v-model="deleteTableDialog"
    :table="schemaForm.name ? { name: schemaForm.name } : null"
    @deleted="emit('update:modelValue', false)"
  />
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useBuefyUi } from '@/utils/buefyUi'
import { apiFetch } from '@/utils/api'
import { useTablesStore } from '../../stores/table'
import DeleteTableModal from './_deleteTable.vue'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  isNewTable: { type: Boolean, default: false },
})

const emit = defineEmits(['update:modelValue'])

const store = useTablesStore()
const ui = useBuefyUi()

const schemaForm = ref({
  name: '',
  description: '',
  collection_type: 'base',
  realtime: true,
  blameable: true,
  schema: [],
  list_rule: 'public',
  view_rule: 'public',
  create_rule: '@request.auth.id != ""',
  update_rule: '@request.auth.id != ""',
  delete_rule: '@request.auth.id != ""',
})

const SYSTEM_FIELDS = new Set([
  'id',
  'created',
  'updated',
  'created_at',
  'updated_at',
  'created_by',
  'updated_by',
])

function isSystemField(name) {
  return SYSTEM_FIELDS.has(String(name || '').trim().toLowerCase())
}

function isAuthCollection(col) {
  if (!col) return false
  const t = String(col.collection_type || col.type || '').toLowerCase()
  return t === 'auth' || String(col.name || '').toLowerCase() === 'users'
}

function resolveRelationTargetTable(options = {}) {
  const raw = String(options.targetTable || '').trim()
  if (!raw) return ''
  const matched = store.tables.find(
    (t) =>
      t.name === raw ||
      t.name.toLowerCase() === raw.toLowerCase() ||
      t.id === raw
  )
  return matched ? matched.name : raw
}

function getRelationTargetValue(fld) {
  return resolveRelationTargetTable(fld?.options || {})
}

function hasTableByName(name) {
  if (!name) return false
  const lower = String(name).toLowerCase()
  return store.tables.some((t) => t.name.toLowerCase() === lower)
}

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return
    if (props.isNewTable) {
      schemaForm.value = {
        name: '',
        description: '',
        collection_type: 'base',
        realtime: true,
        blameable: true,
        schema: [],
        list_rule: 'public',
        view_rule: 'public',
        create_rule: '@request.auth.id != ""',
        update_rule: '@request.auth.id != ""',
        delete_rule: '@request.auth.id != ""',
      }
      return
    }
    const c = store.activeTable
    if (!c) return
    schemaForm.value = {
      name: c.name,
      description: c.description || c.comment || '',
      collection_type: isAuthCollection(c) ? 'auth' : (c.collection_type || c.type || 'base'),
      realtime: c.realtime !== false,
      blameable: c.blameable !== false,
      schema: (c.schema || [])
        .filter((f) => !isSystemField(f?.name))
        .map((f) => {
          const rawType = (f.field_type || f.type || 'text').toLowerCase()
          const opts = f.options ? JSON.parse(JSON.stringify(f.options)) : {}
          let ft = rawType
          if (opts.sqlType && opts.sqlType.toUpperCase().startsWith('VARCHAR')) {
            ft = 'varchar'
          }
          if (ft === 'relation' || ft === 'fk' || opts.targetTable) {
            const resolvedTarget = resolveRelationTargetTable(opts)
            if (resolvedTarget) {
              opts.targetTable = resolvedTarget
            }
            opts.targetField = opts.targetField || opts.target_field || 'id'
          }
          return {
            _uid: f._uid || `fld_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`,
            name: f.name,
            field_type: ft,
            type: ft,
            required: !!f.required,
            unique: !!f.unique,
            options: opts,
          }
        }),
      list_rule: c.listRule ?? c.list_rule ?? 'public',
      view_rule: c.viewRule ?? c.view_rule ?? 'public',
      create_rule: c.createRule ?? c.create_rule ?? '@request.auth.id != ""',
      update_rule: c.updateRule ?? c.update_rule ?? '@request.auth.id != ""',
      delete_rule: c.deleteRule ?? c.delete_rule ?? '@request.auth.id != ""',
    }
    fetchTableIndexes(c.name)
  },
  { immediate: true }
)

const tableIndexes = ref([])
const loadingIndexes = ref(false)
const indexesError = ref('')

const indexedColumnsMap = computed(() => {
  const map = new Map()
  for (const idx of tableIndexes.value) {
    for (const colName of idx.columns || []) {
      const key = String(colName || '').trim().toLowerCase()
      if (!key) continue
      if (!map.has(key)) map.set(key, [])
      map.get(key).push(idx.name)
    }
  }
  return map
})

function getColumnIndexes(colName) {
  const key = String(colName || '').trim().toLowerCase()
  return key ? (indexedColumnsMap.value.get(key) || []) : []
}

async function fetchTableIndexes(tableName) {
  if (!tableName) {
    tableIndexes.value = []
    indexesError.value = ''
    return
  }
  loadingIndexes.value = true
  indexesError.value = ''
  try {
    const res = await apiFetch(`/api/tables/${encodeURIComponent(tableName)}/indexes`)
    const items = Array.isArray(res) ? res : (res?.items ?? res?.data?.items ?? res?.item)
    tableIndexes.value = Array.isArray(items) ? items : []
  } catch (err) {
    tableIndexes.value = []
    indexesError.value = err?.message || 'Failed to load database indexes.'
  } finally {
    loadingIndexes.value = false
  }
}

const DB_ENGINE_TYPES = {
  sqlite: {
    name: 'SQLite',
    types: [
      { type: 'text', sqlType: 'TEXT', label: 'Text', sub: 'TEXT', icon: 'fa-solid fa-align-left' },
      { type: 'number', sqlType: 'INTEGER', label: 'Integer', sub: 'INTEGER', icon: 'fa-solid fa-hashtag' },
      { type: 'real', sqlType: 'REAL', label: 'Real / Float', sub: 'REAL', icon: 'fa-solid fa-calculator' },
      { type: 'bool', sqlType: 'BOOLEAN', label: 'Bool', sub: 'BOOLEAN', icon: 'fa-solid fa-toggle-on' },
      { type: 'date', sqlType: 'DATETIME', label: 'Datetime', sub: 'DATETIME', icon: 'fa-regular fa-calendar' },
      { type: 'json', sqlType: 'JSON', label: 'JSON', sub: 'JSON', icon: 'fa-solid fa-code' },
      { type: 'relation', sqlType: 'FOREIGN KEY', label: 'Relation (FK)', sub: 'RELATION', icon: 'fa-solid fa-diagram-project' },
      { type: 'email', sqlType: 'TEXT', label: 'Email', sub: 'TEXT', icon: 'fa-regular fa-envelope' },
      { type: 'select', sqlType: 'TEXT', label: 'Select', sub: 'TEXT', icon: 'fa-solid fa-list-check' },
    ],
  },
  postgres: {
    name: 'PostgreSQL',
    types: [
      { type: 'varchar', sqlType: 'VARCHAR(255)', label: 'Varchar', sub: 'VARCHAR', icon: 'fa-solid fa-font' },
      { type: 'text', sqlType: 'TEXT', label: 'Text', sub: 'TEXT', icon: 'fa-solid fa-align-left' },
      { type: 'number', sqlType: 'INTEGER', label: 'Integer', sub: 'INT4', icon: 'fa-solid fa-hashtag' },
      { type: 'bigint', sqlType: 'BIGINT', label: 'BigInt', sub: 'INT8', icon: 'fa-solid fa-hashtag' },
      { type: 'real', sqlType: 'DOUBLE PRECISION', label: 'Numeric / Float', sub: 'NUMERIC', icon: 'fa-solid fa-calculator' },
      { type: 'bool', sqlType: 'BOOLEAN', label: 'Bool', sub: 'BOOLEAN', icon: 'fa-solid fa-toggle-on' },
      { type: 'date', sqlType: 'TIMESTAMPTZ', label: 'Timestamp (TZ)', sub: 'TIMESTAMPTZ', icon: 'fa-regular fa-calendar' },
      { type: 'json', sqlType: 'JSONB', label: 'JSONB', sub: 'BINARY JSON', icon: 'fa-solid fa-code' },
      { type: 'uuid', sqlType: 'UUID', label: 'UUID', sub: 'UUID', icon: 'fa-solid fa-fingerprint' },
      { type: 'relation', sqlType: 'FOREIGN KEY', label: 'Relation (FK)', sub: 'RELATION', icon: 'fa-solid fa-diagram-project' },
      { type: 'email', sqlType: 'VARCHAR(255)', label: 'Email', sub: 'VARCHAR', icon: 'fa-regular fa-envelope' },
      { type: 'select', sqlType: 'VARCHAR(100)', label: 'Select (Enum)', sub: 'ENUM', icon: 'fa-solid fa-list-check' },
    ],
  },
  mysql: {
    name: 'MySQL',
    types: [
      { type: 'varchar', sqlType: 'VARCHAR(255)', label: 'Varchar', sub: 'VARCHAR', icon: 'fa-solid fa-font' },
      { type: 'text', sqlType: 'TEXT', label: 'Text', sub: 'TEXT', icon: 'fa-solid fa-align-left' },
      { type: 'number', sqlType: 'INT', label: 'Integer', sub: 'INT', icon: 'fa-solid fa-hashtag' },
      { type: 'bigint', sqlType: 'BIGINT', label: 'BigInt', sub: 'BIGINT', icon: 'fa-solid fa-hashtag' },
      { type: 'real', sqlType: 'DECIMAL(12,2)', label: 'Decimal', sub: 'DECIMAL', icon: 'fa-solid fa-calculator' },
      { type: 'bool', sqlType: 'TINYINT(1)', label: 'Bool', sub: 'TINYINT(1)', icon: 'fa-solid fa-toggle-on' },
      { type: 'date', sqlType: 'DATETIME', label: 'DateTime', sub: 'DATETIME', icon: 'fa-regular fa-calendar' },
      { type: 'json', sqlType: 'JSON', label: 'JSON', sub: 'JSON', icon: 'fa-solid fa-code' },
      { type: 'relation', sqlType: 'FOREIGN KEY', label: 'Relation (FK)', sub: 'RELATION', icon: 'fa-solid fa-diagram-project' },
      { type: 'email', sqlType: 'VARCHAR(255)', label: 'Email', sub: 'VARCHAR', icon: 'fa-regular fa-envelope' },
      { type: 'select', sqlType: 'VARCHAR(100)', label: 'Select (Enum)', sub: 'ENUM', icon: 'fa-solid fa-list-check' },
    ],
  },
  mariadb: {
    name: 'MariaDB',
    types: [
      { type: 'varchar', sqlType: 'VARCHAR(255)', label: 'Varchar', sub: 'VARCHAR', icon: 'fa-solid fa-font' },
      { type: 'text', sqlType: 'TEXT', label: 'Text', sub: 'TEXT', icon: 'fa-solid fa-align-left' },
      { type: 'number', sqlType: 'INT', label: 'Integer', sub: 'INT', icon: 'fa-solid fa-hashtag' },
      { type: 'bigint', sqlType: 'BIGINT', label: 'BigInt', sub: 'BIGINT', icon: 'fa-solid fa-hashtag' },
      { type: 'real', sqlType: 'DECIMAL(12,2)', label: 'Decimal', sub: 'DECIMAL', icon: 'fa-solid fa-calculator' },
      { type: 'bool', sqlType: 'TINYINT(1)', label: 'Bool', sub: 'TINYINT(1)', icon: 'fa-solid fa-toggle-on' },
      { type: 'date', sqlType: 'DATETIME', label: 'DateTime', sub: 'DATETIME', icon: 'fa-regular fa-calendar' },
      { type: 'json', sqlType: 'JSON', label: 'JSON', sub: 'JSON', icon: 'fa-solid fa-code' },
      { type: 'relation', sqlType: 'FOREIGN KEY', label: 'Relation (FK)', sub: 'RELATION', icon: 'fa-solid fa-diagram-project' },
      { type: 'email', sqlType: 'VARCHAR(255)', label: 'Email', sub: 'VARCHAR', icon: 'fa-regular fa-envelope' },
      { type: 'select', sqlType: 'VARCHAR(100)', label: 'Select (Enum)', sub: 'ENUM', icon: 'fa-solid fa-list-check' },
    ],
  },
}

const activeEngineKey = computed(() => {
  const eng = String(store.dbEngine || 'mariadb').toLowerCase()
  if (eng.includes('maria')) return 'mariadb'
  if (eng.includes('mysql')) return 'mysql'
  if (eng.includes('postgres')) return 'postgres'
  if (eng.includes('sqlite')) return 'sqlite'
  return 'mariadb'
})

const activeEngineName = computed(() => {
  return DB_ENGINE_TYPES[activeEngineKey.value]?.name || 'MariaDB'
})

const currentDbTypes = computed(() => {
  return DB_ENGINE_TYPES[activeEngineKey.value]?.types || DB_ENGINE_TYPES.mariadb.types
})

function formatRelationFieldName(targetTable, existingFields = [], currentIdx = -1) {
  if (!targetTable) return 'relation_id'
  let baseName = targetTable.toLowerCase().trim()
  if (baseName.endsWith('ies')) {
    baseName = baseName.slice(0, -3) + 'y'
  } else if (baseName.endsWith('sses')) {
    baseName = baseName.slice(0, -2)
  } else if (baseName.endsWith('xes') || baseName.endsWith('shes') || baseName.endsWith('ches')) {
    baseName = baseName.slice(0, -2)
  } else if (baseName.endsWith('s') && !baseName.endsWith('ss') && !baseName.endsWith('us') && !baseName.endsWith('is')) {
    baseName = baseName.slice(0, -1)
  }
  const candidate = `${baseName}_id`
  if (!Array.isArray(existingFields) || existingFields.length === 0) return candidate

  const isTaken = existingFields.some((f, i) => i !== currentIdx && f && f.name === candidate)
  if (!isTaken) return candidate

  let counter = 2
  while (existingFields.some((f, i) => i !== currentIdx && f && f.name === `${baseName}_id_${counter}`)) {
    counter++
  }
  return `${baseName}_id_${counter}`
}

function getTargetTableColumns(tableName) {
  if (!tableName) return []
  const col = store.tables.find((t) => t.name.toLowerCase() === tableName.toLowerCase())
  if (!col || !Array.isArray(col.schema)) return []
  return col.schema.map((f) => f.name).filter((n) => n && n !== 'id')
}

function isRelationField(fld) {
  if (!fld) return false
  const t = (fld.field_type || fld.type || '').toLowerCase()
  return t === 'relation' || t === 'fk' || !!getRelationTargetValue(fld)
}

function isVarcharField(fld) {
  if (!fld) return false
  const t = (fld.field_type || fld.type || '').toLowerCase()
  if (t === 'varchar') return true
  const sql = (fld.options?.sqlType || '').toUpperCase()
  return sql.startsWith('VARCHAR')
}

function getSqlTypeDisplay(fld) {
  if (!fld) return 'TEXT'
  if (fld.options?.sqlType) return fld.options.sqlType
  const t = (fld.field_type || fld.type || '').toLowerCase()
  if (t === 'relation') return 'FOREIGN KEY'
  const matched = currentDbTypes.value.find((dt) => dt.type === t)
  if (matched?.sqlType) return matched.sqlType
  return t.toUpperCase()
}

function addSchemaFieldByType(t) {
  const options = {}
  let colName = `field_${schemaForm.value.schema.length + 1}`

  if (t.type === 'relation') {
    const defaultTarget =
      store.tables.find((c) => c.name !== schemaForm.value.name)?.name ||
      (store.tables[0]?.name || '')
    options.targetTable = defaultTarget
    options.targetField = 'id'
    options.sqlType = 'FOREIGN KEY'
    colName = formatRelationFieldName(defaultTarget, schemaForm.value.schema)
  } else if (t.sqlType && t.sqlType.startsWith('VARCHAR')) {
    const len = t.sqlType.includes('(100)') ? 100 : 255
    options.length = len
    options.sqlType = `VARCHAR(${len})`
  } else if (t.sqlType) {
    options.sqlType = t.sqlType
  }

  schemaForm.value.schema.push({
    _uid: `fld_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`,
    name: colName,
    field_type: t.type,
    type: t.type,
    required: false,
    unique: false,
    options,
  })
}

function onRelationTargetTableChange(fld, targetTable, idx) {
  fld.options = fld.options || {}
  fld.options.targetTable = targetTable
  fld.options.targetField = 'id'
  if (targetTable) {
    fld.name = formatRelationFieldName(targetTable, schemaForm.value.schema, idx)
  }
}

function onFieldTypeChange(fld, newType, idx) {
  fld.field_type = newType
  fld.type = newType
  fld.options = fld.options || {}

  const matched = currentDbTypes.value.find((dt) => dt.type === newType)
  if (newType === 'relation') {
    const defaultTarget =
      fld.options.targetTable ||
      store.tables.find((c) => c.name !== schemaForm.value.name)?.name ||
      (store.tables[0]?.name || '')
    fld.options.targetTable = defaultTarget
    fld.options.targetField = 'id'
    fld.options.sqlType = 'FOREIGN KEY'
    if (defaultTarget) {
      fld.name = formatRelationFieldName(defaultTarget, schemaForm.value.schema, idx)
    }
  } else if (newType === 'varchar') {
    const len = fld.options.length || 255
    fld.options.length = len
    fld.options.sqlType = `VARCHAR(${len})`
  } else if (matched?.sqlType) {
    if (matched.sqlType.startsWith('VARCHAR')) {
      const len = fld.options.length || (matched.sqlType.includes('(100)') ? 100 : 255)
      fld.options.length = len
      fld.options.sqlType = `VARCHAR(${len})`
    } else {
      fld.options.sqlType = matched.sqlType
    }
  }
}

function updateVarcharLength(fld, val) {
  const num = parseInt(val, 10)
  const len = !isNaN(num) && num > 0 ? num : 255
  fld.options = fld.options || {}
  fld.options.length = len
  fld.options.sqlType = `VARCHAR(${len})`
}

const draggedFieldIdx = ref(null)
const dragOverFieldIdx = ref(null)

function moveSchemaField(fromIdx, direction) {
  const toIdx = fromIdx + direction
  if (toIdx < 0 || toIdx >= schemaForm.value.schema.length) return
  const item = schemaForm.value.schema.splice(fromIdx, 1)[0]
  schemaForm.value.schema.splice(toIdx, 0, item)
}

function onFieldDragStart(idx, e) {
  draggedFieldIdx.value = idx
  if (e.dataTransfer) {
    e.dataTransfer.effectAllowed = 'move'
    e.dataTransfer.setData('text/plain', String(idx))
  }
}

function onFieldDragOver(idx, e) {
  e.preventDefault()
  if (draggedFieldIdx.value === null || draggedFieldIdx.value === idx) return
  dragOverFieldIdx.value = idx
}

function onFieldDragLeave(idx) {
  if (dragOverFieldIdx.value === idx) {
    dragOverFieldIdx.value = null
  }
}

function onFieldDrop(idx, e) {
  e.preventDefault()
  const from =
    draggedFieldIdx.value !== null
      ? draggedFieldIdx.value
      : parseInt(e.dataTransfer?.getData('text/plain'), 10)
  if (!isNaN(from) && from !== idx && from >= 0 && from < schemaForm.value.schema.length) {
    const item = schemaForm.value.schema.splice(from, 1)[0]
    schemaForm.value.schema.splice(idx, 0, item)
  }
  draggedFieldIdx.value = null
  dragOverFieldIdx.value = null
}

function onFieldDragEnd() {
  draggedFieldIdx.value = null
  dragOverFieldIdx.value = null
}

async function handleSaveSchema() {
  if (!schemaForm.value.name || !schemaForm.value.name.trim()) {
    ui.notify({ type: 'warning', message: 'Table name is required' })
    return
  }
  const hasEmptyCol = schemaForm.value.schema.some((f) => !f.name || !f.name.trim())
  if (hasEmptyCol) {
    ui.notify({ type: 'warning', message: 'All column names are required' })
    return
  }
  try {
    const colType = schemaForm.value.collection_type || schemaForm.value.type || 'base'
    const base =
      !props.isNewTable && store.activeTable
        ? JSON.parse(JSON.stringify(store.activeTable))
        : {}
    const payload = {
      ...base,
      ...schemaForm.value,
      name: schemaForm.value.name.trim().toLowerCase(),
      collection_type: colType,
      type: colType,
      realtime: Boolean(schemaForm.value.realtime),
      blameable: Boolean(schemaForm.value.blameable),
      listRule: schemaForm.value.list_rule,
      viewRule: schemaForm.value.view_rule,
      createRule: schemaForm.value.create_rule,
      updateRule: schemaForm.value.update_rule,
      deleteRule: schemaForm.value.delete_rule,
      schema: schemaForm.value.schema
        .filter((f) => !isSystemField(f?.name))
        .map((f) => {
          let ft = (f.field_type || f.type || 'text').toLowerCase()
        const opts = f.options ? { ...f.options } : {}
        if (ft === 'varchar') {
          ft = 'text'
          opts.length = opts.length || 255
          opts.sqlType = `VARCHAR(${opts.length})`
        } else if (ft === 'real') {
          ft = 'number'
          opts.sqlType = 'REAL'
        }
        return {
          name: f.name.trim(),
          type: ft,
          field_type: ft,
          required: !!f.required,
          unique: !!f.unique,
          options: opts,
        }
      }),
    }
    await store.saveTableSchema(payload, props.isNewTable)
    emit('update:modelValue', false)
    ui.notify({ type: 'positive', message: 'Table structure saved successfully!' })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
  }
}

const deleteTableDialog = ref(false)

function confirmDeleteTable() {
  if (!schemaForm.value.name) return
  deleteTableDialog.value = true
}
</script>

<style scoped>
.badge-mini-6 {
  padding: 1px 6px;
}

.gap-2 {
  gap: 2px;
}

.field-input-type {
  padding: 5px 8px;
  width: 140px;
}

.field-input-sm {
  padding: 5px 8px;
}

.btn-del-sm {
  padding: 5px 7px;
}

.badge-sm-6 {
  padding: 3px 8px;
}

.lh-14 {
  line-height: 1.4;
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

.padi-header-fields-grid {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 3fr) minmax(0, 4fr);
  gap: 10px;
}

.padi-options-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.padi-rules-grid-3 {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}

@media screen and (max-width: 768px) {
  .padi-header-fields-grid,
  .padi-options-grid,
  .padi-rules-grid-3 {
    grid-template-columns: 1fr;
  }
}
</style>
