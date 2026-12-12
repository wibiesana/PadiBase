<template>
  <q-dialog :model-value="modelValue" @update:model-value="emit('update:modelValue', $event)">
    <q-card class="padi-modal-card rule-builder-card column no-wrap">
      <!-- Header -->
      <div class="row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-base shrink-0">
        <div class="row items-center no-wrap q-gutter-x-sm">
          <div class="mode-icon-box mode-icon-box--indigo row items-center justify-center padi-badge-indigo rounded-borders">
            <i class="fa-solid fa-wand-magic-sparkles text-body1"></i>
          </div>
          <div>
            <div class="row items-center q-gutter-x-xs">
              <span class="text-subtitle2 text-weight-bolder text-white">
                Visual Rule Builder &amp; Expression Studio
              </span>
              <span class="padi-badge-indigo font-mono rounded-borders q-px-xs text-caption">RBAC &amp; ABAC</span>
            </div>
            <div class="text-padi-muted text-caption">
              Construct advanced endpoint access rules with visual <code>&amp;&amp; (AND)</code>,
              <code>|| (OR)</code>, role checks, and ownership constraints.
            </div>
          </div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <!-- Scrollable Body -->
      <q-card-section class="q-gutter-y-md overflow-auto flex-1 q-pa-md">
        <!-- 1. Target Endpoint Info Banner -->
        <div class="row items-center justify-between q-pa-sm padi-bg-sub padi-border rounded-borders">
          <div class="row items-center q-gutter-x-sm font-mono text-caption">
            <span class="text-padi-muted text-uppercase text-weight-bold">Target Endpoint:</span>
            <span class="font-mono text-weight-bold text-uppercase rounded-borders q-px-xs" :class="methodBadgeClass">
              {{ method }}
            </span>
            <span class="text-padi-main text-weight-bold">/api/{{ path }}</span>
            <span v-if="isOverride" class="padi-badge-amber rounded-borders q-px-xs text-caption">
              OVERRIDE ({{ targetTable }})
            </span>
          </div>
          <div class="row items-center q-gutter-x-xs text-padi-dim font-mono text-caption">
            <span>Current Rule:</span>
            <span class="padi-badge-slate font-mono rounded-borders q-px-xs">{{ authRule || 'public' }}</span>
          </div>
        </div>

        <!-- 2. Quick Presets Templates (Grid Cards) -->
        <div>
          <div class="row items-center justify-between q-mb-xs">
            <div class="row items-center q-gutter-x-xs text-caption text-weight-bolder text-uppercase text-padi-muted">
              <i class="fa-solid fa-bolt text-amber"></i>
              <span>Popular &amp; Recommended Presets</span>
            </div>
            <span class="text-padi-dim text-caption">Click card to auto-populate expression</span>
          </div>

          <div class="row q-col-gutter-sm q-row-gutter-sm">
            <div v-for="p in rulePresets" :key="p.id" class="col-12 col-md-4 min-width-0">
              <div
                class="padi-preset-card q-pa-sm cursor-pointer full-height column no-wrap justify-between rounded-borders"
                :class="{ 'padi-preset-card--active': isPresetActive(p) }"
                :title="p.expr"
                @click="applyPreset(p)"
              >
                <div class="full-width min-width-0">
                  <div class="row items-center justify-between no-wrap q-gutter-x-xs full-width">
                    <div class="col row items-center no-wrap q-gutter-x-xs overflow-hidden">
                      <i
                        v-if="isPresetActive(p)"
                        class="fa-solid fa-circle-check text-indigo shrink-0 text-caption"
                      ></i>
                      <span
                        class="padi-preset-card__title text-weight-bolder ellipsis"
                        :class="isPresetActive(p) ? 'text-indigo' : 'text-padi-main'"
                      >
                        {{ p.title }}
                      </span>
                    </div>
                    <span
                      class="padi-preset-tag shrink-0 font-mono"
                      :class="'padi-preset-tag--' + p.id"
                    >
                      {{ p.tag }}
                    </span>
                  </div>

                  <div class="padi-preset-card__desc text-padi-muted q-mt-xs">
                    {{ p.desc }}
                  </div>
                </div>

                <div
                  class="padi-preset-card__expr q-pt-xs q-mt-xs padi-border-t font-mono"
                  :class="isPresetActive(p) ? 'text-indigo text-weight-bold' : 'text-padi-muted'"
                >
                  {{ p.expr }}
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 3. Logical Conditions (Visual Rules) Block -->
        <div class="q-gutter-y-xs">
          <div class="row items-center justify-between q-pb-xs padi-border-b">
            <div class="row items-center q-gutter-x-xs">
              <i class="fa-solid fa-layer-group text-indigo"></i>
              <span class="text-caption text-weight-bolder text-uppercase text-padi-main">
                Logical Conditions (Visual Rules)
              </span>
              <span class="text-padi-dim text-caption">Combine using AND / OR</span>
            </div>
            <button
              type="button"
              class="padi-btn-indigo rounded-borders q-px-sm q-py-xs text-caption"
              @click="addRuleConditionRow"
            >
              <i class="fa-solid fa-plus q-mr-xs text-caption"></i>
              <span>Add Condition</span>
            </button>
          </div>

          <datalist id="ep-rule-fields-list">
            <option v-for="f in availableFieldOptions" :key="f" :value="f" />
          </datalist>

          <div class="q-gutter-y-xs q-pt-xs">
            <div
              v-for="(cond, idx) in rbConditions"
              :key="idx"
              class="rule-condition-row rounded-borders q-pa-xs padi-border row items-center q-gutter-x-xs"
              :class="{ 'rule-condition-row--grouped': cond.inGroup }"
            >
              <div v-if="idx === 0" class="shrink-0 text-center where-label-col">
                <span class="font-mono text-weight-bold block q-py-xs rounded-borders text-caption text-padi-muted bg-white-5">
                  WHERE
                </span>
              </div>
              <div v-else class="shrink-0 connector-select-col">
                <select
                  v-model="cond.connector"
                  class="padi-select full-width font-mono text-weight-bold text-emerald rounded-borders q-px-xs q-py-xs text-caption"
                  @change="recomputeFromConditions"
                >
                  <option value="AND">AND</option>
                  <option value="OR">OR</option>
                </select>
              </div>

              <div class="col min-width-0">
                <input
                  v-model="cond.field"
                  type="text"
                  list="ep-rule-fields-list"
                  autocomplete="off"
                  class="padi-input full-width font-mono rounded-borders q-px-sm q-py-xs text-caption"
                  placeholder="Field or @request.auth..."
                  @input="recomputeFromConditions"
                />
              </div>

              <div class="shrink-0 operator-select-col">
                <select
                  v-model="cond.op"
                  class="padi-select full-width font-mono rounded-borders q-px-sm q-py-xs text-caption"
                  @change="recomputeFromConditions"
                >
                  <option v-for="op in operatorOptions" :key="op.value" :value="op.value">
                    {{ op.label }}
                  </option>
                </select>
              </div>

              <div class="col min-width-0">
                <input
                  v-model="cond.val"
                  type="text"
                  class="padi-input full-width font-mono rounded-borders q-px-sm q-py-xs text-caption"
                  placeholder='@request.auth.id or "value"'
                  @input="recomputeFromConditions"
                />
              </div>

              <button
                type="button"
                class="group-btn rounded-borders cursor-pointer font-bold text-caption shrink-0"
                :class="{ 'group-btn--active': cond.inGroup }"
                title="Group with parentheses ( ... )"
                @click="toggleConditionGroup(idx)"
              >
                ( )
              </button>

              <button
                type="button"
                class="padi-btn-danger shrink-0 rounded-borders q-px-xs q-py-xs"
                title="Delete condition"
                @click="removeRuleConditionRow(idx)"
              >
                <i class="fa-solid fa-trash-can text-caption"></i>
              </button>
            </div>
          </div>
        </div>

        <!-- 4. Compiled Rule Expression Box -->
        <div class="padi-bg-sub padi-border rounded-borders q-pa-sm">
          <div class="row items-center justify-between q-mb-xs">
            <span class="text-caption font-mono text-padi-muted">Compiled Rule Expression</span>
            <div class="row items-center q-gutter-x-xs">
              <button
                type="button"
                class="padi-btn-outline rounded-borders q-px-sm q-py-none text-caption"
                @click="resetRuleBuilder"
              >
                <i class="fa-solid fa-rotate-left text-caption q-mr-xs"></i>
                <span>Reset</span>
              </button>
              <button
                type="button"
                class="padi-btn-outline rounded-borders q-px-sm q-py-none text-caption"
                @click="copyRuleBuilderExpr"
              >
                <i class="fa-regular fa-copy text-caption q-mr-xs"></i>
                <span>Copy</span>
              </button>
            </div>
          </div>
          <textarea
            v-model="rbExpression"
            rows="2"
            class="padi-textarea full-width font-mono text-cyan padi-bg-code rounded-borders q-pa-sm text-caption"
            placeholder="e.g. (@request.auth.role = 'user' && user_id = @request.auth.id) || @request.auth.role = 'admin'"
            @input="onExpressionManualInput"
          ></textarea>
        </div>

        <!-- 5. Live Permission Simulator (RBAC & ABAC) -->
        <div class="q-gutter-y-xs">
          <div class="text-caption text-weight-bolder text-padi-muted text-uppercase row items-center q-gutter-x-xs">
            <i class="fa-solid fa-vial text-cyan"></i>
            <span>Live Permission Simulator (RBAC &amp; ABAC)</span>
          </div>
          <div class="row q-col-gutter-sm">
            <div v-for="sim in simulationResults" :key="sim.name" class="col-12 col-sm-6 col-md-3">
              <div
                class="sim-persona-card rounded-borders q-pa-sm full-height column justify-between"
                :class="sim.allowed ? 'sim-persona-card--allowed' : 'sim-persona-card--denied'"
              >
                <div>
                  <div class="row items-center justify-between q-mb-xs">
                    <div class="row items-center q-gutter-x-xs">
                      <i :class="[sim.icon, sim.allowed ? 'text-emerald' : 'text-rose']" class="text-caption"></i>
                      <span class="text-weight-bold text-padi-main text-caption">{{ sim.name }}</span>
                    </div>
                    <span
                      :class="sim.allowed ? 'padi-badge-emerald' : 'padi-badge-rose'"
                      class="rounded-borders q-px-xs q-py-none text-caption text-weight-bold"
                    >
                      {{ sim.allowed ? 'ALLOWED' : 'DENIED' }}
                    </span>
                  </div>
                  <div class="text-padi-dim font-mono text-caption">{{ sim.desc }}</div>
                </div>
                <div
                  class="text-caption q-mt-xs font-mono"
                  :class="sim.allowed ? 'text-emerald' : 'text-rose'"
                >
                  {{ sim.reason }}
                </div>
              </div>
            </div>
          </div>
        </div>
      </q-card-section>

      <!-- Footer -->
      <div class="row items-center justify-between q-px-lg q-py-sm padi-border-t padi-bg-base shrink-0">
        <button type="button" class="padi-btn-outline rounded-borders q-px-sm q-py-xs" @click="emit('update:modelValue', false)">
          <span>Cancel</span>
        </button>
        <button type="button" class="padi-btn-emerald rounded-borders q-px-sm q-py-xs" @click="applyRuleBuilder">
          <i class="fa-solid fa-check text-caption q-mr-xs"></i>
          <span>Apply Rule to Endpoint</span>
        </button>
      </div>
    </q-card>
  </q-dialog>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useQuasar, copyToClipboard } from 'quasar'
