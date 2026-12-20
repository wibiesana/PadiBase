<template>
  <b-modal
    :model-value="modelValue"
    
    
    @update:model-value="emit('update:modelValue', $event)"
   has-modal-card :can-cancel="['escape', 'outside']" class="padi-buefy-drawer">
    <div
      v-if="collection"
      class="padi-drawer-card is-flex is-flex-direction-column full-height is-flex-wrap-nowrap drawer-main-card"
    >
      <!-- ================= DRAWER HEADER ================= -->
      <div
        class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-4 padi-border-b padi-bg-surface drawer-header-bar"
      >
        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 ellipsis">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center is-flex-shrink-0 drawer-sub-icon rounded-borders">
            <i class="fa-solid fa-code text-body2"></i>
          </div>
          <div class="ellipsis">
            <div class="has-text-weight-bold ellipsis is-size-6">
              Table Setup &amp; API:
              <span class="is-family-monospace has-text-primary">{{ collection.name }}</span>
            </div>
            <div class="has-text-grey-light ellipsis text-caption-11">
              Configure resources, access rules, table settings, and live REST endpoints.
            </div>
          </div>
        </div>

        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0">
          <b-dropdown position="is-bottom-left" aria-role="menu">
            <template #trigger>
              <button
                type="button"
                class="button is-dark is-outlined is-small btn-pad-12 rounded-borders text-caption-11"
                title="Export API Collection (Postman, Insomnia, Thunder Client, Bruno & others)"
              >
                <i class="fa-solid fa-download has-text-link text-caption-11"></i>
                <span class="is-family-monospace has-text-weight-bold">Export API</span>
                <i class="fa-solid fa-chevron-down has-text-grey-light text-caption-9"></i>
              </button>
            </template>

            <div class="px-3 py-1 lh-13">
              <div class="is-uppercase has-text-grey has-text-weight-bold text-caption-10">
                API Collection (.json)
              </div>
              <div class="has-text-grey-light text-caption-10">
                Postman &bull; Insomnia &bull; Bruno &bull; Thunder Client
              </div>
            </div>

            <b-dropdown-item @click="exportSingle('postman')">
              <i class="fa-solid fa-rocket has-text-primary is-size-7 mr-1"></i>
              <span>Current Table (<span class="is-family-monospace has-text-primary">{{ collection.name }}</span>)</span>
            </b-dropdown-item>

            <b-dropdown-item @click="exportAll('postman')">
              <i class="fa-solid fa-layer-group has-text-link is-size-7 mr-1"></i>
              <span class="has-text-weight-bold">All Tables + Custom APIs</span>
            </b-dropdown-item>

            <hr class="dropdown-divider" />

            <b-dropdown-item @click="showExportModal = true">
              <i class="fa-solid fa-sliders has-text-warning is-size-7 mr-1"></i>
              <span class="has-text-warning text-weight-semibold">Export Options...</span>
            </b-dropdown-item>
          </b-dropdown>
          <b-button outlined rounded size="is-small" type="is-dark" @click="emit('update:modelValue', false)"><i class="fa-solid fa-xmark"></i></b-button>
        </div>
      </div>

      <!-- ================= DRAWER BODY: LEFT TABS + RIGHT CONTENT ================= -->
      <div class="padi-drawer-split-body is-flex-grow-1 min-width-0 min-height-0 is-flex is-flex-wrap-nowrap is-clipped">
        <!-- Left Sidebar Tabs (horizontal scrollable bar with arrow buttons on mobile) -->
        <div class="padi-drawer-tabs-bar is-flex-shrink-0">
          <button
            type="button"
            class="padi-tabs-scroll-btn"
            :disabled="!canScrollTabsLeft"
            title="Scroll tabs left"
            @click="scrollMobileTabs(-180)"
          >
            <i class="fa-solid fa-chevron-left"></i>
          </button>

          <aside
            ref="tabsSidebarRef"
            class="padi-drawer-split-sidebar padi-bg-sub padi-border-r is-flex is-flex-direction-column is-flex-wrap-nowrap overflow-auto p-2 is-flex-shrink-0 w-215 gap-4"
            @wheel="onMobileTabsWheel"
            @scroll="updateTabScrollState"
          >
          <!-- Resources & Security Group -->
          <div
            class="padi-drawer-group-label is-flex is-align-items-center is-justify-content-space-between px-1 pt-1 pb-1 has-text-primary has-text-weight-bold is-uppercase text-caption-10 tracking-wide"
          >
            <span>Resources &amp; Security</span>
            <i class="fa-solid fa-shapes text-caption-10"></i>
          </div>

          <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === 'resources' }" type="button" @click="activeTab = 'resources'">
            <i class="fa-solid fa-shapes has-text-primary"></i>
            <span>Resources</span>
          </button>

          <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === 'rules' }" type="button" @click="activeTab = 'rules'">
            <i class="fa-solid fa-shield-halved has-text-link"></i>
            <span>Access Rules</span>
          </button>

          <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === 'settings' }" type="button" @click="activeTab = 'settings'">
            <i class="fa-solid fa-gear has-text-warning"></i>
            <span>Settings</span>
          </button>

          <!-- API Endpoints Group -->
          <div
            class="padi-drawer-group-label px-1 pt-2 pb-1 mt-1 padi-border-t has-text-grey has-text-weight-bold is-uppercase text-caption-10 tracking-wide"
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
              class="padi-drawer-group-label px-1 pt-2 pb-1 mt-1 padi-border-t has-text-info has-text-weight-bold is-uppercase text-caption-10 tracking-wide"
            >
              Auth &amp; Security
            </div>

            <button class="padi-drawer-tab" :class="{ 'padi-drawer-tab-active': activeTab === aTab.id }" v-for="aTab in authTabs" :key="aTab.id" type="button" @click="activeTab = aTab.id">
              <i :class="[aTab.icon, 'has-text-info']"></i>
              <span>{{ aTab.label }}</span>
            </button>
          </template>
          </aside>

          <button
            type="button"
            class="padi-tabs-scroll-btn"
            :disabled="!canScrollTabsRight"
            title="Scroll tabs right"
            @click="scrollMobileTabs(180)"
          >
            <i class="fa-solid fa-chevron-right"></i>
          </button>
        </div>

        <!-- Right Content Area -->
        <div ref="contentScrollRef" class="padi-drawer-split-content is-flex-grow-1 min-width-0 overflow-auto p-4 padi-bg-surface pb-6">
          <!-- ================= TAB 1: RESOURCES & FIELD PROJECTIONS ================= -->
          <div v-if="activeTab === 'resources'" class="is-flex is-flex-direction-column is-gap-4">
            <div class="is-flex is-align-items-center is-justify-content-space-between pb-2 padi-border-b">
              <div>
                <div class="is-size-6 has-text-weight-bold is-flex is-align-items-center is-gap-1">
                  <i class="fa-solid fa-shapes has-text-primary"></i>
                  <span>Resources &amp; Field Projections</span>
                </div>
                <div class="has-text-grey-light text-caption-11">
                  Configure exposed data columns and relation expansion rules for table
                  <span class="is-family-monospace has-text-weight-bold has-text-primary">{{ collection.name }}</span>.
                </div>
              </div>
            </div>

            <!-- Explanation Banner -->
            <div class="p-3 padi-bg-card padi-border is-gap-2 rounded-borders">
              <div class="is-flex is-align-items-flex-start is-flex-wrap-nowrap is-gap-2">
                <div
                  class="is-flex is-align-items-center is-justify-content-center tag is-primary is-light is-flex-shrink-0 drawer-icon-box rounded-borders"
                >
                  <i class="fa-solid fa-shapes is-size-6"></i>
                </div>
                <div>
                  <div class="is-flex is-align-items-center is-gap-1">
                    <span class="has-text-weight-bold is-size-7">
                      API Resource &amp; Output Transformer
                    </span>
                    <span class="tag is-primary is-light is-family-monospace is-uppercase text-caption-9">
                      Unified
                    </span>
                  </div>
                  <div class="has-text-grey-lighter mt-1 text-caption-11 lh-15">
                    API Resource provides a single unified output transformer for table
                    <code class="has-text-primary is-family-monospace">{{ collection.name }}</code>. It automatically
                    shapes data, masks hidden columns, and expands relations across
                    <strong>List (/api/{{ collection.name }})</strong>,
                    <strong>All (/api/{{ collection.name }}/all)</strong>, and
                    <strong>Single View (/api/{{ collection.name }}/:id)</strong>.
                  </div>
                </div>
              </div>

              <!-- 3 Capability Cards -->
              <div class="padi-rel-mode-grid pt-3 mt-2 padi-border-t">
                <div class="min-width-0">
                  <div class="p-2 padi-bg-sub padi-border is-flex is-align-items-flex-start is-flex-wrap-nowrap is-gap-1 rounded-borders full-height">
                    <i class="fa-solid fa-shield-halved has-text-primary mt-1 text-caption-11"></i>
                    <div>
                      <div class="has-text-weight-bold text-caption-11">1. Data Masking</div>
                      <div class="has-text-grey-light text-caption-10">
                        Unselected columns stay sealed server-side and never leak to clients.
                      </div>
                    </div>
                  </div>
                </div>
                <div class="min-width-0">
                  <div class="p-2 padi-bg-sub padi-border is-flex is-align-items-flex-start is-flex-wrap-nowrap is-gap-1 rounded-borders full-height">
                    <i class="fa-solid fa-network-wired has-text-info mt-1 text-caption-11"></i>
                    <div>
                      <div class="has-text-weight-bold text-caption-11">2. Embedded Relations</div>
                      <div class="has-text-grey-light text-caption-10">
                        Automatically embeds related records as nested JSON objects (e.g. user, chapter).
                      </div>
                    </div>
                  </div>
                </div>
                <div class="min-width-0">
                  <div class="p-2 padi-bg-sub padi-border is-flex is-align-items-flex-start is-flex-wrap-nowrap is-gap-1 rounded-borders full-height">
                    <i class="fa-solid fa-cube has-text-link mt-1 text-caption-11"></i>
                    <div>
                      <div class="has-text-weight-bold text-caption-11">3. Unified API Contract</div>
                      <div class="has-text-grey-light text-caption-10">
                        One consistent model transformation for all read endpoints.
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <!-- Main Configuration & Live JSON Preview Split Grid -->
            <div class="columns is-multiline is-variable is-3 mb-0">
              <!-- Left 7 Cols: Configuration Controls -->
              <div class="column is-12 is-7-desktop min-width-0 is-flex is-flex-direction-column is-gap-4">
                <!-- Section 1: Exposed Columns -->
                <div class="p-3 padi-bg-card padi-border is-flex is-flex-direction-column is-gap-3 rounded-borders">
                  <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-2 pb-2 padi-border-b">
                    <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                      <i class="fa-solid fa-table-columns has-text-grey-light text-caption-11"></i>
                      <span class="has-text-weight-bold is-size-7">
                        1. Exposed Columns (Field Projection)
                      </span>
                      <span class="tag is-primary is-light is-family-monospace">
                        {{
                          resourceFields.length === allColumnNames.length
                            ? 'All Columns (*)'
                            : `${resourceFields.length} Columns Active`
                        }}
                      </span>
                    </div>
                    <div class="is-flex is-gap-1">
                      <button
                        type="button"
                        class="button is-dark is-outlined is-small badge-mini-pad rounded-borders text-caption-10"
                        @click="selectAllResourceCols"
                      >
                        Select All (*)
                      </button>
                      <button
                        type="button"
                        class="button is-dark is-outlined is-small badge-mini-pad rounded-borders text-caption-10"
                        @click="selectSafeResourceCols"
                      >
                        Safe Columns
                      </button>
                    </div>
                  </div>

                  <div class="is-flex is-flex-wrap-wrap is-gap-1 p-2 padi-bg-sub padi-border rounded-borders">
                    <button
    v-for="colName in allColumnNames"
    :key="colName"
    type="button"
    class="is-family-monospace is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1"
    :class="[
      resourceFields.includes(colName) ? 'tag is-primary is-light col-badge--active' : 'tag is-light col-badge--inactive'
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

                  <div class="has-text-grey text-caption-10">
                    <i class="fa-solid fa-circle-info mr-1"></i>
                    Clients can still request fewer columns using <code class="is-family-monospace">?fields=</code>,
                    but cannot expose hidden columns.
                  </div>
                </div>

                <!-- Section 2: Embedded Relations -->
                <div class="p-3 padi-bg-card padi-border is-gap-3 rounded-borders">
                  <div class="is-flex is-align-items-center is-justify-content-space-between pb-1 padi-border-b">
                    <div class="is-flex is-align-items-center is-gap-1">
                      <i class="fa-solid fa-network-wired has-text-info text-caption-11"></i>
                      <span class="has-text-weight-bold is-size-7">
                        2. Embedded Relations (Eager Loading)
                      </span>
                      <span class="tag is-info is-light is-family-monospace">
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
                  <div class="padi-rel-mode-grid mt-2">
                    <div class="min-width-0">
                      <div class="padi-relation-mode-card padi-relation-mode-card--disabled h-100" :class="{ 'padi-relation-mode-card--active': relMode === 'disabled' }" @click="setRelationMode('disabled')">
                        <div class="padi-relation-mode-card__title">1. Disabled</div>
                        <div class="padi-relation-mode-card__desc">
                          Raw foreign key IDs only (e.g. <code>user_id: 1</code>). 0 extra queries.
                        </div>
                      </div>
                    </div>

                    <div class="min-width-0">
                      <div
                        class="padi-relation-mode-card padi-relation-mode-card--all h-100"
                        :class="{
                          'padi-relation-mode-card--active': relMode === 'all',
                          'padi-relation-mode-card--disabled-state': detectedRelations.length === 0,
                        }"
                        :title="detectedRelations.length === 0 ? 'No foreign key relations found in this table' : ''"
                        @click="detectedRelations.length > 0 && setRelationMode('all')"
                      >
                        <div class="padi-relation-mode-card__title has-text-primary">
                          2. All Relations (*)
                        </div>
                        <div class="padi-relation-mode-card__desc">
                          Eager-loads all foreign keys in 1 batch query with default fields.
                        </div>
                      </div>
                    </div>

                    <div class="min-width-0">
                      <div
                        class="padi-relation-mode-card padi-relation-mode-card--custom h-100"
                        :class="{
                          'padi-relation-mode-card--active': relMode === 'custom',
                          'padi-relation-mode-card--disabled-state': detectedRelations.length === 0,
                        }"
                        :title="detectedRelations.length === 0 ? 'No foreign key relations found in this table' : ''"
                        @click="detectedRelations.length > 0 && setRelationMode('custom')"
                      >
                        <div class="padi-relation-mode-card__title has-text-link">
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
                    class="p-3 padi-bg-sub padi-border is-gap-1 mt-3 rounded-borders"
                  >
                    <div class="is-flex is-align-items-center is-gap-1 has-text-grey has-text-weight-bold text-caption-11">
                      <i class="fa-solid fa-ban text-caption-11"></i>
                      <span>No Eager Relations (Disabled)</span>
                    </div>
                    <div class="has-text-grey-light text-caption-11 lh-14">
                      Foreign key references stay as numeric/string IDs (e.g. <code class="is-family-monospace has-text-primary">user_id: 1</code>). Extra relation queries are skipped.
                    </div>
                  </div>

                  <!-- All Relations State Banner (Application Default) -->
                  <div
                    v-else-if="relMode === 'all'"
                    class="p-3 padi-bg-sub padi-border is-gap-1 mt-3 rounded-borders border-left-emerald-3"
                  >
                    <div class="is-flex is-align-items-center is-gap-1 has-text-primary has-text-weight-bold text-caption-11">
                      <i class="fa-solid fa-bolt text-caption-11"></i>
                      <span>All Relations Active (*) - Application Default</span>
                    </div>
                    <div class="has-text-grey-light text-caption-11 lh-14">
                      Eager loading automatically detects foreign key relations (<span class="has-text-primary is-family-monospace">{{ detectedRelations.join(', ') || 'no foreign keys' }}</span>) and loads each relation using application default columns (e.g. <code class="is-family-monospace has-text-primary">id</code>, <code class="is-family-monospace has-text-primary">name/username/title</code>).
                    </div>
                  </div>

                  <!-- Custom Relations Controls -->
                  <div
                    v-else-if="relMode === 'custom'"
                    class="p-3 padi-bg-sub padi-border is-gap-3 mt-3 rounded-borders"
                  >
                    <!-- Section Title & Description -->
                    <div>
                      <div class="is-flex is-align-items-center is-justify-content-space-between">
                        <div class="has-text-weight-bold text-caption-11">
                          Select Relations to Embed:
                        </div>
                        <span class="has-text-grey is-family-monospace text-caption-10">
                          {{ customRelations.length }} Relations Active
                        </span>
                      </div>
                      <div class="has-text-grey-light text-caption-10">
                        Click relation button to toggle eager loading on or off.
                      </div>
                    </div>

                    <!-- Available / Detected Relation Chips -->
                    <div class="is-flex is-flex-wrap-wrap is-gap-1 q-my-xs">
                      <button
                        v-for="rel in detectedRelations"
                        :key="rel"
                        type="button"
                        class="is-family-monospace is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 transition btn-pad-10 rounded-borders text-caption-11"
                        :class="customRelations.includes(rel) ? 'tag is-info is-light has-text-weight-bold' : 'tag is-light'"
                        @click="toggleCustomRelation(rel)"
                      >
                        <i
                          :class="customRelations.includes(rel) ? 'fa-solid fa-check has-text-info' : 'fa-solid fa-plus has-text-grey-light'"
                          class="text-caption-9"
                        ></i>
                        <span>{{ rel }}</span>
                      </button>
                    </div>

                    <div
                      v-if="detectedRelations.length === 0"
                      class="is-flex is-align-items-center is-gap-1 text-caption-11 has-text-grey-light is-family-monospace mt-1 py-1"
                    >
                      <i class="fa-solid fa-circle-info text-caption-11"></i>
                      <span>No foreign key relations found in this table.</span>
                    </div>

                    <!-- Customize Fields per Relation Section -->
                    <div v-if="customRelations.length > 0" class="q-pt-md mt-2 padi-border-t is-gap-3">
                      <div class="is-flex is-align-items-center is-justify-content-space-between">
                        <div class="is-flex is-align-items-center is-gap-1 has-text-weight-bold text-caption-11">
                          <i class="fa-solid fa-sliders has-text-info text-caption-11"></i>
                          <span>Customize Fields per Relation:</span>
                        </div>
                        <span class="has-text-grey text-caption-10">
                          Choose columns included in nested JSON objects
                        </span>
                      </div>

                      <div class="is-gap-3">
                        <div
                          v-for="rel in customRelations"
                          :key="rel"
                          class="p-3 padi-bg-card padi-border is-gap-1 rounded-borders border-cyan-glow"
                        >
                          <!-- Relation Card Header -->
                          <div class="is-flex is-align-items-center is-justify-content-space-between">
                            <div class="is-flex is-align-items-center is-gap-1">
                              <span class="dot-cyan-6 inline-block"></span>
                              <span class="is-family-monospace has-text-weight-bold text-caption-11">{{ rel }}</span>
                              <span class="has-text-grey is-family-monospace text-caption-10">
                                ({{ findTargetCollectionForRelation(rel) ? `target: ${findTargetCollectionForRelation(rel).name}` : 'relation' }})
                              </span>
                              <span
                                class="tag is-link is-light is-family-monospace badge-mini-6 rounded-borders text-caption-9"
                              >
                                {{ getActiveFieldsForRelation(rel).length }} columns
                              </span>
                            </div>

                            <div class="is-flex is-align-items-center is-gap-1">
                              <button
                                type="button"
                                class="button is-dark is-outlined is-small badge-chip rounded-borders text-caption-10"
                                @click="selectAllRelationFields(rel)"
                              >
                                Select All
                              </button>
                              <button
                                type="button"
                                class="button is-dark is-outlined is-small badge-chip rounded-borders text-caption-10"
                                @click="resetRelationFieldsDefault(rel)"
                              >
                                Reset Default
                              </button>
                            </div>
                          </div>

                          <!-- Available Field Chips for this Relation -->
                          <div class="is-flex is-flex-wrap-wrap is-gap-1 py-1">
                            <button
    v-for="colName in getRelationAvailableColumns(rel)"
    :key="colName"
    type="button"
    class="is-family-monospace is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 badge-chip-10 rounded-borders text-caption-10"
    :class="getActiveFieldsForRelation(rel).includes(colName) ? 'tag is-info is-light' : 'tag is-light'"
    @click="toggleRelationField(rel, colName)"
  >
    <i
      :class="getActiveFieldsForRelation(rel).includes(colName) ? 'fa-solid fa-check has-text-info' : 'fa-solid fa-plus has-text-grey-light'"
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
              <div class="column is-12 is-5-desktop min-width-0">
                <div
                  class="p-3 padi-bg-sub padi-border is-flex is-flex-direction-column is-flex-wrap-nowrap is-gap-2 full-height rounded-borders"
                >
                  <div class="is-flex is-align-items-center is-justify-content-space-between pb-1 padi-border-b">
                    <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1">
                      <span
                        class="padi-dot-realtime"
                      ></span>
                      <span class="has-text-weight-bold is-uppercase text-caption-11">
                        Client JSON Preview
                      </span>
                    </div>
                    <div class="is-flex is-align-items-center padi-bg-card padi-border rounded-borders p-1">
                      <button class="is-clickable is-family-monospace" :class="resourcePreviewMode === 'single' ? 'tab-btn--active-emerald' : 'tab-btn--inactive'" type="button" @click="resourcePreviewMode = 'single'">
                        Single
                      </button>
                      <button class="is-clickable is-family-monospace" :class="resourcePreviewMode === 'list' ? 'tab-btn--active-emerald' : 'tab-btn--inactive'" type="button" @click="resourcePreviewMode = 'list'">
                        List
                      </button>
                    </div>
                  </div>

                  <div class="has-text-grey-light text-caption-11">
                    Live output received by client on
                    <code class="has-text-primary is-family-monospace">
                      {{
                        resourcePreviewMode === 'single'
                          ? `/api/${collection.name}/:id`
                          : `/api/${collection.name}`
                      }}
                    </code>
                    :
                  </div>

                  <pre
                    class="is-flex-grow-1 min-width-0 p-3 padi-bg-code padi-border is-family-monospace has-text-white overflow-auto my-0 code-box-360 rounded-borders text-caption-11 lh-15"
                  >{{ resourceJsonPreview }}</pre>

                  <div class="is-flex is-align-items-center is-justify-content-space-between pt-1 padi-border-t has-text-grey text-caption-10">
                    <span>Reflects active columns &amp; relations</span>
                    <button
                      type="button"
                      class="button is-dark is-outlined is-small badge-mini-pad rounded-borders text-caption-10"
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
              class="is-flex is-align-items-center is-justify-content-space-between p-3 padi-bg-card padi-border rounded-borders"
            >
              <div class="is-flex is-align-items-center is-gap-1 has-text-grey-light text-caption-11">
                <i class="fa-solid fa-circle-check has-text-primary"></i>
                <span>
                  Resource projections are applied immediately on live API requests without server restart.
                </span>
              </div>
              <button
                type="button"
                class="button is-primary is-small"
                :disabled="saving"
                @click="saveRulesAndResources"
              >
                <i class="fa-solid fa-check text-caption-11"></i>
                <span>{{ saving ? 'Saving...' : 'Save Resource Projections' }}</span>
              </button>
            </div>
          </div>

          <!-- ================= TAB 2: ACCESS RULES (RBAC) — EXACT MATCH TO SCREENSHOT ================= -->
          <div v-else-if="activeTab === 'rules'" class="is-flex is-flex-direction-column is-gap-4">
            <!-- Header & Presets Bar -->
            <div class="pb-4 padi-border-b is-gap-2">
              <div>
                <div class="has-text-weight-bold is-flex is-align-items-center is-gap-1 is-size-6">
                  <i class="fa-solid fa-shield-halved has-text-link"></i>
                  <span>API Access Rules (RBAC)</span>
                </div>
                <div class="has-text-grey-light mt-1 text-caption-11">
                  Configure access rules and authorization filters for table
                  <span class="is-family-monospace has-text-weight-bold has-text-primary">{{ collection.name }}</span>.
                  Evaluated automatically on every live request.
                </div>
              </div>

              <!-- Global Rule Profile Presets Row (Below subtitle, matching screenshot) -->
              <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-2 mt-2">
                <span class="has-text-grey has-text-weight-bold mr-1 text-caption-11">Presets:</span>
                <button
                  type="button"
                  class="tag is-primary is-light is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 btn-pad-12 rounded-borders text-caption-11"
                  @click="applySecurityProfile('recommended')"
                >
                  <i class="fa-solid fa-shield-halved text-caption-10"></i>
                  <span>Public Read, Auth Write</span>
                </button>
                <button
                  type="button"
                  class="tag is-info is-light is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 btn-pad-12 rounded-borders text-caption-11"
                  @click="applySecurityProfile('public_all')"
                >
                  <i class="fa-solid fa-lock-open text-caption-10"></i>
                  <span>Public (All Open)</span>
                </button>
                <button
                  type="button"
                  class="tag is-warning is-light is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 btn-pad-12 rounded-borders text-caption-11"
                  @click="applySecurityProfile('private_all')"
                >
                  <i class="fa-solid fa-user-check text-caption-10"></i>
                  <span>Require Auth</span>
                </button>
                <button
                  type="button"
                  class="padi-btn-indigo is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 btn-pad-12 rounded-borders text-caption-11"
                  @click="openRuleBuilder('update_rule')"
                >
                  <i class="fa-solid fa-wand-magic-sparkles text-caption-10"></i>
                  <span>Visual Rule Builder (&amp;&amp; / ||)</span>
                </button>
              </div>
            </div>

            <!-- 6 Rule Cards Grid (2 Columns) -->
            <div class="columns is-multiline is-variable is-3 mb-0">
              <div v-for="rc in ruleConfigs" :key="rc.key" class="column is-12 is-6-desktop min-width-0">
                <div
                  class="p-3 padi-bg-sub padi-border is-flex is-flex-direction-column is-flex-wrap-nowrap is-justify-content-space-between full-height rounded-borders min-width-0"
                >
                  <div class="is-gap-1 min-width-0">
                    <div class="has-text-weight-bold is-size-7">
                      {{ rc.label }}
                    </div>
                    <div class="has-text-grey-light text-caption-11 lh-14">
                      {{ rc.desc }}
                    </div>
                    <div class="pt-1">
                      <span
                        class="tag is-primary is-light is-family-monospace badge-chip-10 rounded-borders text-caption-10"
                      >
                        {{ rc.endpoint }}
                      </span>
                    </div>

                    <!-- Per-Card Preset Pills Row (Matching Screenshot) -->
                    <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 pt-1">
                      <button
                        type="button"
                        class="tag is-primary is-light is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 preset-tab-btn rounded-borders text-caption-10"
                        @click="rulesForm[rc.key] = 'public'"
                      >
                        <i class="fa-solid fa-lock-open text-caption-9"></i>
                        <span>Public</span>
                      </button>
                      <button
                        type="button"
                        class="tag is-info is-light is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 preset-tab-btn rounded-borders text-caption-10"
                        @click="setRequireAuthRule(rc.key)"
                      >
                        <i class="fa-solid fa-user-check text-caption-9"></i>
                        <span>Require Auth</span>
                      </button>
                      <button
                        type="button"
                        class="tag is-link is-light is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 preset-tab-btn rounded-borders text-caption-10"
                        @click="appendOwnerRule(rc.key)"
                      >
                        <i class="fa-solid fa-user-shield text-caption-9"></i>
                        <span>Creator / Owner</span>
                      </button>

                      <!-- Roles Dropdown Pill -->
                      <button
                        type="button"
                        class="tag is-warning is-light is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 preset-tab-btn rounded-borders text-caption-10"
                      >
                        <i class="fa-solid fa-crown text-caption-9"></i>
                        <span>Roles ▾</span>

                        <div
                          anchor="bottom left"
                          self="top left"
                          :offset="[0, 6]"
                          class="padi-inline-menu padi-bg-sub padi-border shadow-2xl popup-menu-box min-w-230 rounded-borders"
                        >
                          <div class="p-2 w-240">
                            <!-- Search Roles Input -->
                            <div class="padi-search-wrap mb-1">
                              <i
                                class="fa-solid fa-magnifying-glass search-icon text-caption-9 has-text-warning"
                              ></i>
                              <input
                                v-model="roleSearchQuery"
                                type="text"
                                placeholder="Filter roles..."
                                class="input is-small is-fullwidth is-family-monospace input-chip-filter rounded-borders text-caption-10"
                              />
                              <i
                                v-if="roleSearchQuery"
                                class="fa-solid fa-xmark is-clickable has-text-grey-light search-clear-icon text-caption-10"
                                @click="roleSearchQuery = ''"
                              ></i>
                            </div>

                            <div
                              class="is-flex is-align-items-center is-justify-content-space-between px-1 pb-1 has-text-weight-bold is-uppercase padi-border-b text-caption-9"
                            >
                              <div class="is-flex is-align-items-center is-gap-1 has-text-warning">
                                <i class="fa-solid fa-crown text-caption-9"></i>
                                <span>Authorized Roles</span>
                              </div>
                              <span class="has-text-grey is-family-monospace">Multi-select</span>
                            </div>

                            <div class="py-1 is-gap-1 max-h-180 overflow-auto">
                              <div class="is-flex is-align-items-center is-justify-content-space-between px-2 py-1 is-clickable transition" :class="isRoleSelected(rc.key, roleName) ? 'role-chip-amber-active' : 'role-chip-inactive'" v-for="roleName in filteredRoles" :key="roleName" @click="toggleRoleInRule(rc.key, roleName)">
                                <div class="is-flex is-align-items-center is-gap-1">
                                  <i class="fa-solid fa-shield-halved text-caption-9" :class="isRoleSelected(rc.key, roleName) ? 'has-text-warning' : 'has-text-grey-light'"></i>
                                  <span class="is-family-monospace" :class="isRoleSelected(rc.key, roleName) ? 'has-text-warning has-text-weight-bold' : ''">
                                    {{ roleName }}
                                  </span>
                                </div>
                                <i
                                  v-if="isRoleSelected(rc.key, roleName)"
                                  class="fa-solid fa-check has-text-warning has-text-weight-bold text-caption-10"
                                ></i>
                              </div>
                            </div>

                            <!-- Add Custom Role to Rule Input -->
                            <div class="pt-1 padi-border-t is-flex is-align-items-center is-gap-1">
                              <input
                                v-model="customRoleInputs[rc.key]"
                                type="text"
                                placeholder="Custom role..."
                                class="input is-small is-flex-grow-1 min-width-0 is-family-monospace badge-chip-10 rounded-borders text-caption-10"
                                @keyup.enter="addCustomRole(rc.key)"
                              />
                              <button
                                type="button"
                                class="tag is-warning is-light is-clickable badge-chip-10 rounded-borders text-caption-10"
                                @click="addCustomRole(rc.key)"
                              >
                                Add
                              </button>
                            </div>
                          </div>
                        </div>
                      </button>

                      <button
                        type="button"
                        class="tag is-danger is-light is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 preset-tab-btn rounded-borders text-caption-10"
                        title="Clear expression"
                        @click="rulesForm[rc.key] = ''"
                      >
                        <i class="fa-solid fa-xmark text-caption-9"></i>
                        <span>Clear</span>
                      </button>
                    </div>
                  </div>

                  <div class="pt-2 min-width-0 is-fullwidth">
                    <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between is-gap-1 pb-1">
                      <span class="has-text-grey-light is-family-monospace text-caption-10 is-flex is-align-items-center is-gap-1">
                        <i class="fa-solid fa-code text-caption-9 has-text-grey"></i>
                        <span>Rule Expression</span>
                      </span>

                      <!-- Standout Eye-Catching Visual Rule Builder Button -->
                      <button
                        type="button"
                        class="padi-btn-rule-builder is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 rounded-borders"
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
                      class="input is-small is-fullwidth is-family-monospace rule-input-field rounded-borders is-size-7"
                      placeholder='e.g. user_id = @request.auth.id || @request.auth.role = "admin"'
                    />
                  </div>
                </div>
              </div>
            </div>

            <!-- Save Access Rules Bar -->
            <div
              class="is-flex is-align-items-center is-justify-content-space-between p-3 padi-bg-card padi-border rounded-borders"
            >
              <div class="is-flex is-align-items-center is-gap-1 has-text-grey-light text-caption-11">
                <i class="fa-solid fa-circle-check has-text-primary"></i>
                <span>
                  RBAC rules are enforced immediately on live API requests without server restart.
                </span>
              </div>
              <button
                type="button"
                class="button is-primary is-small"
                :disabled="saving"
                @click="saveRulesAndResources"
              >
                <i class="fa-solid fa-check text-caption-11"></i>
                <span>{{ saving ? 'Saving...' : 'Save Access Rules' }}</span>
              </button>
            </div>
          </div>

          <!-- ================= TAB 3: TABLE SETTINGS (REALTIME & BLAMEABLE) ================= -->
          <div v-else-if="activeTab === 'settings'" class="is-flex is-flex-direction-column is-gap-4">
            <div class="is-flex is-align-items-center is-justify-content-space-between pb-2 padi-border-b">
              <div>
                <div class="is-size-6 has-text-weight-bold is-flex is-align-items-center is-gap-1">
                  <i class="fa-solid fa-gear has-text-warning"></i>
                  <span>Table Settings</span>
                </div>
                <div class="has-text-grey-light text-caption-11">
                  Configure realtime SSE broadcasting and blameable tracking for table
                  <span class="is-family-monospace has-text-weight-bold has-text-primary">{{ collection.name }}</span>.
                </div>
              </div>
            </div>

            <!-- Realtime Stream (SSE) Card -->
            <div class="p-3 padi-bg-card padi-border is-gap-1 rounded-borders">
              <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap">
                <div class="is-flex is-align-items-center is-gap-1">
                  <i class="fa-solid fa-bolt has-text-primary text-body2"></i>
                  <span class="is-size-7 has-text-weight-bold">Realtime Stream (SSE)</span>
                  <span
                    :class="settingsForm.realtime ? 'tag is-primary is-light' : 'tag is-light'" class="is-family-monospace is-uppercase badge-mini-6 rounded-borders text-caption-9"
                  >
                    {{ settingsForm.realtime ? 'ON' : 'OFF' }}
                  </span>
                </div>
                <b-switch v-model="settingsForm.realtime" type="is-primary"  />
              </div>
              <div class="has-text-grey-light text-caption-11 lh-15">
                Broadcast live create, update, and delete events for table
                <span class="is-family-monospace has-text-primary">{{ collection.name }}</span> via
                <code class="has-text-info is-family-monospace">/api/realtime</code>.
              </div>
            </div>

            <!-- Blameable Behaviour Card -->
            <div class="p-3 padi-bg-card padi-border is-gap-1 rounded-borders">
              <div class="is-flex is-align-items-center is-justify-content-space-between is-flex-wrap-nowrap">
                <div class="is-flex is-align-items-center is-gap-1">
                  <i class="fa-solid fa-user-shield has-text-link text-body2"></i>
                  <span class="is-size-7 has-text-weight-bold">Blameable Behaviour</span>
                  <span
                    :class="settingsForm.blameable ? 'tag is-link is-light' : 'tag is-light'" class="is-family-monospace is-uppercase badge-mini-6 rounded-borders text-caption-9"
                  >
                    {{ settingsForm.blameable ? 'ON' : 'OFF' }}
                  </span>
                </div>
                <b-switch v-model="settingsForm.blameable" color="indigo-4"  type="is-primary" />
              </div>
              <div class="has-text-grey-light text-caption-11 lh-15">
                Automatically populate <code class="is-family-monospace has-text-info">created_by</code> and
                <code class="is-family-monospace has-text-info">updated_by</code> user IDs on record create/update
                mutations. Safely skipped for unauthenticated requests.
              </div>
            </div>

            <div class="is-flex is-justify-content-flex-end pt-2 padi-border-t">
              <button
                type="button"
                class="button is-primary is-small"
                :disabled="saving"
                @click="saveRulesAndResources"
              >
                <i class="fa-solid fa-floppy-disk text-caption-11"></i>
                <span>{{ saving ? 'Saving...' : 'Save Table Settings' }}</span>
              </button>
            </div>
          </div>

          <!-- ================= TAB 4+: ENDPOINT GUIDE & CODE SNIPPETS ================= -->
          <div v-else class="is-flex is-flex-direction-column is-gap-4">
            <div>
              <div class="is-size-6 has-text-weight-bold">
                {{ currentDoc.title }}
              </div>
              <div class="has-text-grey-light is-size-7">
                {{ currentDoc.desc }}
              </div>
            </div>

            <!-- Active Rule Bar -->
            <div
              v-if="currentDoc.ruleKey"
              class="is-flex is-align-items-center is-justify-content-space-between px-3 py-2 padi-bg-card padi-border rounded-borders"
            >
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-2">
                <span class="has-text-primary has-text-weight-bold text-caption-11">
                  <i class="fa-solid fa-shield-halved mr-1"></i>
                  {{ currentDoc.ruleLabel }}
                </span>
                <code class="tag is-primary is-light is-family-monospace text-caption-11">
                  {{ rulesForm[currentDoc.ruleKey] || 'public' }}
                </code>
              </div>
              <button
                type="button"
                class="has-text-link has-text-weight-bold is-clickable is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 btn-tab-inline text-caption-11"
                @click="activeTab = 'rules'"
              >
                <span>Edit Rule</span>
                <i class="fa-solid fa-arrow-right text-caption-9"></i>
              </button>
            </div>

            <!-- Method & URL Bar -->
            <div
              class="is-flex is-align-items-center is-justify-content-space-between p-2 padi-bg-sub padi-border is-family-monospace rounded-borders border-emerald-glow"
            >
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-2 ellipsis">
                <span :class="currentDoc.badgeClass" class="badge-chip-10 rounded-borders text-caption-10">
                  {{ currentDoc.method }}
                </span>
                <span class="has-text-weight-bold ellipsis is-size-7">
                  {{ currentDoc.path }}
                </span>
              </div>
              <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 is-flex-shrink-0">
                <button
                  type="button"
                  class="button is-dark is-outlined is-small badge-chip-11 rounded-borders text-caption-11"
                  @click="copyText(currentDoc.path)"
                >
                  <i class="fa-regular fa-copy text-caption-10"></i>
                  <span>Copy Path</span>
                </button>
                <button
                  type="button"
                  class="button is-primary is-small badge-chip-11 rounded-borders text-caption-11"
                  @click="copyText(baseUrl + currentDoc.path)"
                >
                  <i class="fa-solid fa-link text-caption-10"></i>
                  <span>Copy URL</span>
                </button>
              </div>
            </div>

            <!-- 1. Request Code Snippet (JS SDK / JS Fetch / cURL) -->
            <div>
              <div class="is-flex is-align-items-center is-justify-content-space-between mb-1">
                <div class="is-flex is-align-items-center padi-bg-sub padi-border rounded-borders pad-3 gap-4">
                  <button class="is-clickable" :class="snippetMode === mode.id ? 'tab-btn--active-emerald' : 'tab-btn--inactive'" v-for="mode in [ { id: 'sdk', label: 'JS SDK' }, { id: 'js', label: 'JS Fetch' }, { id: 'curl', label: 'cURL' }, ]" :key="mode.id" type="button" @click="snippetMode = mode.id">
                    {{ mode.label }}
                  </button>
                </div>

                <button
                  type="button"
                  class="button is-dark is-outlined is-small badge-chip-10 rounded-borders text-caption-10"
                  @click="copyText(activeSnippetText)"
                >
                  <i class="fa-regular fa-copy text-caption-9"></i>
                  <span>Copy Snippet</span>
                </button>
              </div>

              <pre
                class="p-3 padi-bg-code padi-border is-family-monospace has-text-white overflow-auto my-0 code-box-260 rounded-borders text-caption-11 lh-15"
              >{{ activeSnippetText }}</pre>
            </div>

            <!-- 2. JSON Response (Padi Framework) -->
            <div>
              <div class="is-flex is-align-items-center is-justify-content-space-between mb-1">
                <div class="is-flex is-align-items-center is-gap-1 has-text-info has-text-weight-bold is-uppercase text-caption-11">
                  <i class="fa-solid fa-code text-caption-10"></i>
                  <span>JSON Response (Padi Framework)</span>
                </div>
                <div class="is-flex is-align-items-center is-gap-1">
                  <span class="is-family-monospace has-text-grey-light has-text-weight-bold text-caption-10">
                    {{ currentDoc.statusCode }}
                  </span>
                  <button
                    type="button"
                    class="button is-dark is-outlined is-small badge-mini-pad rounded-borders text-caption-10"
                    @click="copyText(currentDoc.responseJson)"
                  >
                    <i class="fa-regular fa-copy text-caption-9"></i>
                    <span>Copy</span>
                  </button>
                </div>
              </div>

              <pre
                class="p-3 padi-bg-code padi-border is-family-monospace has-text-info overflow-auto my-0 code-box-280 rounded-borders text-caption-11 lh-15"
              >{{ currentDoc.responseJson }}</pre>
            </div>
          </div>
        </div>
      </div>

      <!-- ================= DRAWER FOOTER ================= -->
      <div class="is-flex is-justify-content-flex-end px-4 py-2 padi-border-t padi-bg-base is-flex-shrink-0">
        <button type="button" class="button is-dark is-outlined is-small" @click="emit('update:modelValue', false)">
          Close
        </button>
      </div>
    </div>
  </b-modal>

  <!-- ================= VISUAL RULE BUILDER & EXPRESSION STUDIO MODAL ================= -->
  <VisualRuleBuilderModal
    v-model="ruleBuilderOpen"
    mode="table"
    :table-name="collection?.name || ''"
    :initial-target-key="rbTargetKey"
    :rules-map="rulesForm"
    :column-names="(collection?.schema || []).map((f) => f.name).filter(Boolean)"
    :owner-column="ownerColumnName"
    :available-roles="availableRoles"
    @apply="onRuleBuilderApplied"
  />

  <ApiExportModal v-model="showExportModal" initial-scope="all" :active-table="collection" />
