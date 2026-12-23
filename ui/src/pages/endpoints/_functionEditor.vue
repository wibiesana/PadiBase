<template>
  <main class="is-flex-grow-1 min-width-0 is-flex is-flex-direction-column is-flex-wrap-nowrap is-clipped padi-bg-sub">
    <!-- ================= TOP HEADER BAR ================= -->
    <header class="fn-header is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-wrap px-4 py-2 padi-border-b padi-bg-surface is-flex-shrink-0 is-gap-2">
      <div class="is-flex-grow-1 min-width-0 is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
        <div class="fn-header-icon is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-warning is-light rounded-borders is-flex-shrink-0">
          <i class="fa-solid fa-bolt text-body2"></i>
        </div>
        <div class="min-width-0">
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
            <span class="is-size-6 has-text-weight-bold ellipsis">
              {{ isEditing ? `${activeName}.js` : 'Create JS Function' }}
            </span>
            <span class="tag is-warning is-light is-family-monospace has-text-weight-bold text-caption-10 rounded-borders is-flex-shrink-0">
              JS RUNTIME
            </span>
            <span
              v-if="isEditing && isDirty"
              class="tag is-danger is-light is-family-monospace has-text-weight-bold text-caption-10 rounded-borders is-flex-shrink-0"
            >
              unsaved
            </span>
          </div>
          <div class="text-caption-11 has-text-grey-light ellipsis">
            Server-side JS &amp; API routes in <code class="is-family-monospace has-text-warning">padi_functions/</code> (hot-reload).
          </div>
        </div>
      </div>

      <div class="is-flex is-align-items-center is-flex-wrap-wrap is-gap-1 min-width-0">
        <button
          type="button"
          class="button is-dark is-outlined is-small rounded-borders"
          title="Copy AI Prompt with schema, roles, runtime rules & current code"
          @click="copyAiPrompt"
        >
          <i class="fa-solid fa-robot text-purple-3 text-caption-11"></i>
          <span>Copy AI Prompt</span>
        </button>
        <button
          type="button"
          class="button is-dark is-outlined is-small rounded-borders"
          title="Regenerate padibase.d.ts & AGENTS.md"
          @click="emit('sync-types')"
        >
          <i class="fa-solid fa-wand-magic-sparkles has-text-info text-caption-11"></i>
          <span>Sync .d.ts</span>
        </button>
        <button
          v-if="isEditing"
          type="button"
          class="button is-danger is-small rounded-borders"
          title="Delete function"
          @click="confirmDeleteFunction"
        >
          <i class="fa-solid fa-trash text-caption-11"></i>
          <span>Delete</span>
        </button>
        <button
          type="button"
          class="button is-warning is-small rounded-borders"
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
    <div class="is-flex-grow-1 overflow-auto p-5 pb-6">
      <div class="is-flex is-flex-direction-column is-flex-wrap-nowrap is-fullwidth min-width-0 is-gap-3">

      <!-- Card 1: Function Path, Config & Rule Builder -->
      <div class="box padi-bg-card padi-border mb-0 p-5">
        <div class="padi-fn-name-grid mb-4">
          <div class="min-width-0">
            <label class="label is-small mb-1">
              Function Name / Path <span class="has-text-danger">*</span>
            </label>
            <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
              <input
                v-model="nameInput"
                placeholder="e.g. checkout or reports/dashboard"
                class="input is-small is-flex-grow-1 min-width-0 is-family-monospace"
                @keydown.enter.prevent="isEditing && isNameChanged ? renameCurrentFunction() : null"
              />
              <button
                v-if="isNameChanged"
                type="button"
                class="button is-warning is-light is-small is-flex-shrink-0"
                :disabled="renamingFunction || savingCode"
                title="Rename function file & endpoint"
                @click="renameCurrentFunction()"
              >
                <i class="fa-solid fa-pen text-caption-11"></i>
                <span>{{ renamingFunction ? 'Renaming...' : 'Rename' }}</span>
              </button>
            </div>
          </div>
          <div class="min-width-0">
            <label class="label is-small mb-1">
              File Path
            </label>
            <div class="input is-small is-fullwidth is-family-monospace padi-bg-code has-text-grey ellipsis">
              padi_functions/{{ effectiveName || 'your_function' }}.js
            </div>
          </div>
        </div>

        <!-- Config Row: Access Rule (RBAC) + Methods & Timeout -->
        <div class="padi-fn-config-grid padi-border-t pt-4 mt-1">
          <!-- Left Column: Access Rule (RBAC) matching SQL Endpoint -->
          <div class="min-width-0">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-2 mb-3">
              <span class="is-size-7 has-text-weight-bold is-flex is-align-items-center is-gap-1">
                <i class="fa-solid fa-shield-halved has-text-link"></i>
                <span>API Access Rule (RBAC)</span>
              </span>
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                <!-- 1. Public: Emerald Green -->
                <button
                  type="button"
                  class="button is-small is-success"
                  :class="{ 'is-light': !isPublicRuleExpression(fnConfig.rule) }"
                  title="Allow unauthenticated public access"
                  @click="setFnRule(RULE_PUBLIC)"
                >
                  <i class="fa-solid fa-lock-open is-size-7"></i>
                  <span>Public</span>
                  <i v-if="isPublicRuleExpression(fnConfig.rule)" class="fa-solid fa-check is-size-7"></i>
                </button>

                <!-- 2. Require Auth: Cyan -->
                <button
                  type="button"
                  class="button is-small is-info"
                  :class="{ 'is-light': !isAuthRuleActive }"
                  title="Require valid logged-in user session"
                  @click="setFnRule(RULE_REQUIRE_AUTH)"
                >
                  <i class="fa-solid fa-user-check is-size-7"></i>
                  <span>Require Auth</span>
                  <i v-if="isAuthRuleActive" class="fa-solid fa-check is-size-7"></i>
                </button>

                <!-- 3. Owner: Indigo -->
                <button
                  type="button"
                  class="button is-small is-link"
                  :class="{ 'is-light': !isOwnerRuleActive }"
                  :title="`Restrict access to the record owner (${getOwnerRuleExpression()})`"
                  @click="setFnRule(getOwnerRuleExpression())"
                >
                  <i class="fa-solid fa-user-shield is-size-7"></i>
                  <span>Owner</span>
                  <i v-if="isOwnerRuleActive" class="fa-solid fa-check is-size-7"></i>
                </button>

                <!-- 4. Roles Dropdown: Amber -->
                <button
                  type="button"
                  class="button is-small is-warning"
                  :class="{ 'is-light': !(fnConfig.rule && fnConfig.rule.includes('@request.auth.role')) }"
                  title="Filter or require specific roles"
                >
                  <i class="fa-solid fa-crown is-size-7"></i>
                  <span>Roles ▾</span>

                  <div
                    anchor="bottom left"
                    self="top left"
                    :offset="[0, 6]"
                    class="padi-inline-menu padi-bg-sub padi-border shadow-2xl roles-menu-popup"
                  >
                    <div class="p-2 roles-dropdown-box">
                      <!-- Search Roles Input -->
                      <div class="padi-search-wrap mb-1">
                        <i class="fa-solid fa-magnifying-glass search-icon has-text-warning"></i>
                        <input
                          v-model="roleSearchQuery"
                          type="text"
                          placeholder="Filter roles..."
                          class="input is-small is-fullwidth is-family-monospace rounded-borders is-size-7"
                        />
                        <i
                          v-if="roleSearchQuery"
                          class="fa-solid fa-xmark is-clickable has-text-grey-light search-clear-icon"
                          @click="roleSearchQuery = ''"
                        ></i>
                      </div>

                      <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-1 pb-1 has-text-weight-bold is-uppercase padi-border-b is-size-7">
                        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 has-text-warning">
                          <i class="fa-solid fa-crown is-size-7"></i>
                          <span>Authorized Roles</span>
                        </div>
                        <span class="has-text-grey is-family-monospace">Select</span>
                      </div>

                      <div class="py-1 is-gap-1 scroll-list-box">
                        <div
                          v-for="roleName in filteredAvailableRoles"
                          :key="roleName"
                          class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-2 py-1 is-clickable transition rounded-borders is-size-7"
                          :class="isRoleActive(roleName) ? 'role-chip-active' : 'role-chip-inactive'"
                          @click="applyRoleToFunction(roleName)"
                        >
                          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                            <i
                              class="fa-solid fa-shield-halved is-size-7"
                              :class="isRoleActive(roleName) ? 'has-text-warning' : 'has-text-grey-light'"
                            ></i>
                            <span
                              class="is-family-monospace"
                              :class="isRoleActive(roleName) ? 'text-amber has-text-weight-bold' : ''"
                            >
                              {{ roleName }}
                            </span>
                          </div>
                          <i
                            v-if="isRoleActive(roleName)"
                            class="fa-solid fa-check has-text-warning has-text-weight-bold is-size-7"
                          ></i>
                        </div>
                      </div>

                      <!-- Add Custom Role to Rule Input -->
                      <div class="pt-1 padi-border-t is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                        <input
                          v-model="customRoleInput"
                          type="text"
                          placeholder="Custom role..."
                          class="input is-small is-flex-grow-1 is-family-monospace rounded-borders px-2 py-1 is-size-7"
                          @keyup.enter="addCustomRole"
                        />
                        <button
                          type="button"
                          class="tag is-warning is-light is-clickable rounded-borders px-2 py-1 is-size-7"
                          @click="addCustomRole"
                        >
                          Add
                        </button>
                      </div>
                    </div>
                  </div>
                </button>
              </div>
            </div>

            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-2">
              <span class="has-text-grey is-family-monospace text-caption-11 is-flex is-align-items-center is-gap-1">
                <i class="fa-solid fa-code text-caption-10"></i>
                <span>Rule Expression</span>
              </span>
              <button
                type="button"
                class="button is-small is-link is-light"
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
              class="input is-small is-fullwidth is-family-monospace mb-2"
              @change="syncConfigToCode"
            />
            <div class="has-text-grey is-size-7">
              Evaluated on every request before handler execution. Use <code>public</code> to allow unauthenticated access.
            </div>
          </div>

          <!-- Right Column: Allowed HTTP Methods & Timeout -->
          <div class="min-width-0">
            <div class="field mb-3">
              <label class="label is-small mb-1">
                Allowed HTTP Methods
              </label>
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                <button
                  v-for="m in httpMethodOptions"
                  :key="m"
                  type="button"
                  class="button is-small is-family-monospace"
                  :class="fnConfig.methods.includes(m)
                    ? (m === 'GET' ? 'is-success' : m === 'POST' ? 'is-info' : m === 'PUT' ? 'is-warning' : m === 'PATCH' ? 'is-link' : 'is-danger')
                    : 'is-light'"
                  @click="toggleConfigMethod(m)"
                >
                  {{ m }}
                </button>
              </div>
            </div>

            <div class="field mb-3">
              <label class="label is-small mb-1">
                Timeout (ms)
              </label>
              <input
                v-model.number="fnConfig.timeoutMs"
                type="number"
                min="100"
                max="60000"
                step="500"
                class="input is-small is-fullwidth is-family-monospace"
                @change="syncConfigToCode"
              />
            </div>

            <div class="field mb-3">
              <label class="label is-small mb-1">
                Route Override <span class="has-text-grey has-text-weight-normal">(optional)</span>
              </label>
              <input
                v-model="fnConfig.route"
                placeholder="e.g. /api/orders/:id or /api/orders"
                class="input is-small is-fullwidth is-family-monospace"
                @change="syncConfigToCode"
              />
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 mt-2">
                <button
                  type="button"
                  class="button is-info is-light is-small"
                  @click="setQuickRoute(`/api/${tablesStore.tables[0]?.name || 'orders'}`)"
                >
                  Override Table
                </button>
                <button
                  type="button"
                  class="button is-link is-light is-small"
                  @click="setQuickRoute(`/api/${tablesStore.tables[0]?.name || 'orders'}/:id`)"
                >
                  Custom /:id
                </button>
                <button
                  v-if="fnConfig.route"
                  type="button"
                  class="button is-danger is-light is-small"
                  @click="setQuickRoute('')"
                >
                  Clear
                </button>
              </div>
            </div>

            <div class="field mb-0">
              <label class="label is-small mb-1">
                Description <span class="has-text-grey has-text-weight-normal">(optional)</span>
              </label>
              <input
                v-model="fnConfig.description"
                placeholder="Short summary for Dashboard & OpenAPI/Postman"
                class="input is-small is-fullwidth"
                @change="syncConfigToCode"
              />
            </div>
          </div>
        </div>

        <!-- Starter Templates (shown when creating new function) -->
        <div v-if="!isEditing" class="padi-border-t pt-4 mt-4">
          <div class="is-size-7 has-text-weight-bold mb-2">
            Starter Templates
          </div>
          <div class="padi-fn-tpl-grid">
            <div
              v-for="tpl in starterTemplates"
              :key="tpl.id"
              class="min-width-0"
            >
              <div
                class="p-2 padi-bg-surface padi-border rounded-borders is-clickable full-height"
                :class="{ 'tpl-card-active': selectedTemplate === tpl.id }"
                @click="applyTemplate(tpl)"
              >
                <div class="is-size-7 has-text-weight-bold is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                  <i class="fa-solid fa-bolt has-text-warning text-caption-10"></i>
                  <span class="ellipsis">{{ tpl.title }}</span>
                </div>
                <div class="text-caption-10 has-text-grey mt-1">{{ tpl.desc }}</div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Card 2: JavaScript Handler Code + Inline Query Builder -->
      <div class="box padi-bg-card padi-border mb-0 p-5">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-3 is-gap-2">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <span class="is-size-6 has-text-weight-bold">JavaScript Handler</span>
            <span class="is-family-monospace text-caption-11 has-text-grey">
              padi_functions/{{ effectiveName || 'your_function' }}.js
            </span>
          </div>
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <button
              type="button"
              class="btn-visual-sql-builder is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 rounded-borders text-caption-11"
              title="Open Visual SQL & Active Record Builder"
              @click="router.push('/sqlbuilder')"
            >
              <i class="fa-solid fa-wand-magic-sparkles text-caption-10"></i>
              <span>Visual SQL Builder</span>
            </button>
            <span class="tag is-primary is-light is-family-monospace rounded-borders text-caption-10">
              Hot-Reload &bull; In-Memory Pool
            </span>
          </div>
        </div>

        <textarea
          ref="codeEditorRef"
          v-model="code"
          rows="16"
          spellcheck="false"
          class="is-fullwidth padi-bg-code padi-border is-family-monospace fn-code-editor rounded-borders p-4"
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
      <div v-if="isEditing" class="box padi-bg-card padi-border mb-0 p-5">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between pb-3 mb-3 padi-border-b is-gap-2">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <i class="fa-solid fa-flask has-text-info"></i>
            <span class="is-size-6 has-text-weight-bold">Live Test Runner</span>
            <span class="is-family-monospace text-caption-11 has-text-grey">{{ fnConfig.route || `/api/fn/${activeName}` }}</span>
          </div>
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-2">
            <div class="select is-small">
              <select v-model="testForm.method" class="is-family-monospace">
                <option value="GET">GET</option>
                <option value="POST">POST</option>
                <option value="PUT">PUT</option>
                <option value="PATCH">PATCH</option>
                <option value="DELETE">DELETE</option>
              </select>
            </div>
            <button
              type="button"
              class="button is-primary is-small rounded-borders"
              :disabled="runningTest"
              @click="runTest"
            >
              <i :class="runningTest ? 'fa-solid fa-circle-notch fa-spin' : 'fa-solid fa-play'" class="text-caption-10"></i>
              <span>{{ runningTest ? 'Running...' : 'Run Test' }}</span>
            </button>
          </div>
        </div>

        <div v-if="routeParamNames.length > 0" class="mb-2">
          <label class="is-block is-size-7 has-text-weight-bold mb-1">
            Path Params (<code class="is-family-monospace has-text-warning">req.params</code>)
          </label>
          <div class="padi-fn-tpl-grid">
            <div v-for="p in routeParamNames" :key="p" class="min-width-0">
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                <span class="is-family-monospace text-caption-11 has-text-warning">:{{ p }}</span>
                <input
                  v-model="testForm.pathParams[p]"
                  :placeholder="`Value for ${p}`"
                  class="input is-small is-flex-grow-1 is-family-monospace rounded-borders text-caption-11"
                />
              </div>
            </div>
          </div>
        </div>

        <div class="padi-test-runner-grid mb-3">
          <div class="min-width-0">
            <label class="label is-small mb-1">
              Query Params (JSON)
            </label>
            <textarea
              v-model="testForm.queryRaw"
              rows="4"
              placeholder='{ "page": "1" }'
              class="textarea is-small is-family-monospace text-caption-11"
            ></textarea>
          </div>
          <div class="min-width-0">
            <label class="label is-small mb-1">
              Request Body (JSON)
            </label>
            <textarea
              v-model="testForm.bodyRaw"
              rows="4"
              placeholder='{ "items": [{ "product_id": 1, "qty": 2 }] }'
              class="textarea is-small is-family-monospace text-caption-11"
            ></textarea>
          </div>
        </div>

        <div v-if="testResult" class="is-gap-1 padi-border-t pt-4">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between">
            <span class="is-size-7 has-text-weight-bold is-uppercase">Response</span>
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
              <span
                class="is-family-monospace rounded-borders text-caption-10"
                :class="testResult.status < 400 ? 'tag is-primary is-light' : 'tag is-danger is-light'"
              >
                HTTP {{ testResult.status }}
              </span>
              <span class="is-family-monospace has-text-grey text-caption-10">{{ testResult.duration_ms }}ms</span>
              <button
                type="button"
                class="button is-dark is-outlined is-small rounded-borders text-caption-10"
                style="padding: 2px 7px"
                title="Copy response JSON"
                @click="copyResponse"
              >
                <i class="fa-regular fa-copy has-text-primary mr-1"></i>
                <span>Copy</span>
              </button>
            </div>
          </div>
          <pre
            class="p-4 padi-bg-code padi-border has-text-primary is-family-monospace text-caption-11 rounded-borders overflow-auto"
            style="max-height: 240px; white-space: pre-wrap; margin: 0"
          >{{ formatJson(testResult.body) }}</pre>

          <div v-if="testResult.logs && testResult.logs.length > 0">
            <div class="is-size-7 has-text-weight-bold is-uppercase has-text-warning mt-1 mb-1">
              Console Logs (ctx.log)
            </div>
            <pre
              class="p-4 padi-bg-code padi-border has-text-warning is-family-monospace text-caption-11 rounded-borders overflow-auto"
              style="max-height: 150px; white-space: pre-wrap; margin: 0"
            >{{ testResult.logs.join('\n') }}</pre>
          </div>
        </div>

        <div v-if="testError" class="p-4 padi-bg-code padi-border has-text-danger is-family-monospace text-caption-11 rounded-borders">
          {{ testError }}
        </div>
      </div>
    </div>
    </div>

    <VisualRuleBuilderModal
      v-model="showRuleBuilder"
      mode="function"
      :target-table="tablesStore.tables[0]?.name || ''"
      :auth-rule="fnConfig.rule"
      :available-roles="availableRoles"
      @apply="onRuleApplied"
    />

    <b-modal
      v-model="deleteDialogOpen"
      has-modal-card
      :can-cancel="['escape', 'outside']"
    >
      <div class="modal-w-460 padi-modal-card rounded-borders">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b">
          <div class="is-flex is-align-items-center is-gap-1 min-width-0" style="flex: 1">
            <div class="modal-icon-34 is-flex is-align-items-center is-justify-content-center tag is-danger is-light rounded-borders is-flex-shrink-0">
              <i class="fa-solid fa-triangle-exclamation text-body2"></i>
            </div>
            <div class="is-size-6 has-text-weight-bold delete-fn-title">
              Delete Server-Side Function
            </div>
          </div>
          <b-button outlined rounded size="is-small" type="is-dark" class="is-flex-shrink-0" @click="deleteDialogOpen = false">
            <i class="fa-solid fa-xmark"></i>
          </b-button>
        </div>

        <section class="is-gap-2">
          <b-message type="is-danger" size="is-small" class="mb-0 delete-alert-msg">
            Function <strong class="is-family-monospace">"padi_functions/{{ deleteTargetName }}.js"</strong> will be permanently deleted and cannot be recovered!
          </b-message>

          <div>
            <label class="is-block is-size-7 mb-1">
              Type <code class="has-text-danger has-text-weight-bold">delete</code> below to confirm:
            </label>
            <input
              v-model="deleteConfirmText"
              type="text"
              placeholder="Type delete here..."
              class="input is-small is-fullwidth is-family-monospace rounded-borders"
              @keyup.enter="submitDeleteFunction"
            />
          </div>
        </section>

        <div class="is-flex is-flex-justify-content-flex-end is-gap-1 px-5 py-2 padi-border-t padi-bg-base">
          <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="deleteDialogOpen = false">
            Cancel
          </button>
          <button
            type="button"
            class="button is-danger is-small rounded-borders"
            :disabled="deleteConfirmText.trim().toLowerCase() !== 'delete' || deletingFunction"
            @click="submitDeleteFunction"
          >
            <i class="fa-solid fa-trash-can text-caption-11"></i>
            <span>Delete Permanently</span>
          </button>
        </div>
      </div>
    </b-modal>
  </main>
