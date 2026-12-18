<template>
  <b-modal :model-value="modelValue" has-modal-card :can-cancel="['escape', 'outside']" @update:model-value="emit('update:modelValue', $event)">
    <div class="padi-modal-card is-flex is-flex-direction-column is-flex-wrap-nowrap rule-builder-card">
      <!-- Header -->
      <div class="is-flex is-align-items-center is-justify-content-space-between px-4 py-3 padi-border-b padi-bg-base is-flex-shrink-0">
        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-2">
          <div class="is-flex is-align-items-center is-justify-content-center tag is-link is-light drawer-icon-box rounded-borders">
            <i class="fa-solid fa-wand-magic-sparkles is-size-6"></i>
          </div>
          <div>
            <div class="is-flex is-align-items-center is-gap-1">
              <span class="is-size-6 has-text-weight-bold">
                Visual Rule Builder &amp; Expression Studio
              </span>
              <span class="tag is-link is-light is-family-monospace">RBAC &amp; ABAC</span>
            </div>
            <div class="has-text-grey-light text-caption-11">
              Construct advanced access rules with visual <code>&amp;&amp; (AND)</code>,
              <code>|| (OR)</code>, role checks, and ownership constraints.
            </div>
          </div>
        </div>
        <b-button outlined rounded size="is-small" type="is-dark" @click="closeModal">
          <i class="fa-solid fa-xmark"></i>
        </b-button>
      </div>

      <!-- Scrollable Body -->
      <section class="is-gap-3 overflow-auto flex-1 p-3">
        <!-- 1. Target Rule Selector & Current Context Info -->
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-2 p-2 padi-bg-sub padi-border rounded-borders">
          <div v-if="mode === 'table'" class="is-flex is-align-items-center is-gap-2">
            <span class="is-size-7 has-text-weight-bold has-text-grey-light is-uppercase text-caption-11">
              Target Rule:
            </span>
            <button
              type="button"
              class="input is-small is-family-monospace has-text-weight-bold is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-justify-content-space-between btn-w290 rounded-borders text-caption-11"
            >
              <span class="has-text-primary ellipsis">{{ getTargetRuleLabel(rbTargetKey) }}</span>
              <i class="fa-solid fa-chevron-down has-text-grey-light ml-2 text-caption-10"></i>

              <div
                anchor="bottom left"
                self="top left"
                :offset="[0, 4]"
                class="padi-inline-menu padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-320 rounded-borders"
              >
                <div class="p-2 w-320">
                  <div class="padi-search-wrap mb-1">
                    <i class="fa-solid fa-magnifying-glass search-icon text-caption-10 has-text-primary"></i>
                    <input
                      v-model="targetRuleSearch"
                      type="text"
                      placeholder="Filter target rule..."
                      class="input is-small is-fullwidth is-family-monospace input-filter-field rounded-borders text-caption-11"
                    />
                    <i
                      v-if="targetRuleSearch"
                      class="fa-solid fa-xmark is-clickable has-text-grey-light search-clear-icon text-caption-10"
                      @click="targetRuleSearch = ''"
                    ></i>
                  </div>

                  <div class="py-1 is-gap-1">
                    <div
                      v-for="opt in filteredTargetRules"
                      :key="opt.value"
                      class="is-flex is-align-items-center is-justify-content-space-between px-2 py-1 is-clickable transition"
                      :class="rbTargetKey === opt.value ? 'target-chip--active' : 'target-chip--inactive'"
                      @click="rbTargetKey = opt.value; onTargetRuleChange()"
                    >
                      <span class="is-family-monospace ellipsis" :class="rbTargetKey === opt.value ? 'has-text-primary has-text-weight-bold' : ''">
                        {{ opt.label }}
                      </span>
                      <i v-if="rbTargetKey === opt.value" class="fa-solid fa-check has-text-primary text-caption-10"></i>
                    </div>
                  </div>
                </div>
              </div>
            </button>
          </div>
          <div v-else class="is-flex is-align-items-center is-gap-2">
            <span class="is-size-7 has-text-weight-bold has-text-grey-light is-uppercase text-caption-11">
              Target Rule:
            </span>
            <span class="tag is-link is-light is-family-monospace">
              API Function Auth Guard (config.rule)
            </span>
          </div>

          <div v-if="displayTableName" class="is-flex is-align-items-center is-gap-1 has-text-grey-light is-family-monospace text-caption-11">
            <span>Table:</span>
            <span class="tag is-primary is-light is-family-monospace font-bold">{{ displayTableName }}</span>
          </div>
        </div>

        <!-- Contextual Notice for Create Operation -->
        <div
          v-if="mode === 'table' && rbTargetKey === 'create_rule'"
          class="is-flex is-align-items-flex-start is-flex-wrap-nowrap is-gap-2 p-2 padi-border rounded-borders padi-notice-banner-amber"
        >
          <i class="fa-solid fa-circle-info has-text-warning mt-1 is-size-6"></i>
          <div>
            <div class="is-flex is-align-items-center is-gap-1">
              <span class="has-text-weight-bold has-text-warning is-size-7">Create Operation (POST) Context</span>
              <span class="tag is-warning is-light text-caption-9">Context-Aware</span>
            </div>
            <div class="has-text-grey-light mt-1 text-caption-11 lh-14">
              During record creation, record-level ownership checks (such as <code class="has-text-warning">created_by = @request.auth.id</code>) are not applicable because the row does not yet exist. Configure authentication (<code class="has-text-primary">@request.auth.id != ""</code>) or role clearances (<code class="has-text-info">@request.auth.role = "admin"</code>).
            </div>
          </div>
        </div>

        <!-- 2. Quick Presets Templates (Grid Cards) -->
        <div>
          <div class="is-flex is-align-items-center is-justify-content-space-between mb-1">
            <div class="is-flex is-align-items-center is-gap-1 is-size-7 has-text-weight-bold is-uppercase has-text-grey-light">
              <i class="fa-solid fa-bolt has-text-warning text-caption-11"></i>
              <span>Popular &amp; Recommended Presets</span>
            </div>
            <span class="has-text-grey text-caption-10">Click card to auto-populate expression</span>
          </div>

          <div class="padi-presets-grid mt-1">
            <div v-for="p in activePresets" :key="p.id" class="min-width-0">
              <div
                class="p-2 padi-preset-card is-clickable full-height is-flex is-flex-direction-column is-flex-wrap-nowrap is-justify-content-space-between"
                :class="{ 'padi-preset-card--active': isPresetActive(p) }"
                :title="p.expr"
                @click="applyPreset(p)"
              >
                <div class="is-fullwidth min-width-0">
                  <!-- Header: Title + Tag -->
                  <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap is-gap-1 is-fullwidth min-width-0">
                    <div class="is-flex-grow-1 min-width-0 is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-clipped">
                      <i
                        v-if="isPresetActive(p)"
                        class="fa-solid fa-circle-check has-text-link is-flex-shrink-0 text-caption-11"
                      ></i>
                      <span class="padi-preset-card__title has-text-weight-bold" :class="isPresetActive(p) ? 'has-text-link' : ''" :title="p.title">
                        {{ p.title }}
                      </span>
                    </div>
                    <span class="is-flex-shrink-0 padi-preset-tag" :class="'padi-preset-tag--' + p.id">
                      {{ p.tag }}
                    </span>
                  </div>

                  <!-- Description -->
                  <div class="padi-preset-card__desc has-text-grey-light mt-1" :title="p.desc">
                    {{ p.desc }}
                  </div>
                </div>

                <!-- Monospace Expression -->
                <div
                  class="pt-1 mt-1 padi-border-t is-family-monospace padi-preset-card__expr"
                  :class="isPresetActive(p) ? 'has-text-link has-text-weight-bold' : 'has-text-grey-light'"
                >
                  {{ p.expr }}
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 3. Logical Conditions (Visual Rules) Block -->
        <div class="is-gap-1">
          <div class="is-flex is-align-items-center is-justify-content-space-between pb-1 padi-border-b">
            <div class="is-flex is-align-items-center is-gap-1">
              <i class="fa-solid fa-layer-group has-text-link is-size-7"></i>
              <span class="is-size-7 has-text-weight-bold is-uppercase tracking-wide">
                Logical Conditions (Visual Rules)
              </span>
              <span class="has-text-grey is-size-7 text-caption-10">Combine using AND / OR</span>
            </div>
            <button
              type="button"
              class="padi-btn-indigo btn-pad-12 rounded-borders text-caption-11"
              @click="addRuleConditionRow"
            >
              <i class="fa-solid fa-plus mr-1 text-caption-10"></i>
              <span>Add Condition</span>
            </button>
          </div>

          <!-- Conditions List -->
          <div class="is-gap-1 pt-1">
            <div
              v-for="(cond, idx) in rbConditions"
              :key="idx"
              class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 p-1 padi-border"
              :class="cond.inGroup ? 'cond-row--grouped' : 'cond-row--default'"
            >
              <!-- Connector or WHERE -->
              <div v-if="idx === 0" class="is-flex-shrink-0 has-text-centered w-68">
                <span class="is-family-monospace has-text-weight-bold is-block py-1 badge-label-lead rounded-borders text-caption-10">
                  WHERE
                </span>
              </div>
              <div v-else class="is-flex-shrink-0 w-78">
                <button
                  type="button"
                  class="input is-small is-fullwidth is-family-monospace has-text-weight-bold is-clickable is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap btn-pad-8 rounded-borders text-caption-10"
                >
                  <span class="has-text-primary">{{ cond.connector }}</span>
                  <i class="fa-solid fa-chevron-down has-text-grey-light text-caption-8"></i>

                  <div
                    anchor="bottom left"
                    self="top left"
                    :offset="[0, 4]"
                    class="padi-inline-menu padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-100 rounded-borders"
                  >
                    <div class="p-1">
                      <div
                        v-for="c in ['AND', 'OR']"
                        :key="c"
                        class="is-flex is-align-items-center is-justify-content-space-between px-2 py-1 is-clickable transition"
                        :class="cond.connector === c ? 'connector-chip--active' : 'connector-chip--inactive'"
                        @click="cond.connector = c; recomputeFromConditions()"
                      >
                        <span class="is-family-monospace has-text-weight-bold" :class="cond.connector === c ? 'has-text-primary' : ''">
                          {{ c }}
                        </span>
                        <i v-if="cond.connector === c" class="fa-solid fa-check has-text-primary text-caption-9"></i>
                      </div>
                    </div>
                  </div>
                </button>
              </div>

              <!-- Field Input with Buefy Dropdown & Search -->
              <b-dropdown :mobile-modal="false" expanded aria-role="menu" class="rb-cond-flex min-width-0">
                <template #trigger>
                  <div class="is-relative is-flex is-align-items-center is-fullwidth">
                    <input
                      v-model="cond.field"
                      type="text"
                      autocomplete="off"
                      class="input is-small is-fullwidth is-family-monospace input-search-custom rounded-borders text-caption-11"
                      style="padding-right: 26px"
                      placeholder="Field or @request..."
                      @input="recomputeFromConditions"
                    />
                    <i
                      class="fa-solid fa-chevron-down has-text-grey-light text-caption-9"
                      style="position: absolute; right: 10px; pointer-events: none"
                    ></i>
                  </div>
                </template>

                <div class="p-2 is-fullwidth" @click.stop>
                  <div class="padi-search-wrap mb-1">
                    <i class="fa-solid fa-magnifying-glass search-icon text-caption-10 has-text-primary"></i>
                    <input
                      v-model="fieldSearchQueries[idx]"
                      type="text"
                      placeholder="Search field or variable..."
                      class="input is-small is-fullwidth is-family-monospace input-filter-field rounded-borders text-caption-11"
                    />
                  </div>

                  <div class="py-1 is-flex is-flex-direction-column is-gap-1 overflow-auto max-h-180">
                    <b-dropdown-item
                      v-for="f in getFilteredFieldOptions(idx)"
                      :key="f"
                      aria-role="menuitem"
                      class="is-flex is-align-items-center is-justify-content-space-between px-2 py-1 is-clickable transition rounded-borders"
                      :class="cond.field === f ? 'field-chip--active' : 'field-chip--inactive'"
                      @click="cond.field = f; recomputeFromConditions()"
                    >
                      <div class="is-flex is-align-items-center is-gap-1">
                        <i
                          :class="
                            f.startsWith('@request')
                              ? 'fa-solid fa-shield-halved has-text-info'
                              : 'fa-solid fa-table-cells has-text-primary'
                          "
                          class="text-caption-9"
                        ></i>
                        <span class="is-family-monospace">{{ f }}</span>
                      </div>
                      <i v-if="cond.field === f" class="fa-solid fa-check has-text-primary text-caption-9"></i>
                    </b-dropdown-item>
                  </div>
                </div>
              </b-dropdown>

              <!-- Operator Select -->
              <div class="is-flex-shrink-0 w-145">
                <button
                  type="button"
                  class="input is-small is-fullwidth is-family-monospace is-clickable is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap input-filter-field rounded-borders text-caption-11"
                >
                  <span class="ellipsis">{{ getOperatorLabel(cond.op) }}</span>
                  <i class="fa-solid fa-chevron-down has-text-grey-light ml-1 text-caption-9"></i>

                  <div
                    anchor="bottom left"
                    self="top left"
                    :offset="[0, 4]"
                    class="padi-inline-menu padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-170 rounded-borders"
                  >
                    <div class="p-1">
                      <div
                        v-for="op in operatorOptions"
                        :key="op.value"
                        class="is-flex is-align-items-center is-justify-content-space-between px-2 py-1 is-clickable transition"
                        :class="cond.op === op.value ? 'op-chip--active' : 'op-chip--inactive'"
                        @click="cond.op = op.value; recomputeFromConditions()"
                      >
                        <span class="is-family-monospace" :class="cond.op === op.value ? 'has-text-primary has-text-weight-bold' : ''">
                          {{ op.label }}
                        </span>
                        <i v-if="cond.op === op.value" class="fa-solid fa-check has-text-primary text-caption-9"></i>
                      </div>
                    </div>
                  </div>
                </button>
              </div>

              <!-- Value Input with Quick-Pick Dropdown -->
              <b-dropdown :mobile-modal="false" expanded aria-role="menu" class="rb-cond-flex min-width-0">
                <template #trigger>
                  <div class="is-relative is-flex is-align-items-center is-fullwidth">
                    <input
                      v-model="cond.val"
                      type="text"
                      autocomplete="off"
                      class="input is-small is-fullwidth is-family-monospace input-filter-field rounded-borders text-caption-11"
                      style="padding-right: 26px"
                      placeholder='@request.auth.id or "value"'
                      @input="recomputeFromConditions"
                    />
                    <i
                      class="fa-solid fa-chevron-down has-text-grey-light text-caption-9"
                      style="position: absolute; right: 10px; pointer-events: none"
                    ></i>
                  </div>
                </template>

                <div class="p-2 is-fullwidth">
                  <div class="py-1 is-flex is-flex-direction-column is-gap-1 overflow-auto max-h-180">
                    <b-dropdown-item
                      v-for="vOpt in ruleValueOptions"
                      :key="vOpt"
                      aria-role="menuitem"
                      class="is-flex is-align-items-center is-justify-content-space-between px-2 py-1 is-clickable transition rounded-borders"
                      :class="cond.val === vOpt ? 'field-chip--active' : 'field-chip--inactive'"
                      @click="cond.val = vOpt; recomputeFromConditions()"
                    >
                      <div class="is-flex is-align-items-center is-gap-1">
                        <i
                          :class="
                            vOpt.startsWith('@request')
                              ? 'fa-solid fa-shield-halved has-text-info'
                              : 'fa-solid fa-quote-left has-text-primary'
                          "
                          class="text-caption-9"
                        ></i>
                        <span class="is-family-monospace">{{ vOpt }}</span>
                      </div>
                      <i v-if="cond.val === vOpt" class="fa-solid fa-check has-text-primary text-caption-9"></i>
                    </b-dropdown-item>
                  </div>
                </div>
              </b-dropdown>

              <!-- ( ) Parenthesis Toggle Button -->
              <button
                class="is-clickable font-bold is-size-7 is-flex-shrink-0"
                :class="cond.inGroup ? 'group-btn--active' : 'group-btn--inactive'"
                type="button"
                title="Group with parentheses ( ... )"
                @click="toggleConditionGroup(idx)"
              >
                ( )
              </button>

              <!-- Delete Condition Button -->
              <button
                type="button"
                class="is-clickable is-flex-shrink-0 has-text-grey-light hover:text-rose btn-icon-30"
                title="Remove condition"
                @click="removeRuleConditionRow(idx)"
              >
                <i class="fa-solid fa-trash-can text-caption-11"></i>
              </button>
            </div>
          </div>
        </div>

        <!-- 4. Generated Expression Preview -->
        <div class="p-3 padi-bg-code padi-border is-gap-1 rounded-borders">
          <div class="is-flex is-align-items-center is-justify-content-space-between pb-1 padi-border-b">
            <div class="is-flex is-align-items-center is-gap-1">
              <span class="dot-emerald-7 inline-block"></span>
              <span class="is-size-7 has-text-weight-bold is-uppercase tracking-wide">
                Generated Rule Expression
              </span>
            </div>
            <button
              type="button"
              class="button is-dark is-outlined is-small badge-chip-10 rounded-borders text-caption-10"
              @click="copyRuleBuilderExpr"
            >
              <i class="fa-regular fa-copy mr-1 text-caption-9"></i>
              <span>Copy</span>
            </button>
          </div>

          <input
            v-model="rbExpression"
            type="text"
            class="input is-small is-fullwidth is-family-monospace has-text-primary input-filter-field rounded-borders is-size-7"
            placeholder='e.g. (@request.auth.role = "user" && user_id = @request.auth.id) || @request.auth.role = "admin"'
          />
          <div class="has-text-grey-light text-caption-10">
            You can edit the raw expression above directly or let the visual builder generate it.
          </div>
        </div>

        <!-- 5. Live Simulator -->
        <div class="is-gap-1">
          <div class="is-flex is-align-items-center is-justify-content-space-between">
            <div class="is-flex is-align-items-center is-gap-1">
              <i class="fa-solid fa-flask-vial text-teal text-caption-11"></i>
              <span class="is-size-7 has-text-weight-bold is-uppercase tracking-wide">
                Live Access Simulator (Test Permissions)
              </span>
            </div>
            <span class="has-text-grey text-caption-10">Real-time evaluation across common personas</span>
          </div>

          <div class="padi-sim-grid mt-2">
            <div v-for="sim in simulationResults" :key="sim.name" class="min-width-0">
              <div class="padi-sim-card" :class="{ 'padi-sim-card--allowed': sim.allowed }">
                <div class="is-flex is-align-items-center is-justify-content-space-between is-gap-2">
                  <div class="is-flex is-align-items-center is-gap-1 min-width-0">
                    <i :class="[sim.icon, sim.allowed ? 'has-text-primary' : 'has-text-grey-light']" class="text-caption-11 is-flex-shrink-0"></i>
                    <span class="padi-sim-card__name">
                      {{ sim.name }}
                    </span>
                  </div>
                  <span class="padi-sim-badge" :class="{ 'padi-sim-badge--allowed': sim.allowed }">
                    {{ sim.allowed ? 'ALLOWED' : 'DENIED' }}
                  </span>
                </div>

                <div class="padi-sim-card__desc">
                  {{ sim.desc }}
                </div>

                <div class="is-family-monospace has-text-weight-bold text-caption-10" :class="sim.allowed ? 'has-text-primary' : 'text-negative'">
                  {{ sim.allowed ? '✓ ' + sim.reason : '✕ ' + sim.reason }}
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- Footer Actions -->
      <div class="is-flex is-align-items-center is-justify-content-space-between px-4 py-2 padi-border-t padi-bg-base is-flex-shrink-0">
        <button
          type="button"
          class="button is-dark is-outlined is-small btn-pad-14 rounded-borders text-caption-11"
          @click="resetRuleBuilder"
        >
          <i class="fa-solid fa-rotate-left mr-1 text-caption-10"></i>
          <span>Reset</span>
        </button>
        <div class="is-flex is-align-items-center is-gap-2">
          <button
            type="button"
            class="button is-dark is-outlined is-small btn-pad-14 rounded-borders text-caption-11"
            @click="closeModal"
          >
            Cancel
          </button>
          <button
            type="button"
            class="padi-btn-indigo btn-pad-18 rounded-borders text-caption-11"
            @click="applyRuleBuilder"
          >
            <i class="fa-solid fa-check mr-1 text-caption-11"></i>
            <span>Apply Rule Expression</span>
          </button>
        </div>
      </div>
    </div>
  </b-modal>