</template>

<script setup>
import { ref, computed, watch, nextTick } from 'vue'
import { useBuefyUi, copyToClipboard } from '@/utils/buefyUi'
import { useTablesStore } from '../stores/table'
import ApiExportModal from './ApiExportModal.vue'
import VisualRuleBuilderModal from './VisualRuleBuilderModal.vue'
import { exportApiCollection, fetchAllExportData } from '../utils/apiExporter'
import { apiFetch } from '../utils/api'
import {
  RULE_PUBLIC,
  RULE_REQUIRE_AUTH,
  getOwnerRuleExpression,
  isRoleInRuleExpression,
  toggleRoleInRuleExpression,
  normalizeRoleName,
} from '../utils/accessRulePresets'

const props = defineProps({
  modelValue: { type: Boolean, default: false },
  initialTab: { type: String, default: 'list' },
})

const emit = defineEmits(['update:modelValue'])

const ui = useBuefyUi()
const tablesStore = useTablesStore()

const activeTab = ref(props.initialTab || 'list')
const contentScrollRef = ref(null)

watch(activeTab, () => {
  nextTick(() => {
    contentScrollRef.value?.scrollTo({ top: 0, behavior: 'smooth' })
  })
})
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
  const val = normalizeRoleName(customRoleInputs.value[ruleKey])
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