import { useCollectionsStore } from '../../stores/collections'
import { evaluateRuleSafely } from '../../utils/ruleEvaluator'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  method: { type: String, default: 'GET' },
  path: { type: String, default: '' },
  isOverride: { type: Boolean, default: false },
  targetTable: { type: String, default: '' },
  authRule: { type: String, default: 'public' },
})

const emit = defineEmits(['update:modelValue', 'apply'])

const $q = useQuasar()
const collectionsStore = useCollectionsStore()

const rbExpression = ref('')
const rbConditions = ref([])
const selectedPresetId = ref('')

const methodBadgeClass = computed(() => {
  const method = String(props.method || 'GET').toUpperCase()
  if (method === 'GET') return 'padi-badge-emerald'
  if (method === 'POST') return 'padi-badge-cyan'
  if (method === 'PUT') return 'padi-badge-amber'
  if (method === 'PATCH') return 'padi-badge-indigo'
  if (method === 'DELETE') return 'padi-badge-rose'
  return 'padi-badge-slate'
})

const operatorOptions = [
  { label: '= (Equal)', value: '=' },
  { label: '!= (Not Equal)', value: '!=' },
  { label: '> (Greater)', value: '>' },
  { label: '>= (Greater or Equal)', value: '>=' },
  { label: '< (Less)', value: '<' },
  { label: '<= (Less or Equal)', value: '<=' },
  { label: '~ (Like / Contains)', value: '~' },
  { label: '!~ (Not Like)', value: '!~' },
]

