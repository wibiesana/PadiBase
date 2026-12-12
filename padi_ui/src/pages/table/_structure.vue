<template>
  <q-dialog
    :model-value="modelValue"
    position="right"
    full-height
    @update:model-value="emit('update:modelValue', $event)"
  >
    <q-card class="padi-drawer-card column full-height no-wrap padi-dialog-structure">
      <div class="row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-surface shrink-0">
        <div class="row items-center q-gutter-x-sm">
          <div class="padi-icon-box-34 padi-badge-emerald">
            <i class="fa-solid fa-table-columns text-body2"></i>
          </div>
          <div>
            <div class="text-subtitle2 text-weight-bolder text-padi-main">
              {{ isNewTable ? 'Create New Table / Collection' : `Table Structure: ${schemaForm.name}` }}
            </div>
            <div class="text-caption text-padi-muted text-caption-11">
              Configure columns, types, and API access rules
            </div>
          </div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <q-card-section class="col scroll q-gutter-y-md q-pa-lg">
        <div class="row q-col-gutter-md q-row-gutter-sm">
          <div class="col-12 col-sm-5">
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Table Name</label>
            <input
              v-model="schemaForm.name"
              type="text"
              :disabled="!isNewTable"
              placeholder="e.g. products, orders"
              class="padi-input full-width font-mono"
            />
          </div>
          <div class="col-12 col-sm-3">
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Table Type</label>
            <select v-model="schemaForm.collection_type" class="padi-select full-width font-mono">
              <option value="base">base</option>
              <option value="auth">auth</option>
            </select>
          </div>
          <div class="col-12 col-sm-4">
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Description (Optional)</label>
            <input
              v-model="schemaForm.description"
              type="text"
              placeholder="e.g. Chapter likes and reactions"
              class="padi-input full-width"
            />
          </div>
        </div>

        <!-- System Managed Fields Card -->
        <div class="padi-sys-fields-card">
          <div class="row items-center justify-between q-mb-xs">
            <div class="row items-center q-gutter-x-xs">
              <i class="fa-solid fa-server text-emerald text-caption-11"></i>
              <span class="text-caption text-weight-bolder text-uppercase text-padi-main">
                System Fields
              </span>
            </div>
            <div class="row items-center q-gutter-x-xs text-padi-dim text-caption text-caption-10">
              <i class="fa-solid fa-lock text-caption-9"></i>
              <span>Managed automatically by PadiBase</span>
            </div>
          </div>
          <div class="text-padi-muted text-caption q-mb-sm text-caption-11">
            Primary key and audit fields are automatically generated and maintained. You do not need to add them manually.
          </div>
          <div class="row items-center q-gutter-xs flex-wrap font-mono">
            <div class="padi-sys-field-item">
              <i class="fa-solid fa-key text-amber text-caption-10"></i>
              <span class="text-weight-bold text-padi-main">id</span>
              <span class="text-padi-dim text-caption-10">(PK)</span>
            </div>
            <div class="padi-sys-field-item">
              <i class="fa-regular fa-clock text-emerald text-caption-10"></i>
              <span class="text-weight-bold text-padi-main">created_at</span>
            </div>
            <div class="padi-sys-field-item">
              <i class="fa-regular fa-clock text-emerald text-caption-10"></i>
              <span class="text-weight-bold text-padi-main">updated_at</span>
            </div>
            <div class="padi-sys-field-item">
              <i class="fa-regular fa-user text-cyan text-caption-10"></i>
              <span class="text-weight-bold text-padi-main">created_by</span>
            </div>
            <div class="padi-sys-field-item">
              <i class="fa-regular fa-user text-cyan text-caption-10"></i>
              <span class="text-weight-bold text-padi-main">updated_by</span>
            </div>
          </div>
        </div>

        <!-- Columns List -->
        <div class="padi-bg-card padi-border q-pa-md padi-card-rounded">
          <div class="row items-center justify-between q-mb-md">
            <div>
              <span class="text-caption text-weight-bolder text-uppercase text-padi-sec block">
                Schema Columns
              </span>
              <span class="text-caption text-padi-dim text-caption-11">
                Configure field names, data types, and foreign key relations
              </span>
            </div>
            <span class="padi-badge-slate font-mono text-caption-10">
              {{ schemaForm.schema.length }} column{{ schemaForm.schema.length !== 1 ? 's' : '' }}
            </span>
          </div>

          <div v-if="schemaForm.schema.length === 0" class="padi-empty-columns q-mb-md">
            <i class="fa-solid fa-layer-group q-mr-xs text-padi-dim"></i>
            <span>No columns added yet. Click one of the data type buttons below to add columns.</span>
          </div>

          <div v-else class="q-mb-md">
            <div
              v-for="(fld, idx) in schemaForm.schema"
              :key="fld._uid || idx"
              class="padi-col-builder-card"
              :class="{
                'padi-col-builder-card--relation': isRelationField(fld),
                'padi-col-builder-card--dragging': draggedFieldIdx === idx,
                'padi-col-builder-card--dragover': dragOverFieldIdx === idx && draggedFieldIdx !== idx,
              }"
              @dragover.prevent="onFieldDragOver(idx, $event)"
              @dragleave="onFieldDragLeave(idx)"
              @drop="onFieldDrop(idx, $event)"
            >
              <!-- Relation Reference Banner -->
              <div v-if="isRelationField(fld)" class="padi-col-ref-banner">
                <div class="row items-center no-wrap q-gutter-x-xs">
                  <span class="text-weight-bolder text-cyan row items-center q-gutter-x-xs">
                    <i class="fa-solid fa-diagram-project"></i>
                    <span>References:</span>
                  </span>
                  <select
                    :value="fld.options?.targetTable || ''"
                    class="padi-col-ref-select"
                    @change="(e) => onRelationTargetTableChange(fld, e.target.value, idx)"
                  >
                    <option value="">-- Target Table --</option>
                    <option v-for="c in store.collections" :key="c.name" :value="c.name">
                      {{ c.name }}
                    </option>
                  </select>
                  <span class="text-cyan font-weight-bold">.</span>
                  <select
                    :value="fld.options?.targetField || 'id'"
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
                <span class="padi-badge-cyan font-mono badge-mini-6 rounded-borders text-caption-9">
                  <i class="fa-solid fa-link q-mr-xs"></i>Auto Foreign Key
                </span>
              </div>

              <!-- Main Column Controls Row -->
              <div class="row items-center q-col-gutter-xs no-wrap">
                <div class="row items-center no-wrap q-gutter-x-xs shrink-0 q-mr-xs">
                  <div
                    class="padi-col-drag-handle"
                    title="Drag to reorder column"
                    draggable="true"
                    @dragstart="onFieldDragStart(idx, $event)"
                    @dragend="onFieldDragEnd"
                  >
                    <i class="fa-solid fa-grip-vertical text-padi-dim text-caption-11"></i>
                  </div>

                  <div class="column no-wrap justify-center q-gutter-y-none gap-2">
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

                  <span class="padi-col-idx-badge font-mono" :title="`Position #${idx + 1}`">
                    {{ idx + 1 }}
                  </span>
                </div>

                <div class="shrink-0">
                  <select
                    class="padi-select font-mono field-input-type rounded-borders text-caption-11 text-weight-bolder"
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

                <div class="col">
                  <input
                    v-model="fld.name"
                    class="padi-input full-width font-mono field-input-sm rounded-borders text-caption-11"
                    placeholder="column_name"
                  />
                </div>

                <div v-if="isVarcharField(fld)" class="padi-col-len-box" title="Character Length">
                  <span class="text-padi-dim text-caption text-uppercase text-caption-9">Len:</span>
                  <input
                    type="number"
                    :value="fld.options?.length || 255"
                    min="1"
                    max="65535"
                    class="padi-col-len-input font-mono"
                    @input="(e) => updateVarcharLength(fld, e.target.value)"
                  />
                </div>

                <div class="padi-col-sql-badge font-mono" :title="'SQL data type: ' + getSqlTypeDisplay(fld)">
                  SQL: {{ getSqlTypeDisplay(fld) }}
                </div>

                <label class="row items-center no-wrap q-gutter-x-xs text-caption text-padi-sec cursor-pointer shrink-0 q-px-xs" title="Required (NOT NULL)">
                  <input v-model="fld.required" type="checkbox" />
                  <span class="text-caption-11">Req</span>
                </label>

                <label class="row items-center no-wrap q-gutter-x-xs text-caption text-padi-sec cursor-pointer shrink-0 q-px-xs" title="Unique constraint">
                  <input v-model="fld.unique" type="checkbox" />
                  <span class="text-caption-11">Uniq</span>
                </label>

                <div class="shrink-0 text-right">
                  <button
                    class="padi-btn-danger btn-del-sm rounded-borders"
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
          <div class="padi-border-t q-pt-sm">
            <div class="row items-center justify-between q-mb-sm flex-wrap gap-y-xs">
              <div class="row items-center q-gutter-x-sm">
                <span class="text-caption text-weight-bold text-padi-sec row items-center q-gutter-x-xs">
                  <i class="fa-solid fa-database text-emerald"></i>
                  <span>Database Engine:</span>
                </span>
                <div class="padi-badge-emerald font-mono text-weight-bold text-uppercase row items-center q-gutter-x-xs badge-sm-6 rounded-borders text-caption-11">
                  <span class="padi-dot-realtime"></span>
                  <span>{{ activeEngineName }}</span>
                </div>
              </div>
              <div class="row items-center q-gutter-x-xs text-padi-dim text-caption text-caption-10">
                <i class="fa-solid fa-lock text-emerald text-caption-10"></i>
                <span>Locked to active database ({{ activeEngineName }})</span>
              </div>
            </div>

            <div class="q-mb-xs text-caption text-padi-dim text-caption-10">
              Click a type to instantly append a column:
            </div>

            <div class="row items-center q-gutter-xs flex-wrap">
              <button
                v-for="t in currentDbTypes"
                :key="t.type + ':' + t.sqlType"
                type="button"
                class="padi-type-btn"
                :class="{ 'padi-type-btn--relation': t.type === 'relation' }"
                :title="`Add ${t.label} column (${t.sub}) for ${activeEngineName}`"
                @click="addSchemaFieldByType(t)"
              >
                <i :class="[t.icon, t.type === 'relation' ? 'text-cyan' : 'text-emerald']" class="text-caption-10"></i>
                <span>{{ t.label }}</span>
                <span class="padi-type-sub font-mono">{{ t.sub }}</span>
              </button>
            </div>
          </div>
        </div>

        <!-- Table Options (Realtime & Blameable) -->
        <div class="padi-bg-card padi-border q-pa-md padi-card-rounded">
          <div class="text-caption text-weight-bolder text-uppercase text-padi-sec q-mb-sm">
            <i class="fa-solid fa-sliders text-emerald q-mr-xs"></i>
            Table Options
          </div>
          <div class="row q-col-gutter-sm q-row-gutter-sm">
            <div class="col-12 col-sm-6">
              <div class="q-pa-sm padi-bg-surface padi-border full-height rounded-borders">
                <div class="row items-center justify-between no-wrap q-mb-xs">
                  <span class="text-caption text-weight-bold text-padi-main row items-center q-gutter-x-xs">
                    <i class="fa-solid fa-bolt text-emerald"></i>
                    <span>Realtime Stream (SSE)</span>
                  </span>
                  <q-toggle v-model="schemaForm.realtime" color="teal-5" dense />
                </div>
                <div class="text-caption text-padi-muted text-caption-11 lh-14">
                  Broadcast create, update, and delete events via
                  <code class="text-emerald font-mono">/api/realtime</code>.
                </div>
              </div>
            </div>

            <div class="col-12 col-sm-6">
              <div class="q-pa-sm padi-bg-surface padi-border full-height rounded-borders">
                <div class="row items-center justify-between no-wrap q-mb-xs">
                  <span class="text-caption text-weight-bold text-padi-main row items-center q-gutter-x-xs">
                    <i class="fa-solid fa-user-shield text-indigo"></i>
                    <span>Blameable Behaviour</span>
                  </span>
                  <q-toggle v-model="schemaForm.blameable" color="indigo-4" dense />
                </div>
                <div class="text-caption text-padi-muted text-caption-11 lh-14">
                  Automatically track <code class="font-mono text-cyan">created_by</code> and
                  <code class="font-mono text-cyan">updated_by</code> user IDs on mutations.
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- API Access Rules -->
        <div class="padi-bg-card padi-border q-pa-md padi-card-rounded">
          <div class="text-caption text-weight-bolder text-uppercase text-padi-sec q-mb-sm">
            <i class="fa-solid fa-shield-halved text-emerald q-mr-xs"></i>
            API Access Rules
          </div>
          <div class="row q-col-gutter-sm q-row-gutter-sm">
            <div class="col-12 col-sm-6">
              <label class="block text-caption text-padi-muted q-mb-xs">List Rule</label>
              <input v-model="schemaForm.list_rule" class="padi-input full-width font-mono" />
            </div>
            <div class="col-12 col-sm-6">
              <label class="block text-caption text-padi-muted q-mb-xs">View Rule</label>
              <input v-model="schemaForm.view_rule" class="padi-input full-width font-mono" />
            </div>
            <div class="col-12 col-sm-4">
              <label class="block text-caption text-padi-muted q-mb-xs">Create Rule</label>
              <input v-model="schemaForm.create_rule" class="padi-input full-width font-mono" />
            </div>
            <div class="col-12 col-sm-4">
              <label class="block text-caption text-padi-muted q-mb-xs">Update Rule</label>
              <input v-model="schemaForm.update_rule" class="padi-input full-width font-mono" />
            </div>
            <div class="col-12 col-sm-4">
              <label class="block text-caption text-padi-muted q-mb-xs">Delete Rule</label>
              <input v-model="schemaForm.delete_rule" class="padi-input full-width font-mono" />
            </div>
          </div>
        </div>
      </q-card-section>

      <div class="row items-center justify-between q-px-lg q-py-md padi-border-t padi-bg-base">
        <div>
          <button
            v-if="!isNewTable"
            type="button"
            class="padi-btn-danger"
            @click="confirmDeleteCollection"
          >
            <i class="fa-solid fa-trash-can text-caption-11"></i>
            <span>Drop Table</span>
          </button>
        </div>
        <div class="row q-gutter-x-sm">
          <button type="button" class="padi-btn-outline" @click="emit('update:modelValue', false)">Cancel</button>
          <button type="button" class="padi-btn-emerald" @click="handleSaveSchema">
            <i class="fa-solid fa-floppy-disk text-caption-11"></i>
            <span>Save Table Structure</span>
          </button>
        </div>
      </div>
    </q-card>
  </q-dialog>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useQuasar } from 'quasar'
