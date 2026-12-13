<template>
  <q-dialog
    :model-value="modelValue"
    position="right"
    full-height
    @update:model-value="emit('update:modelValue', $event)"
  >
    <q-card
      v-if="collection"
      class="padi-drawer-card column full-height no-wrap drawer-main-card"
    >
      <!-- ================= DRAWER HEADER ================= -->
      <div
        class="row items-center justify-between q-px-md padi-border-b padi-bg-surface drawer-header-bar"
      >
        <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
          <div class="row items-center justify-center shrink-0 drawer-sub-icon rounded-borders">
            <i class="fa-solid fa-code text-body2"></i>
          </div>
          <div class="ellipsis">
            <div class="text-weight-bolder text-padi-main ellipsis text-subtitle2">
              Table Setup &amp; API:
              <span class="font-mono text-emerald">{{ collection.name }}</span>
            </div>
            <div class="text-padi-muted ellipsis text-caption-11">
              Configure resources, access rules, table settings, and live REST endpoints.
            </div>
          </div>
        </div>

        <div class="row items-center no-wrap q-gutter-x-sm shrink-0">
          <button
            type="button"
            class="padi-btn-outline btn-pad-12 rounded-borders text-caption-11"
            title="Export API Collection (Postman, Insomnia, Thunder Client, Bruno & others)"
          >
            <i class="fa-solid fa-download text-indigo text-caption-11"></i>
            <span class="font-mono text-weight-bold text-white">Export API</span>
            <i class="fa-solid fa-chevron-down text-padi-muted text-caption-9"></i>

            <q-menu anchor="bottom right" self="top right" :offset="[0, 6]">
              <q-list dense class="min-w-265 q-py-xs">
                <q-item-label header class="q-py-xs lh-13">
                  <div class="text-uppercase text-padi-dim text-weight-bold text-caption-10">
                    API Collection (.json)
                  </div>
                  <div class="text-padi-muted text-caption-10 text-weight-regular">
                    Postman &bull; Insomnia &bull; Bruno &bull; Thunder Client
                  </div>
                </q-item-label>

                <q-item clickable v-close-popup @click="exportSingle('postman')">
                  <q-item-section avatar class="min-w-26">
                    <i class="fa-solid fa-rocket text-emerald text-caption"></i>
                  </q-item-section>
                  <q-item-section class="text-caption text-padi-main">
                    Current Table (<span class="font-mono text-emerald">{{ collection.name }}</span>)
                  </q-item-section>
                </q-item>

                <q-item clickable v-close-popup @click="exportAll('postman')">
                  <q-item-section avatar class="min-w-26">
                    <i class="fa-solid fa-layer-group text-indigo text-caption"></i>
                  </q-item-section>
                  <q-item-section class="text-caption text-weight-bold text-padi-main">
                    All Tables + Custom APIs
                  </q-item-section>
                </q-item>

                <q-separator dark class="q-my-xs" />

                <q-item clickable v-close-popup @click="showExportModal = true">
                  <q-item-section avatar class="min-w-26">
                    <i class="fa-solid fa-sliders text-amber text-caption"></i>
                  </q-item-section>
                  <q-item-section class="text-caption text-amber text-weight-semibold">
                    Export Options...
                  </q-item-section>
                </q-item>
              </q-list>
            </q-menu>
          </button>
          <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
        </div>
      </div>

      <!-- ================= DRAWER BODY: LEFT TABS + RIGHT CONTENT ================= -->
      <div class="col row no-wrap overflow-hidden">
        <!-- Left Sidebar Tabs -->
        <aside
          class="padi-bg-sub padi-border-r column no-wrap overflow-auto q-pa-sm shrink-0 w-215 gap-4"
        >
          <!-- Resources & Security Group -->
          <div
            class="row items-center justify-between q-px-xs q-pt-xs q-pb-xs text-emerald text-weight-bolder text-uppercase text-caption-10 tracking-wide"
          >
            <span>Resources &amp; Security</span>
            <i class="fa-solid fa-shapes text-caption-10"></i>
          </div>

          <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === 'resources' }" type="button" @click="activeTab = 'resources'">
            <i class="fa-solid fa-shapes text-emerald"></i>
            <span>Resources</span>
          </button>

          <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === 'rules' }" type="button" @click="activeTab = 'rules'">
            <i class="fa-solid fa-shield-halved text-indigo"></i>
            <span>Access Rules</span>
          </button>

          <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === 'settings' }" type="button" @click="activeTab = 'settings'">
            <i class="fa-solid fa-gear text-amber"></i>
            <span>Settings</span>
          </button>

          <!-- API Endpoints Group -->
          <div
            class="q-px-xs q-pt-sm q-pb-xs q-mt-xs padi-border-t text-padi-dim text-weight-bolder text-uppercase text-caption-10 tracking-wide"
          >
            API Endpoints
          </div>

          <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === ep.id }" v-for="ep in endpointTabs" :key="ep.id" type="button" @click="activeTab = ep.id">
            <i :class="[ep.icon, ep.color]"></i>
            <span>{{ ep.label }}</span>
          </button>

          <!-- Auth Group (if auth collection) -->
          <template v-if="isAuthCollection">
            <div
              class="q-px-xs q-pt-sm q-pb-xs q-mt-xs padi-border-t text-cyan text-weight-bolder text-uppercase text-caption-10 tracking-wide"
            >
              Auth &amp; Security
            </div>

            <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === aTab.id }" v-for="aTab in authTabs" :key="aTab.id" type="button" @click="activeTab = aTab.id">
              <i :class="[aTab.icon, 'text-cyan']"></i>
              <span>{{ aTab.label }}</span>
            </button>
          </template>
        </aside>

        <!-- Right Content Area -->
        <div class="col overflow-auto q-pa-lg padi-bg-surface q-pb-xl">
          <!-- ================= TAB 1: RESOURCES & FIELD PROJECTIONS ================= -->
          <div v-if="activeTab === 'resources'" class="column q-gutter-y-lg">
            <div class="row items-center justify-between q-pb-sm padi-border-b">
              <div>
                <div class="text-subtitle2 text-weight-bolder text-padi-main row items-center q-gutter-x-xs">
                  <i class="fa-solid fa-shapes text-emerald"></i>
                  <span>Resources &amp; Field Projections</span>
                </div>
                <div class="text-padi-muted text-caption-11">
                  Configure exposed data columns and relation expansion rules for table
                  <span class="font-mono text-weight-bold text-emerald">{{ collection.name }}</span>.
                </div>
              </div>
            </div>

            <!-- Explanation Banner -->
            <div class="q-pa-md padi-bg-card padi-border q-gutter-y-sm rounded-borders">
              <div class="row items-start no-wrap q-gutter-x-sm">
                <div
                  class="row items-center justify-center padi-badge-emerald shrink-0 drawer-icon-box rounded-borders"
                >
                  <i class="fa-solid fa-shapes text-subtitle2"></i>
                </div>
                <div>
                  <div class="row items-center q-gutter-x-xs">
                    <span class="text-weight-bolder text-white text-caption">
                      API Resource &amp; Output Transformer
                    </span>
                    <span class="padi-badge-emerald font-mono text-uppercase text-caption-9">
                      Unified
                    </span>
                  </div>
                  <div class="text-padi-sec q-mt-xs text-caption-11 lh-15">
                    API Resource provides a single unified output transformer for table
                    <code class="text-emerald font-mono">{{ collection.name }}</code>. It automatically
                    shapes data, masks hidden columns, and expands relations across
                    <strong>List (/api/{{ collection.name }})</strong>,
                    <strong>All (/api/{{ collection.name }}/all)</strong>, and
                    <strong>Single View (/api/{{ collection.name }}/:id)</strong>.
                  </div>
                </div>
              </div>

              <!-- 3 Capability Cards -->
              <div class="row q-col-gutter-sm q-row-gutter-sm q-pt-xs padi-border-t">
                <div class="col-12 col-sm-4">
                  <div class="q-pa-sm padi-bg-sub padi-border row items-start no-wrap q-gutter-x-xs rounded-borders">
                    <i class="fa-solid fa-shield-halved text-emerald q-mt-xs text-caption-11"></i>
                    <div>
                      <div class="text-weight-bold text-white text-caption-11">1. Data Masking</div>
                      <div class="text-padi-muted text-caption-10">
                        Unselected columns stay sealed server-side and never leak to clients.
                      </div>
                    </div>
                  </div>
                </div>
                <div class="col-12 col-sm-4">
                  <div class="q-pa-sm padi-bg-sub padi-border row items-start no-wrap q-gutter-x-xs rounded-borders">
                    <i class="fa-solid fa-network-wired text-cyan q-mt-xs text-caption-11"></i>
                    <div>
                      <div class="text-weight-bold text-white text-caption-11">2. Embedded Relations</div>
                      <div class="text-padi-muted text-caption-10">
                        Automatically embeds related records as nested JSON objects (e.g. user, chapter).
                      </div>
                    </div>
                  </div>
                </div>
                <div class="col-12 col-sm-4">
                  <div class="q-pa-sm padi-bg-sub padi-border row items-start no-wrap q-gutter-x-xs rounded-borders">
                    <i class="fa-solid fa-cube text-indigo q-mt-xs text-caption-11"></i>
                    <div>
                      <div class="text-weight-bold text-white text-caption-11">3. Unified API Contract</div>
                      <div class="text-padi-muted text-caption-10">
                        One consistent model transformation for all read endpoints.
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <!-- Main Configuration & Live JSON Preview Split Grid -->
            <div class="row q-col-gutter-md q-row-gutter-md">
              <!-- Left 7 Cols: Configuration Controls -->
              <div class="col-12 col-lg-7 column q-gutter-y-lg">
                <!-- Section 1: Exposed Columns -->
                <div class="q-pa-md padi-bg-card padi-border q-gutter-y-md rounded-borders">
                  <div class="row items-center justify-between q-pb-xs padi-border-b">
                    <div class="row items-center q-gutter-x-xs">
                      <i class="fa-solid fa-table-columns text-padi-muted text-caption-11"></i>
                      <span class="text-weight-bold text-padi-main text-caption">
                        1. Exposed Columns (Field Projection)
                      </span>
                      <span class="padi-badge-emerald font-mono">
                        {{
                          resourceFields.length === allColumnNames.length
                            ? 'All Columns (*)'
                            : `${resourceFields.length} Columns Active`
                        }}
                      </span>
                    </div>
                    <div class="row q-gutter-x-xs">
                      <button
                        type="button"
                        class="padi-btn-outline badge-mini-pad rounded-borders text-caption-10"
                        @click="selectAllResourceCols"
                      >
                        Select All (*)
                      </button>
                      <button
                        type="button"
                        class="padi-btn-outline badge-mini-pad rounded-borders text-caption-10"
                        @click="selectSafeResourceCols"
                      >
                        Safe Columns
                      </button>
                    </div>
                  </div>

                  <div class="row q-gutter-xs q-pa-sm padi-bg-sub padi-border rounded-borders">
                    <button
    v-for="colName in allColumnNames"
    :key="colName"
    type="button"
    class="font-mono cursor-pointer row items-center no-wrap q-gutter-x-xs"
    :class="[
      resourceFields.includes(colName) ? 'padi-badge-emerald col-badge--active' : 'padi-badge-slate col-badge--inactive'
    ]"
    @click="toggleResourceCol(colName)"
  >
    <i
      :class="resourceFields.includes(colName) ? 'fa-solid fa-check' : 'fa-solid fa-ban'"
      class="text-caption-9"
    ></i>
                      <span>{{ colName }}</span>
                    </button>
                  </div>

                  <div class="text-padi-dim text-caption-10">
                    <i class="fa-solid fa-circle-info q-mr-xs"></i>
                    Clients can still request fewer columns using <code class="font-mono">?fields=</code>,
                    but cannot expose hidden columns.
                  </div>
                </div>

                <!-- Section 2: Embedded Relations -->
                <div class="q-pa-md padi-bg-card padi-border q-gutter-y-md rounded-borders">
                  <div class="row items-center justify-between q-pb-xs padi-border-b">
                    <div class="row items-center q-gutter-x-xs">
                      <i class="fa-solid fa-network-wired text-cyan text-caption-11"></i>
                      <span class="text-weight-bold text-padi-main text-caption">
                        2. Embedded Relations (Eager Loading)
                      </span>
                      <span class="padi-badge-cyan font-mono">
                        {{
                          relMode === 'disabled'
                            ? 'Disabled'
                            : relMode === 'all'
                              ? 'All Relations (*)'
                              : `${customRelations.length} Relations Active`
                        }}
                      </span>
                    </div>
                  </div>

                  <!-- 3 Mode Radio Cards -->
                  <div class="row q-col-gutter-sm q-row-gutter-sm">
                    <div class="col-12 col-sm-4">
                      <div class="padi-relation-mode-card padi-relation-mode-card--disabled" :class="{ 'padi-relation-mode-card--active': relMode === 'disabled' }" @click="setRelationMode('disabled')">
                        <div class="padi-relation-mode-card__title text-white">1. Disabled</div>
                        <div class="padi-relation-mode-card__desc">
                          Raw foreign key IDs only (e.g. <code>user_id: 1</code>). 0 extra queries.
                        </div>
                      </div>
                    </div>

                    <div class="col-12 col-sm-4">
                      <div class="padi-relation-mode-card padi-relation-mode-card--all" :class="{ 'padi-relation-mode-card--active': relMode === 'all' }" @click="setRelationMode('all')">
                        <div class="padi-relation-mode-card__title text-emerald">
                          2. All Relations (*)
                        </div>
                        <div class="padi-relation-mode-card__desc">
                          Eager-loads all foreign keys in 1 batch query with default fields.
                        </div>
                      </div>
                    </div>

                    <div class="col-12 col-sm-4">
                      <div class="padi-relation-mode-card padi-relation-mode-card--custom" :class="{ 'padi-relation-mode-card--active': relMode === 'custom' }" @click="setRelationMode('custom')">
                        <div class="padi-relation-mode-card__title text-indigo">
                          3. Custom Relations
                        </div>
                        <div class="padi-relation-mode-card__desc">
                          Choose specific relations and customize exact columns to embed.
                        </div>
                      </div>
                    </div>
                  </div>

                  <!-- Disabled State Banner -->
                  <div
                    v-if="relMode === 'disabled'"
                    class="q-pa-md padi-bg-sub padi-border q-gutter-y-xs q-mt-md rounded-borders"
                  >
                    <div class="row items-center q-gutter-x-xs text-padi-dim text-weight-bold text-caption-11">
                      <i class="fa-solid fa-ban text-caption-11"></i>
                      <span>No Eager Relations (Disabled)</span>
                    </div>
                    <div class="text-padi-muted text-caption-11 lh-14">
                      Foreign key references stay as numeric/string IDs (e.g. <code class="font-mono text-emerald">user_id: 1</code>). Extra relation queries are skipped.
                    </div>
                  </div>

                  <!-- All Relations State Banner (Application Default) -->
                  <div
                    v-else-if="relMode === 'all'"
                    class="q-pa-md padi-bg-sub padi-border q-gutter-y-xs q-mt-md rounded-borders border-left-emerald-3"
                  >
                    <div class="row items-center q-gutter-x-xs text-emerald text-weight-bold text-caption-11">
                      <i class="fa-solid fa-bolt text-caption-11"></i>
                      <span>All Relations Active (*) - Application Default</span>
                    </div>
                    <div class="text-padi-muted text-caption-11 lh-14">
                      Eager loading automatically detects foreign key relations (<span class="text-emerald font-mono">{{ detectedRelations.join(', ') || 'no foreign keys' }}</span>) and loads each relation using application default columns (e.g. <code class="font-mono text-emerald">id</code>, <code class="font-mono text-emerald">name/username/title</code>).
                    </div>
                  </div>

                  <!-- Custom Relations Controls -->
                  <div
                    v-else-if="relMode === 'custom'"
                    class="q-pa-md padi-bg-sub padi-border q-gutter-y-md q-mt-md rounded-borders"
                  >
                    <!-- Section Title & Description -->
                    <div>
                      <div class="row items-center justify-between">
                        <div class="text-weight-bold text-padi-main text-caption-11">
                          Select Relations to Embed:
                        </div>
                        <span class="text-padi-dim font-mono text-caption-10">
                          {{ customRelations.length }} Relations Active
                        </span>
                      </div>
                      <div class="text-padi-muted text-caption-10">
                        Click relation button to toggle eager loading on or off.
                      </div>
                    </div>

                    <!-- Available / Detected Relation Chips -->
                    <div class="row q-gutter-xs q-my-xs">
                      <button
                        v-for="rel in detectedRelations"
                        :key="rel"
                        type="button"
                        class="font-mono cursor-pointer row items-center no-wrap q-gutter-x-xs transition btn-pad-10 rounded-borders text-caption-11"
                        :class="customRelations.includes(rel) ? 'padi-badge-cyan text-weight-bold' : 'padi-badge-slate'"
                        @click="toggleCustomRelation(rel)"
                      >
                        <i
                          :class="customRelations.includes(rel) ? 'fa-solid fa-check text-cyan' : 'fa-solid fa-plus text-padi-muted'"
                          class="text-caption-9"
                        ></i>
                        <span>{{ rel }}</span>
                      </button>
                    </div>

                    <div
                      v-if="detectedRelations.length === 0"
                      class="row items-center q-gutter-x-xs text-caption-11 text-padi-muted font-mono q-mt-xs q-py-xs"
                    >
                      <i class="fa-solid fa-circle-info text-caption-11"></i>
                      <span>No foreign key relations found in this table.</span>
                    </div>

                    <!-- Customize Fields per Relation Section -->
                    <div v-if="customRelations.length > 0" class="q-pt-md q-mt-sm padi-border-t q-gutter-y-md">
                      <div class="row items-center justify-between">
                        <div class="row items-center q-gutter-x-xs text-weight-bolder text-padi-main text-caption-11">
                          <i class="fa-solid fa-sliders text-cyan text-caption-11"></i>
                          <span>Customize Fields per Relation:</span>
                        </div>
                        <span class="text-padi-dim text-caption-10">
                          Choose columns included in nested JSON objects
                        </span>
                      </div>

                      <div class="q-gutter-y-md">
                        <div
                          v-for="rel in customRelations"
                          :key="rel"
                          class="q-pa-md padi-bg-card padi-border q-gutter-y-xs rounded-borders border-cyan-glow"
                        >
                          <!-- Relation Card Header -->
                          <div class="row items-center justify-between">
                            <div class="row items-center q-gutter-x-xs">
                              <span class="dot-cyan-6 inline-block"></span>
                              <span class="font-mono text-weight-bolder text-white text-caption-11">{{ rel }}</span>
                              <span class="text-padi-dim font-mono text-caption-10">
                                ({{ findTargetCollectionForRelation(rel) ? `target: ${findTargetCollectionForRelation(rel).name}` : 'relation' }})
                              </span>
                              <span
                                class="padi-badge-indigo font-mono badge-mini-6 rounded-borders text-caption-9"
                              >
                                {{ getActiveFieldsForRelation(rel).length }} columns
                              </span>
                            </div>

                            <div class="row items-center q-gutter-x-xs">
                              <button
                                type="button"
                                class="padi-btn-outline badge-chip rounded-borders text-caption-10"
                                @click="selectAllRelationFields(rel)"
                              >
                                Select All
                              </button>
                              <button
                                type="button"
                                class="padi-btn-outline badge-chip rounded-borders text-caption-10"
                                @click="resetRelationFieldsDefault(rel)"
                              >
                                Reset Default
                              </button>
                            </div>
                          </div>

                          <!-- Available Field Chips for this Relation -->
                          <div class="row q-gutter-xs q-py-xs">
                            <button
    v-for="colName in getRelationAvailableColumns(rel)"
    :key="colName"
    type="button"
    class="font-mono cursor-pointer row items-center no-wrap q-gutter-x-xs badge-chip-10 rounded-borders text-caption-10"
    :class="getActiveFieldsForRelation(rel).includes(colName) ? 'padi-badge-cyan' : 'padi-badge-slate'"
    @click="toggleRelationField(rel, colName)"
  >
    <i
      :class="getActiveFieldsForRelation(rel).includes(colName) ? 'fa-solid fa-check text-cyan' : 'fa-solid fa-plus text-padi-muted'"
      class="text-caption-8"
    ></i>
                              <span>{{ colName }}</span>
                            </button>
                          </div>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Right 5 Cols: Live Client JSON Response Preview -->
              <div class="col-12 col-lg-5">
                <div
                  class="q-pa-md padi-bg-sub padi-border column no-wrap q-gutter-y-sm full-height rounded-borders"
                >
                  <div class="row items-center justify-between q-pb-xs padi-border-b">
                    <div class="row items-center no-wrap q-gutter-x-xs">
                      <span
                        class="padi-dot-realtime"
                      ></span>
                      <span class="text-weight-bolder text-white text-uppercase text-caption-11">
                        Client JSON Preview
                      </span>
                    </div>
                    <div class="row items-center padi-bg-card padi-border rounded-borders q-pa-xs">
                      <button class="cursor-pointer font-mono" :class="resourcePreviewMode === 'single' ? 'tab-btn--active-emerald' : 'tab-btn--inactive'" type="button" @click="resourcePreviewMode = 'single'">
                        Single
                      </button>
                      <button class="cursor-pointer font-mono" :class="resourcePreviewMode === 'list' ? 'tab-btn--active-emerald' : 'tab-btn--inactive'" type="button" @click="resourcePreviewMode = 'list'">
                        List
                      </button>
                    </div>
                  </div>

                  <div class="text-padi-muted text-caption-11">
                    Live output received by client on
                    <code class="text-emerald font-mono">
                      {{
                        resourcePreviewMode === 'single'
                          ? `/api/${collection.name}/:id`
                          : `/api/${collection.name}`
                      }}
                    </code>
                    :
                  </div>

                  <pre
                    class="col q-pa-md padi-bg-code padi-border font-mono text-emerald overflow-auto q-my-none code-box-360 rounded-borders text-caption-11 lh-15"
                  >{{ resourceJsonPreview }}</pre>

                  <div class="row items-center justify-between q-pt-xs padi-border-t text-padi-dim text-caption-10">
                    <span>Reflects active columns &amp; relations</span>
                    <button
                      type="button"
                      class="padi-btn-outline badge-mini-pad rounded-borders text-caption-10"
                      @click="copyText(resourceJsonPreview)"
                    >
                      <i class="fa-regular fa-copy text-caption-9"></i>
                      <span>Copy JSON</span>
                    </button>
                  </div>
                </div>
              </div>
            </div>

            <!-- Save Resource Projections Bar -->
            <div
              class="row items-center justify-between q-pa-md padi-bg-card padi-border rounded-borders"
            >
              <div class="row items-center q-gutter-x-xs text-padi-muted text-caption-11">
                <i class="fa-solid fa-circle-check text-emerald"></i>
                <span>
                  Resource projections are applied immediately on live API requests without server restart.
                </span>
              </div>
              <button
                type="button"
                class="padi-btn-emerald"
                :disabled="saving"
                @click="saveRulesAndResources"
              >
                <i class="fa-solid fa-check text-caption-11"></i>
                <span>{{ saving ? 'Saving...' : 'Save Resource Projections' }}</span>
              </button>
            </div>
          </div>

          <!-- ================= TAB 2: ACCESS RULES (RBAC) — EXACT MATCH TO SCREENSHOT ================= -->
          <div v-else-if="activeTab === 'rules'" class="column q-gutter-y-lg">
            <!-- Header & Presets Bar -->
            <div class="q-pb-md padi-border-b q-gutter-y-sm">
              <div>
                <div class="text-weight-bolder text-padi-main row items-center q-gutter-x-xs text-subtitle2">
                  <i class="fa-solid fa-shield-halved text-indigo"></i>
                  <span>API Access Rules (RBAC)</span>
                </div>
                <div class="text-padi-muted q-mt-xs text-caption-11">
                  Configure access rules and authorization filters for table
                  <span class="font-mono text-weight-bold text-emerald">{{ collection.name }}</span>.
                  Evaluated automatically on every live request.
                </div>
              </div>

              <!-- Global Rule Profile Presets Row (Below subtitle, matching screenshot) -->
              <div class="row items-center q-gutter-x-xs q-pt-xs">
                <span class="text-padi-dim text-weight-bold q-mr-xs text-caption-11">Presets:</span>
                <button
                  type="button"
                  class="padi-badge-emerald cursor-pointer row items-center no-wrap q-gutter-x-xs btn-pad-12 rounded-borders text-caption-11"
                  @click="applySecurityProfile('recommended')"
                >
                  <i class="fa-solid fa-shield-halved text-caption-10"></i>
                  <span>Public Read, Auth Write</span>
                </button>
                <button
                  type="button"
                  class="padi-badge-cyan cursor-pointer row items-center no-wrap q-gutter-x-xs btn-pad-12 rounded-borders text-caption-11"
                  @click="applySecurityProfile('public_all')"
                >
                  <i class="fa-solid fa-lock-open text-caption-10"></i>
                  <span>Public (All Open)</span>
                </button>
                <button
                  type="button"
                  class="padi-badge-amber cursor-pointer row items-center no-wrap q-gutter-x-xs btn-pad-12 rounded-borders text-caption-11"
                  @click="applySecurityProfile('private_all')"
                >
                  <i class="fa-solid fa-user-check text-caption-10"></i>
                  <span>Require Auth</span>
                </button>
                <button
                  type="button"
                  class="padi-btn-indigo cursor-pointer row items-center no-wrap q-gutter-x-xs btn-pad-12 rounded-borders text-caption-11"
                  @click="openRuleBuilder('update_rule')"
                >
                  <i class="fa-solid fa-wand-magic-sparkles text-caption-10"></i>
                  <span>Visual Rule Builder (&amp;&amp; / ||)</span>
                </button>
              </div>
            </div>

            <!-- 6 Rule Cards Grid (2 Columns) -->
            <div class="row q-col-gutter-md q-row-gutter-md">
              <div v-for="rc in ruleConfigs" :key="rc.key" class="col-12 col-md-6">
                <div
                  class="q-pa-md padi-bg-sub padi-border column no-wrap justify-between full-height rounded-borders min-width-0"
                >
                  <div class="q-gutter-y-xs min-width-0">
                    <div class="text-weight-bolder text-padi-main text-caption">
                      {{ rc.label }}
                    </div>
                    <div class="text-padi-muted text-caption-11 lh-14">
                      {{ rc.desc }}
                    </div>
                    <div class="q-pt-xs">
                      <span
                        class="padi-badge-emerald font-mono badge-chip-10 rounded-borders text-caption-10"
                      >
                        {{ rc.endpoint }}
                      </span>
                    </div>

                    <!-- Per-Card Preset Pills Row (Matching Screenshot) -->
                    <div class="row items-center q-gutter-xs q-pt-xs">
                      <button
                        type="button"
                        class="padi-badge-emerald cursor-pointer row items-center no-wrap q-gutter-x-xs preset-tab-btn rounded-borders text-caption-10"
                        @click="rulesForm[rc.key] = 'public'"
                      >
                        <i class="fa-solid fa-lock-open text-caption-9"></i>
                        <span>Public</span>
                      </button>
                      <button
                        type="button"
                        class="padi-badge-cyan cursor-pointer row items-center no-wrap q-gutter-x-xs preset-tab-btn rounded-borders text-caption-10"
                        @click="setRequireAuthRule(rc.key)"
                      >
                        <i class="fa-solid fa-user-check text-caption-9"></i>
                        <span>Require Auth</span>
                      </button>
                      <button
                        type="button"
                        class="padi-badge-indigo cursor-pointer row items-center no-wrap q-gutter-x-xs preset-tab-btn rounded-borders text-caption-10"
                        @click="appendOwnerRule(rc.key)"
                      >
                        <i class="fa-solid fa-user-shield text-caption-9"></i>
                        <span>Creator / Owner</span>
                      </button>

                      <!-- Roles Dropdown Pill -->
                      <button
                        type="button"
                        class="padi-badge-amber cursor-pointer row items-center no-wrap q-gutter-x-xs preset-tab-btn rounded-borders text-caption-10"
                      >
                        <i class="fa-solid fa-crown text-caption-9"></i>
                        <span>Roles ▾</span>

                        <q-menu
                          anchor="bottom left"
                          self="top left"
                          :offset="[0, 6]"
                          class="padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-230 rounded-borders"
                        >
                          <div class="q-pa-sm w-240">
                            <!-- Search Roles Input -->
                            <div class="padi-search-wrap q-mb-xs">
                              <i
                                class="fa-solid fa-magnifying-glass search-icon text-caption-9 text-amber"
                              ></i>
                              <input
                                v-model="roleSearchQuery"
                                type="text"
                                placeholder="Filter roles..."
                                class="padi-input full-width font-mono input-chip-filter rounded-borders text-caption-10"
                              />
                              <i
                                v-if="roleSearchQuery"
                                class="fa-solid fa-xmark cursor-pointer text-padi-muted hover:text-white search-clear-icon text-caption-10"
                                @click="roleSearchQuery = ''"
                              ></i>
                            </div>

                            <div
                              class="row items-center justify-between q-px-xs q-pb-xs text-weight-bolder text-uppercase padi-border-b text-caption-9"
                            >
                              <div class="row items-center q-gutter-x-xs text-amber">
                                <i class="fa-solid fa-crown text-caption-9"></i>
                                <span>Authorized Roles</span>
                              </div>
                              <span class="text-padi-dim font-mono">Multi-select</span>
                            </div>

                            <div class="q-py-xs q-gutter-y-xs max-h-180 overflow-auto">
                              <div class="row items-center justify-between q-px-sm q-py-xs cursor-pointer transition" :class="isRoleSelected(rc.key, roleName) ? 'role-chip-amber-active' : 'role-chip-inactive'" v-for="roleName in filteredRoles" :key="roleName" @click="toggleRoleInRule(rc.key, roleName)">
                                <div class="row items-center q-gutter-x-xs">
                                  <i class="fa-solid fa-shield-halved text-caption-9" :class="isRoleSelected(rc.key, roleName) ? 'text-amber' : 'text-padi-muted'"></i>
                                  <span class="font-mono" :class="isRoleSelected(rc.key, roleName) ? 'text-amber text-weight-bold' : 'text-padi-main'">
                                    {{ roleName }}
                                  </span>
                                </div>
                                <i
                                  v-if="isRoleSelected(rc.key, roleName)"
                                  class="fa-solid fa-check text-amber text-weight-bold text-caption-10"
                                ></i>
                              </div>
                            </div>

                            <!-- Add Custom Role to Rule Input -->
                            <div class="q-pt-xs padi-border-t row items-center q-gutter-x-xs">
                              <input
                                v-model="customRoleInputs[rc.key]"
                                type="text"
                                placeholder="Custom role..."
                                class="padi-input col font-mono badge-chip-10 rounded-borders text-caption-10"
                                @keyup.enter="addCustomRole(rc.key)"
                              />
                              <button
                                type="button"
                                class="padi-badge-amber cursor-pointer badge-chip-10 rounded-borders text-caption-10"
                                @click="addCustomRole(rc.key)"
                              >
                                Add
                              </button>
                            </div>
                          </div>
                        </q-menu>
                      </button>

                      <button
                        type="button"
                        class="padi-badge-rose cursor-pointer row items-center no-wrap q-gutter-x-xs preset-tab-btn rounded-borders text-caption-10"
                        title="Clear expression"
                        @click="rulesForm[rc.key] = ''"
                      >
                        <i class="fa-solid fa-xmark text-caption-9"></i>
                        <span>Clear</span>
                      </button>
                    </div>
                  </div>

                  <div class="q-pt-sm min-width-0 full-width">
                    <div class="row items-center justify-between q-pb-xs">
                      <span class="text-padi-muted font-mono text-caption-10 row items-center q-gutter-x-xs">
                        <i class="fa-solid fa-code text-caption-9 text-padi-dim"></i>
                        <span>Rule Expression</span>
                      </span>

                      <!-- Standout Eye-Catching Visual Rule Builder Button -->
                      <button
                        type="button"
                        class="padi-btn-rule-builder cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders"
                        title="Open interactive Visual Rule Builder modal (&& / || GUI)"
                        @click="openRuleBuilder(rc.key)"
                      >
                        <i class="fa-solid fa-wand-magic-sparkles text-caption-10 text-purple-2"></i>
                        <span>Visual Rule Builder</span>
                        <i class="fa-solid fa-arrow-up-right-from-square text-caption-8 opacity-75"></i>
                      </button>
                    </div>

                    <input
                      v-model="rulesForm[rc.key]"
                      type="text"
                      class="padi-input full-width font-mono rule-input-field full-width rounded-borders text-caption"
                      placeholder='e.g. user_id = @request.auth.id || @request.auth.role = "admin"'
                    />
                  </div>
                </div>
              </div>
            </div>

            <!-- Save Access Rules Bar -->
            <div
              class="row items-center justify-between q-pa-md padi-bg-card padi-border rounded-borders"
            >
              <div class="row items-center q-gutter-x-xs text-padi-muted text-caption-11">
                <i class="fa-solid fa-circle-check text-emerald"></i>
                <span>
                  RBAC rules are enforced immediately on live API requests without server restart.
                </span>
              </div>
              <button
                type="button"
                class="padi-btn-emerald"
                :disabled="saving"
                @click="saveRulesAndResources"
              >
                <i class="fa-solid fa-check text-caption-11"></i>
                <span>{{ saving ? 'Saving...' : 'Save Access Rules' }}</span>
              </button>
            </div>
          </div>

          <!-- ================= TAB 3: TABLE SETTINGS (REALTIME & BLAMEABLE) ================= -->
          <div v-else-if="activeTab === 'settings'" class="column q-gutter-y-lg">
            <div class="row items-center justify-between q-pb-sm padi-border-b">
              <div>
                <div class="text-subtitle2 text-weight-bolder text-padi-main row items-center q-gutter-x-xs">
                  <i class="fa-solid fa-gear text-amber"></i>
                  <span>Table Settings</span>
                </div>
                <div class="text-padi-muted text-caption-11">
                  Configure realtime SSE broadcasting and blameable tracking for table
                  <span class="font-mono text-weight-bold text-emerald">{{ collection.name }}</span>.
                </div>
              </div>
            </div>

            <!-- Realtime Stream (SSE) Card -->
            <div class="q-pa-md padi-bg-card padi-border q-gutter-y-xs rounded-borders">
              <div class="row items-center justify-between no-wrap">
                <div class="row items-center q-gutter-x-xs">
                  <i class="fa-solid fa-bolt text-emerald text-body2"></i>
                  <span class="text-caption text-weight-bolder text-padi-main">Realtime Stream (SSE)</span>
                  <span
                    :class="settingsForm.realtime ? 'padi-badge-emerald' : 'padi-badge-slate'" class="font-mono text-uppercase badge-mini-6 rounded-borders text-caption-9"
                  >
                    {{ settingsForm.realtime ? 'ON' : 'OFF' }}
                  </span>
                </div>
                <q-toggle v-model="settingsForm.realtime" color="teal-5" />
              </div>
              <div class="text-padi-muted text-caption-11 lh-15">
                Broadcast live create, update, and delete events for table
                <span class="font-mono text-emerald">{{ collection.name }}</span> via
                <code class="text-cyan font-mono">/api/realtime</code>.
              </div>
            </div>

            <!-- Blameable Behaviour Card -->
            <div class="q-pa-md padi-bg-card padi-border q-gutter-y-xs rounded-borders">
              <div class="row items-center justify-between no-wrap">
                <div class="row items-center q-gutter-x-xs">
                  <i class="fa-solid fa-user-shield text-indigo text-body2"></i>
                  <span class="text-caption text-weight-bolder text-padi-main">Blameable Behaviour</span>
                  <span
                    :class="settingsForm.blameable ? 'padi-badge-indigo' : 'padi-badge-slate'" class="font-mono text-uppercase badge-mini-6 rounded-borders text-caption-9"
                  >
                    {{ settingsForm.blameable ? 'ON' : 'OFF' }}
                  </span>
                </div>
                <q-toggle v-model="settingsForm.blameable" color="indigo-4" />
              </div>
              <div class="text-padi-muted text-caption-11 lh-15">
                Automatically populate <code class="font-mono text-cyan">created_by</code> and
                <code class="font-mono text-cyan">updated_by</code> user IDs on record create/update
                mutations. Safely skipped for unauthenticated requests.
              </div>
            </div>

            <div class="row justify-end q-pt-sm padi-border-t">
              <button
                type="button"
                class="padi-btn-emerald"
                :disabled="saving"
                @click="saveRulesAndResources"
              >
                <i class="fa-solid fa-floppy-disk text-caption-11"></i>
                <span>{{ saving ? 'Saving...' : 'Save Table Settings' }}</span>
              </button>
            </div>
          </div>

          <!-- ================= TAB 4+: ENDPOINT GUIDE & CODE SNIPPETS ================= -->
          <div v-else class="column q-gutter-y-lg">
            <div>
              <div class="text-subtitle2 text-weight-bolder text-padi-main">
                {{ currentDoc.title }}
              </div>
              <div class="text-padi-muted text-caption">
                {{ currentDoc.desc }}
              </div>
            </div>

            <!-- Active Rule Bar -->
            <div
              v-if="currentDoc.ruleKey"
              class="row items-center justify-between q-px-md q-py-sm padi-bg-card padi-border rounded-borders"
            >
              <div class="row items-center no-wrap q-gutter-x-sm">
                <span class="text-emerald text-weight-bold text-caption-11">
                  <i class="fa-solid fa-shield-halved q-mr-xs"></i>
                  {{ currentDoc.ruleLabel }}
                </span>
                <code class="padi-badge-emerald font-mono text-caption-11">
                  {{ rulesForm[currentDoc.ruleKey] || 'public' }}
                </code>
              </div>
              <button
                type="button"
                class="text-indigo text-weight-bold cursor-pointer row items-center no-wrap q-gutter-x-xs btn-tab-inline text-caption-11"
                @click="activeTab = 'rules'"
              >
                <span>Edit Rule</span>
                <i class="fa-solid fa-arrow-right text-caption-9"></i>
              </button>
            </div>

            <!-- Method & URL Bar -->
            <div
              class="row items-center justify-between q-pa-sm padi-bg-sub padi-border font-mono rounded-borders border-emerald-glow"
            >
              <div class="row items-center no-wrap q-gutter-x-sm ellipsis">
                <span :class="currentDoc.badgeClass" class="badge-chip-10 rounded-borders text-caption-10">
                  {{ currentDoc.method }}
                </span>
                <span class="text-white text-weight-bold ellipsis text-caption">
                  {{ currentDoc.path }}
                </span>
              </div>
              <div class="row items-center no-wrap q-gutter-x-xs shrink-0">
                <button
                  type="button"
                  class="padi-btn-outline badge-chip-11 rounded-borders text-caption-11"
                  @click="copyText(currentDoc.path)"
                >
                  <i class="fa-regular fa-copy text-caption-10"></i>
                  <span>Copy Path</span>
                </button>
                <button
                  type="button"
                  class="padi-btn-emerald badge-chip-11 rounded-borders text-caption-11"
                  @click="copyText(baseUrl + currentDoc.path)"
                >
                  <i class="fa-solid fa-link text-caption-10"></i>
                  <span>Copy URL</span>
                </button>
              </div>
            </div>

            <!-- 1. Request Code Snippet (JS SDK / JS Fetch / cURL) -->
            <div>
              <div class="row items-center justify-between q-mb-xs">
                <div class="row items-center padi-bg-sub padi-border rounded-borders pad-3 gap-4">
                  <button class="cursor-pointer" :class="snippetMode === mode.id ? 'tab-btn--active-emerald' : 'tab-btn--inactive'" v-for="mode in [ { id: 'sdk', label: 'JS SDK' }, { id: 'js', label: 'JS Fetch' }, { id: 'curl', label: 'cURL' }, ]" :key="mode.id" type="button" @click="snippetMode = mode.id">
                    {{ mode.label }}
                  </button>
                </div>

                <button
                  type="button"
                  class="padi-btn-outline badge-chip-10 rounded-borders text-caption-10"
                  @click="copyText(activeSnippetText)"
                >
                  <i class="fa-regular fa-copy text-caption-9"></i>
                  <span>Copy Snippet</span>
                </button>
              </div>

              <pre
                class="q-pa-md padi-bg-code padi-border font-mono text-emerald overflow-auto q-my-none code-box-260 rounded-borders text-caption-11 lh-15"
              >{{ activeSnippetText }}</pre>
            </div>

            <!-- 2. JSON Response (Padi Framework) -->
            <div>
              <div class="row items-center justify-between q-mb-xs">
                <div class="row items-center q-gutter-x-xs text-cyan text-weight-bolder text-uppercase text-caption-11">
                  <i class="fa-solid fa-code text-caption-10"></i>
                  <span>JSON Response (Padi Framework)</span>
                </div>
                <div class="row items-center q-gutter-x-xs">
                  <span class="font-mono text-padi-muted text-weight-bold text-caption-10">
                    {{ currentDoc.statusCode }}
                  </span>
                  <button
                    type="button"
                    class="padi-btn-outline badge-mini-pad rounded-borders text-caption-10"
                    @click="copyText(currentDoc.responseJson)"
                  >
                    <i class="fa-regular fa-copy text-caption-9"></i>
                    <span>Copy</span>
                  </button>
                </div>
              </div>

              <pre
                class="q-pa-md padi-bg-code padi-border font-mono text-cyan overflow-auto q-my-none code-box-280 rounded-borders text-caption-11 lh-15"
              >{{ currentDoc.responseJson }}</pre>
            </div>
          </div>
        </div>
      </div>

      <!-- ================= DRAWER FOOTER ================= -->
      <div class="row justify-end q-px-lg q-py-sm padi-border-t padi-bg-base no-shrink">
        <button type="button" class="padi-btn-outline" @click="emit('update:modelValue', false)">
          Close
        </button>
      </div>
    </q-card>
  </q-dialog>

  <!-- ================= VISUAL RULE BUILDER & EXPRESSION STUDIO MODAL ================= -->
  <q-dialog v-model="ruleBuilderOpen">
    <q-card class="padi-modal-card column no-wrap rule-builder-card">
      <!-- Header -->
      <div class="row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-base shrink-0">
        <div class="row items-center no-wrap q-gutter-x-sm">
          <div
            class="row items-center justify-center padi-badge-indigo drawer-icon-box rounded-borders"
          >
            <i class="fa-solid fa-wand-magic-sparkles text-subtitle2"></i>
          </div>
          <div>
            <div class="row items-center q-gutter-x-xs">
              <span class="text-subtitle2 text-weight-bolder text-white">
                Visual Rule Builder &amp; Expression Studio
              </span>
              <span class="padi-badge-indigo font-mono">RBAC &amp; ABAC</span>
            </div>
            <div class="text-padi-muted text-caption-11">
              Construct advanced access rules with visual <code>&amp;&amp; (AND)</code>,
              <code>|| (OR)</code>, role checks, and ownership constraints.
            </div>
          </div>
        </div>
        <q-btn flat round dense icon="fa-solid fa-xmark" color="grey-5" v-close-popup />
      </div>

      <!-- Scrollable Body -->
      <q-card-section class="q-gutter-y-md overflow-auto flex-1 q-pa-md">
        <!-- 1. Target Rule Selector & Current Table Info -->
        <div class="row items-center justify-between q-pa-sm padi-bg-sub padi-border rounded-borders">
          <div class="row items-center q-gutter-x-sm">
            <span class="text-caption text-weight-bold text-padi-muted text-uppercase text-caption-11">
              Target Rule:
            </span>
            <button
              type="button"
              class="padi-input font-mono text-weight-bold cursor-pointer row items-center no-wrap justify-between btn-w290 rounded-borders text-caption-11"
            >
              <span class="text-emerald ellipsis">{{ getTargetRuleLabel(rbTargetKey) }}</span>
              <i class="fa-solid fa-chevron-down text-padi-muted q-ml-sm text-caption-10"></i>

              <q-menu
                anchor="bottom left"
                self="top left"
                :offset="[0, 4]"
                class="padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-320 rounded-borders"
              >
                <div class="q-pa-sm w-320">
                  <div class="padi-search-wrap q-mb-xs">
                    <i class="fa-solid fa-magnifying-glass search-icon text-caption-10 text-emerald"></i>
                    <input
                      v-model="targetRuleSearch"
                      type="text"
                      placeholder="Filter target rule..."
                      class="padi-input full-width font-mono input-filter-field rounded-borders text-caption-11"
                    />
                    <i
                      v-if="targetRuleSearch"
                      class="fa-solid fa-xmark cursor-pointer text-padi-muted hover:text-white search-clear-icon text-caption-10"
                      @click="targetRuleSearch = ''"
                    ></i>
                  </div>

                  <div class="q-py-xs q-gutter-y-xs">
                    <div class="row items-center justify-between q-px-sm q-py-xs cursor-pointer transition" :class="rbTargetKey === opt.value ? 'target-chip--active' : 'target-chip--inactive'" v-for="opt in filteredTargetRules" :key="opt.value" v-close-popup @click="rbTargetKey = opt.value; onTargetRuleChange()">
                      <span class="font-mono ellipsis" :class="rbTargetKey === opt.value ? 'text-emerald text-weight-bold' : 'text-padi-main'">
                        {{ opt.label }}
                      </span>
                      <i v-if="rbTargetKey === opt.value" class="fa-solid fa-check text-emerald text-caption-10"></i>
                    </div>
                  </div>
                </div>
              </q-menu>
            </button>
          </div>
          <div class="row items-center q-gutter-x-xs text-padi-muted font-mono text-caption-11">
            <span>Table:</span>
            <span class="padi-badge-emerald font-mono font-bold">{{ collection?.name }}</span>
          </div>
        </div>

        <!-- Contextual Notice for Create Operation -->
        <div
          v-if="rbTargetKey === 'create_rule'"
          class="row items-start no-wrap q-gutter-x-sm q-pa-sm padi-border rounded-borders padi-notice-banner-amber"
        >
          <i class="fa-solid fa-circle-info text-amber q-mt-xs text-subtitle2"></i>
          <div>
            <div class="row items-center q-gutter-x-xs">
              <span class="text-weight-bold text-amber text-caption">Create Operation (POST) Context</span>
              <span class="padi-badge-amber text-caption-9">Context-Aware</span>
            </div>
            <div class="text-padi-muted q-mt-xs text-caption-11 lh-14">
              During record creation, record-level ownership checks (such as <code class="text-amber">created_by = @request.auth.id</code>) are not applicable because the row does not yet exist. Configure authentication (<code class="text-emerald">@request.auth.id != ""</code>) or role clearances (<code class="text-cyan">@request.auth.role = "admin"</code>).
            </div>
          </div>
        </div>

        <!-- 2. Quick Presets Templates (Grid Cards) -->
        <div>
          <div class="row items-center justify-between q-mb-xs">
            <div class="row items-center q-gutter-x-xs text-caption text-weight-bolder text-uppercase text-padi-muted">
              <i class="fa-solid fa-bolt text-amber text-caption-11"></i>
              <span>Popular &amp; Recommended Presets</span>
            </div>
            <span class="text-padi-dim text-caption-10">Click card to auto-populate expression</span>
          </div>

          <div class="row q-col-gutter-sm q-row-gutter-sm">
            <div v-for="p in activePresets" :key="p.id" class="col-12 col-md-4 min-width-0">
              <div class="q-pa-sm padi-preset-card cursor-pointer full-height column no-wrap justify-between" :class="{ 'padi-preset-card--active': isPresetActive(p) }" :title="p.expr" @click="applyPreset(p)">
                <div class="full-width min-width-0">
                  <!-- Header: Title + Tag -->
                  <div class="row items-center justify-between no-wrap q-gutter-x-xs full-width min-width-0">
                    <div class="col row items-center no-wrap q-gutter-x-xs min-width-0 overflow-hidden">
                      <i
                        v-if="isPresetActive(p)"
                        class="fa-solid fa-circle-check text-indigo shrink-0 text-caption-11"
                      ></i>
                      <span class="padi-preset-card__title text-weight-bolder" :class="isPresetActive(p) ? 'text-indigo' : 'text-padi-main'" :title="p.title">
                        {{ p.title }}
                      </span>
                    </div>
                    <span class="shrink-0 padi-preset-tag" :class="'padi-preset-tag--' + p.id">
                      {{ p.tag }}
                    </span>
                  </div>

                  <!-- Description with clean 2-line clamp -->
                  <div
                    class="padi-preset-card__desc text-padi-muted q-mt-xs"
                    :title="p.desc"
                  >
                    {{ p.desc }}
                  </div>
                </div>

                <!-- Monospace Expression with clean ellipsis -->
                <div class="q-pt-xs q-mt-xs padi-border-t font-mono padi-preset-card__expr" :class="isPresetActive(p) ? 'text-indigo text-weight-bold' : 'text-padi-muted'">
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
              <i class="fa-solid fa-layer-group text-indigo text-caption"></i>
              <span class="text-caption text-weight-bolder text-uppercase text-padi-main tracking-wide">
                Logical Conditions (Visual Rules)
              </span>
              <span class="text-padi-dim text-caption text-caption-10">Combine using AND / OR</span>
            </div>
            <button
              type="button"
              class="padi-btn-indigo btn-pad-12 rounded-borders text-caption-11"
              @click="addRuleConditionRow"
            >
              <i class="fa-solid fa-plus q-mr-xs text-caption-10"></i>
              <span>Add Condition</span>
            </button>
          </div>

          <!-- Conditions List -->
          <div class="q-gutter-y-xs q-pt-xs">
            <div class="row items-center q-gutter-x-xs q-pa-xs padi-border" :class="cond.inGroup ? 'cond-row--grouped' : 'cond-row--default'" v-for="(cond, idx) in rbConditions" :key="idx">
              <!-- Connector or WHERE -->
              <div v-if="idx === 0" class="shrink-0 text-center w-68">
                <span
                  class="font-mono text-weight-bold block q-py-xs badge-label-lead rounded-borders text-caption-10"
                >
                  WHERE
                </span>
              </div>
              <div v-else class="shrink-0 w-78">
                <button
                  type="button"
                  class="padi-input full-width font-mono text-weight-bold cursor-pointer row items-center justify-between no-wrap btn-pad-8 rounded-borders text-caption-10"
                >
                  <span class="text-emerald">{{ cond.connector }}</span>
                  <i class="fa-solid fa-chevron-down text-padi-muted text-caption-8"></i>

                  <q-menu
                    anchor="bottom left"
                    self="top left"
                    :offset="[0, 4]"
                    class="padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-100 rounded-borders"
                  >
                    <div class="q-pa-xs">
                      <div class="row items-center justify-between q-px-sm q-py-xs cursor-pointer transition" :class="cond.connector === c ? 'connector-chip--active' : 'connector-chip--inactive'" v-for="c in ['AND', 'OR']" :key="c" v-close-popup @click="cond.connector = c; recomputeFromConditions()">
                        <span class="font-mono text-weight-bold" :class="cond.connector === c ? 'text-emerald' : 'text-padi-main'">
                          {{ c }}
                        </span>
                        <i v-if="cond.connector === c" class="fa-solid fa-check text-emerald text-caption-9"></i>
                      </div>
                    </div>
                  </q-menu>
                </button>
              </div>

              <!-- Field Input with Quasar Dropdown & Search -->
              <div class="col min-width-0 relative-position">
                <div class="row items-center relative-position">
                  <input
                    v-model="cond.field"
                    type="text"
                    autocomplete="off"
                    class="padi-input full-width font-mono input-search-custom rounded-borders text-caption-11"
                    placeholder="Field or @request..."
                    @input="recomputeFromConditions"
                  />
                  <i
                    class="fa-solid fa-chevron-down absolute-right cursor-pointer text-padi-muted hover:text-emerald q-mr-sm search-icon-fixed text-caption-9"
                  >
                    <q-menu
                      anchor="bottom left"
                      self="top left"
                      :offset="[0, 4]"
                      class="padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-290 max-h-250 rounded-borders"
                    >
                      <div class="q-pa-sm w-290">
                        <div class="padi-search-wrap q-mb-xs">
                          <i
                            class="fa-solid fa-magnifying-glass search-icon text-caption-10 text-emerald"
                          ></i>
                          <input
                            v-model="fieldSearchQueries[idx]"
                            type="text"
                            placeholder="Search field or variable..."
                            class="padi-input full-width font-mono input-filter-field rounded-borders text-caption-11"
                          />
                        </div>

                        <div class="q-py-xs q-gutter-y-xs overflow-auto max-h-180">
                          <div
                            v-for="f in getFilteredFieldOptions(idx)"
                            :key="f"
                            class="row items-center justify-between q-px-sm q-py-xs cursor-pointer transition"
                            :class="cond.field === f ? 'field-chip--active' : 'field-chip--inactive'"
                            v-close-popup
                            @click="cond.field = f; recomputeFromConditions()"
                          >
                            <div class="row items-center q-gutter-x-xs">
                              <i
                                :class="
                                  f.startsWith('@request')
                                    ? 'fa-solid fa-shield-halved text-cyan'
                                    : 'fa-solid fa-table-cells text-emerald'
                                "
                                class="text-caption-9"
                              ></i>
                              <span class="font-mono text-padi-main">{{ f }}</span>
                            </div>
                            <i v-if="cond.field === f" class="fa-solid fa-check text-emerald text-caption-9"></i>
                          </div>
                        </div>
                      </div>
                    </q-menu>
                  </i>
                </div>
              </div>

              <!-- Operator Select with Quasar Dropdown -->
              <div class="shrink-0 w-145">
                <button
                  type="button"
                  class="padi-input full-width font-mono cursor-pointer row items-center justify-between no-wrap input-filter-field rounded-borders text-caption-11"
                >
                  <span class="ellipsis text-padi-main">{{ getOperatorLabel(cond.op) }}</span>
                  <i class="fa-solid fa-chevron-down text-padi-muted q-ml-xs text-caption-9"></i>

                  <q-menu
                    anchor="bottom left"
                    self="top left"
                    :offset="[0, 4]"
                    class="padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-170 rounded-borders"
                  >
                    <div class="q-pa-xs">
                      <div class="row items-center justify-between q-px-sm q-py-xs cursor-pointer transition" :class="cond.op === op.value ? 'op-chip--active' : 'op-chip--inactive'" v-for="op in operatorOptions" :key="op.value" v-close-popup @click="cond.op = op.value; recomputeFromConditions()">
                        <span class="font-mono" :class="cond.op === op.value ? 'text-emerald text-weight-bold' : 'text-padi-main'">
                          {{ op.label }}
                        </span>
                        <i v-if="cond.op === op.value" class="fa-solid fa-check text-emerald text-caption-9"></i>
                      </div>
                    </div>
                  </q-menu>
                </button>
              </div>

              <!-- Value Input -->
              <div class="col min-width-0">
                <input
                  v-model="cond.val"
                  type="text"
                  class="padi-input full-width font-mono input-filter-field rounded-borders text-caption-11"
                  placeholder='@request.auth.id or "value"'
                  @input="recomputeFromConditions"
                />
              </div>

              <!-- ( ) Parenthesis Toggle Button -->
              <button class="cursor-pointer font-bold text-caption shrink-0" :class="cond.inGroup ? 'group-btn--active' : 'group-btn--inactive'" type="button" title="Group with parentheses ( ... )" @click="toggleConditionGroup(idx)">
                ( )
              </button>

              <!-- Delete Condition Button -->
              <button
                type="button"
                class="cursor-pointer shrink-0 text-padi-muted hover:text-rose btn-icon-30"
                title="Remove condition"
                @click="removeRuleConditionRow(idx)"
              >
                <i class="fa-solid fa-trash-can text-caption-11"></i>
              </button>
            </div>
          </div>
        </div>

        <!-- 4. Generated Expression Preview -->
        <div class="q-pa-md padi-bg-code padi-border q-gutter-y-xs rounded-borders">
          <div class="row items-center justify-between q-pb-xs padi-border-b">
            <div class="row items-center q-gutter-x-xs">
              <span
                class="dot-emerald-7 inline-block"
              ></span>
              <span class="text-caption text-weight-bolder text-uppercase text-padi-main tracking-wide">
                Generated Rule Expression
              </span>
            </div>
            <button
              type="button"
              class="padi-btn-outline badge-chip-10 rounded-borders text-caption-10"
              @click="copyRuleBuilderExpr"
            >
              <i class="fa-regular fa-copy q-mr-xs text-caption-9"></i>
              <span>Copy</span>
            </button>
          </div>

          <input
            v-model="rbExpression"
            type="text"
            class="padi-input full-width font-mono text-emerald input-filter-field rounded-borders text-caption"
            placeholder='e.g. (@request.auth.role = "user" && user_id = @request.auth.id) || @request.auth.role = "admin"'
          />
          <div class="text-padi-muted text-caption-10">
            You can edit the raw expression above directly or let the visual builder generate it.
          </div>
        </div>

        <!-- 5. Live Simulator -->
        <div class="q-gutter-y-xs">
          <div class="row items-center justify-between">
            <div class="row items-center q-gutter-x-xs">
              <i class="fa-solid fa-flask-vial text-teal text-caption-11"></i>
              <span class="text-caption text-weight-bolder text-uppercase text-padi-main tracking-wide">
                Live Access Simulator (Test Permissions)
              </span>
            </div>
            <span class="text-padi-dim text-caption-10">Real-time evaluation across common personas</span>
          </div>

          <div class="row q-col-gutter-xs q-row-gutter-xs">
            <div v-for="sim in simulationResults" :key="sim.name" class="col-12 col-sm-6 col-md-3">
              <div class="padi-sim-card" :class="{ 'padi-sim-card--allowed': sim.allowed }">
                <div class="row items-center justify-between no-wrap">
                  <div class="row items-center no-wrap q-gutter-x-xs ellipsis">
                    <i :class="[sim.icon, sim.allowed ? 'text-emerald' : 'text-padi-muted']" class="text-caption-11"></i>
                    <span class="padi-sim-card__name ellipsis">
                      {{ sim.name }}
                    </span>
                  </div>
                  <span class="padi-sim-badge" :class="{ 'padi-sim-badge--allowed': sim.allowed }">
                    {{ sim.allowed ? 'ALLOWED' : 'DENIED' }}
                  </span>
                </div>

                <div class="padi-sim-card__desc ellipsis">
                  {{ sim.desc }}
                </div>

                <div class="font-mono text-weight-bold ellipsis text-caption-9" :class="sim.allowed ? 'text-emerald' : 'text-negative'">
                  {{ sim.allowed ? '✓ ' + sim.reason : '✕ ' + sim.reason }}
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- End of Conditions -->
      </q-card-section>

      <!-- Footer Actions -->
      <div class="row items-center justify-between q-px-lg q-py-sm padi-border-t padi-bg-base shrink-0">
        <button
          type="button"
          class="padi-btn-outline btn-pad-14 rounded-borders text-caption-11"
          @click="resetRuleBuilder"
        >
          <i class="fa-solid fa-rotate-left q-mr-xs text-caption-10"></i>
          <span>Reset</span>
        </button>
        <div class="row items-center q-gutter-x-sm">
          <button
            type="button"
            class="padi-btn-outline btn-pad-14 rounded-borders text-caption-11"
            @click="ruleBuilderOpen = false"
          >
            Cancel
          </button>
          <button
            type="button"
            class="padi-btn-indigo btn-pad-18 rounded-borders text-caption-11"
            @click="applyRuleBuilder"
          >
            <i class="fa-solid fa-check q-mr-xs text-caption-11"></i>
            <span>Apply Rule to Input</span>
          </button>
        </div>
      </div>
    </q-card>
  </q-dialog>

  <ApiExportModal v-model="showExportModal" initial-scope="all" :active-collection="collection" />