const rulePresets = [
  {
    id: 'public',
    title: 'Public Access',
    tag: 'PUBLIC',
    desc: 'No token required; open to any client.',
    expr: 'public',
  },
  {
    id: 'auth_required',
    title: 'Require Authentication',
    tag: 'AUTH',
    desc: 'User must be signed in with a valid token.',
    expr: '@request.auth.id != ""',
  },
  {
    id: 'owner_only',
    title: 'Owner Only',
    tag: 'OWNER',
    desc: 'User must own this record (user_id matches token ID).',
    expr: 'user_id = @request.auth.id',
  },
  {
    id: 'admin_only',
    title: 'Admin Only',
    tag: 'ADMIN',
    desc: 'Restricted strictly to users with admin role.',
    expr: '@request.auth.role = "admin"',
  },
  {
    id: 'owner_or_admin',
    title: 'Owner or Admin',
    tag: 'HYBRID',
    desc: 'Accessible to either record owner or system administrators.',
    expr: 'user_id = @request.auth.id || @request.auth.role = "admin"',
  },
  {
    id: 'staff_or_admin',
    title: 'Staff or Admin',
    tag: 'STAFF',
    desc: 'Restricted to staff or administrative role accounts.',
    expr: '@request.auth.role = "staff" || @request.auth.role = "admin"',
  },
]