import { useCollectionsStore } from '../../stores/collections'
import ConfirmDialog from '../../components/ConfirmDialog.vue'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  isNewTable: { type: Boolean, default: false },
})

const emit = defineEmits(['update:modelValue'])

const store = useCollectionsStore()
const $q = useQuasar()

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
    const c = store.activeCollection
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
  }
)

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
  const col = store.collections.find((c) => c.name.toLowerCase() === tableName.toLowerCase())
  if (!col || !Array.isArray(col.schema)) return []
  return col.schema.map((f) => f.name).filter((n) => n && n !== 'id')
}

function isRelationField(fld) {
  if (!fld) return false
  const t = (fld.field_type || fld.type || '').toLowerCase()
  return t === 'relation' || t === 'fk' || !!fld.options?.targetTable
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
      store.collections.find((c) => c.name !== schemaForm.value.name)?.name ||
      (store.collections[0]?.name || '')
    options.targetTable = defaultTarget
    options.collectionId = defaultTarget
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
  fld.options.collectionId = targetTable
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
      store.collections.find((c) => c.name !== schemaForm.value.name)?.name ||
      (store.collections[0]?.name || '')
    fld.options.targetTable = defaultTarget
    fld.options.collectionId = defaultTarget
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
    $q.notify({ type: 'warning', message: 'Table name is required' })
    return
  }
  const hasEmptyCol = schemaForm.value.schema.some((f) => !f.name || !f.name.trim())
  if (hasEmptyCol) {
    $q.notify({ type: 'warning', message: 'All column names are required' })
    return
  }
  try {
    const colType = schemaForm.value.collection_type || schemaForm.value.type || 'base'
    const base =
      !props.isNewTable && store.activeCollection
        ? JSON.parse(JSON.stringify(store.activeCollection))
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
    await store.saveCollectionSchema(payload, props.isNewTable)
    emit('update:modelValue', false)
    $q.notify({ type: 'positive', message: 'Table structure saved successfully!' })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  }
}

function confirmDeleteCollection() {
  const name = schemaForm.value.name
  $q.dialog({
    component: ConfirmDialog,
    componentProps: {
      title: `Drop Table "${name}"`,
      message: `Type "delete" below to confirm permanent deletion of table "${name}":`,
      warningNote: 'All records and schema definitions for this table will be permanently lost.',
      variant: 'danger',
      icon: 'fa-solid fa-triangle-exclamation',
      prompt: true,
      promptPlaceholder: 'Type delete here...',
      confirmKeyword: 'delete',
      okLabel: 'Drop Table',
      okColor: 'negative',
      okIcon: 'fa-solid fa-trash-can',
      cancelLabel: 'Cancel',
    },
  }).onOk(async (val) => {
    if (String(val).trim().toLowerCase() !== 'delete') {
      $q.notify({ type: 'warning', message: 'Deletion cancelled: must type "delete"' })
      return
    }
    try {
      await store.deleteCollection(name)
      emit('update:modelValue', false)
      $q.notify({ type: 'positive', message: `Table "${name}" deleted successfully` })
    } catch (e) {
      $q.notify({ type: 'negative', message: e.message })
    }
  })
}
</script>

<style scoped lang="scss">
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
</style>