</template>

<script setup>
import { ref, computed, watch, onMounted, defineAsyncComponent } from 'vue'
import { useRouter } from 'vue-router'
import { useBuefyUi, copyToClipboard } from '@/utils/buefyUi'
import { apiFetch } from '../../utils/api'
import { buildSampleParamValue } from '../../utils/sampleParams'
import { useTablesStore } from '../../stores/table'
import ApiExampleCard from './_apiExampleCard.vue'
import {
  RULE_PUBLIC,
  RULE_REQUIRE_AUTH,
  getOwnerRuleExpression,
  isPublicRuleExpression,
  isRequireAuthExpression,
  isOwnerRuleExpression,
  isRoleInRuleExpression,
  toggleRoleInRuleExpression,
  normalizeRoleName,
} from '../../utils/accessRulePresets'

const VisualRuleBuilderModal = defineAsyncComponent(() => import('../../components/VisualRuleBuilderModal.vue'))

const props = defineProps({
  functionName: { type: String, default: '' },
})

const emit = defineEmits(['saved', 'deleted', 'created', 'renamed', 'sync-types'])

const router = useRouter()
const ui = useBuefyUi()
const tablesStore = useTablesStore()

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
    desc: 'Expose at a custom route or override a built-in table route with req.params',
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
    collections: tablesStore.tables,
    tableNames: tablesStore.tables.map((c) => c.name).filter(Boolean).slice(0, 1),
    dbEngine: tablesStore.dbEngine,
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