const availableFieldOptions = computed(() => {
  const defaults = [
    '@request.auth.id',
    '@request.auth.role',
    '@request.auth.email',
    '@request.auth.verified',
    'user_id',
    'created_by',
    'author_id',
    'status',
    'role',
    'id',
  ]
  const targetCol = collectionsStore.collections.find((c) => c.name === props.targetTable)
  if (targetCol && targetCol.schema) {
    const colFields = targetCol.schema.map((f) => f.name).filter(Boolean)
    return Array.from(new Set([...defaults, ...colFields]))
  }
  return defaults
})

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return
    const current = props.authRule || 'public'
    rbExpression.value = current
    selectedPresetId.value = ''
    parseExpressionIntoConditions(current)
  }
)

function isPresetActive(p) {
  if (selectedPresetId.value) {
    return selectedPresetId.value === p.id
  }
  const cleanExpr = (rbExpression.value || '').replace(/\s+/g, ' ').trim()
  const cleanP = (p.expr || '').replace(/\s+/g, ' ').trim()
  return cleanExpr === cleanP
}

function applyPreset(p) {
  selectedPresetId.value = p.id
  rbExpression.value = p.expr
  parseExpressionIntoConditions(p.expr)
}

function parseExpressionIntoConditions(expr) {
  const clean = (expr || '').trim()
  const list = []

  if (!clean || clean === 'public') {
    list.push({ connector: 'AND', field: 'public', op: '=', val: 'true', inGroup: false })
    rbConditions.value = list
    return
  }

  if (clean === 'admin') {
    list.push({ connector: 'AND', field: '@request.auth.role', op: '=', val: '"admin"', inGroup: false })
    rbConditions.value = list
    return
  }

  const orParts = clean.split('||').map((s) => s.trim()).filter(Boolean)
  orParts.forEach((orPart, orIdx) => {
    const isGroup = orPart.startsWith('(') && orPart.endsWith(')')
    const inner = isGroup ? orPart.slice(1, -1).trim() : orPart
    const andParts = inner.split('&&').map((s) => s.trim()).filter(Boolean)

    andParts.forEach((andPart, andIdx) => {
      const connector = orIdx === 0 && andIdx === 0 ? 'AND' : andIdx > 0 ? 'AND' : 'OR'
      let field = '@request.auth.role'
      let op = '='
      let val = '"user"'

      const ops = ['!=', '==', '=', '!~', '~', '>=', '<=', '>', '<']
      for (const o of ops) {
        if (andPart.includes(o)) {
          const segs = andPart.split(o)
          field = segs[0].trim()
          op = o === '==' ? '=' : o
          val = segs.slice(1).join(o).trim()
          break
        }
      }

      list.push({
        connector,
        field,
        op,
        val,
        inGroup: isGroup,
      })
    })
  })

  if (list.length === 0) {
    list.push({ connector: 'AND', field: '@request.auth.role', op: '=', val: '"user"', inGroup: false })
  }

  rbConditions.value = list
}

