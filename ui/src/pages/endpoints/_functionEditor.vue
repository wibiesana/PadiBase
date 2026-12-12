<template>
  <main class="col min-width-0 column no-wrap overflow-hidden padi-bg-sub">
    <!-- ================= TOP HEADER BAR ================= -->
    <header class="fn-header row items-center justify-between no-wrap q-px-md q-py-sm padi-border-b padi-bg-surface shrink-0 q-gutter-x-sm">
      <div class="col min-width-0 row items-center no-wrap q-gutter-x-sm">
        <div class="fn-header-icon row items-center justify-center padi-badge-amber rounded-borders shrink-0">
          <i class="fa-solid fa-bolt text-body2"></i>
        </div>
        <div class="min-width-0">
          <div class="row items-center no-wrap q-gutter-x-xs">
            <span class="text-subtitle2 text-weight-bolder text-padi-main ellipsis">
              {{ isEditing ? `${activeName}.js` : 'Create JS Function' }}
            </span>
            <span class="padi-badge-amber font-mono text-weight-bold text-caption-10 rounded-borders shrink-0">
              JS RUNTIME
            </span>
            <span
              v-if="isEditing && isDirty"
              class="padi-badge-rose font-mono text-weight-bold text-caption-10 rounded-borders shrink-0"
            >
              unsaved
            </span>
          </div>
          <div class="text-caption-11 text-padi-muted ellipsis">
            Server-side JS &amp; API routes in <code class="font-mono text-amber">padi_functions/</code> (hot-reload).
          </div>
        </div>
      </div>

      <div class="row items-center no-wrap q-gutter-x-xs shrink-0">
        <button
          type="button"
          class="padi-btn-outline rounded-borders"
          title="Copy AI Prompt with schema, roles, runtime rules & current code"
          @click="copyAiPrompt"
        >
          <i class="fa-solid fa-robot text-purple-3 text-caption-11"></i>
          <span>Copy AI Prompt</span>
        </button>
        <button
          type="button"
          class="padi-btn-outline rounded-borders"
          title="Regenerate padibase.d.ts & AGENTS.md"
          @click="emit('sync-types')"
        >
          <i class="fa-solid fa-wand-magic-sparkles text-cyan text-caption-11"></i>
          <span>Sync .d.ts</span>
        </button>
        <button
          v-if="isEditing"
          type="button"
          class="padi-btn-danger rounded-borders"
          title="Delete function"
          @click="confirmDeleteFunction"
        >
          <i class="fa-solid fa-trash text-caption-11"></i>
          <span>Delete</span>
        </button>
        <button
          type="button"
          class="padi-btn-emerald rounded-borders"
          :disabled="savingCode"
          @click="handlePrimarySave"
        >
          <i :class="isEditing ? 'fa-solid fa-floppy-disk' : 'fa-solid fa-plus'" class="text-caption-11"></i>
          <span>
            {{ savingCode ? 'Saving...' : isEditing ? 'Save (Ctrl+S)' : 'Create Function' }}
          </span>
        </button>
      </div>
    </header>

    <!-- ================= SCROLLABLE WORKSPACE ================= -->
    <div class="col overflow-auto q-pa-lg q-pb-xl">
      <div class="column no-wrap full-width min-width-0 q-gutter-y-lg">

      <!-- Card 1: Function Path, Config & Rule Builder -->
      <div class="q-pa-lg padi-bg-card padi-border rounded-borders q-gutter-y-md">
        <div class="row q-col-gutter-md">
          <div class="col-12 col-lg-5 min-width-0">
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Function Name / Path <span class="text-rose">*</span>
            </label>
            <div class="row items-center no-wrap q-gutter-x-xs">
              <input
                v-model="nameInput"
                placeholder="e.g. checkout or reports/dashboard"
                class="padi-input col min-width-0 font-mono rounded-borders"
                @keydown.enter.prevent="isEditing && isNameChanged ? renameCurrentFunction() : null"
              />
              <button
                v-if="isNameChanged"
                type="button"
                class="padi-btn-outline rounded-borders shrink-0"
                :disabled="renamingFunction || savingCode"
                title="Rename function file & endpoint"
                @click="renameCurrentFunction()"
              >
                <i class="fa-solid fa-pen text-amber text-caption-11"></i>
                <span>{{ renamingFunction ? 'Renaming...' : 'Rename' }}</span>
              </button>
            </div>
          </div>
          <div class="col-12 col-lg-7 min-width-0">
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              File Path
            </label>
            <div class="padi-input full-width font-mono rounded-borders text-padi-muted ellipsis">
              padi_functions/{{ effectiveName || 'your_function' }}.js
            </div>
          </div>
        </div>

        <!-- Config Row: Access Rule (RBAC) + Methods & Timeout -->
        <div class="row q-col-gutter-lg padi-border-t q-pt-md">
          <!-- Left Column: Access Rule (RBAC) matching SQL Endpoint -->
          <div class="col-12 col-lg-7 min-width-0 q-gutter-y-xs">
            <div class="row items-center justify-between">
              <span class="text-caption text-weight-bold text-padi-main row items-center q-gutter-x-xs">
                <i class="fa-solid fa-shield-halved text-indigo"></i>
                <span>API Access Rule (RBAC)</span>
              </span>
              <div class="row items-center q-gutter-xs">
                <!-- 1. Public: Emerald Green -->
                <button
                  type="button"
                  class="padi-badge-emerald cursor-pointer rounded-borders q-px-sm q-py-xs text-caption row items-center no-wrap q-gutter-x-xs"
                  :class="{ 'badge-active-emerald': fnConfig.rule === 'public' }"
                  title="Allow unauthenticated public access"
                  @click="setFnRule('public')"
                >
                  <i class="fa-solid fa-lock-open text-caption"></i>
                  <span>Public</span>
                  <i v-if="fnConfig.rule === 'public'" class="fa-solid fa-check text-caption text-weight-bolder"></i>
                </button>

                <!-- 2. Require Auth: Cyan -->
                <button
                  type="button"
                  class="padi-badge-cyan cursor-pointer rounded-borders q-px-sm q-py-xs text-caption row items-center no-wrap q-gutter-x-xs"
                  :class="{ 'badge-active-cyan': isAuthRuleActive }"
                  title="Require valid logged-in user session"
                  @click="setFnRule('@request.auth.id != &quot;&quot;')"
                >
                  <i class="fa-solid fa-user-check text-caption"></i>
                  <span>Require Auth</span>
                  <i v-if="isAuthRuleActive" class="fa-solid fa-check text-caption text-weight-bolder"></i>
                </button>

                <!-- 3. Owner: Indigo -->
                <button
                  type="button"
                  class="padi-badge-indigo cursor-pointer rounded-borders q-px-sm q-py-xs text-caption row items-center no-wrap q-gutter-x-xs"
                  :class="{ 'badge-active-indigo': fnConfig.rule === 'user_id = @request.auth.id' }"
                  title="Restrict access to the record owner"
                  @click="setFnRule('user_id = @request.auth.id')"
                >
                  <i class="fa-solid fa-user-shield text-caption"></i>
                  <span>Owner</span>
                  <i v-if="fnConfig.rule === 'user_id = @request.auth.id'" class="fa-solid fa-check text-caption text-weight-bolder"></i>
                </button>

                <!-- 4. Roles Dropdown: Amber -->
                <button
                  type="button"
                  class="padi-badge-amber cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders q-px-sm q-py-xs text-caption"
                  :class="{ 'badge-active-amber': fnConfig.rule && fnConfig.rule.includes('@request.auth.role') }"
                  title="Filter or require specific roles"
                >
                  <i class="fa-solid fa-crown text-caption"></i>
                  <span>Roles ▾</span>

                  <q-menu
                    anchor="bottom left"
                    self="top left"
                    :offset="[0, 6]"
                    class="padi-bg-sub padi-border shadow-2xl roles-menu-popup"
                  >
                    <div class="q-pa-sm roles-dropdown-box">
                      <!-- Search Roles Input -->
                      <div class="padi-search-wrap q-mb-xs">
                        <i class="fa-solid fa-magnifying-glass search-icon text-amber"></i>
                        <input
                          v-model="roleSearchQuery"
                          type="text"
                          placeholder="Filter roles..."
                          class="padi-input full-width font-mono rounded-borders text-caption"
                        />
                        <i
                          v-if="roleSearchQuery"
                          class="fa-solid fa-xmark cursor-pointer text-padi-muted hover:text-white search-clear-icon"
                          @click="roleSearchQuery = ''"
                        ></i>
                      </div>

                      <div class="row items-center justify-between q-px-xs q-pb-xs text-weight-bolder text-uppercase padi-border-b text-caption">
                        <div class="row items-center q-gutter-x-xs text-amber">
                          <i class="fa-solid fa-crown text-caption"></i>
                          <span>Authorized Roles</span>
                        </div>
                        <span class="text-padi-dim font-mono">Select</span>
                      </div>

                      <div class="q-py-xs q-gutter-y-xs scroll-list-box">
                        <div
                          v-for="roleName in filteredAvailableRoles"
                          :key="roleName"
                          class="row items-center justify-between q-px-sm q-py-xs cursor-pointer transition rounded-borders text-caption"
                          :class="isRoleActive(roleName) ? 'role-chip-active' : 'role-chip-inactive'"
                          @click="applyRoleToFunction(roleName)"
                        >
                          <div class="row items-center q-gutter-x-xs">
                            <i
                              class="fa-solid fa-shield-halved text-caption"
                              :class="isRoleActive(roleName) ? 'text-amber' : 'text-padi-muted'"
                            ></i>
                            <span
                              class="font-mono"
                              :class="isRoleActive(roleName) ? 'text-amber text-weight-bold' : 'text-padi-main'"
                            >
                              {{ roleName }}
                            </span>
                          </div>
                          <i
                            v-if="isRoleActive(roleName)"
                            class="fa-solid fa-check text-amber text-weight-bold text-caption"
                          ></i>
                        </div>
                      </div>

                      <!-- Add Custom Role to Rule Input -->
                      <div class="q-pt-xs padi-border-t row items-center q-gutter-x-xs">
                        <input
                          v-model="customRoleInput"
                          type="text"
                          placeholder="Custom role..."
                          class="padi-input col font-mono rounded-borders q-px-sm q-py-xs text-caption"
                          @keyup.enter="addCustomRole"
                        />
                        <button
                          type="button"
                          class="padi-badge-amber cursor-pointer rounded-borders q-px-sm q-py-xs text-caption"
                          @click="addCustomRole"
                        >
                          Add
                        </button>
                      </div>
                    </div>
                  </q-menu>
                </button>
              </div>
            </div>

            <div class="row items-center justify-between q-pt-sm q-pb-xs">
              <span class="text-padi-muted font-mono text-caption-11 row items-center q-gutter-x-xs">
                <i class="fa-solid fa-code text-caption-10 text-padi-dim"></i>
                <span>Rule Expression</span>
              </span>
              <button
                type="button"
                class="padi-btn-rule-builder cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders"
                title="Open Visual Rule Builder"
                @click="showRuleBuilder = true"
              >
                <i class="fa-solid fa-wand-magic-sparkles text-caption-10"></i>
                <span>Visual Rule Builder</span>
                <i class="fa-solid fa-arrow-up-right-from-square text-caption-8 opacity-75"></i>
              </button>
            </div>

            <input
              v-model="fnConfig.rule"
              placeholder='e.g. public, @request.auth.id != "", or @request.auth.role = "admin"'
              class="padi-input full-width font-mono rounded-borders q-px-md q-py-sm"
              @change="syncConfigToCode"
            />
            <div class="text-padi-dim text-caption">
              Evaluated on every request before handler execution. Use <code>public</code> to allow unauthenticated access.
            </div>
          </div>

          <!-- Right Column: Allowed HTTP Methods & Timeout -->
          <div class="col-12 col-lg-5 min-width-0 q-gutter-y-sm">
            <div>
              <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                Allowed HTTP Methods
              </label>
              <div class="row items-center q-gutter-xs">
                <button
                  v-for="m in httpMethodOptions"
                  :key="m"
                  type="button"
                  class="rounded-borders font-mono text-caption-10"
                  :class="fnConfig.methods.includes(m) ? 'padi-btn-emerald' : 'padi-btn-outline'"
                  style="padding: 4px 10px"
                  @click="toggleConfigMethod(m)"
                >
                  {{ m }}
                </button>
              </div>
            </div>

            <div>
              <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                Timeout (ms)
              </label>
              <input
                v-model.number="fnConfig.timeoutMs"
                type="number"
                min="100"
                max="60000"
                step="500"
                class="padi-input full-width font-mono rounded-borders"
                @change="syncConfigToCode"
              />
            </div>

            <div>
              <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                Route Override <span class="text-padi-dim text-weight-regular">(optional)</span>
              </label>
              <input
                v-model="fnConfig.route"
                placeholder="e.g. /api/orders/:id or /api/collections/orders/records"
                class="padi-input full-width font-mono rounded-borders"
                @change="syncConfigToCode"
              />
              <div class="row items-center q-gutter-xs q-mt-xs">
                <button
                  type="button"
                  class="padi-btn-outline rounded-borders text-caption-10"
                  style="padding: 1px 6px"
                  @click="setQuickRoute(`/api/collections/${collectionsStore.collections[0]?.name || 'orders'}/records`)"
                >
                  Override Collection
                </button>
                <button
                  type="button"
                  class="padi-btn-outline rounded-borders text-caption-10"
                  style="padding: 1px 6px"
                  @click="setQuickRoute(`/api/${collectionsStore.collections[0]?.name || 'orders'}/:id`)"
                >
                  Custom /:id
                </button>
                <button
                  v-if="fnConfig.route"
                  type="button"
                  class="padi-btn-outline rounded-borders text-caption-10 text-rose"
                  style="padding: 1px 6px"
                  @click="setQuickRoute('')"
                >
                  Clear
                </button>
              </div>
            </div>

            <div>
              <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                Description <span class="text-padi-dim text-weight-regular">(optional)</span>
              </label>
              <input
                v-model="fnConfig.description"
                placeholder="Short summary for Dashboard & OpenAPI/Postman"
                class="padi-input full-width rounded-borders"
                @change="syncConfigToCode"
              />
            </div>
          </div>
        </div>

        <!-- Starter Templates (shown when creating new function) -->
        <div v-if="!isEditing" class="padi-border-t q-pt-md">
          <div class="text-caption text-weight-bold text-padi-sec q-mb-sm">
            Starter Templates
          </div>
          <div class="row q-col-gutter-sm">
            <div
              v-for="tpl in starterTemplates"
              :key="tpl.id"
              class="col-12 col-sm-6 col-md-4"
            >
              <div
                class="q-pa-sm padi-bg-surface padi-border rounded-borders cursor-pointer full-height"
                :class="{ 'tpl-card-active': selectedTemplate === tpl.id }"
                @click="applyTemplate(tpl)"
              >
                <div class="text-caption text-weight-bold text-padi-main row items-center no-wrap q-gutter-x-xs">
                  <i class="fa-solid fa-bolt text-amber text-caption-10"></i>
                  <span class="ellipsis">{{ tpl.title }}</span>
                </div>
                <div class="text-caption-10 text-padi-dim q-mt-xs">{{ tpl.desc }}</div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Card 2: JavaScript Handler Code + Inline Query Builder -->
      <div class="q-pa-lg padi-bg-card padi-border rounded-borders q-gutter-y-sm">
        <div class="row items-center justify-between q-pb-xs q-gutter-sm">
          <div class="row items-center q-gutter-xs">
            <span class="text-subtitle2 text-weight-bolder text-padi-main">JavaScript Handler</span>
            <span class="font-mono text-caption-11 text-padi-dim">
              padi_functions/{{ effectiveName || 'your_function' }}.js
            </span>
          </div>
          <div class="row items-center q-gutter-x-xs">
            <button
              type="button"
              class="btn-visual-sql-builder cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders text-caption-11"
              title="Open Visual SQL & Active Record Builder"
              @click="router.push('/sqlbuilder')"
            >
              <i class="fa-solid fa-wand-magic-sparkles text-caption-10"></i>
              <span>Visual SQL Builder</span>
            </button>
            <span class="padi-badge-emerald font-mono rounded-borders text-caption-10">
              Hot-Reload &bull; In-Memory Pool
            </span>
          </div>
        </div>

        <textarea
          ref="codeEditorRef"
          v-model="code"
          rows="16"
          spellcheck="false"
          class="full-width padi-bg-code padi-border text-padi-main font-mono fn-code-editor rounded-borders q-pa-md"
          @input="onCodeManualInput"
          @keydown.ctrl.s.prevent="handlePrimarySave"
          @keydown.tab.prevent="handleTabKey"
        ></textarea>
      </div>

      <!-- Card 2.5: API Address & Example Params -->
      <ApiExampleCard
        :base-url="liveUrlPreview"
        :methods="fnConfig.methods.length ? fnConfig.methods : ['GET']"
        :query-params="fnExampleParams.queryParams"
        :body-params="fnExampleParams.bodyParams"
        :auth-rule="fnConfig.rule"
        badge-text="JS FUNCTION"
        badge-tone="amber"
        :sdk-fn-name="effectiveName || 'your_function'"
      />

      <!-- Card 3: Live Test Runner -->
      <div v-if="isEditing" class="q-pa-lg padi-bg-card padi-border rounded-borders q-gutter-y-md">
        <div class="row items-center justify-between q-pb-sm padi-border-b q-gutter-sm">
          <div class="row items-center q-gutter-xs">
            <i class="fa-solid fa-flask text-cyan"></i>
            <span class="text-subtitle2 text-weight-bolder text-padi-main">Live Test Runner</span>
            <span class="font-mono text-caption-11 text-padi-dim">{{ fnConfig.route || `/api/fn/${activeName}` }}</span>
          </div>
          <div class="row items-center q-gutter-xs">
            <select v-model="testForm.method" class="padi-select font-mono rounded-borders" style="width: 110px">
              <option value="GET">GET</option>
              <option value="POST">POST</option>
              <option value="PUT">PUT</option>
              <option value="PATCH">PATCH</option>
              <option value="DELETE">DELETE</option>
            </select>
            <button
              type="button"
              class="padi-btn-emerald rounded-borders"
              :disabled="runningTest"
              @click="runTest"
            >
              <i :class="runningTest ? 'fa-solid fa-circle-notch fa-spin' : 'fa-solid fa-play'" class="text-caption-10"></i>
              <span>{{ runningTest ? 'Running...' : 'Run Test' }}</span>
            </button>
          </div>
        </div>

        <div v-if="routeParamNames.length > 0" class="q-mb-sm">
          <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
            Path Params (<code class="font-mono text-amber">req.params</code>)
          </label>
          <div class="row q-col-gutter-sm">
            <div v-for="p in routeParamNames" :key="p" class="col-12 col-sm-4">
              <div class="row items-center no-wrap q-gutter-x-xs">
                <span class="font-mono text-caption-11 text-amber">:{{ p }}</span>
                <input
                  v-model="testForm.pathParams[p]"
                  :placeholder="`Value for ${p}`"
                  class="padi-input col font-mono rounded-borders text-caption-11"
                />
              </div>
            </div>
          </div>
        </div>

        <div class="row q-col-gutter-md">
          <div class="col-12 col-md-6">
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Query Params (JSON)
            </label>
            <textarea
              v-model="testForm.queryRaw"
              rows="4"
              placeholder='{ "page": "1" }'
              class="padi-input full-width font-mono rounded-borders text-caption-11"
            ></textarea>
          </div>
          <div class="col-12 col-md-6">
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Request Body (JSON)
            </label>
            <textarea
              v-model="testForm.bodyRaw"
              rows="4"
              placeholder='{ "items": [{ "product_id": 1, "qty": 2 }] }'
              class="padi-input full-width font-mono rounded-borders text-caption-11"
            ></textarea>
          </div>
        </div>

        <div v-if="testResult" class="q-gutter-y-sm padi-border-t q-pt-md">
          <div class="row items-center justify-between">
            <span class="text-caption text-weight-bold text-uppercase text-padi-sec">Response</span>
            <div class="row items-center q-gutter-x-xs">
              <span
                class="font-mono rounded-borders text-caption-10"
                :class="testResult.status < 400 ? 'padi-badge-emerald' : 'padi-badge-rose'"
              >
                HTTP {{ testResult.status }}
              </span>
              <span class="font-mono text-padi-dim text-caption-10">{{ testResult.duration_ms }}ms</span>
              <button
                type="button"
                class="padi-btn-outline rounded-borders text-caption-10"
                style="padding: 2px 7px"
                title="Copy response JSON"
                @click="copyResponse"
              >
                <i class="fa-regular fa-copy text-emerald q-mr-xs"></i>
                <span>Copy</span>
              </button>
            </div>
          </div>
          <pre
            class="q-pa-md padi-bg-code padi-border text-emerald font-mono text-caption-11 rounded-borders overflow-auto"
            style="max-height: 240px; white-space: pre-wrap; margin: 0"
          >{{ formatJson(testResult.body) }}</pre>

          <div v-if="testResult.logs && testResult.logs.length > 0">
            <div class="text-caption text-weight-bold text-uppercase text-amber q-mt-xs q-mb-xs">
              Console Logs (ctx.log)
            </div>
            <pre
              class="q-pa-md padi-bg-code padi-border text-amber font-mono text-caption-11 rounded-borders overflow-auto"
              style="max-height: 150px; white-space: pre-wrap; margin: 0"
            >{{ testResult.logs.join('\n') }}</pre>
          </div>
        </div>

        <div v-if="testError" class="q-pa-md padi-bg-code padi-border text-rose font-mono text-caption-11 rounded-borders">
          {{ testError }}
        </div>
      </div>
    </div>
    </div>

    <RuleBuilderModal
      v-model="showRuleBuilder"
      :is-override="false"
      :target-table="collectionsStore.collections[0]?.name || ''"
      :auth-rule="fnConfig.rule"
      @apply="onRuleApplied"
    />
  </main>