const isAuthRuleActive = computed(() => isRequireAuthExpression(fnConfig.value.rule))
const isOwnerRuleActive = computed(() => isOwnerRuleExpression(fnConfig.value.rule))

function setFnRule(expr) {
  fnConfig.value.rule = expr
  syncConfigToCode()
}

function isRoleActive(roleName) {
  return isRoleInRuleExpression(fnConfig.value.rule, roleName)
}

function applyRoleToFunction(roleName) {
  fnConfig.value.rule = toggleRoleInRuleExpression(fnConfig.value.rule, roleName)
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
  const val = normalizeRoleName(customRoleInput.value)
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
    collections: tablesStore.tables,
    tableNames: tablesStore.tables.map((c) => c.name).filter(Boolean).slice(0, 1),
    dbEngine: tablesStore.dbEngine,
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
    ui.notify({ type: 'negative', message: e.message || 'Failed to read function' })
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
    ui.notify({ type: 'warning', message: 'Function name cannot be empty' })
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
      ui.notify({ type: 'positive', message: `Renamed to padi_functions/${updatedName}.js` })
    }
    emit('renamed', updatedName)
    return true
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to rename function' })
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
    ui.notify({ type: 'positive', message: `Saved padi_functions/${activeName.value}.js` })
    emit('saved')
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to save function' })
  } finally {
    savingCode.value = false
  }
}