function recomputeFromConditions() {
  if (rbConditions.value.length === 0) {
    rbExpression.value = ''
    return
  }

  if (rbConditions.value.length === 1) {
    const c0 = rbConditions.value[0]
    if (c0.field === 'public' && (c0.val === 'true' || c0.val === '')) {
      rbExpression.value = 'public'
      return
    }
    if (c0.field === '@request.auth.role' && c0.op === '=' && (c0.val === '"admin"' || c0.val === "'admin'")) {
      rbExpression.value = '@request.auth.role = "admin"'
      return
    }
    if (c0.field === '@request.auth.id' && c0.op === '!=' && (c0.val === '""' || c0.val === "''")) {
      rbExpression.value = '@request.auth.id != ""'
      return
    }
  }

  const groups = []
  let currentGroup = []
  let lastInGroup = null

  rbConditions.value.forEach((cond) => {
    if (lastInGroup === null || cond.inGroup === lastInGroup) {
      currentGroup.push(cond)
    } else {
      groups.push({ inGroup: lastInGroup, items: currentGroup })
      currentGroup = [cond]
    }
    lastInGroup = cond.inGroup
  })
  if (currentGroup.length > 0) {
    groups.push({ inGroup: lastInGroup, items: currentGroup })
  }

  const formattedSegments = groups.map((grp) => {
    const segStr = grp.items
      .map((item, i) => {
        const conn = i === 0 ? '' : item.connector === 'OR' ? ' || ' : ' && '
        return `${conn}${item.field} ${item.op} ${item.val}`
      })
      .join('')
    return grp.inGroup && grp.items.length > 1 ? `(${segStr})` : segStr
  })

  rbExpression.value = formattedSegments.join(' || ')
}

function addRuleConditionRow() {
  const isFirst = rbConditions.value.length === 0
  rbConditions.value.push({
    connector: isFirst ? 'AND' : 'OR',
    field: '@request.auth.role',
    op: '=',
    val: '"admin"',
    inGroup: false,
  })
  recomputeFromConditions()
}

function removeRuleConditionRow(idx) {
  rbConditions.value.splice(idx, 1)
  recomputeFromConditions()
}

function toggleConditionGroup(idx) {
  if (rbConditions.value[idx]) {
    rbConditions.value[idx].inGroup = !rbConditions.value[idx].inGroup
    recomputeFromConditions()
  }
}

function onExpressionManualInput() {
  selectedPresetId.value = ''
}

async function copyRuleBuilderExpr() {
  if (rbExpression.value) {
    await copyToClipboard(rbExpression.value)
    $q.notify({ type: 'positive', message: 'Rule expression copied!' })
  }
}

function resetRuleBuilder() {
  selectedPresetId.value = 'public'
  rbExpression.value = 'public'
  parseExpressionIntoConditions('public')
}

function applyRuleBuilder() {
  const expr = rbExpression.value.trim() || 'public'
  emit('apply', expr)
  $q.notify({ type: 'positive', message: 'Rule applied to endpoint access rule' })
  emit('update:modelValue', false)
}

const simulatorPersonas = [
  {
    id: '',
    role: '',
    name: 'Guest / Public',
    desc: 'Unauthenticated (No Token)',
    icon: 'fa-regular fa-user',
    is_owner: false,
  },
  {
    id: '4',
    role: 'user',
    name: 'User (Owner)',
    desc: 'ID: 4, Role: "user", Owner: Yes',
    icon: 'fa-solid fa-user-check',
    is_owner: true,
  },
  {
    id: '5',
    role: 'user',
    name: 'User (Non-Owner)',
    desc: 'ID: 5, Role: "user", Owner: No',
    icon: 'fa-solid fa-user-xmark',
    is_owner: false,
  },
  {
    id: '1',
    role: 'admin',
    name: 'Administrator',
    desc: 'ID: 1, Role: "admin"',
    icon: 'fa-solid fa-crown',
    is_owner: false,
  },
]