</template>

<script setup>
import { ref, computed, watch, onMounted, defineAsyncComponent } from 'vue'
import { useRouter } from 'vue-router'
import { useQuasar, copyToClipboard } from 'quasar'
import { apiFetch } from '../../utils/api'
import { buildSampleParamValue } from '../../utils/sampleParams'
import { useCollectionsStore } from '../../stores/collections'
import ConfirmDialog from '../../components/ConfirmDialog.vue'
import ApiExampleCard from './_apiExampleCard.vue'

const RuleBuilderModal = defineAsyncComponent(() => import('./_ruleBuilder.vue'))

const props = defineProps({
  functionName: { type: String, default: '' },
})

const emit = defineEmits(['saved', 'deleted', 'created', 'renamed', 'sync-types'])

const router = useRouter()
const $q = useQuasar()
const collectionsStore = useCollectionsStore()

const httpMethodOptions = ['GET', 'POST', 'PUT', 'PATCH', 'DELETE']

const activeName = ref('')
const nameInput = ref('')
const selectedTemplate = ref('blank')
const code = ref('')
const savedCode = ref('')
const savingCode = ref(false)
const renamingFunction = ref(false)
const codeEditorRef = ref(null)

const showRuleBuilder = ref(false)
const roleSearchQuery = ref('')
const customRoleInput = ref('')
const availableRoles = ref(['admin', 'user', 'editor', 'staff', 'manager', 'author'])
const fnConfig = ref({
  methods: ['GET', 'POST'],
  rule: 'public',
  timeoutMs: 10000,
  route: '',
  description: '',
})