</template>

<script setup>
import { ref, computed, watch } from 'vue'
import { useBuefyUi, copyToClipboard } from '@/utils/buefyUi'
import { evaluateRuleSafely } from '../utils/ruleEvaluator'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  mode: { type: String, default: 'table' }, // 'table' | 'function'
  tableName: { type: String, default: '' },
  targetTable: { type: String, default: '' },
  authRule: { type: String, default: '' },
  initialTargetKey: { type: String, default: 'update_rule' },
  rulesMap: { type: Object, default: () => ({}) },
  columnNames: { type: Array, default: () => [] },
  ownerColumn: { type: String, default: 'created_by' },
  availableRoles: { type: Array, default: () => ['admin', 'user', 'staff'] },
})

const emit = defineEmits(['update:modelValue', 'apply'])

const ui = useBuefyUi()

const rbTargetKey = ref(props.initialTargetKey || 'update_rule')
const rbExpression = ref('')
const rbConditions = ref([])
const selectedPresetId = ref('')
const targetRuleSearch = ref('')
const fieldSearchQueries = ref({})

const displayTableName = computed(() => props.tableName || props.targetTable || '')

const targetRuleOptions = [
  { value: 'list_rule', label: '1. List Records (GET /api/...)', badge: 'GET' },
  { value: 'all_rule', label: '2. All Records (GET /api/.../all)', badge: 'GET' },
  { value: 'view_rule', label: '3. View Single (GET /api/.../:id)', badge: 'GET' },
  { value: 'create_rule', label: '4. Create Record (POST /api/...)', badge: 'POST' },
  { value: 'update_rule', label: '5. Update Record (PATCH /api/.../:id)', badge: 'PATCH' },
  { value: 'delete_rule', label: '6. Delete Record (DELETE /api/.../:id)', badge: 'DELETE' },
  { value: 'apply_all_write', label: '⚡ All Write Operations (Create, Update, Delete)', badge: 'BULK' },
  { value: 'apply_all_rules', label: '🌐 All Table Rules (List, View, Write)', badge: 'ALL' },
]