function evaluateRulePersona(expr, persona, ownerCol = 'user_id') {
  const clean = (expr || '').trim()
  if (!clean || clean === 'public' || clean === '*' || clean === 'anyone') {
    return { allowed: true, reason: 'Public Access' }
  }
  if (clean === 'admin' || clean === 'locked') {
    if (persona.role === 'admin' || persona.role === 'superadmin') {
      return { allowed: true, reason: 'Admin Role' }
    }
    return { allowed: false, reason: 'Admin Only' }
  }

  if (persona.role === 'admin' || persona.role === 'superadmin') {
    return { allowed: true, reason: 'Admin Bypass' }
  }

  if (clean === '@request.auth.id != ""' || clean === "@request.auth.id != ''") {
    return persona.id
      ? { allowed: true, reason: 'Authenticated User' }
      : { allowed: false, reason: 'Not Logged In' }
  }

  if (!persona.id) {
    return { allowed: false, reason: 'Authentication Required' }
  }

  try {
    const res = evaluateRuleSafely(clean, {
      auth: { id: persona.id, role: persona.role, email: persona.email || '' },
      [ownerCol]: persona.is_owner ? persona.id : '__other__',
      '@request.auth.id': persona.id,
      '@request.auth.role': persona.role,
    })
    return { allowed: Boolean(res), reason: res ? 'Condition Satisfied' : 'Condition Mismatched' }
  } catch {
    // Fallback
  }

  return { allowed: persona.is_owner, reason: persona.is_owner ? 'Record Owner' : 'Not Record Owner' }
}

const simulationResults = computed(() => {
  const expr = rbExpression.value.trim()
  const owner = 'user_id'
  return simulatorPersonas.map((p) => {
    const sim = evaluateRulePersona(expr, p, owner)
    return {
      ...p,
      allowed: sim.allowed,
      reason: sim.reason,
    }
  })
})
</script>

<style scoped lang="scss">
.mode-icon-box {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  &--indigo {
    background: #4f46e5;
  }
}

.rule-builder-card {
  width: 880px;
  max-width: 95vw;
  max-height: 92vh;
}

.rule-condition-row {
  border-radius: 10px;
  background: rgba(15, 23, 42, 0.6);
  border: 1px solid var(--padi-border, #1e293b);
  transition: all 0.15s ease;
  &--grouped {
    background: rgba(99, 102, 241, 0.12);
    border-color: rgba(99, 102, 241, 0.5);
  }
}

.group-btn {
  width: 32px;
  height: 32px;
  border-radius: 7px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: transparent;
  color: #94a3b8;
  transition: all 0.15s ease;
  &--active {
    border-color: #6366f1;
    background: #6366f1;
    color: #ffffff;
  }
}

.sim-persona-card {
  border-radius: 10px;
  transition: all 0.15s ease;
  &--allowed {
    border: 1px solid rgba(16, 185, 129, 0.4);
    background: rgba(16, 185, 129, 0.08);
  }
  &--denied {
    border: 1px solid rgba(239, 68, 68, 0.3);
    background: rgba(239, 68, 68, 0.08);
  }
}

.where-label-col {
  width: 68px;
}

.connector-select-col {
  width: 78px;
}

.operator-select-col {
  width: 135px;
}

.bg-white-5 {
  background: rgba(255, 255, 255, 0.06);
}

.padi-preset-tag--public {
  border: 1px solid rgba(16, 185, 129, 0.3);
  color: #10b981;
  background: rgba(16, 185, 129, 0.1);
}

.padi-preset-tag--auth_required {
  border: 1px solid rgba(99, 102, 241, 0.3);
  color: #6366f1;
  background: rgba(99, 102, 241, 0.1);
}

.padi-preset-tag--owner_only {
  border: 1px solid rgba(14, 165, 233, 0.3);
  color: #0ea5e9;
  background: rgba(14, 165, 233, 0.1);
}

.padi-preset-tag--admin_only {
  border: 1px solid rgba(245, 158, 11, 0.3);
  color: #f59e0b;
  background: rgba(245, 158, 11, 0.1);
}

.padi-preset-tag--owner_or_admin {
  border: 1px solid rgba(6, 182, 212, 0.3);
  color: #06b6d4;
  background: rgba(6, 182, 212, 0.1);
}

.padi-preset-tag--staff_or_admin {
  border: 1px solid rgba(236, 72, 153, 0.3);
  color: #ec4899;
  background: rgba(236, 72, 153, 0.1);
}
</style>