const runningTest = ref(false)
const testResult = ref(null)
const testError = ref('')
const testForm = ref({
  method: 'POST',
  pathParams: {},
  queryRaw: '{}',
  bodyRaw: '{}',
})

const starterTemplates = [
  {
    id: 'paginated_sql',
    title: 'Paginated SQL Report',
    desc: 'Custom JOIN/GROUP BY SQL with automatic totalItems & totalPages via ctx.db.paginate()',
    code: `export const config = {
  methods: ["GET"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
  description: "Paginated SQL report",
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const page = Number(req.query.page || 1);
  const perPage = Number(req.query.perPage || 30);
  return ctx.db.paginate(
    "SELECT id, email, role, created_at FROM users ORDER BY created_at DESC",
    [],
    { page, perPage }
  );
}
`,
  },
  {
    id: 'route_override',
    title: 'Route Override (:id)',
    desc: 'Expose at a custom route or override a built-in collection route with req.params',
    code: `export const config = {
  methods: ["GET"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
  route: "/api/orders/:id/summary",
  description: "Custom route with path parameter",
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const order = ctx.table("orders").getOne(req.params.id);
  if (!order) return ctx.error("Order not found", 404);
  return ctx.json({ order });
}
`,
  },
  {
    id: 'blank',
    title: 'Blank Handler',
    desc: 'Minimal GET/POST endpoint returning JSON',
    code: `export const config = {
  methods: ["GET", "POST"],
  rule: "public",
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  ctx.log("Called with method:", req.method);
  return ctx.json({
    ok: true,
    query: req.query,
    body: req.body,
  });
}
`,
  },
  {
    id: 'active_record_crud',
    title: 'Active Record CRUD',
    desc: 'Native PadiBase REST responses via ctx.table() for list, create, update & delete',
    code: `export const config = {
  methods: ["GET", "POST", "PATCH", "DELETE"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const model = ctx.table("users");

  if (req.method === "GET") {
    if (req.query.id) {
      const row = model.getOne(req.query.id);
      return row || ctx.error("Record not found", 404);
    }
    return model
      .page(req.query.page || 1)
      .perPage(req.query.perPage || 30)
      .list();
  }

  if (req.method === "POST") {
    const created = model.create(req.body);
    return ctx.json(created, 201);
  }

  if (req.method === "PATCH") {
    const id = req.body?.id ?? req.query.id;
    return model.update(id, req.body);
  }

  if (req.method === "DELETE") {
    const id = req.body?.id ?? req.query.id;
    return model.delete(id);
  }
}
`,
  },
  {
    id: 'checkout',
    title: 'Multi-Table Transaction',
    desc: 'Atomic DB transaction across orders, order_items & products',
    code: `export const config = {
  methods: ["POST"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { items } = req.body || {};
  if (!Array.isArray(items) || items.length === 0) {
    return ctx.error("Cart items are required", 400);
  }

  const order = ctx.db.transaction((tx) => {
    let total = 0;
    for (const item of items) {
      const prod = tx.queryOne("SELECT id, price, stock FROM products WHERE id = ?", [item.product_id]);
      if (!prod || prod.stock < item.qty) {
        throw new Error("Insufficient stock for product #" + item.product_id);
      }
      total += prod.price * item.qty;
    }

    const res = tx.execute(
      "INSERT INTO orders (user_id, total, status) VALUES (?, ?, 'pending')",
      [ctx.auth.id, total]
    );
    const orderId = res.lastInsertId;

    for (const item of items) {
      tx.execute(
        "INSERT INTO order_items (order_id, product_id, qty) VALUES (?, ?, ?)",
        [orderId, item.product_id, item.qty]
      );
      tx.execute("UPDATE products SET stock = stock - ? WHERE id = ?", [item.qty, item.product_id]);
    }

    return { orderId, total };
  });

  return ctx.json(order, 201);
}
`,
  },
  {
    id: 'dashboard',
    title: 'Dashboard Multi-Query',
    desc: 'Combine multiple SQL aggregations into 1 JSON response',
    code: `export const config = {
  methods: ["GET"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const summary = ctx.db.queryOne(
    "SELECT COUNT(*) AS total_orders, COALESCE(SUM(total), 0) AS revenue FROM orders"
  );
  const recent = ctx.db.query("SELECT * FROM orders ORDER BY id DESC LIMIT 10");

  return ctx.json({ summary, recent });
}
`,
  },
  {
    id: 'webhook',
    title: 'Webhook HMAC',
    desc: 'Verify X-Signature HMAC-SHA256 before updating database',
    code: `export const config = {
  methods: ["POST"],
  rule: "public",
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const signature = req.headers["x-signature"] || "";
  const secret = ctx.env("WEBHOOK_SECRET", "dev-secret");
  const expected = ctx.crypto.hmacSha256(secret, JSON.stringify(req.body || {}));

  if (signature !== expected) {
    return ctx.error("Invalid webhook signature", 401);
  }

  ctx.log("Verified webhook payload");
  return ctx.json({ received: true });
}
`,
  },
  {
    id: 'insert_return',
    title: 'Insert + Return Record',
    desc: 'Insert row and return created record (HTTP 201)',
    code: `export const config = {
  methods: ["POST"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { name, phone, email } = req.body || {};
  if (!name) return ctx.error("Name is required", 400);

  const res = ctx.db.execute(
    "INSERT INTO customer (name, phone, email) VALUES (?, ?, ?)",
    [name, phone, email]
  );
  const created = ctx.db.queryOne("SELECT * FROM customer WHERE id = ?", [res.lastInsertId]);

  return ctx.json({ ok: true, id: res.lastInsertId, data: created }, 201);
}
`,
  },
  {
    id: 'update_return',
    title: 'Update + Return Record',
    desc: 'Update row, check 404, and return updated record',
    code: `export const config = {
  methods: ["PATCH", "PUT"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { id, name, phone } = req.body || {};
  if (!id) return ctx.error("ID is required", 400);

  const res = ctx.db.execute(
    "UPDATE customer SET name = ?, phone = ? WHERE id = ?",
    [name, phone, id]
  );
  if (res.rowsAffected === 0) {
    return ctx.error("Record not found", 404);
  }

  const updated = ctx.db.queryOne("SELECT * FROM customer WHERE id = ?", [id]);
  return ctx.json({ ok: true, rowsAffected: res.rowsAffected, data: updated });
}
`,
  },
]