const filteredTargetRules = computed(() => {
  const q = targetRuleSearch.value.trim().toLowerCase()
  if (!q) return targetRuleOptions
  return targetRuleOptions.filter((o) => o.label.toLowerCase().includes(q))
})

function getTargetRuleLabel(key) {
  const found = targetRuleOptions.find((o) => o.value === key)
  return found ? found.label : key
}

const operatorOptions = [
  { value: '=', label: '= (equal)' },
  { value: '!=', label: '!= (not equal)' },
  { value: '~', label: '~ (contains)' },
  { value: '!~', label: '!~ (not contains)' },
  { value: '>', label: '> (greater)' },
  { value: '>=', label: '>= (greater equal)' },
  { value: '<', label: '< (less)' },
  { value: '<=', label: '<= (less equal)' },
]

function getOperatorLabel(val) {
  const found = operatorOptions.find((o) => o.value === val)
  return found ? found.label : val
}

const ownerColName = computed(() => props.ownerColumn || 'created_by')

const ruleFieldOptions = computed(() => {
  const cols = (props.columnNames || []).filter(Boolean)
  const baseCols = cols.length > 0 ? cols : [ownerColName.value, 'status', 'role']
  const list = [
    '@request.auth.role',
    '@request.auth.id',
    ownerColName.value,
    ...baseCols.filter((c) => c !== ownerColName.value && c !== 'id'),
  ]
  return Array.from(new Set(list))
})