</template>

<script setup>
import { ref, computed, watch, nextTick } from 'vue'
import { useQuasar, copyToClipboard } from 'quasar'
import { useCollectionsStore } from '../stores/collections'
import ApiExportModal from './ApiExportModal.vue'
import { exportApiCollection, fetchAllExportData } from '../utils/apiExporter'
import { apiFetch } from '../utils/api'
import { evaluateRuleSafely } from '../utils/ruleEvaluator'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  initialTab: { type: String, default: 'list' },
})

const emit = defineEmits(['update:modelValue'])

const $q = useQuasar()
const collectionsStore = useCollectionsStore()

const activeTab = ref(props.initialTab || 'list')
const snippetMode = ref('sdk')
const saving = ref(false)
const showExportModal = ref(false)

const availableRoles = ref(['admin', 'user', 'editor', 'staff', 'manager'])
const customRoleInputs = ref({})
const roleSearchQuery = ref('')

async function fetchAvailableRoles() {
  try {
    const res = await apiFetch('/api/settings')
    if (res && Array.isArray(res.roles) && res.roles.length > 0) {
      availableRoles.value = Array.from(
        new Set(res.roles.map((r) => String(r).trim().toLowerCase()).filter(Boolean))
      )
    }
  } catch {
    // Keep current fallback roles
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      fetchAvailableRoles()
    }
  }
)