const isEditing = computed(() => Boolean(activeName.value))
const isNameChanged = computed(
  () => isEditing.value && Boolean(nameInput.value.trim()) && nameInput.value.trim() !== activeName.value
)
const effectiveName = computed(() => nameInput.value.trim() || activeName.value)
const liveUrlPreview = computed(() => {
  const r = (fnConfig.value.route || '').trim()
  if (r) {
    const clean = r.startsWith('/') ? r : `/${r}`
    return `${window.location.origin}${clean}`
  }
  const name = effectiveName.value || 'your_function'
  return `${window.location.origin}/api/fn/${name}`
})
const routeParamNames = computed(() => {
  const r = (fnConfig.value.route || '').trim()
  if (!r) return []
  const names = []
  for (const seg of r.split('/')) {
    let p = ''
    if (seg.startsWith('{') && seg.endsWith('}')) p = seg.slice(1, -1)
    else if (seg.startsWith(':')) p = seg.slice(1)
    if (p && !names.includes(p)) names.push(p)
  }
  return names
})
const isDirty = computed(() => isEditing.value && code.value !== savedCode.value)

function extractRequestKeys(src, fieldName) {
  const keys = new Set()
  if (!src) return []

  const dotRe = new RegExp(`req\\.${fieldName}\\??\\.([a-zA-Z_$][a-zA-Z0-9_$]*)`, 'g')
  for (const m of src.matchAll(dotRe)) {
    keys.add(m[1])
  }

  const bracketRe = new RegExp(`req\\.${fieldName}\\??\\[\\s*['"]([^'"]+)['"]\\s*\\]`, 'g')
  for (const m of src.matchAll(bracketRe)) {
    keys.add(m[1])
  }

  const destructRe = new RegExp(`(?:const|let|var)\\s*\\{([^}]+)\\}\\s*=\\s*req\\.${fieldName}`, 'g')
  for (const m of src.matchAll(destructRe)) {
    const parts = m[1].split(',')
    for (const part of parts) {
      const ident = part.split(':')[0].split('=')[0].trim()
      if (/^[a-zA-Z_$][a-zA-Z0-9_$]*$/.test(ident)) {
        keys.add(ident)
      }
    }
  }

  return Array.from(keys)
}