function getFilteredFieldOptions(idx) {
  const q = (fieldSearchQueries.value[idx] || '').trim().toLowerCase()
  if (!q) return ruleFieldOptions.value
  return ruleFieldOptions.value.filter((f) => f.toLowerCase().includes(q))
}

const ruleValueOptions = computed(() => {
  const roles = (props.availableRoles && props.availableRoles.length > 0)
    ? props.availableRoles
    : ['admin', 'user', 'staff']
  const roleLiterals = roles.map((r) => JSON.stringify(r))
  return Array.from(
    new Set([
      '@request.auth.id',
      '@request.auth.role',
      '""',
      ...roleLiterals,
      'true',
      'false',
      'null',
    ])
  )
})

const activePresets = computed(() => {
  const isCreate = props.mode === 'table' && rbTargetKey.value === 'create_rule'
  const ownerCol = ownerColName.value
  if (isCreate) {
    return [
      {
        id: 'create_require_auth',
        title: 'All Authenticated Users',
        tag: 'Require Login',
        desc: 'Any signed-in user with valid JWT. Auto-stamps creator.',
        expr: '@request.auth.id != ""',
      },
      {
        id: 'create_roles_only',
        title: 'Authorized Roles Only',
        tag: 'Role Clearance',
        desc: 'Restricted strictly to users with admin or staff roles.',
        expr: '@request.auth.role = "admin" || @request.auth.role = "staff"',
      },
      {
        id: 'create_public',
        title: 'Public Access (Open)',
        tag: 'Public',
        desc: 'Anyone, including anonymous visitors without authentication.',
        expr: 'public',
      },
      {
        id: 'create_admin_only',
        title: 'Locked (Admin Only)',
        tag: 'Admin Only',
        desc: 'Restricted strictly to system administrators.',
        expr: 'admin',
      },
    ]
  }

  return [
    {
      id: 'user_own_admin_all',
      title: 'User Own Data, Admin All',
      tag: 'Recommended',
      desc: 'Users view & edit own records. Admins have full access.',
      expr: `(@request.auth.role = "user" && ${ownerCol} = @request.auth.id) || @request.auth.role = "admin"`,
    },
    {
      id: 'owner_or_admin',
      title: 'Record Owner OR Admin',
      tag: 'Ownership + Role',
      desc: `Record creator (${ownerCol}) or any user with role admin/staff.`,
      expr: `${ownerCol} = @request.auth.id || @request.auth.role = "admin"`,
    },
    {
      id: 'owner_creator_only',
      title: 'Owner / Creator Only',
      tag: 'Own Create',
      desc: `Restricted strictly to the record creator (${ownerCol}).`,
      expr: `${ownerCol} = @request.auth.id`,
    },
    {
      id: 'require_auth',
      title: 'All Authenticated Users',
      tag: 'Require Login',
      desc: 'Any signed-in user with a valid JWT authentication token.',
      expr: '@request.auth.id != ""',
    },
    {
      id: 'public_open',
      title: 'Public Access (Open)',
      tag: 'Public',
      desc: 'Anyone, including anonymous visitors without authentication.',
      expr: 'public',
    },
    {
      id: 'admin_only',
      title: 'Locked (Admin Only)',
      tag: 'Admin Only',
      desc: 'Restricted strictly to system administrators.',
      expr: 'admin',
    },
  ]
})