function openRuleBuilder(ruleKey = 'update_rule') {
  rbTargetKey.value = ruleKey
  ruleBuilderOpen.value = true
}

function onRuleBuilderApplied({ targetKey, expr }) {
  if (targetKey === 'apply_all_write') {
    rulesForm.value.create_rule = expr
    rulesForm.value.update_rule = expr
    rulesForm.value.delete_rule = expr
    ui.notify({ type: 'positive', message: 'Rule applied to all write operations' })
  } else if (targetKey === 'apply_all_rules') {
    rulesForm.value.list_rule = expr
    rulesForm.value.all_rule = expr
    rulesForm.value.view_rule = expr
    rulesForm.value.create_rule = expr
    rulesForm.value.update_rule = expr
    rulesForm.value.delete_rule = expr
    ui.notify({ type: 'positive', message: 'Rule applied to all table rules' })
  } else {
    rulesForm.value[targetKey] = expr
    ui.notify({ type: 'positive', message: 'Rule applied!' })
  }
}

const collection = computed(() => tablesStore.activeTable)
const baseUrl = window.location.origin

const isAuthCollection = computed(() => {
  return (
    collection.value?.collection_type === 'auth' ||
    collection.value?.type === 'auth' ||
    collection.value?.name === 'users'
  )
})