async function createNewFunction() {
  const cleanName = nameInput.value.trim()
  if (!cleanName) {
    ui.notify({ type: 'warning', message: 'Please enter a function name' })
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
    ui.notify({ type: 'positive', message: `Created padi_functions/${createdName}.js` })
    emit('created', createdName)
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to create function' })
  } finally {
    savingCode.value = false
  }
}

const deleteDialogOpen = ref(false)
const deleteTargetName = ref('')
const deleteConfirmText = ref('')
const deletingFunction = ref(false)

function confirmDeleteFunction() {
  if (!activeName.value) return
  deleteTargetName.value = activeName.value
  deleteConfirmText.value = ''
  deleteDialogOpen.value = true
}

async function submitDeleteFunction() {
  if (deleteConfirmText.value.trim().toLowerCase() !== 'delete' || !deleteTargetName.value) {
    ui.notify({ type: 'warning', message: 'Must type "delete" to delete function' })
    return
  }
  deletingFunction.value = true
  try {
    await deleteCurrentFunction(deleteTargetName.value)
    deleteDialogOpen.value = false
  } finally {
    deletingFunction.value = false
  }
}

async function deleteCurrentFunction(name) {
  try {
    await apiFetch(`/api/functions/${encodeFnPath(name)}`, { method: 'DELETE' })
    ui.notify({ type: 'positive', message: `Deleted ${name}.js` })
    startNew()
    emit('deleted')
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to delete function' })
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
    ui.notify({ type: 'warning', message: 'Query Params must be valid JSON' })
    return
  }

  try {
    if (testForm.value.bodyRaw.trim()) {
      body = JSON.parse(testForm.value.bodyRaw)
    }
  } catch {
    ui.notify({ type: 'warning', message: 'Request Body must be valid JSON' })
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
  const tablesSummary = (tablesStore.tables || [])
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
    .then(() => ui.notify({ type: 'positive', message: 'AI Prompt copied! Paste into ChatGPT, Claude, or your IDE.' }))
    .catch(() => {})
}

function copyResponse() {
  if (!testResult.value) return
  copyToClipboard(formatJson(testResult.value.body))
    .then(() => ui.notify({ type: 'positive', message: 'Response copied to clipboard!' }))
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

<style scoped>
.fn-header-icon {
  width: 34px;
  height: 34px;
}

.tpl-card-active {
  border-color: var(--bulma-primary) !important;
  background-color: rgba(245, 158, 11, 0.1) !important;
}

.fn-code-editor {
  color: var(--bulma-text);
  caret-color: var(--bulma-primary);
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
  border: 1px solid var(--bulma-border);
  background: var(--bulma-scheme-main);
  box-shadow: 0 10px 25px rgba(10, 10, 10, 0.12);
}

.roles-dropdown-box {
  width: 240px;
}

.scroll-list-box {
  max-height: 180px;
  overflow-y: auto;
}

.role-chip-active {
  background: hsla(var(--bulma-warning-h), var(--bulma-warning-s), var(--bulma-warning-l), 0.15);
  border: 1px solid hsla(var(--bulma-warning-h), var(--bulma-warning-s), var(--bulma-warning-l), 0.4);
  color: #fcd34d;
}

.role-chip-inactive {
  background: var(--bulma-scheme-main-ter);
  border: 1px solid transparent;
  color: var(--bulma-text);
}

.search-clear-icon {
  position: absolute;
  right: 8px;
  font-size: 10px;
  top: 50%;
  transform: translateY(-50%);
}

.btn-visual-sql-builder {
  background: linear-gradient(135deg, var(--bulma-info) 0%, var(--bulma-link) 100%);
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

.padi-test-runner-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

@media screen and (max-width: 768px) {
  .padi-test-runner-grid {
    grid-template-columns: 1fr;
  }
}

.padi-fn-name-grid {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 12px;
}

.padi-fn-config-grid {
  display: grid;
  grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
  gap: 16px;
}

.padi-fn-tpl-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}

@media screen and (max-width: 1023px) {
  .padi-fn-name-grid,
  .padi-fn-config-grid {
    grid-template-columns: 1fr;
  }
  .padi-fn-tpl-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media screen and (max-width: 640px) {
  .padi-fn-tpl-grid {
    grid-template-columns: 1fr;
  }
}

.modal-icon-34 {
  width: 34px;
  height: 34px;
}

.delete-fn-title {
  min-width: 0;
  overflow-wrap: anywhere;
}

.delete-alert-msg :deep(.message-body) {
  line-height: 1.5;
  overflow-wrap: anywhere;
}
</style>