function parseExpressionIntoConditions(expr) {
  const clean = (expr || '').trim()
  const list = []

  if (
    !clean ||
    clean === 'public' ||
    clean === 'admin' ||
    clean === '@request.auth.id != ""' ||
    clean === "@request.auth.id != ''"
  ) {
    if (clean === 'public') {
      list.push({ connector: 'AND', field: 'public', op: '=', val: 'true', inGroup: false })
    } else if (clean === 'admin') {
      list.push({ connector: 'AND', field: '@request.auth.role', op: '=', val: '"admin"', inGroup: false })
    } else if (clean.startsWith('@request.auth.id')) {
      list.push({ connector: 'AND', field: '@request.auth.id', op: '!=', val: '""', inGroup: false })
    } else {
      list.push({ connector: 'AND', field: '@request.auth.role', op: '=', val: '"user"', inGroup: true })
      list.push({ connector: 'AND', field: ownerColName.value, op: '=', val: '@request.auth.id', inGroup: true })
      list.push({ connector: 'OR', field: '@request.auth.role', op: '=', val: '"admin"', inGroup: false })
    }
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
      rbExpression.value = 'admin'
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
  const isCreate = props.mode === 'table' && rbTargetKey.value === 'create_rule'

  rbConditions.value.push({
    connector: isFirst ? 'AND' : 'OR',
    field: isCreate ? '@request.auth.role' : ownerColName.value,
    op: '=',
    val: isCreate ? '"admin"' : '@request.auth.id',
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

function onTargetRuleChange() {
  selectedPresetId.value = ''
  const isCreate = rbTargetKey.value === 'create_rule'
  if (!rbTargetKey.value.startsWith('apply_')) {
    const current = props.rulesMap?.[rbTargetKey.value]
    if (current) {
      rbExpression.value = current
      parseExpressionIntoConditions(current)
    } else {
      const def = isCreate ? '@request.auth.id != ""' : 'public'
      rbExpression.value = def
      parseExpressionIntoConditions(def)
    }
  }
}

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

async function copyRuleBuilderExpr() {
  if (rbExpression.value) {
    await copyToClipboard(rbExpression.value)
    ui.notify({ type: 'positive', message: 'Rule expression copied!' })
  }
}

function resetRuleBuilder() {
  const isCreate = props.mode === 'table' && rbTargetKey.value === 'create_rule'
  const def = isCreate
    ? '@request.auth.id != ""'
    : `(@request.auth.role = "user" && ${ownerColName.value} = @request.auth.id) || @request.auth.role = "admin"`
  selectedPresetId.value = ''
  rbExpression.value = def
  parseExpressionIntoConditions(def)
}

function closeModal() {
  emit('update:modelValue', false)
}

function applyRuleBuilder() {
  const expr = rbExpression.value.trim() || 'public'
  if (props.mode === 'function') {
    emit('apply', expr)
  } else {
    emit('apply', { targetKey: rbTargetKey.value, expr })
  }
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

function evaluateRulePersona(expr, persona, ownerCol = 'created_by') {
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
  const owner = ownerColName.value
  return simulatorPersonas.map((p) => {
    const sim = evaluateRulePersona(expr, p, owner)
    return {
      ...p,
      allowed: sim.allowed,
      reason: sim.reason,
    }
  })
})

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return
    selectedPresetId.value = ''
    targetRuleSearch.value = ''
    fieldSearchQueries.value = {}

    if (props.mode === 'function') {
      const currentVal = (props.authRule || '').trim() || 'public'
      rbExpression.value = currentVal
      parseExpressionIntoConditions(currentVal)
    } else {
      const key = props.initialTargetKey || 'update_rule'
      rbTargetKey.value = key
      const currentVal = props.rulesMap?.[key] || (key === 'create_rule' ? '@request.auth.id != ""' : 'public')
      rbExpression.value = currentVal
      parseExpressionIntoConditions(currentVal)
    }
  },
  { immediate: true },
)
</script>

<style scoped>
.rule-builder-card {
  width: 880px;
  max-width: 95vw;
  max-height: 92vh;
}

.drawer-icon-box {
  width: 36px;
  height: 36px;
}

.padi-presets-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}

@media screen and (max-width: 768px) {
  .padi-presets-grid {
    grid-template-columns: 1fr;
  }
}

.padi-preset-card__title {
  font-size: 12px;
  line-height: 1.3;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.padi-preset-tag {
  font-size: 9.5px;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: 4px;
  background: rgba(255, 255, 255, 0.06);
  color: #94a3b8;
}

.padi-preset-card__desc {
  font-size: 11px;
  line-height: 1.35;
}

.padi-preset-card__expr {
  font-size: 10.5px;
  line-height: 1.35;
  word-break: break-word;
}

.rb-cond-flex {
  flex: 1 1 0%;
  min-width: 155px;
}

.rb-cond-flex :deep(.dropdown-trigger) {
  width: 100%;
}

.popup-menu-box {
  background: var(--bulma-scheme-main-bis);
  border: 1px solid var(--bulma-border);
}

.min-w-320 { min-width: 320px; }
.min-w-170 { min-width: 170px; }
.min-w-100 { min-width: 100px; }
.w-320 { width: 320px; }
.w-145 { width: 145px; }
.w-78 { width: 78px; }
.w-68 { width: 68px; }
.max-h-180 { max-height: 180px; }

.btn-pad-18 { padding: 5px 18px; }
.btn-pad-14 { padding: 6px 14px; }
.btn-pad-12 { padding: 5px 12px; }
.btn-pad-8 { padding: 5px 8px; }

.dot-emerald-7 {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--bulma-primary);
  display: inline-block;
}

.btn-icon-30 {
  width: 30px;
  height: 30px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 7px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: transparent;
  transition: all 0.16s ease;
}

.btn-icon-30:hover {
  background: rgba(244, 63, 94, 0.14);
  border-color: rgba(244, 63, 94, 0.4);
}

.lh-14 { line-height: 1.4; }
.text-caption-11 { font-size: 11px; }
.text-caption-10 { font-size: 10px; }
.text-caption-9 { font-size: 9px; }
.text-caption-8 { font-size: 8px; }

.target-chip--active {
  border-radius: 8px;
  font-size: 11px;
  background: rgba(16, 185, 129, 0.15);
  border: 1px solid rgba(16, 185, 129, 0.4);
}

.target-chip--inactive {
  border-radius: 8px;
  font-size: 11px;
  background: rgba(30, 41, 59, 0.25);
  border: 1px solid transparent;
}

.cond-row--grouped {
  border-radius: 10px;
  background: rgba(99, 102, 241, 0.12);
  border-color: rgba(99, 102, 241, 0.5);
}

.cond-row--default {
  border-radius: 10px;
  background: rgba(15, 23, 42, 0.6);
}

.connector-chip--active {
  border-radius: 6px;
  font-size: 10px;
  background: rgba(16, 185, 129, 0.15);
}

.connector-chip--inactive {
  border-radius: 6px;
  font-size: 10px;
  background: rgba(30, 41, 59, 0.25);
}

.field-chip--active {
  border-radius: 7px;
  font-size: 11px;
  background: rgba(16, 185, 129, 0.15);
  border: 1px solid rgba(16, 185, 129, 0.4);
}

.field-chip--inactive {
  border-radius: 7px;
  font-size: 11px;
  background: rgba(30, 41, 59, 0.25);
  border: 1px solid transparent;
}

.op-chip--active {
  border-radius: 6px;
  font-size: 11px;
  background: rgba(16, 185, 129, 0.15);
  border: 1px solid rgba(16, 185, 129, 0.4);
}

.op-chip--inactive {
  border-radius: 6px;
  font-size: 11px;
  background: rgba(30, 41, 59, 0.25);
  border: 1px solid transparent;
}

.group-btn--active {
  width: 32px;
  height: 32px;
  border-radius: 7px;
  border: 1px solid var(--bulma-link);
  background: var(--bulma-link);
  color: #ffffff;
}

.group-btn--inactive {
  width: 32px;
  height: 32px;
  border-radius: 7px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: transparent;
  color: var(--bulma-text-weak);
}

.padi-sim-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

@media screen and (max-width: 768px) {
  .padi-sim-grid {
    grid-template-columns: 1fr;
  }
}

.padi-sim-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  height: 100%;
  padding: 8px 10px;
  border-radius: 10px;
  background: rgba(15, 23, 42, 0.55);
  border: 1px solid rgba(255, 255, 255, 0.08);
  transition: border-color 0.15s ease, background 0.15s ease;
}

.padi-sim-card--allowed {
  background: rgba(16, 185, 129, 0.06);
  border-color: rgba(16, 185, 129, 0.35);
}

.padi-sim-card__name {
  font-size: 11px;
  font-weight: 600;
  line-height: 1.25;
  color: var(--bulma-text-strong, #f8fafc);
}

.padi-sim-card__desc {
  font-size: 10px;
  color: var(--bulma-text-weak, #94a3b8);
  line-height: 1.35;
}

.padi-sim-badge {
  flex-shrink: 0;
  font-size: 9px;
  font-weight: 700;
  letter-spacing: 0.05em;
  padding: 2px 7px;
  border-radius: 999px;
  background: rgba(239, 68, 68, 0.14);
  color: #f87171;
  border: 1px solid rgba(239, 68, 68, 0.35);
}

.padi-sim-badge--allowed {
  background: rgba(16, 185, 129, 0.15);
  color: #34d399;
  border-color: rgba(16, 185, 129, 0.4);
}
</style>