const tabsSidebarRef = ref(null)
const canScrollTabsLeft = ref(false)
const canScrollTabsRight = ref(true)

function updateTabScrollState() {
  const el = tabsSidebarRef.value
  if (!el) return
  canScrollTabsLeft.value = el.scrollLeft > 2
  canScrollTabsRight.value = el.scrollLeft + el.clientWidth < el.scrollWidth - 2
}

function scrollMobileTabs(delta) {
  const el = tabsSidebarRef.value
  if (!el) return
  el.scrollBy({ left: delta, behavior: 'smooth' })
  setTimeout(updateTabScrollState, 220)
}

function onMobileTabsWheel(e) {
  const el = e.currentTarget
  if (!el || el.scrollWidth <= el.clientWidth) return
  if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
    el.scrollLeft += e.deltaY
    e.preventDefault()
    updateTabScrollState()
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      nextTick(() => setTimeout(updateTabScrollState, 80))
    }
  }
)

const endpointTabs = [
  { id: 'list', label: 'GET List', icon: 'fa-solid fa-list', color: 'has-text-grey-light' },
  { id: 'all', label: 'GET All', icon: 'fa-solid fa-database', color: 'has-text-grey-light' },
  { id: 'view', label: 'GET Single', icon: 'fa-solid fa-eye', color: 'has-text-grey-light' },
  { id: 'create', label: 'POST Create', icon: 'fa-solid fa-plus', color: 'has-text-grey-light' },
  { id: 'update', label: 'PATCH Update', icon: 'fa-solid fa-pen', color: 'has-text-grey-light' },
  { id: 'delete', label: 'DELETE Remove', icon: 'fa-solid fa-trash', color: 'has-text-grey-light' },
  { id: 'realtime', label: 'SSE Realtime', icon: 'fa-solid fa-bolt', color: 'has-text-grey-light' },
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

const allTableNames = computed(() => {
  return (tablesStore.tables || [])
    .map((c) => c.name)
    .filter((n) => n !== collection.value?.name)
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
  return 'created_by'
})

function isRoleSelected(ruleKey, roleName) {
  return isRoleInRuleExpression(rulesForm.value[ruleKey], roleName)
}

function toggleRoleInRule(ruleKey, roleName) {
  rulesForm.value[ruleKey] = toggleRoleInRuleExpression(rulesForm.value[ruleKey], roleName)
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

function findTargetCollectionForRelation(relName) {
  if (!relName) return null
  const name = relName.toLowerCase()
  const allCols = tablesStore.tables || []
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
  if (mode !== 'disabled' && detectedRelations.value.length === 0) {
    relMode.value = 'disabled'
    return
  }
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
        relObj[f] = `example ${rel.replace(/_/g, ' ')}`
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
  rulesForm.value[key] = RULE_REQUIRE_AUTH
}

function appendOwnerRule(key) {
  rulesForm.value[key] = getOwnerRuleExpression(ownerColumnName.value)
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

    await tablesStore.patchTable(collection.value.name, updated)
    ui.notify({
      type: 'positive',
      message:
        activeTab.value === 'settings'
          ? 'Table settings saved successfully!'
          : 'Access Rules & API Resource saved successfully!',
    })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message })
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
  ui.notify({ type: 'positive', message: 'Disalin ke clipboard!' })
}