const filteredRoles = computed(() => {
  const q = roleSearchQuery.value.trim().toLowerCase()
  if (!q) return availableRoles.value
  return availableRoles.value.filter((r) => r.toLowerCase().includes(q))
})

async function addCustomRole(ruleKey) {
  const val = (customRoleInputs.value[ruleKey] || '').trim().toLowerCase().replace(/[^a-z0-9_-]/g, '_')
  if (!val) return
  if (!availableRoles.value.includes(val)) {
    availableRoles.value.push(val)
    try {
      const current = await apiFetch('/api/settings')
      await apiFetch('/api/settings', {
        method: 'POST',
        body: JSON.stringify({
          ...current,
          roles: [...availableRoles.value],
        }),
      })
    } catch (e) {
      console.warn('Could not persist new role to settings:', e)
    }
  }
  toggleRoleInRule(ruleKey, val)
  customRoleInputs.value[ruleKey] = ''
}

// Visual Rule Builder state
const ruleBuilderOpen = ref(false)
const rbTargetKey = ref('update_rule')
const rbExpression = ref('')

const targetRuleSearch = ref('')
const targetRuleOptions = [
  { value: 'list_rule', label: '1. List Records (GET /api/...)', badge: 'GET' },
  { value: 'all_rule', label: '2. All Records (GET /api/.../all)', badge: 'GET' },
  { value: 'view_rule', label: '3. View Single (GET /api/.../:id)', badge: 'GET' },
  { value: 'create_rule', label: '4. Create Record (POST /api/...)', badge: 'POST' },
  { value: 'update_rule', label: '5. Update Record (PATCH /api/.../:id)', badge: 'PATCH' },
  { value: 'delete_rule', label: '6. Delete Record (DELETE /api/.../:id)', badge: 'DELETE' },
  { value: 'apply_all_write', label: '⚡ All Write Operations (Create, Update, Delete)', badge: 'BULK' },
  { value: 'apply_all_rules', label: '🌐 All Collection Rules (List, View, Write)', badge: 'ALL' },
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

const fieldSearchQueries = ref({})

function getFilteredFieldOptions(idx) {
  const q = (fieldSearchQueries.value[idx] || '').trim().toLowerCase()
  if (!q) return ruleFieldOptions.value
  return ruleFieldOptions.value.filter((f) => f.toLowerCase().includes(q))
}

const collection = computed(() => collectionsStore.activeCollection)
const baseUrl = window.location.origin

const isAuthCollection = computed(() => {
  return (
    collection.value?.collection_type === 'auth' ||
    collection.value?.type === 'auth' ||
    collection.value?.name === 'users'
  )
})

const endpointTabs = [
  { id: 'list', label: 'GET List', icon: 'fa-solid fa-list', color: 'text-padi-muted' },
  { id: 'all', label: 'GET All', icon: 'fa-solid fa-database', color: 'text-padi-muted' },
  { id: 'view', label: 'GET Single', icon: 'fa-solid fa-eye', color: 'text-padi-muted' },
  { id: 'create', label: 'POST Create', icon: 'fa-solid fa-plus', color: 'text-padi-muted' },
  { id: 'update', label: 'PATCH Update', icon: 'fa-solid fa-pen', color: 'text-padi-muted' },
  { id: 'delete', label: 'DELETE Remove', icon: 'fa-solid fa-trash', color: 'text-padi-muted' },
  { id: 'realtime', label: 'SSE Realtime', icon: 'fa-solid fa-bolt', color: 'text-padi-muted' },
]

const authTabs = [
  { id: 'auth', label: 'Auth (Login)', icon: 'fa-solid fa-right-to-bracket' },
  { id: 'register', label: 'Register', icon: 'fa-solid fa-user-plus' },
  { id: 'forgot', label: 'Forgot Pw', icon: 'fa-solid fa-key' },
  { id: 'reset', label: 'Reset Pw', icon: 'fa-solid fa-unlock' },
  { id: 'change_pw', label: 'Change Pw', icon: 'fa-solid fa-lock' },
  { id: 'me', label: 'Profile (/me)', icon: 'fa-solid fa-user-circle' },
]

// Access Rules state
const rulesForm = ref({
  list_rule: 'public',
  all_rule: 'public',
  view_rule: 'public',
  create_rule: '@request.auth.id != ""',
  update_rule: '@request.auth.id != ""',
  delete_rule: '@request.auth.id != ""',
})

// Table Settings state
const settingsForm = ref({
  realtime: true,
  blameable: true,
})

// Resource Projections state
const resourceFields = ref([])
const relMode = ref('all')
const customRelations = ref([])
const relationCustomFields = ref({})
const resourcePreviewMode = ref('single')

const SENSITIVE_COLUMNS = new Set([
  'password',
  'password_hash',
  'passwordhash',
  'tokenkey',
  'token_key',
  'remember_token',
  'reset_token',
])

function isSensitiveColumn(colName) {
  return SENSITIVE_COLUMNS.has(String(colName || '').trim().toLowerCase())
}

const allColumnNames = computed(() => {
  if (!collection.value) return ['id']
  const schemaCols = (collection.value.schema || []).map((f) => f.name)
  const set = new Set(['id', ...schemaCols, 'created_at', 'updated_at'])
  return Array.from(set).filter((c) => !isSensitiveColumn(c))
})

const detectedRelations = computed(() => {
  if (!collection.value) return []
  const rels = []
  const tableSet = new Set(allTableNames.value.map((t) => String(t).toLowerCase()))
  ;(collection.value.schema || []).forEach((f) => {
    if (!f?.name) return
    const fType = String(f.type || f.field_type || '').toLowerCase()
    const relName = f.name.replace(/_id$/, '')
    if (fType === 'relation') {
      rels.push(relName)
      return
    }
    if (f.name.endsWith('_id')) {
      const base = relName.toLowerCase()
      const hasTargetTable =
        tableSet.has(base) ||
        tableSet.has(`${base}s`) ||
        tableSet.has(`${base}es`) ||
        (base.endsWith('y') && tableSet.has(`${base.slice(0, -1)}ies`))
      if (hasTargetTable) {
        rels.push(relName)
      }
    }
  })
  return rels
})

const remainingRelations = computed(() => {
  return detectedRelations.value.filter((r) => !customRelations.value.includes(r))
})

const allAvailableRelations = computed(() => {
  return Array.from(new Set([...detectedRelations.value, ...customRelations.value]))
})

watch(
  () => [props.modelValue, props.initialTab, collection.value],
  ([open, tab, col], oldValues) => {
    const [oldOpen, oldTab] = oldValues || []
    if (open && (!oldOpen || tab !== oldTab)) {
      activeTab.value = tab || 'resources'
    }
    if (col) {
      settingsForm.value = {
        realtime: col.realtime !== false,
        blameable: col.blameable !== false,
      }
      rulesForm.value = {
        list_rule: col.listRule || col.list_rule || 'public',
        all_rule: col.allRule || col.all_rule || col.listRule || col.list_rule || 'public',
        view_rule: col.viewRule || col.view_rule || 'public',
        create_rule: col.createRule || col.create_rule || '@request.auth.id != ""',
        update_rule: col.updateRule || col.update_rule || '@request.auth.id != ""',
        delete_rule: col.deleteRule || col.delete_rule || '@request.auth.id != ""',
      }
      if (Array.isArray(col.resourceFields) && col.resourceFields.length > 0) {
        const safeFields = col.resourceFields.filter((c) => !isSensitiveColumn(c))
        resourceFields.value = safeFields.length > 0 ? safeFields : [...allColumnNames.value]
      } else {
        resourceFields.value = [...allColumnNames.value]
      }

      if (Array.isArray(col.resourceRelations)) {
        if (col.resourceRelations.length === 0 || col.resourceRelations.includes('none')) {
          relMode.value = 'disabled'
          customRelations.value = []
        } else if (col.resourceRelations.includes('*')) {
          relMode.value = 'all'
          customRelations.value = [...detectedRelations.value]
        } else {
          relMode.value = 'custom'
          customRelations.value = [...col.resourceRelations]
        }
      } else {
        relMode.value = detectedRelations.value.length > 0 ? 'all' : 'disabled'
        customRelations.value = [...detectedRelations.value]
      }

      const rawRelFields = col.relationFields || col.relation_fields || col.resourceRelationFields
      if (rawRelFields) {
        const sanitized = {}
        for (const [k, cols] of Object.entries(rawRelFields)) {
          if (Array.isArray(cols)) {
            sanitized[k] = cols.filter((c) => !isSensitiveColumn(c))
          }
        }
        relationCustomFields.value = sanitized
      } else {
        relationCustomFields.value = {}
      }
    }
  },
  { immediate: true }
)

const ruleConfigs = computed(() => {
  const cName = collection.value?.name || 'table'
  return [
    {
      key: 'list_rule',
      label: '1. List Records (GET List - Paginated)',
      desc: `Who is allowed to list & search paginated records from /api/${cName}?`,
      endpoint: `/api/${cName}`,
    },
    {
      key: 'all_rule',
      label: '2. All Records (GET All - Unpaginated)',
      desc: `Who is allowed to fetch all records without pagination from /api/${cName}/all?`,
      endpoint: `/api/${cName}/all`,
    },
    {
      key: 'view_rule',
      label: '3. View Single Record (GET Single)',
      desc: `Who is allowed to view single record detail from /api/${cName}/:id?`,
      endpoint: `/api/${cName}/:id`,
    },
    {
      key: 'create_rule',
      label: '4. Create New Record (POST Create)',
      desc: `Who is allowed to insert new records into /api/${cName}?`,
      endpoint: `/api/${cName}`,
    },
    {
      key: 'update_rule',
      label: '5. Update Record (PATCH Update)',
      desc: `Who is allowed to modify existing records in /api/${cName}/:id?`,
      endpoint: `/api/${cName}/:id`,
    },
    {
      key: 'delete_rule',
      label: '6. Delete Record (DELETE Remove)',
      desc: `Who is allowed to delete records from /api/${cName}/:id?`,
      endpoint: `/api/${cName}/:id`,
    },
  ]
})

const ownerColumnName = computed(() => {
  const col = collection.value
  if (!col) return 'created_by'
  const schema = (col.schema || []).map((f) => (f.name || '').toLowerCase())
  if (schema.includes('user_id')) return 'user_id'
  if (schema.includes('owner_id')) return 'owner_id'
  if (schema.includes('author_id')) return 'author_id'
  if (schema.includes('created_by')) return 'created_by'
  if (col.type === 'auth' || col.collection_type === 'auth' || col.name === 'users') {
    return 'id'
  }
  return 'user_id'
})

const ruleFieldOptions = computed(() => {
  const col = collection.value
  const tableCols = (col?.schema || []).map((f) => f.name).filter(Boolean)
  const list = [
    '@request.auth.role',
    '@request.auth.id',
    ownerColumnName.value,
    ...tableCols.filter((c) => c !== ownerColumnName.value && c !== 'id'),
  ]
  return Array.from(new Set(list))
})

const activePresets = computed(() => {
  const isCreate = rbTargetKey.value === 'create_rule'
  const ownerCol = ownerColumnName.value
  if (isCreate) {
    return [
      {
        id: 'create_require_auth',
        title: 'All Authenticated Users',
        tag: 'Require Login',
        border: 'rgba(6, 182, 212, 0.4)',
        color: '#67e8f9',
        bg: 'rgba(6, 182, 212, 0.1)',
        desc: 'Any signed-in user with valid JWT. Auto-stamps creator.',
        expr: '@request.auth.id != ""',
      },
      {
        id: 'create_roles_only',
        title: 'Authorized Roles Only',
        tag: 'Role Clearance',
        border: 'rgba(99, 102, 241, 0.4)',
        color: '#a5b4fc',
        bg: 'rgba(99, 102, 241, 0.1)',
        desc: 'Restricted strictly to users with admin or staff roles.',
        expr: '@request.auth.role = "admin" || @request.auth.role = "staff"',
      },
      {
        id: 'create_public',
        title: 'Public Access (Open)',
        tag: 'Public',
        border: 'rgba(255, 255, 255, 0.2)',
        color: '#f8fafc',
        bg: 'rgba(255, 255, 255, 0.06)',
        desc: 'Anyone, including anonymous visitors without authentication.',
        expr: 'public',
      },
      {
        id: 'create_admin_only',
        title: 'Locked (Admin Only)',
        tag: 'Admin Only',
        border: 'rgba(244, 63, 94, 0.4)',
        color: '#fda4af',
        bg: 'rgba(244, 63, 94, 0.1)',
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
      border: 'rgba(99, 102, 241, 0.4)',
      color: '#a5b4fc',
      bg: 'rgba(99, 102, 241, 0.1)',
      desc: 'Users view & edit own records. Admins have full access.',
      expr: `(@request.auth.role = "user" && ${ownerCol} = @request.auth.id) || @request.auth.role = "admin"`,
    },
    {
      id: 'owner_or_admin',
      title: 'Record Owner OR Admin',
      tag: 'Ownership + Role',
      border: 'rgba(16, 185, 129, 0.4)',
      color: '#6ee7b7',
      bg: 'rgba(16, 185, 129, 0.1)',
      desc: `Record creator (${ownerCol}) or any user with role admin/staff.`,
      expr: `${ownerCol} = @request.auth.id || @request.auth.role = "admin"`,
    },
    {
      id: 'owner_creator_only',
      title: 'Owner / Creator Only',
      tag: 'Own Create',
      border: 'rgba(245, 158, 11, 0.4)',
      color: '#fcd34d',
      bg: 'rgba(245, 158, 11, 0.1)',
      desc: `Restricted strictly to the record creator (${ownerCol}).`,
      expr: `${ownerCol} = @request.auth.id`,
    },
    {
      id: 'require_auth',
      title: 'All Authenticated Users',
      tag: 'Require Login',
      border: 'rgba(6, 182, 212, 0.4)',
      color: '#67e8f9',
      bg: 'rgba(6, 182, 212, 0.1)',
      desc: 'Any signed-in user with a valid JWT authentication token.',
      expr: '@request.auth.id != ""',
    },
    {
      id: 'public_open',
      title: 'Public Access (Open)',
      tag: 'Public',
      border: 'rgba(255, 255, 255, 0.2)',
      color: '#f8fafc',
      bg: 'rgba(255, 255, 255, 0.06)',
      desc: 'Anyone, including anonymous visitors without authentication.',
      expr: 'public',
    },
    {
      id: 'admin_only',
      title: 'Locked (Admin Only)',
      tag: 'Admin Only',
      border: 'rgba(244, 63, 94, 0.4)',
      color: '#fda4af',
      bg: 'rgba(244, 63, 94, 0.1)',
      desc: 'Restricted strictly to system administrators.',
      expr: 'admin',
    },
  ]
})

const rbConditions = ref([])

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
      list.push({ connector: 'AND', field: ownerColumnName.value, op: '=', val: '@request.auth.id', inGroup: true })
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
      let connector = orIdx === 0 && andIdx === 0 ? 'AND' : andIdx > 0 ? 'AND' : 'OR'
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

  let groups = []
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
  const isCreate = rbTargetKey.value === 'create_rule'

  rbConditions.value.push({
    connector: isFirst ? 'AND' : 'OR',
    field: isCreate ? '@request.auth.role' : ownerColumnName.value,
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
    const current = rulesForm.value[rbTargetKey.value]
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

const selectedPresetId = ref('')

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

function openRuleBuilder(ruleKey = 'update_rule') {
  rbTargetKey.value = ruleKey
  const currentVal = rulesForm.value[ruleKey] || (ruleKey === 'create_rule' ? '@request.auth.id != ""' : 'public')
  rbExpression.value = currentVal
  selectedPresetId.value = ''
  parseExpressionIntoConditions(currentVal)
  ruleBuilderOpen.value = true
}

async function copyRuleBuilderExpr() {
  if (rbExpression.value) {
    await copyToClipboard(rbExpression.value)
    $q.notify({ type: 'positive', message: 'Rule expression copied!' })
  }
}

function resetRuleBuilder() {
  const isCreate = rbTargetKey.value === 'create_rule'
  const def = isCreate
    ? '@request.auth.id != ""'
    : `(@request.auth.role = "user" && ${ownerColumnName.value} = @request.auth.id) || @request.auth.role = "admin"`
  selectedPresetId.value = ''
  rbExpression.value = def
  parseExpressionIntoConditions(def)
}

function applyRuleBuilder() {
  const expr = rbExpression.value.trim() || 'public'
  if (rbTargetKey.value === 'apply_all_write') {
    rulesForm.value.create_rule = expr
    rulesForm.value.update_rule = expr
    rulesForm.value.delete_rule = expr
    $q.notify({ type: 'positive', message: 'Rule applied to all write operations' })
  } else if (rbTargetKey.value === 'apply_all_rules') {
    rulesForm.value.list_rule = expr
    rulesForm.value.all_rule = expr
    rulesForm.value.view_rule = expr
    rulesForm.value.create_rule = expr
    rulesForm.value.update_rule = expr
    rulesForm.value.delete_rule = expr
    $q.notify({ type: 'positive', message: 'Rule applied to all collection rules' })
  } else {
    rulesForm.value[rbTargetKey.value] = expr
    $q.notify({ type: 'positive', message: 'Rule applied!' })
  }
  ruleBuilderOpen.value = false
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
  } catch (e) {
    // Fallback
  }

  return { allowed: persona.is_owner, reason: persona.is_owner ? 'Record Owner' : 'Not Record Owner' }
}

const simulationResults = computed(() => {
  const expr = rbExpression.value.trim()
  const owner = ownerColumnName.value
  return simulatorPersonas.map((p) => {
    const sim = evaluateRulePersona(expr, p, owner)
    return {
      ...p,
      allowed: sim.allowed,
      reason: sim.reason,
    }
  })
})

function isRoleSelected(ruleKey, roleName) {
  const val = rulesForm.value[ruleKey] || ''
  return val.includes(`"${roleName}"`) || val.includes(`'${roleName}'`)
}

function toggleRoleInRule(ruleKey, roleName) {
  const current = rulesForm.value[ruleKey] || ''
  const token = `@request.auth.role = "${roleName}"`
  if (current.includes(token)) {
    rulesForm.value[ruleKey] = current
      .replace(new RegExp(`\\s*\\|\\|\\s*${token}`, 'g'), '')
      .replace(new RegExp(`${token}\\s*\\|\\|\\s*`, 'g'), '')
      .replace(token, '')
      .trim() || 'public'
  } else if (!current || current === 'public') {
    rulesForm.value[ruleKey] = token
  } else {
    rulesForm.value[ruleKey] = `${current} || ${token}`
  }
}

function selectAllResourceCols() {
  resourceFields.value = [...allColumnNames.value]
}

function selectSafeResourceCols() {
  resourceFields.value = allColumnNames.value.filter(
    (c) => !isSensitiveColumn(c) && !['token', 'secret'].includes(String(c).toLowerCase())
  )
}

function toggleResourceCol(colName) {
  const idx = resourceFields.value.indexOf(colName)
  if (idx >= 0) {
    if (resourceFields.value.length > 1) resourceFields.value.splice(idx, 1)
  } else {
    resourceFields.value.push(colName)
  }
}

const allTableNames = computed(() => {
  return (collectionsStore.collections || [])
    .map((c) => c.name)
    .filter((n) => n !== collection.value?.name)
})

function findTargetCollectionForRelation(relName) {
  if (!relName) return null
  const name = relName.toLowerCase()
  const allCols = collectionsStore.collections || []
  let target = allCols.find((c) => c && c.name && c.name.toLowerCase() === name)
  if (target) return target
  target = allCols.find((c) => c && c.name && c.name.toLowerCase() === name + 's')
  if (target) return target
  if (name.endsWith('y')) {
    target = allCols.find((c) => c && c.name && c.name.toLowerCase() === name.slice(0, -1) + 'ies')
    if (target) return target
  }
  if (name.endsWith('s')) {
    target = allCols.find((c) => c && c.name && c.name.toLowerCase() === name.slice(0, -1))
    if (target) return target
  }
  return null
}

function getRelationAvailableColumns(relName) {
  const targetCol = findTargetCollectionForRelation(relName)
  if (targetCol) {
    const schemaCols = (targetCol.schema || []).map((f) => f.name).filter(Boolean)
    const set = new Set(['id', ...schemaCols, 'created_at'])
    return Array.from(set).filter((c) => !isSensitiveColumn(c))
  }
  if (relName === 'user' || relName === 'users') {
    return ['id', 'username', 'email', 'name', 'avatar', 'role', 'status', 'created_at']
  }
  if (relName === 'chapter' || relName === 'chapters') {
    return ['id', 'title', 'slug', 'chapter_number', 'content', 'created_at']
  }
  return ['id', 'name', 'title', 'description', 'status', 'created_at']
}

function getDefaultRelationColumns(relName) {
  const avail = getRelationAvailableColumns(relName)
  const def = ['id']
  const second = avail.find((c) => ['name', 'title', 'username', 'email', 'slug'].includes(c)) || avail[1]
  if (second && second !== 'id') def.push(second)
  return def
}

function getActiveFieldsForRelation(rel) {
  if (relationCustomFields.value[rel] && relationCustomFields.value[rel].length > 0) {
    return relationCustomFields.value[rel]
  }
  return getDefaultRelationColumns(rel)
}

function toggleRelationField(rel, colName) {
  if (!relationCustomFields.value[rel]) {
    relationCustomFields.value[rel] = [...getDefaultRelationColumns(rel)]
  }
  const list = relationCustomFields.value[rel]
  const idx = list.indexOf(colName)
  if (idx >= 0) {
    if (list.length > 1) {
      list.splice(idx, 1)
    }
  } else {
    list.push(colName)
  }
}

function selectAllRelationFields(rel) {
  relationCustomFields.value[rel] = [...getRelationAvailableColumns(rel)]
}

function resetRelationFieldsDefault(rel) {
  relationCustomFields.value[rel] = [...getDefaultRelationColumns(rel)]
}

function setRelationMode(mode) {
  relMode.value = mode
  if (mode === 'custom' && customRelations.value.length === 0) {
    customRelations.value =
      detectedRelations.value.length > 0
        ? [...detectedRelations.value]
        : allTableNames.value.includes('users')
          ? ['user']
          : []
  }
}

function removeCustomRelation(rel) {
  const idx = customRelations.value.indexOf(rel)
  if (idx >= 0) {
    customRelations.value.splice(idx, 1)
  }
  delete relationCustomFields.value[rel]
}

function toggleCustomRelation(rel) {
  const idx = customRelations.value.indexOf(rel)
  if (idx >= 0) customRelations.value.splice(idx, 1)
  else customRelations.value.push(rel)
}

const sampleRecordObject = computed(() => {
  const rec = {}
  resourceFields.value.forEach((f) => {
    if (f === 'id') rec.id = 1
    else if (f === 'email') rec.email = 'alina@example.com'
    else if (f === 'username') rec.username = 'alina'
    else if (f.endsWith('_id')) rec[f] = 4
    else if (f === 'created_at' || f === 'updated_at') rec[f] = '2026-11-14 20:00:00'
    else rec[f] = `sample_${f}`
  })

  const isAll = relMode.value === 'all'
  const isCustom = relMode.value === 'custom'

  const activeRels = isAll
    ? detectedRelations.value
    : isCustom
      ? customRelations.value
      : []

  activeRels.forEach((rel) => {
    // Mode All Relations: always use app default columns (e.g. id, display name/title/username)
    // Mode Custom Relations: use custom column configurations from user (relationCustomFields)
    const fields = isAll ? getDefaultRelationColumns(rel) : getActiveFieldsForRelation(rel)
    const relObj = {}
    fields.forEach((f) => {
      if (f === 'id') {
        relObj.id = rel === 'user' || rel === 'users' ? 4 : rel === 'chapter' ? 486 : 101
      } else if (f === 'username') {
        relObj.username = 'alina'
      } else if (f === 'email') {
        relObj.email = 'alina@example.com'
      } else if (f === 'name' || f === 'nama') {
        relObj[f] = 'Alina Rose'
      } else if (f === 'title' || f === 'judul') {
        relObj[f] = rel === 'chapter' ? 'Bab 1: 18:47' : `Sample ${rel} Title`
      } else if (f === 'slug') {
        relObj.slug = 'sample-slug-1'
      } else if (f === 'created_at' || f === 'updated_at') {
        relObj[f] = '2026-11-14 20:00:00'
      } else {
        relObj[f] = `sample_${f}`
      }
    })
    rec[rel] = relObj
  })

  return rec
})

const resourceJsonPreview = computed(() => {
  if (resourcePreviewMode.value === 'list') {
    return JSON.stringify(
      {
        message: 'Success',
        success: true,
        item: [sampleRecordObject.value],
        meta: {
          current_page: 1,
          per_page: 30,
          total: 1,
          last_page: 1,
        },
      },
      null,
      2
    )
  }
  return JSON.stringify(
    {
      message: 'Success',
      success: true,
      item: sampleRecordObject.value,
    },
    null,
    2
  )
})

function applySecurityProfile(profile) {
  if (profile === 'recommended') {
    rulesForm.value.list_rule = 'public'
    rulesForm.value.all_rule = 'public'
    rulesForm.value.view_rule = 'public'
    rulesForm.value.create_rule = '@request.auth.id != ""'
    rulesForm.value.update_rule = '@request.auth.id != ""'
    rulesForm.value.delete_rule = '@request.auth.id != ""'
  } else if (profile === 'public_all') {
    rulesForm.value.list_rule = 'public'
    rulesForm.value.all_rule = 'public'
    rulesForm.value.view_rule = 'public'
    rulesForm.value.create_rule = 'public'
    rulesForm.value.update_rule = 'public'
    rulesForm.value.delete_rule = 'public'
  } else if (profile === 'private_all') {
    rulesForm.value.list_rule = '@request.auth.id != ""'
    rulesForm.value.all_rule = '@request.auth.id != ""'
    rulesForm.value.view_rule = '@request.auth.id != ""'
    rulesForm.value.create_rule = '@request.auth.id != ""'
    rulesForm.value.update_rule = '@request.auth.id != ""'
    rulesForm.value.delete_rule = '@request.auth.id != ""'
  }
}

function setRequireAuthRule(key) {
  rulesForm.value[key] = '@request.auth.id != ""'
}

function appendOwnerRule(key) {
  const ownerCol = allColumnNames.value.includes('user_id')
    ? 'user_id'
    : isAuthCollection.value
      ? 'id'
      : 'created_by'
  rulesForm.value[key] = `@request.auth.id != "" && ${ownerCol} = @request.auth.id`
}

async function saveRulesAndResources() {
  if (!collection.value) return
  saving.value = true
  try {
    const updated = JSON.parse(JSON.stringify(collection.value))
    updated.realtime = Boolean(settingsForm.value.realtime)
    updated.blameable = Boolean(settingsForm.value.blameable)
    updated.listRule = rulesForm.value.list_rule || 'public'
    updated.list_rule = updated.listRule
    updated.allRule = rulesForm.value.all_rule || 'public'
    updated.all_rule = updated.allRule
    updated.viewRule = rulesForm.value.view_rule || 'public'
    updated.view_rule = updated.viewRule
    updated.createRule = rulesForm.value.create_rule || '@request.auth.id != ""'
    updated.create_rule = updated.createRule
    updated.updateRule = rulesForm.value.update_rule || '@request.auth.id != ""'
    updated.update_rule = updated.updateRule
    updated.deleteRule = rulesForm.value.delete_rule || '@request.auth.id != ""'
    updated.delete_rule = updated.deleteRule

    const fieldsVal =
      resourceFields.value.length === allColumnNames.value.length ? null : [...resourceFields.value]
    const relationsVal =
      relMode.value === 'disabled'
        ? []
        : relMode.value === 'all'
          ? ['*']
          : [...customRelations.value]

    updated.resourceFields = fieldsVal
    updated.resourceRelations = relationsVal
    updated.relationFields = relMode.value === 'custom' ? relationCustomFields.value : {}
    updated.resourceRelationFields = relMode.value === 'custom' ? relationCustomFields.value : {}
    updated.listFields = fieldsVal
    updated.allFields = fieldsVal
    updated.viewFields = fieldsVal
    updated.listRelations = relationsVal
    updated.allRelations = relationsVal
    updated.viewRelations = relationsVal

    await collectionsStore.patchCollection(collection.value.name, updated)
    $q.notify({
      type: 'positive',
      message:
        activeTab.value === 'settings'
          ? 'Table settings saved successfully!'
          : 'Access Rules & API Resource saved successfully!',
    })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message })
  } finally {
    saving.value = false
  }
}

const currentDoc = computed(() => {
  const cName = collection.value?.name || 'users'
  const samplePayload = {}
  ;(collection.value?.schema || []).forEach((f) => {
    samplePayload[f.name] = f.name.endsWith('_id') ? 1 : `sample_${f.name}`
  })
  const payloadStr = JSON.stringify(samplePayload, null, 2)

  const docsMap = {
    list: {
      title: `Fetch Paginated Records (${cName})`,
      desc: `Retrieve ${cName} records with pagination, search filters, and sorting.`,
      method: 'GET',
      badgeClass: 'padi-badge-emerald',
      path: `/api/${cName}?page=1&perPage=30`,
      statusCode: '200 OK',
      ruleKey: 'list_rule',
      ruleLabel: 'Active Rule (List):',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\n// 1. Paginated records list (Auto eager-loads relations)\nconst result = await padi.table('${cName}').getList(1, 30, {\n  sort: '-created'\n});\nconsole.log(result.items, result.totalItems);`,
      js: `const res = await fetch('${baseUrl}/api/${cName}?page=1&perPage=30');\nconst { item, meta } = await res.json();\nconsole.log(item, meta);`,
      curl: `curl -X GET "${baseUrl}/api/${cName}?page=1&perPage=30"`,
      responseJson: JSON.stringify(
        {
          message: 'Success',
          message_code: 'SUCCESS',
          success: true,
          item: [sampleRecordObject.value],
          meta: { current_page: 1, per_page: 30, total: 1, last_page: 1 },
        },
        null,
        2
      ),
    },
    all: {
      title: `Fetch All Records Without Pagination (${cName})`,
      desc: `Retrieve rows from ${cName} via /api/${cName}/all (max 5,000 records). Evaluated by dedicated allRule.`,
      method: 'GET',
      badgeClass: 'padi-badge-emerald',
      path: `/api/${cName}/all?limit=5000&sort_by=id&order=desc`,
      statusCode: '200 OK',
      ruleKey: 'all_rule',
      ruleLabel: 'Active Rule (All):',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst items = await padi.table('${cName}').getFullList({\n  sort: '-created'\n});\nconsole.log(items);`,
      js: `const res = await fetch('${baseUrl}/api/${cName}/all?limit=5000&sort_by=id&order=desc');\nconst { item } = await res.json();\nconsole.log(item);`,
      curl: `curl -X GET "${baseUrl}/api/${cName}/all?limit=5000&sort_by=id&order=desc"`,
      responseJson: JSON.stringify(
        {
          message: 'Success',
          message_code: 'SUCCESS',
          success: true,
          item: [sampleRecordObject.value],
        },
        null,
        2
      ),
    },
    view: {
      title: `Fetch Single Record by ID (${cName})`,
      desc: `Retrieve single record details from ${cName} using ID.`,
      method: 'GET',
      badgeClass: 'padi-badge-emerald',
      path: `/api/${cName}/RECORD_ID`,
      statusCode: '200 OK',
      ruleKey: 'view_rule',
      ruleLabel: 'Active Rule (Single View):',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst record = await padi.table('${cName}').getOne('RECORD_ID');\nconsole.log(record);`,
      js: `const res = await fetch('${baseUrl}/api/${cName}/RECORD_ID');\nconst { item } = await res.json();\nconsole.log(item);`,
      curl: `curl -X GET "${baseUrl}/api/${cName}/RECORD_ID"`,
      responseJson: JSON.stringify(
        {
          message: 'Success',
          message_code: 'SUCCESS',
          success: true,
          item: sampleRecordObject.value,
        },
        null,
        2
      ),
    },
    create: {
      title: `Create New Record (${cName})`,
      desc: `Insert a new record into table ${cName}.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/${cName}`,
      statusCode: '201 Created',
      ruleKey: 'create_rule',
      ruleLabel: 'Active Rule (Create):',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst newRecord = await padi.table('${cName}').create(${payloadStr});\nconsole.log('Created ID:', newRecord.id);`,
      js: `const res = await fetch('${baseUrl}/api/${cName}', {\n  method: 'POST',\n  headers: { 'Content-Type': 'application/json' },\n  body: JSON.stringify(${payloadStr})\n});\nconst { item } = await res.json();`,
      curl: `curl -X POST "${baseUrl}/api/${cName}" \\\n  -H "Content-Type: application/json" \\\n  -d '${payloadStr}'`,
      responseJson: JSON.stringify(
        {
          message: 'Success',
          message_code: 'CREATED',
          success: true,
          item: sampleRecordObject.value,
        },
        null,
        2
      ),
    },
    update: {
      title: `Update Record (${cName})`,
      desc: `Modify some or all fields of an existing record by ID.`,
      method: 'PATCH',
      badgeClass: 'padi-badge-amber',
      path: `/api/${cName}/RECORD_ID`,
      statusCode: '200 OK',
      ruleKey: 'update_rule',
      ruleLabel: 'Active Rule (Update):',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst updated = await padi.table('${cName}').update('RECORD_ID', ${payloadStr});\nconsole.log(updated);`,
      js: `const res = await fetch('${baseUrl}/api/${cName}/RECORD_ID', {\n  method: 'PATCH',\n  headers: { 'Content-Type': 'application/json' },\n  body: JSON.stringify(${payloadStr})\n});\nconst { item } = await res.json();`,
      curl: `curl -X PATCH "${baseUrl}/api/${cName}/RECORD_ID" \\\n  -H "Content-Type: application/json" \\\n  -d '${payloadStr}'`,
      responseJson: JSON.stringify(
        {
          message: 'Success',
          message_code: 'SUCCESS',
          success: true,
          item: sampleRecordObject.value,
        },
        null,
        2
      ),
    },
    delete: {
      title: `Delete Record (${cName})`,
      desc: `Remove a record from table ${cName} by ID.`,
      method: 'DELETE',
      badgeClass: 'padi-badge-rose',
      path: `/api/${cName}/RECORD_ID`,
      statusCode: '200 OK',
      ruleKey: 'delete_rule',
      ruleLabel: 'Active Rule (Delete):',
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nawait padi.table('${cName}').delete('RECORD_ID');`,
      js: `const res = await fetch('${baseUrl}/api/${cName}/RECORD_ID', {\n  method: 'DELETE'\n});\nconst { item } = await res.json();`,
      curl: `curl -X DELETE "${baseUrl}/api/${cName}/RECORD_ID"`,
      responseJson: JSON.stringify(
        {
          message: 'Record deleted successfully.',
          message_code: 'SUCCESS',
          success: true,
          item: { id: 1, deleted: true },
        },
        null,
        2
      ),
    },
    realtime: {
      title: `Subscribe to Realtime SSE Stream (${cName})`,
      desc: `Listen for live data changes when Realtime is enabled on table ${cName}. Filtered by table access rules.`,
      method: 'GET',
      badgeClass: 'padi-badge-cyan',
      path: `/api/realtime`,
      statusCode: '200 OK (text/event-stream)',
      ruleKey: null,
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\n// ─── 1. SUBSCRIBE ────────────────────────────────────────────────────────\n// Topic options:\n// • '*' (default): all events (create, update, delete) for all records in '${cName}'\n// • 'create' | 'update' | 'delete': filter by a specific action\n// • 'RECORD_ID' (e.g. '105'): filter for a single specific record only\nconst unsubscribe = padi.table('${cName}').subscribe('*', (e) => {\n  console.log('Action:', e.action); // 'create' | 'update' | 'delete'\n  console.log('Table :', e.table);  // '${cName}'\n  console.log('Record:', e.record); // Full updated payload\n});\n\n// ─── 2. UNSUBSCRIBE ──────────────────────────────────────────────────────\n// Call the returned cleanup function when done (recommended on component unmount)\nunsubscribe();`,
      js: `// ─── 1. SUBSCRIBE (Native EventSource) ───────────────────────────────────\nconst evtSource = new EventSource('${baseUrl}/api/realtime');\n\nevtSource.onmessage = (event) => {\n  const data = JSON.parse(event.data);\n  // Event schema: { table: '${cName}', action: 'create' | 'update' | 'delete', record: {...} }\n  if (data.table === '${cName}') {\n    console.log('Action:', data.action);\n    console.log('Record:', data.record);\n  }\n};\n\nevtSource.onerror = (err) => {\n  console.error('SSE Error:', err);\n};\n\n// ─── 2. UNSUBSCRIBE / CLOSE ─────────────────────────────────────────────\n// Terminate the SSE stream when component unmounts or stream is no longer needed\nevtSource.close();`,
      curl: `curl -N "${baseUrl}/api/realtime"`,
      responseJson: JSON.stringify(
        {
          action: 'create',
          collection: cName,
          record: sampleRecordObject.value,
        },
        null,
        2
      ),
    },
    auth: {
      title: `User Login & Obtain JWT Token (${cName})`,
      desc: `Verify identity (username/email) & password and return a signed JWT token along with user record.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/${cName}/auth-with-password`,
      statusCode: '200 OK',
      ruleKey: null,
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst authData = await padi.table('${cName}').authWithPassword('john@example.com', 'secret123456');\nconsole.log(authData.token, authData.record);`,
      js: `const res = await fetch('${baseUrl}/api/${cName}/auth-with-password', {\n  method: 'POST',\n  headers: { 'Content-Type': 'application/json' },\n  body: JSON.stringify({ identity: 'john@example.com', password: 'secret123456' })\n});\nconst { item } = await res.json();`,
      curl: `curl -X POST "${baseUrl}/api/${cName}/auth-with-password" -H "Content-Type: application/json" -d '{"identity":"john@example.com","password":"secret123456"}'`,
      responseJson: JSON.stringify(
        {
          message: 'Success',
          success: true,
          item: {
            token: 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...',
            record: sampleRecordObject.value,
          },
        },
        null,
        2
      ),
    },
    register: {
      title: `Register New Account (${cName})`,
      desc: `Create a new user account in ${cName} and immediately receive a signed JWT token + user record.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/${cName}/register`,
      statusCode: '201 Created',
      ruleKey: null,
      sdk: `import PadiBase from 'padibase';\nconst padi = new PadiBase('${baseUrl}');\n\nconst newUser = await padi.table('${cName}').register({\n  email: 'john@example.com',\n  password: 'secret123456',\n  passwordConfirm: 'secret123456'\n});`,
      js: `const res = await fetch('${baseUrl}/api/${cName}/register', {\n  method: 'POST',\n  headers: { 'Content-Type': 'application/json' },\n  body: JSON.stringify({ email: 'john@example.com', password: 'secret123456', passwordConfirm: 'secret123456' })\n});`,
      curl: `curl -X POST "${baseUrl}/api/${cName}/register" -H "Content-Type: application/json" -d '{"email":"john@example.com","password":"secret123456","passwordConfirm":"secret123456"}'`,
      responseJson: JSON.stringify(
        {
          message: 'Success',
          message_code: 'CREATED',
          success: true,
          item: {
            token: 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...',
            record: sampleRecordObject.value,
          },
        },
        null,
        2
      ),
    },
    forgot: {
      title: `Forgot Password - Generate Reset Token (${cName})`,
      desc: `Generate a one-time password reset token for a user account by email.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/${cName}/forgot-password`,
      statusCode: '200 OK',
      ruleKey: null,
      sdk: `await padi.table('${cName}').requestPasswordReset('john@example.com');`,
      js: `await fetch('${baseUrl}/api/${cName}/forgot-password', {\n  method: 'POST',\n  headers: { 'Content-Type': 'application/json' },\n  body: JSON.stringify({ email: 'john@example.com' })\n});`,
      curl: `curl -X POST "${baseUrl}/api/${cName}/forgot-password" -H "Content-Type: application/json" -d '{"email":"john@example.com"}'`,
      responseJson: JSON.stringify(
        {
          message: 'Password reset token generated successfully.',
          success: true,
          item: { email: 'john@example.com', reset_token: 'd7f4a1c2e8b940bf' },
        },
        null,
        2
      ),
    },
    reset: {
      title: `Reset Password with Token (${cName})`,
      desc: `Verify the one-time reset token and set a new Argon2id-hashed password.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/${cName}/reset-password`,
      statusCode: '200 OK',
      ruleKey: null,
      sdk: `await padi.table('${cName}').confirmPasswordReset('TOKEN', 'newSecret123', 'newSecret123');`,
      js: `await fetch('${baseUrl}/api/${cName}/reset-password', {\n  method: 'POST',\n  headers: { 'Content-Type': 'application/json' },\n  body: JSON.stringify({ token: 'TOKEN', password: 'newSecret123', passwordConfirm: 'newSecret123' })\n});`,
      curl: `curl -X POST "${baseUrl}/api/${cName}/reset-password" -H "Content-Type: application/json" -d '{"token":"TOKEN","password":"newSecret123","passwordConfirm":"newSecret123"}'`,
      responseJson: JSON.stringify(
        { message: 'Password has been reset successfully.', success: true },
        null,
        2
      ),
    },
    change_pw: {
      title: `Change Password for Logged-in User (${cName})`,
      desc: `Verify current password and update to a new password while returning a refreshed JWT token.`,
      method: 'POST',
      badgeClass: 'padi-badge-cyan',
      path: `/api/${cName}/change-password`,
      statusCode: '200 OK',
      ruleKey: null,
      sdk: `await padi.table('${cName}').changePassword('oldPass123', 'newPass789', 'newPass789');`,
      js: `await fetch('${baseUrl}/api/${cName}/change-password', {\n  method: 'POST',\n  headers: { 'Content-Type': 'application/json', 'Authorization': 'Bearer JWT_TOKEN' },\n  body: JSON.stringify({ oldPassword: 'old', newPassword: 'new', passwordConfirm: 'new' })\n});`,
      curl: `curl -X POST "${baseUrl}/api/${cName}/change-password" -H "Authorization: Bearer JWT_TOKEN"`,
      responseJson: JSON.stringify(
        { message: 'Password updated successfully.', success: true },
        null,
        2
      ),
    },
    me: {
      title: `Get Current User Profile & Refresh JWT (${cName})`,
      desc: `Fetch the authenticated user's record and receive a refreshed JWT token.`,
      method: 'GET',
      badgeClass: 'padi-badge-cyan',
      path: `/api/${cName}/me`,
      statusCode: '200 OK',
      ruleKey: null,
      sdk: `const authData = await padi.table('${cName}').authRefresh();\nconsole.log(authData.record);`,
      js: `const res = await fetch('${baseUrl}/api/${cName}/me', {\n  headers: { 'Authorization': 'Bearer YOUR_JWT_TOKEN' }\n});`,
      curl: `curl -X GET "${baseUrl}/api/${cName}/me" -H "Authorization: Bearer YOUR_JWT_TOKEN"`,
      responseJson: JSON.stringify(
        {
          message: 'Success',
          success: true,
          item: {
            token: 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...',
            record: sampleRecordObject.value,
          },
        },
        null,
        2
      ),
    },
  }

  return docsMap[activeTab.value] || docsMap.list
})

const activeSnippetText = computed(() => {
  if (snippetMode.value === 'sdk') return currentDoc.value.sdk
  if (snippetMode.value === 'js') return currentDoc.value.js
  return currentDoc.value.curl
})

async function copyText(str) {
  await copyToClipboard(str)
  $q.notify({ type: 'positive', message: 'Disalin ke clipboard!' })
}

function exportSingle(format = 'postman') {
  if (!collection.value) return
  const res = exportApiCollection({
    format,
    baseUrl,
    scope: 'single',
    singleCollection: collection.value,
  })
  $q.notify({
    type: 'positive',
    message: `Downloaded ${res.filename} (${res.stats.endpointsCount} endpoints)`,
  })
}

async function exportAll(format = 'postman') {
  try {
    const data = await fetchAllExportData()
    const cols = data.collections.length > 0 ? data.collections : collectionsStore.collections
    const res = exportApiCollection({
      format,
      baseUrl,
      scope: 'all',
      collections: cols,
      customEndpoints: data.customEndpoints,
      storageBuckets: data.storageBuckets,
    })
    $q.notify({
      type: 'positive',
      message: `Downloaded ${res.filename} (${res.stats.endpointsCount} endpoints across ${res.stats.foldersCount} folders)`,
    })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to export all APIs' })
  }
}
</script>

<style scoped lang="scss">
.drawer-main-card {
  width: 1040px;
  max-width: 95vw;
}

.drawer-header-bar {
  height: 56px;
  flex-shrink: 0;
}

.drawer-icon-box {
  width: 36px;
  height: 36px;
}

.icon-box-24 {
  width: 24px;
  height: 24px;
}

.border-left-emerald-3 {
  border-left: 3px solid #10b981;
}

.border-cyan-glow {
  border-color: rgba(6, 182, 212, 0.35) !important;
}

.border-emerald-glow {
  border-color: rgba(16, 185, 129, 0.35) !important;
}

.dot-cyan-6 {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #06b6d4;
  display: inline-block;
}

.dot-emerald-7 {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: #10b981;
  display: inline-block;
}

.rule-builder-card {
  width: 880px;
  max-width: 95vw;
  max-height: 92vh;
}

.popup-menu-box {
  background: #0b1120;
  border: 1px solid #1e293b;
}

.min-w-340 { min-width: 340px; }
.min-w-320 { min-width: 320px; }
.min-w-290 { min-width: 290px; }
.min-w-265 { min-width: 265px; }
.min-w-230 { min-width: 230px; }
.min-w-170 { min-width: 170px; }
.min-w-100 { min-width: 100px; }
.min-w-26 { min-width: 26px; }

.max-w-440 { max-width: 440px; }
.w-340 { width: 340px; }
.w-320 { width: 320px; }
.w-290 { width: 290px; }
.w-240 { width: 240px; }
.w-215 { width: 215px; }
.w-145 { width: 145px; }
.w-78 { width: 78px; }
.w-68 { width: 68px; }

.max-h-180 { max-height: 180px; }
.max-h-250 { max-height: 250px; }

.btn-pad-18 { padding: 5px 18px; }
.btn-pad-14 { padding: 6px 14px; }
.btn-pad-12 { padding: 5px 12px; }
.btn-pad-10 { padding: 4px 10px; }
.btn-pad-8 { padding: 5px 8px; }
.pad-3 { padding: 3px; }
.gap-4 { gap: 4px; }

.btn-tab-inline {
  background: rgba(99, 102, 241, 0.12);
  border: 1px solid rgba(99, 102, 241, 0.35);
  color: #a5b4fc !important;
  border-radius: 8px;
  padding: 4px 10px;
  transition: all 0.16s ease;

  &:hover {
    background: rgba(99, 102, 241, 0.24);
    border-color: rgba(129, 140, 248, 0.65);
    color: #e0e7ff !important;
  }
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

  &:hover {
    background: rgba(244, 63, 94, 0.14);
    border-color: rgba(244, 63, 94, 0.4);
  }
}

.no-shrink { flex-shrink: 0; }
.lh-15 { line-height: 1.5; }
.lh-14 { line-height: 1.4; }
.lh-13 { line-height: 1.3; }

.text-caption-11 { font-size: 11px; }
.text-caption-10 { font-size: 10px; }
.text-caption-9 { font-size: 9px; }
.text-caption-8 { font-size: 8px; }

.drawer-sub-icon {
  width: 32px;
  height: 32px;
  background-color: rgba(99, 102, 241, 0.16);
  border: 1px solid rgba(99, 102, 241, 0.4);
}
.col-badge--active {
  padding: 4px 10px;
  font-size: 11px;
}
.col-badge--inactive {
  padding: 4px 10px;
  font-size: 11px;
  opacity: 0.55;
  text-decoration: line-through;
}
.item-chip--active {
  border-radius: 7px;
  font-size: 11px;
  background: rgba(16, 185, 129, 0.12);
}
.item-chip--inactive {
  border-radius: 7px;
  font-size: 11px;
  background: rgba(30, 41, 59, 0.3);
}
.tab-btn--active-emerald {
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 700;
  border-radius: 6px;
  border: none;
  background: #059669;
  color: #ffffff;
}
.tab-btn--inactive {
  padding: 2px 8px;
  font-size: 10px;
  font-weight: 700;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: #94a3b8;
}
.role-chip-amber-active {
  border-radius: 8px;
  font-size: 11px;
  background: rgba(245, 158, 11, 0.15);
}
.role-chip-inactive {
  border-radius: 8px;
  font-size: 11px;
  background: rgba(30, 41, 59, 0.3);
}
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
  border: 1px solid #6366f1;
  background: #6366f1;
  color: #ffffff;
}
.group-btn--inactive {
  width: 32px;
  height: 32px;
  border-radius: 7px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: transparent;
  color: #94a3b8;
}
</style>