function parseJsonObjectSafe(raw) {
  try {
    const parsed = JSON.parse(raw || '{}')
    if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
      return parsed
    }
  } catch {
    // ignore invalid JSON while typing
  }
  return {}
}

const fnExampleParams = computed(() => {
  const src = code.value || ''
  const sampleOpts = {
    collections: collectionsStore.collections,
    tableNames: collectionsStore.collections.map((c) => c.name).filter(Boolean).slice(0, 1),
    dbEngine: collectionsStore.dbEngine,
  }

  const queryParams = {}
  for (const key of extractRequestKeys(src, 'query')) {
    queryParams[key] = buildSampleParamValue(key, sampleOpts)
  }
  Object.assign(queryParams, parseJsonObjectSafe(testForm.value.queryRaw))

  const bodyParams = {}
  for (const key of extractRequestKeys(src, 'body')) {
    bodyParams[key] = buildSampleParamValue(key, sampleOpts)
  }
  Object.assign(bodyParams, parseJsonObjectSafe(testForm.value.bodyRaw))

  return { queryParams, bodyParams }
})

function encodeFnPath(name) {
  return String(name || '')
    .split('/')
    .map((s) => encodeURIComponent(s))
    .join('/')
}

function parseConfigFromCode(src) {
  const next = {
    methods: ['GET', 'POST'],
    rule: 'public',
    timeoutMs: 10000,
    route: '',
    description: '',
  }
  const match = src.match(/(?:export\s+)?const\s+config\s*=\s*\{([\s\S]*?)\}/)
  if (!match) {
    fnConfig.value = next
    return
  }
  const block = match[1]
  const methodsMatch = block.match(/methods\s*:\s*\[([^\]]*)\]/)
  if (methodsMatch) {
    const ms = methodsMatch[1]
      .split(',')
      .map((s) => s.trim().replace(/^['"]|['"]$/g, '').toUpperCase())
      .filter(Boolean)
    if (ms.length > 0) next.methods = ms
  }
  const ruleMatch = block.match(/rule\s*:\s*(['"])(.*?)\1/)
  if (ruleMatch) {
    next.rule = ruleMatch[2].trim() || 'public'
  }
  const timeoutMatch = block.match(/(?:timeoutMs|timeout_ms)\s*:\s*(\d+)/)
  if (timeoutMatch) {
    next.timeoutMs = Math.min(60000, Math.max(100, Number(timeoutMatch[1]) || 10000))
  }
  const routeMatch = block.match(/route\s*:\s*(['"])(.*?)\1/)
  if (routeMatch) {
    next.route = routeMatch[2].trim()
  }
  const descMatch = block.match(/description\s*:\s*(['"])(.*?)\1/)
  if (descMatch) {
    next.description = descMatch[2].trim()
  }
  fnConfig.value = next
}

function syncConfigToCode() {
  const methodsStr = fnConfig.value.methods.map((m) => JSON.stringify(m)).join(', ')
  const ruleStr = JSON.stringify((fnConfig.value.rule || 'public').trim() || 'public')
  const timeout = Math.min(60000, Math.max(100, Number(fnConfig.value.timeoutMs) || 10000))
  const lines = [
    `  methods: [${methodsStr}],`,
    `  rule: ${ruleStr},`,
    `  timeoutMs: ${timeout},`,
  ]
  const routeVal = (fnConfig.value.route || '').trim()
  if (routeVal) {
    lines.push(`  route: ${JSON.stringify(routeVal.startsWith('/') ? routeVal : `/${routeVal}`)},`)
  }
  const descVal = (fnConfig.value.description || '').trim()
  if (descVal) {
    lines.push(`  description: ${JSON.stringify(descVal)},`)
  }
  const newBlock = `export const config = {\n${lines.join('\n')}\n};`

  const regex = /(?:export\s+)?const\s+config\s*=\s*\{[\s\S]*?\};?/
  if (regex.test(code.value)) {
    code.value = code.value.replace(regex, newBlock)
  } else {
    code.value = `${newBlock}\n\n${code.value}`
  }
}

function setQuickRoute(routePath) {
  fnConfig.value.route = routePath
  syncConfigToCode()
}

function toggleConfigMethod(m) {
  const list = [...fnConfig.value.methods]
  if (list.includes(m)) {
    if (list.length <= 1) return
    fnConfig.value.methods = list.filter((x) => x !== m)
  } else {
    fnConfig.value.methods = [...list, m]
  }
  syncConfigToCode()
}

function onRuleApplied(expr) {
  fnConfig.value.rule = (expr || 'public').trim() || 'public'
  syncConfigToCode()
}

const filteredAvailableRoles = computed(() => {
  const q = (roleSearchQuery.value || '').trim().toLowerCase()
  if (!q) return availableRoles.value
  return availableRoles.value.filter((r) => r.toLowerCase().includes(q))
})

const isAuthRuleActive = computed(() => {
  const r = (fnConfig.value.rule || '').trim()
  return r === '@request.auth.id != ""' || r === "@request.auth.id != ''"
})

function setFnRule(expr) {
  fnConfig.value.rule = expr
  syncConfigToCode()
}

function isRoleActive(roleName) {
  const current = fnConfig.value.rule || ''
  return current.includes(`'${roleName}'`) || current.includes(`"${roleName}"`) || current === roleName
}

function applyRoleToFunction(roleName) {
  const roleExpr = `@request.auth.role = '${roleName}'`
  const cur = (fnConfig.value.rule || '').trim()
  if (!cur || cur === 'public') {
    fnConfig.value.rule = roleExpr
  } else if (!cur.includes(roleName)) {
    fnConfig.value.rule = `(${cur}) || ${roleExpr}`
  }
  syncConfigToCode()
}

async function fetchRoles() {
  try {
    const res = await apiFetch('/api/settings')
    if (res && Array.isArray(res.roles) && res.roles.length > 0) {
      availableRoles.value = res.roles
    }
  } catch {
    // Fallback to default roles
  }
}

async function addCustomRole() {
  const val = (customRoleInput.value || '').trim().toLowerCase().replace(/[^a-z0-9_-]/g, '_')
  if (!val) return
  if (!availableRoles.value.includes(val)) {
    availableRoles.value.push(val)
    try {
      const current = await apiFetch('/api/settings')
      await apiFetch('/api/settings', {
        method: 'POST',
        body: {
          ...current,
          roles: availableRoles.value,
        },
      })
    } catch {
      // Local state is already updated
    }
  }
  applyRoleToFunction(val)
  customRoleInput.value = ''
}

onMounted(() => {
  fetchRoles()
})

function syncTestFormFromCode({ reset = false } = {}) {
  const src = code.value || ''
  const sampleOpts = {
    collections: collectionsStore.collections,
    tableNames: collectionsStore.collections.map((c) => c.name).filter(Boolean).slice(0, 1),
    dbEngine: collectionsStore.dbEngine,
  }

  const detectedQuery = {}
  for (const key of extractRequestKeys(src, 'query')) {
    detectedQuery[key] = buildSampleParamValue(key, sampleOpts)
  }
  const currentQuery = reset ? {} : parseJsonObjectSafe(testForm.value.queryRaw)
  const nextQuery = reset ? detectedQuery : { ...detectedQuery, ...currentQuery }
  testForm.value.queryRaw = Object.keys(nextQuery).length > 0 ? JSON.stringify(nextQuery, null, 2) : '{}'

  const detectedBody = {}
  for (const key of extractRequestKeys(src, 'body')) {
    detectedBody[key] = buildSampleParamValue(key, sampleOpts)
  }
  const currentBody = reset ? {} : parseJsonObjectSafe(testForm.value.bodyRaw)
  const nextBody = reset ? detectedBody : { ...detectedBody, ...currentBody }
  testForm.value.bodyRaw = Object.keys(nextBody).length > 0 ? JSON.stringify(nextBody, null, 2) : '{}'

  const nextPathParams = {}
  for (const p of routeParamNames.value) {
    const existing = !reset ? testForm.value.pathParams?.[p] : undefined
    nextPathParams[p] = existing !== undefined && existing !== ''
      ? existing
      : String(buildSampleParamValue(p, sampleOpts))
  }
  testForm.value.pathParams = nextPathParams

  if (fnConfig.value.methods.length > 0 && !fnConfig.value.methods.includes(testForm.value.method)) {
    testForm.value.method = fnConfig.value.methods[0]
  }
}

watch(routeParamNames, () => {
  syncTestFormFromCode({ reset: false })
})

function onCodeManualInput() {
  parseConfigFromCode(code.value)
  syncTestFormFromCode({ reset: false })
}

function startNew() {
  activeName.value = ''
  nameInput.value = ''
  selectedTemplate.value = 'blank'
  code.value = starterTemplates[0].code
  savedCode.value = ''
  testResult.value = null
  testError.value = ''
  parseConfigFromCode(code.value)
  syncTestFormFromCode({ reset: true })
}

function startNewWithDraft(draft) {
  activeName.value = ''
  nameInput.value = (draft?.name || '').trim()
  selectedTemplate.value = ''
  code.value = draft?.code || starterTemplates[0].code
  savedCode.value = ''
  testResult.value = null
  testError.value = ''
  parseConfigFromCode(code.value)
  syncTestFormFromCode({ reset: true })
  if (draft?.sampleBody && typeof draft.sampleBody === 'object') {
    testForm.value.bodyRaw = JSON.stringify(draft.sampleBody, null, 2)
  }
}

function applyTemplate(tpl) {
  selectedTemplate.value = tpl.id
  code.value = tpl.code
  parseConfigFromCode(code.value)
  syncTestFormFromCode({ reset: true })
}

async function loadFunction(name) {
  if (!name) {
    startNew()
    return
  }
  if (name === activeName.value) {
    return
  }
  try {
    const res = await apiFetch(`/api/functions/${encodeFnPath(name)}`)
    activeName.value = res.name || name
    nameInput.value = activeName.value
    code.value = res.code || ''
    savedCode.value = code.value
    testResult.value = null
    testError.value = ''
    parseConfigFromCode(code.value)
    if (Array.isArray(res.methods) && res.methods.length > 0) {
      testForm.value.method = res.methods[0]
    }
    syncTestFormFromCode({ reset: true })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to read function' })
  }
}

watch(
  () => props.functionName,
  (val) => {
    loadFunction(val)
  },
  { immediate: true }
)

async function handlePrimarySave() {
  if (isEditing.value) {
    await saveCurrentFunction()
  } else {
    await createNewFunction()
  }
}

async function renameCurrentFunction({ notify = true } = {}) {
  if (!activeName.value) return false
  const nextName = nameInput.value.trim()
  if (!nextName) {
    $q.notify({ type: 'warning', message: 'Function name cannot be empty' })
    nameInput.value = activeName.value
    return false
  }
  if (nextName === activeName.value) return true

  renamingFunction.value = true
  try {
    const res = await apiFetch(`/api/functions/rename/${encodeFnPath(activeName.value)}`, {
      method: 'POST',
      body: { name: nextName },
    })
    const updatedName = res.name || nextName
    activeName.value = updatedName
    nameInput.value = updatedName
    if (notify) {
      $q.notify({ type: 'positive', message: `Renamed to padi_functions/${updatedName}.js` })
    }
    emit('renamed', updatedName)
    return true
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to rename function' })
    return false
  } finally {
    renamingFunction.value = false
  }
}

async function saveCurrentFunction() {
  if (!activeName.value) return
  if (isNameChanged.value) {
    const onlyNameChanged = !isDirty.value
    const ok = await renameCurrentFunction({ notify: onlyNameChanged })
    if (!ok || onlyNameChanged) return
  }
  savingCode.value = true
  try {
    await apiFetch(`/api/functions/${encodeFnPath(activeName.value)}`, {
      method: 'PUT',
      body: { code: code.value },
    })
    savedCode.value = code.value
    $q.notify({ type: 'positive', message: `Saved padi_functions/${activeName.value}.js` })
    emit('saved')
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to save function' })
  } finally {
    savingCode.value = false
  }
}

async function createNewFunction() {
  const cleanName = nameInput.value.trim()
  if (!cleanName) {
    $q.notify({ type: 'warning', message: 'Please enter a function name' })
    return
  }
  savingCode.value = true
  try {
    const res = await apiFetch('/api/functions', {
      method: 'POST',
      body: { name: cleanName, code: code.value },
    })
    const createdName = res.name || cleanName
    activeName.value = createdName
    nameInput.value = createdName
    savedCode.value = code.value
    $q.notify({ type: 'positive', message: `Created padi_functions/${createdName}.js` })
    emit('created', createdName)
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to create function' })
  } finally {
    savingCode.value = false
  }
}

function confirmDeleteFunction() {
  if (!activeName.value) return
  const target = activeName.value
  $q.dialog({
    component: ConfirmDialog,
    componentProps: {
      title: 'Delete Server-Side Function',
      message: `Permanently delete "padi_functions/${target}.js"?`,
      okLabel: 'Delete',
      variant: 'danger',
    },
  }).onOk(() => {
    deleteCurrentFunction(target)
  })
}

async function deleteCurrentFunction(name) {
  try {
    await apiFetch(`/api/functions/${encodeFnPath(name)}`, { method: 'DELETE' })
    $q.notify({ type: 'positive', message: `Deleted ${name}.js` })
    startNew()
    emit('deleted')
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to delete function' })
  }
}

async function runTest() {
  if (!activeName.value) return
  if (isDirty.value) {
    await saveCurrentFunction()
  }

  let query = {}
  let body = null
  try {
    if (testForm.value.queryRaw.trim()) {
      query = JSON.parse(testForm.value.queryRaw)
    }
  } catch {
    $q.notify({ type: 'warning', message: 'Query Params must be valid JSON' })
    return
  }

  try {
    if (testForm.value.bodyRaw.trim()) {
      body = JSON.parse(testForm.value.bodyRaw)
    }
  } catch {
    $q.notify({ type: 'warning', message: 'Request Body must be valid JSON' })
    return
  }

  runningTest.value = true
  testResult.value = null
  testError.value = ''
  try {
    const params = {}
    for (const p of routeParamNames.value) {
      if (testForm.value.pathParams[p] !== undefined && testForm.value.pathParams[p] !== '') {
        params[p] = String(testForm.value.pathParams[p])
      }
    }

    const res = await apiFetch(`/api/functions/test/${encodeFnPath(activeName.value)}`, {
      method: 'POST',
      body: {
        method: testForm.value.method,
        params,
        query,
        body,
      },
    })
    testResult.value = res
  } catch (e) {
    testError.value = e.message || 'Execution failed'
  } finally {
    runningTest.value = false
  }
}

function handleTabKey(e) {
  const el = e.target
  const start = el.selectionStart
  const end = el.selectionEnd
  code.value = `${code.value.slice(0, start)}  ${code.value.slice(end)}`
  requestAnimationFrame(() => {
    el.selectionStart = el.selectionEnd = start + 2
  })
}

function copyAiPrompt() {
  const tablesSummary = (collectionsStore.collections || [])
    .map((c) => {
      const cols = ['id', ...(c.schema || []).map((f) => f.name).filter((n) => n !== 'id')]
      return `- ${c.name} (${c.type || 'base'}): ${cols.join(', ')}`
    })
    .join('\n')

  const prompt = [
    `Write or update a PadiBase Server-Side JS Function (\`padi_functions/${effectiveName.value || 'my_function'}.js\`).`,
    '',
    '## Runtime Rules (Synchronous QuickJS)',
    '- No async/await needed: `ctx.table(name).*`, `ctx.db.*`, and `ctx.http.*` are synchronous.',
    '- Export `export const config = { methods: ["GET", "POST"], rule: "public", timeoutMs: 10000, route?: "/api/...", description?: "..." };`',
    '- Export `export default function handler(req, ctx) { ... }`',
    '- `req`: `{ method, path, params, query, headers, body }`',
    '- Active Record: `ctx.table(name)` supports `.list()`, `.getOne(id)`, `.first(filter)`, `.create(data)`, `.update(id, data)`, `.save(data)`, `.delete(id)`, `.where(filter).sort("-created_at").page(1).perPage(30).list()`. Mutations automatically broadcast Realtime SSE events when table realtime is enabled (or after `ctx.db.transaction` commits).',
    '- Raw SQL & Pagination: `ctx.db.query(sql, params)`, `ctx.db.queryOne(sql, params)`, `ctx.db.paginate(sql, params, { page, perPage })`, `ctx.db.execute(sql, params)`, `ctx.db.transaction((tx) => { ... })`. Always use `?` placeholders.',
    '',
    `## Active RBAC Roles: ${availableRoles.value.join(', ')}`,
    '## Active Database Tables:',
    tablesSummary || '- users (auth): id, name, email, role',
    '',
    '## Current Code:',
    '```js',
    code.value || '',
    '```',
  ].join('\n')

  copyToClipboard(prompt)
    .then(() => $q.notify({ type: 'positive', message: 'AI Prompt copied! Paste into ChatGPT, Claude, or your IDE.' }))
    .catch(() => {})
}

function copyResponse() {
  if (!testResult.value) return
  copyToClipboard(formatJson(testResult.value.body))
    .then(() => $q.notify({ type: 'positive', message: 'Response copied to clipboard!' }))
    .catch(() => {})
}

function formatJson(val) {
  try {
    return JSON.stringify(val, null, 2)
  } catch {
    return String(val)
  }
}

defineExpose({ startNew, startNewWithDraft })
</script>

<style scoped lang="scss">
.fn-header-icon {
  width: 34px;
  height: 34px;
}

.tpl-card-active {
  border-color: #10b981 !important;
  background-color: rgba(16, 185, 129, 0.08) !important;
}

.fn-code-editor {
  resize: vertical;
  outline: none;
  font-size: 12.5px;
  line-height: 1.55;
  tab-size: 2;
  min-height: 320px;
}

.text-caption-11 {
  font-size: 11px;
}

.text-caption-10 {
  font-size: 10px;
}

.roles-menu-popup {
  border-radius: 12px;
  min-width: 230px;
  border: 1px solid #1e293b;
  background: #0b1120;
}

.roles-dropdown-box {
  width: 240px;
}

.scroll-list-box {
  max-height: 180px;
  overflow-y: auto;
}

.role-chip-active {
  background: rgba(245, 158, 11, 0.15);
  border: 1px solid rgba(245, 158, 11, 0.4);
}

.role-chip-inactive {
  background: rgba(30, 41, 59, 0.3);
  border: 1px solid transparent;
}

.search-clear-icon {
  position: absolute;
  right: 8px;
  font-size: 10px;
  top: 50%;
  transform: translateY(-50%);
}

.btn-visual-sql-builder {
  background: linear-gradient(135deg, #06b6d4 0%, #6366f1 100%);
  color: #ffffff;
  font-weight: 700;
  padding: 5px 12px;
  border: 1px solid rgba(103, 232, 249, 0.45);
  box-shadow: 0 2px 12px rgba(6, 182, 212, 0.35);
  transition: transform 0.15s ease, box-shadow 0.15s ease, filter 0.15s ease;

  &:hover {
    filter: brightness(1.1);
    transform: translateY(-1px);
    box-shadow: 0 4px 16px rgba(99, 102, 241, 0.45);
  }
}
</style>