function exportSingle(format = 'postman') {
  if (!collection.value) return
  const res = exportApiCollection({
    format,
    baseUrl,
    scope: 'single',
    singleCollection: collection.value,
  })
  ui.notify({
    type: 'positive',
    message: `Downloaded ${res.filename} (${res.stats.endpointsCount} endpoints)`,
  })
}

async function exportAll(format = 'postman') {
  try {
    const data = await fetchAllExportData()
    const cols = data.collections.length > 0 ? data.collections : tablesStore.tables
    const res = exportApiCollection({
      format,
      baseUrl,
      scope: 'all',
      collections: cols,
      customEndpoints: data.customEndpoints,
      storageBuckets: data.storageBuckets,
    })
    ui.notify({
      type: 'positive',
      message: `Downloaded ${res.filename} (${res.stats.endpointsCount} endpoints across ${res.stats.foldersCount} folders)`,
    })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to export all APIs' })
  }
}
</script>

<style scoped>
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

.drawer-main-card {
  width: 1040px;
  max-width: 95vw;
}

.padi-drawer-tabs-bar {
  display: flex;
  align-items: stretch;
}

.padi-tabs-scroll-btn {
  display: none;
}

@media (max-width: 768px) {
  .padi-drawer-split-body {
    flex-direction: column !important;
  }
  .padi-drawer-tabs-bar {
    width: 100%;
    align-items: center;
    background: var(--bulma-scheme-main-bis);
    border-bottom: 1px solid var(--bulma-border);
    padding: 0 4px;
    gap: 4px;
    flex-shrink: 0;
  }
  .padi-tabs-scroll-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 32px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(15, 27, 51, 0.9);
    color: #fbbf24;
    font-size: 11px;
    flex-shrink: 0;
    cursor: pointer;
    transition: opacity 0.15s ease, background 0.15s ease;
  }
  .padi-tabs-scroll-btn:disabled {
    opacity: 0.3;
    cursor: default;
    color: #64748b;
  }
  .padi-tabs-scroll-btn:not(:disabled):active {
    background: rgba(245, 158, 11, 0.18);
  }
  .padi-drawer-split-sidebar {
    flex: 1 1 auto !important;
    width: auto !important;
    max-width: 100% !important;
    min-width: 0 !important;
    flex-direction: row !important;
    flex-wrap: nowrap !important;
    overflow-x: auto !important;
    overflow-y: hidden !important;
    -webkit-overflow-scrolling: touch;
    touch-action: pan-x;
    overscroll-behavior-x: contain;
    scrollbar-width: none;
    border-right: none !important;
    border-bottom: none !important;
    gap: 6px !important;
    padding: 8px 4px !important;
    flex-shrink: 1 !important;
  }
  .padi-drawer-split-sidebar::-webkit-scrollbar {
    display: none;
  }
  .padi-drawer-group-label {
    display: none !important;
  }
  .padi-drawer-split-sidebar .padi-drawer-tab {
    width: auto !important;
    flex-shrink: 0;
    white-space: nowrap;
    padding: 6px 10px !important;
  }
  .padi-drawer-split-content {
    padding: 12px !important;
    overflow-y: auto !important;
    overflow-x: hidden !important;
  }
  .padi-drawer-split-content :deep(.tag) {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }
}

.drawer-header-bar {
  min-height: 56px;
  flex-shrink: 0;
  flex-wrap: nowrap !important;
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
  border-left: 3px solid var(--bulma-primary);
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
  background: var(--bulma-info);
  display: inline-block;
}

.dot-emerald-7 {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--bulma-primary);
  display: inline-block;
}

.rule-builder-card {
  width: 880px;
  max-width: 95vw;
  max-height: 92vh;
}

.popup-menu-box {
  background: var(--bulma-scheme-main-bis);
  border: 1px solid var(--bulma-border);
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
  color: var(--bulma-link) !important;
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
  color: var(--bulma-text-weak);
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
.padi-rel-mode-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}
@media screen and (max-width: 768px) {
  .padi-rel-mode-grid {
    grid-template-columns: 1fr;
  }
}
.padi-sim-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}
@media screen and (max-width: 768px) {
  .padi-rel-mode-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}
@media screen and (max-width: 768px) {
  .padi-rel-mode-grid {
    grid-template-columns: 1fr;
  }
}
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

