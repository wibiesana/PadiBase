<template>
  <div class="col column no-wrap overflow-hidden relative padi-bg-sub">
    <!-- ================= VISUAL QUERY BUILDER TOP HEADER BAR ================= -->
    <header class="qb-header row items-center justify-between q-px-md q-py-sm padi-border-b padi-bg-surface">
      <div class="row items-center no-wrap q-gutter-x-sm">
        <div class="qb-icon-box row items-center justify-center text-white shrink-0 rounded-borders">
          <i class="fa-solid fa-wand-magic-sparkles text-body2"></i>
        </div>
        <div>
          <div class="row items-center no-wrap q-gutter-x-xs">
            <span class="text-weight-bolder text-padi-main text-subtitle2">Visual SQL &amp; Active Record Builder</span>
            <span class="padi-badge-emerald font-mono text-uppercase text-caption-10">
              {{ outputMode === 'ar' ? 'Active Record' : 'Raw SQL' }}
            </span>
          </div>
          <div class="text-padi-muted text-caption-11">
            Build multi-table queries, JOINs, aggregations &amp; atomic transactions visually — export as Active Record or Raw SQL JS Function.
          </div>
        </div>
      </div>

      <!-- Top Header Actions -->
      <div class="row items-center no-wrap q-gutter-x-xs">
        <button type="button" class="padi-btn-outline rounded-borders" @click="router.push('/endpoints')">
          <i class="fa-solid fa-arrow-left text-padi-muted text-caption-11"></i>
          <span>Back to Functions</span>
        </button>
      </div>
    </header>

    <!-- ================= MAIN BODY: 2 COLUMNS GRID ================= -->
    <main class="col overflow-auto q-pa-md padi-bg-sub">
      <div class="row q-col-gutter-md q-row-gutter-md">
        <!-- LEFT COLUMN: Active Record Visual Designer (7 cols on lg+) -->
        <div class="col-12 col-lg-7 q-gutter-y-md">
          <!-- Card 1: Target Entity & Operation -->
          <div class="qb-card q-pa-md padi-bg-surface padi-border rounded-borders">
            <div class="row q-col-gutter-md q-row-gutter-md items-end">
              <div class="col-12 col-md-5">
                <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                  <i class="fa-solid fa-table text-emerald q-mr-xs"></i>
                  Primary Table (Entity)
                </label>
                <div class="row items-center q-gutter-x-xs no-wrap">
                  <select v-model="selectedTable" class="padi-select col font-mono text-weight-bold rounded-borders">
                    <option v-for="c in collectionsStore.collections" :key="c.name" :value="c.name">
                      {{ c.name }}
                    </option>
                  </select>
                  <input
                    v-model="tableAlias"
                    placeholder="alias"
                    title="Optional table alias (e.g. u)"
                    class="padi-input font-mono rounded-borders q-px-xs qb-alias-input"
                  />
                </div>
              </div>

              <div class="col-12 col-md-7">
                <div class="row items-center justify-between q-mb-xs">
                  <label class="text-caption text-weight-bold text-padi-sec">
                    <i class="fa-solid fa-bolt text-amber q-mr-xs"></i>
                    Query Operation
                  </label>
                  <label v-if="queryOp === 'SELECT'" class="row items-center q-gutter-x-xs cursor-pointer text-caption-11 text-padi-dim">
                    <input v-model="isDistinct" type="checkbox" class="cursor-pointer" />
                    <span>DISTINCT</span>
                  </label>
                </div>
                <div class="qb-op-group row no-wrap padi-bg-card padi-border rounded-borders">
                  <button
                    v-for="op in ['SELECT', 'COUNT', 'INSERT', 'UPDATE', 'DELETE']"
                    :key="op"
                    type="button"
                    class="qb-op-btn col font-mono text-weight-bold cursor-pointer rounded-borders"
                    :class="{ 'qb-op-btn--active': queryOp === op }"
                    @click="queryOp = op"
                  >
                    {{ op }}
                  </button>
                </div>
              </div>
            </div>
          </div>

          <!-- Card 2: Column Selection (.select(), .columns()) -->
          <div v-if="queryOp === 'SELECT' || queryOp === 'INSERT' || queryOp === 'UPDATE'" class="qb-card q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-sm">
            <div class="row items-center justify-between">
              <span class="text-caption text-weight-bold text-padi-sec">
                <i class="fa-solid fa-table-columns text-emerald q-mr-xs"></i>
                {{
                  queryOp === 'INSERT'
                    ? 'Columns to Insert (.insert())'
                    : queryOp === 'UPDATE'
                      ? 'Columns to Update (.set())'
                      : 'Select Columns to Return .columns()'
                }}
              </span>
              <div class="row items-center q-gutter-x-xs">
                <label
                  v-if="queryOp === 'INSERT' || queryOp === 'UPDATE'"
                  class="row items-center q-gutter-x-xs cursor-pointer text-caption-10 font-mono padi-badge-cyan rounded-borders q-px-xs"
                  title="Append SELECT statement to return the created/updated record"
                >
                  <input v-model="returnMutatedRow" type="checkbox" class="cursor-pointer" />
                  <span>Return Record (SELECT)</span>
                </label>
                <button
                  type="button"
                  class="padi-badge-slate cursor-pointer rounded-borders"
                  @click="selectAllColumns"
                >
                  Select All
                </button>
                <button
                  type="button"
                  class="padi-badge-slate cursor-pointer rounded-borders"
                  @click="selectedColumns = []"
                >
                  Clear
                </button>
                <button
                  v-if="queryOp === 'SELECT'"
                  type="button"
                  class="padi-badge-purple cursor-pointer rounded-borders"
                  @click="showCustomColInput = !showCustomColInput"
                >
                  + Custom Expr
                </button>
              </div>
            </div>

            <!-- Custom Expression Input Row -->
            <div v-if="showCustomColInput" class="row items-center q-gutter-x-xs q-pa-xs padi-bg-card padi-border rounded-borders">
              <input
                v-model="customColExpression"
                placeholder="e.g. COUNT(orders.id) AS total_orders"
                class="padi-input col font-mono rounded-borders q-px-sm text-caption"
                @keyup.enter="addCustomColumn"
              />
              <button
                type="button"
                class="padi-badge-purple cursor-pointer rounded-borders q-px-sm q-py-xs text-caption"
                @click="addCustomColumn"
              >
                Add
              </button>
            </div>

            <!-- Primary and Joined Table Columns Chips -->
            <div class="row q-gutter-xs q-pa-sm padi-bg-card padi-border rounded-borders max-h-160 overflow-auto">
              <button
                v-for="col in allAvailableColumns"
                :key="col"
                type="button"
                class="qb-col-chip font-mono cursor-pointer rounded-borders"
                :class="selectedColumns.includes(col) ? 'padi-badge-emerald' : 'padi-badge-slate'"
                @click="toggleColumn(col)"
              >
                {{ col }}
              </button>
            </div>
          </div>

          <!-- Card 2B: Multi-Table Operations & Atomic Transaction (INSERT / UPDATE / DELETE) -->
          <div
            v-if="queryOp === 'INSERT' || queryOp === 'UPDATE' || queryOp === 'DELETE'"
            class="qb-card q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-sm"
          >
            <div class="row items-center justify-between">
              <div class="row items-center q-gutter-x-xs">
                <i class="fa-solid fa-layer-group text-amber"></i>
                <span class="text-caption text-weight-bold text-padi-main">
                  Multi-Table Operations &amp; Transaction
                </span>
                <span class="padi-badge-amber font-mono text-caption-10">{{ 1 + extraInsertTables.length }} Table(s)</span>
              </div>
              <div class="row items-center q-gutter-x-xs">
                <label
                  class="row items-center q-gutter-x-xs text-caption-11 font-mono q-px-xs py-1 rounded-borders"
                  :class="extraInsertTables.length > 0 ? 'padi-badge-emerald' : 'cursor-pointer text-padi-dim'"
                  :title="extraInsertTables.length > 0 ? 'Transaction otomatis aktif saat mengubah 2+ tabel sekaligus' : 'Jalankan dalam database transaction'"
                >
                  <input
                    v-model="useTransaction"
                    type="checkbox"
                    :disabled="extraInsertTables.length > 0"
                    :checked="isTransactionActive"
                    class="cursor-pointer"
                  />
                  <span>{{ extraInsertTables.length > 0 ? 'Transaction: AUTO ON' : 'Use Transaction' }}</span>
                </label>
                <button
                  type="button"
                  class="padi-badge-cyan cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders q-px-sm q-py-xs"
                  @click="addInsertTable"
                >
                  <i class="fa-solid fa-plus text-caption-10"></i>
                  <span>Add Table</span>
                </button>
              </div>
            </div>

            <div v-if="extraInsertTables.length === 0" class="q-pa-sm text-center text-padi-dim text-caption font-mono padi-bg-card padi-border rounded-borders">
              Single-table {{ queryOp }}. Click "+ Add Table" to chain INSERT / UPDATE / DELETE across 2+ tables atomically in one transaction.
            </div>

            <div
              v-for="(item, idx) in extraInsertTables"
              :key="idx"
              class="q-pa-sm padi-bg-card padi-border rounded-borders q-gutter-y-xs"
            >
              <div class="row items-center justify-between q-gutter-x-xs">
                <div class="row items-center q-gutter-x-xs col wrap">
                  <span class="text-caption font-mono text-weight-bold text-amber">#{{ idx + 2 }}</span>
                  <select
                    v-model="item.action"
                    class="padi-select font-mono rounded-borders text-caption text-weight-bold"
                  >
                    <option value="INSERT">INSERT</option>
                    <option value="UPDATE">UPDATE</option>
                    <option value="DELETE">DELETE</option>
                  </select>
                  <select
                    v-model="item.table"
                    class="padi-select font-mono rounded-borders text-caption text-weight-bold"
                    @change="onInsertTableChange(item)"
                  >
                    <option v-for="c in collectionsStore.collections" :key="c.name" :value="c.name">
                      {{ c.name }}
                    </option>
                  </select>
                  <template v-if="item.action === 'INSERT' && queryOp === 'INSERT'">
                    <span class="text-caption-11 text-padi-dim">Link <code>@last_insert_id</code>:</span>
                    <select
                      v-model="item.fkColumn"
                      class="padi-select font-mono rounded-borders text-caption"
                      title="Column to populate with @last_insert_id from primary insert"
                    >
                      <option value="">(None)</option>
                      <option v-for="col in getInsertableColumns(item.table)" :key="col" :value="col">
                        {{ col }}
                      </option>
                    </select>
                    <label
                      class="row items-center q-gutter-x-xs cursor-pointer rounded-borders q-px-xs text-caption-10 font-mono padi-border"
                      :class="item.isBatchArray ? 'padi-badge-cyan' : 'padi-bg-surface text-padi-dim'"
                      title="Loop over an array of items (e.g. req.body.sale_items or req.body.items)"
                    >
                      <input v-model="item.isBatchArray" type="checkbox" class="cursor-pointer" />
                      <span>Batch Array ([])</span>
                    </label>
                  </template>
                  <template v-else-if="item.action === 'UPDATE' || item.action === 'DELETE'">
                    <span class="text-caption-11 text-padi-dim">WHERE:</span>
                    <select
                      v-model="item.whereColumn"
                      class="padi-select font-mono rounded-borders text-caption"
                      title="Match column for UPDATE/DELETE"
                    >
                      <option v-for="col in getTableColumns(item.table)" :key="col" :value="col">
                        {{ col }}
                      </option>
                    </select>
                  </template>
                </div>
                <button
                  type="button"
                  class="padi-btn-danger rounded-borders q-px-xs q-py-xs shrink-0"
                  title="Remove Table"
                  @click="removeInsertTable(idx)"
                >
                  <i class="fa-solid fa-xmark text-caption-11"></i>
                </button>
              </div>

              <div v-if="item.action !== 'DELETE'" class="row q-gutter-xs q-pt-xs">
                <button
                  v-for="col in getInsertableColumns(item.table)"
                  :key="col"
                  type="button"
                  class="qb-col-chip font-mono cursor-pointer rounded-borders"
                  :class="item.columns.includes(col) ? 'padi-badge-amber' : 'padi-badge-slate'"
                  @click="toggleInsertTableColumn(item, col)"
                >
                  {{ col }}<span v-if="item.action === 'INSERT' && item.fkColumn === col" class="text-cyan"> (@last_insert_id)</span>
                </button>
              </div>
            </div>
          </div>

          <!-- Card 3: Relations & JOINs (.join(), .left_join()) -->
          <div v-if="queryOp === 'SELECT' || queryOp === 'COUNT'" class="qb-card q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-sm">
            <div class="row items-center justify-between">
              <div class="row items-center q-gutter-x-xs">
                <i class="fa-solid fa-diagram-project text-cyan"></i>
                <span class="text-caption text-weight-bold text-padi-main">
                  Relations &amp; Table JOINs <code>.join()</code>
                </span>
                <span class="padi-badge-cyan font-mono text-caption-10">{{ joins.length }}</span>
              </div>
              <button
                type="button"
                class="padi-badge-cyan cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders q-px-sm q-py-xs"
                @click="addJoin"
              >
                <i class="fa-solid fa-plus text-caption-10"></i>
                <span>Add JOIN</span>
              </button>
            </div>

            <!-- Empty Joins Notice -->
            <div v-if="joins.length === 0" class="q-pa-sm text-center text-padi-dim text-caption font-mono padi-bg-card padi-border rounded-borders">
              No table relations joined. Click "+ Add JOIN" to link tables (e.g. <code>orders</code>, <code>profiles</code>).
            </div>

            <!-- Join Rows -->
            <div v-for="(j, idx) in joins" :key="idx" class="q-pa-sm padi-bg-card padi-border rounded-borders q-gutter-y-xs">
              <div class="row items-center justify-between">
                <div class="row items-center q-gutter-x-xs">
                  <span class="text-caption font-mono text-weight-bold text-cyan">#{{ idx + 1 }}</span>
                  <select v-model="j.type" class="padi-select font-mono rounded-borders text-caption text-weight-bold">
                    <option value="LEFT JOIN">LEFT JOIN</option>
                    <option value="INNER JOIN">INNER JOIN</option>
                    <option value="RIGHT JOIN">RIGHT JOIN</option>
                    <option value="FULL JOIN">FULL JOIN</option>
                    <option value="CROSS JOIN">CROSS JOIN</option>
                  </select>
                  <span class="text-caption text-padi-dim">table:</span>
                  <select v-model="j.table" class="padi-select font-mono rounded-borders text-caption text-weight-bold" @change="onJoinTableChange(j)">
                    <option v-for="c in collectionsStore.collections" :key="c.name" :value="c.name">
                      {{ c.name }}
                    </option>
                  </select>
                  <input
                    v-model="j.alias"
                    placeholder="alias"
                    class="padi-input font-mono rounded-borders q-px-xs qb-alias-input"
                    title="Join alias"
                  />
                </div>
                <button
                  type="button"
                  class="padi-btn-danger rounded-borders q-px-xs q-py-xs shrink-0"
                  title="Remove JOIN"
                  @click="removeJoin(idx)"
                >
                  <i class="fa-solid fa-xmark text-caption-11"></i>
                </button>
              </div>

              <!-- ON Condition Dropdowns -->
              <div class="row items-center q-gutter-x-xs text-caption font-mono">
                <span class="text-padi-muted">ON</span>
                <select
                  v-model="j.fromColumn"
                  class="padi-select col font-mono rounded-borders q-px-xs text-caption text-weight-bold"
                  title="Field from primary table"
                >
                  <optgroup :label="`Primary: ${selectedTable}`">
                    <option v-for="c in primaryColumnsWithPrefix" :key="c" :value="c">
                      {{ c }}
                    </option>
                  </optgroup>
                </select>

                <select v-model="j.op" class="padi-select font-mono rounded-borders text-caption text-weight-bold qb-join-op">
                  <option value="=">=</option>
                  <option value="!=">!=</option>
                </select>

                <select
                  v-model="j.toColumn"
                  class="padi-select col font-mono rounded-borders q-px-xs text-caption text-weight-bold"
                  title="Field from joined table"
                >
                  <optgroup :label="`Joined: ${j.table}`">
                    <option v-for="c in getJoinedColumnsPrefixed(j)" :key="c" :value="c">
                      {{ c }}
                    </option>
                  </optgroup>
                </select>
              </div>
            </div>
          </div>

          <!-- Card 4: Active Record Filters (where, and_where, or_where) -->
          <div v-if="queryOp !== 'INSERT'" class="qb-card q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-sm">
            <div class="row items-center justify-between">
              <div class="row items-center q-gutter-x-xs">
                <i class="fa-solid fa-filter text-indigo"></i>
                <span class="text-caption text-weight-bold text-padi-main">
                  Filter Conditions <code>.where()</code>, <code>.and_where()</code>, <code>.or_where()</code>
                </span>
                <span class="padi-badge-indigo font-mono text-caption-10">{{ conditions.length }}</span>
              </div>
              <div class="row items-center q-gutter-x-xs">
                <button
                  type="button"
                  class="padi-badge-cyan cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders q-px-sm q-py-xs"
                  title="Add condition with AND logic"
                  @click="addCondition('AND')"
                >
                  <i class="fa-solid fa-plus text-caption-10"></i>
                  <span>and_where()</span>
                </button>
                <button
                  type="button"
                  class="padi-badge-amber cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders q-px-sm q-py-xs"
                  title="Add condition with OR logic"
                  @click="addCondition('OR')"
                >
                  <i class="fa-solid fa-plus text-caption-10"></i>
                  <span>or_where()</span>
                </button>
                <button
                  v-if="conditions.length > 0"
                  type="button"
                  class="padi-badge-slate cursor-pointer rounded-borders q-px-xs"
                  title="Clear all conditions"
                  @click="conditions = []"
                >
                  Clear
                </button>
              </div>
            </div>

            <!-- Empty Conditions Placeholder -->
            <div v-if="conditions.length === 0" class="q-pa-sm text-center text-padi-dim text-caption font-mono padi-bg-card padi-border rounded-borders">
              No filter conditions applied. Click <strong>+ and_where()</strong> or <strong>+ or_where()</strong> to filter records.
            </div>

            <!-- Conditions List -->
            <div v-for="(cond, idx) in conditions" :key="idx" class="q-pa-sm padi-bg-card padi-border rounded-borders q-gutter-y-xs">
              <div class="row items-center q-gutter-x-xs no-wrap">
                <!-- Logic Toggle (WHERE for 1st, AND / OR for subsequent) -->
                <div v-if="idx === 0" class="shrink-0">
                  <span class="padi-badge-indigo font-mono text-caption text-weight-bold rounded-borders q-px-xs">
                    WHERE
                  </span>
                </div>
                <div v-else class="shrink-0">
                  <button
                    type="button"
                    class="cursor-pointer font-mono text-caption text-weight-bold rounded-borders q-px-xs"
                    :class="cond.logic === 'AND' ? 'padi-badge-cyan' : 'padi-badge-amber'"
                    title="Click to toggle between AND and OR"
                    @click="cond.logic = cond.logic === 'AND' ? 'OR' : 'AND'"
                  >
                    {{ cond.logic }} ⇄
                  </button>
                </div>

                <!-- Column Dropdown -->
                <select
                  v-model="cond.column"
                  class="padi-select col font-mono rounded-borders q-px-xs text-caption text-weight-bold"
                  title="Field to filter"
                >
                  <optgroup :label="`Primary: ${selectedTable}`">
                    <option v-for="c in primaryColumnsWithPrefix" :key="c" :value="c">
                      {{ c }}
                    </option>
                  </optgroup>
                  <optgroup
                    v-for="j in joins"
                    :key="j.table"
                    :label="`Joined: ${j.table}${j.alias ? ' (' + j.alias + ')' : ''}`"
                  >
                    <option v-for="c in getJoinedColumnsPrefixed(j)" :key="c" :value="c">
                      {{ c }}
                    </option>
                  </optgroup>
                </select>

                <!-- Operator Dropdown -->
                <select v-model="cond.op" class="padi-select font-mono rounded-borders text-caption text-weight-bold qb-op-select">
                  <option value="=">=</option>
                  <option value="!=">!=</option>
                  <option value=">">&gt;</option>
                  <option value=">=">&gt;=</option>
                  <option value="<">&lt;</option>
                  <option value="<=">&lt;=</option>
                  <option value="LIKE">LIKE</option>
                  <option value="ILIKE">ILIKE</option>
                  <option value="IN">IN</option>
                  <option value="NOT IN">NOT IN</option>
                  <option value="IS NULL">IS NULL</option>
                  <option value="IS NOT NULL">IS NOT NULL</option>
                  <option value="BETWEEN">BETWEEN</option>
                </select>

                <!-- Value Input -->
                <input
                  v-if="cond.op !== 'IS NULL' && cond.op !== 'IS NOT NULL'"
                  v-model="cond.val"
                  placeholder="value or :param"
                  class="padi-input col font-mono rounded-borders q-px-xs text-caption"
                />

                <!-- Delete Condition Button -->
                <button
                  type="button"
                  class="padi-btn-danger rounded-borders q-px-xs q-py-xs shrink-0"
                  title="Delete condition"
                  @click="removeCondition(idx)"
                >
                  <i class="fa-solid fa-xmark text-caption-11"></i>
                </button>
              </div>

              <!-- Quick Value Helper Pills -->
              <div v-if="cond.op !== 'IS NULL' && cond.op !== 'IS NOT NULL'" class="row items-center q-gutter-x-xs text-caption-10 font-mono">
                <span class="text-padi-dim">Presets:</span>
                <button
                  type="button"
                  class="padi-badge-slate cursor-pointer rounded-borders q-px-xs"
                  @click="cond.val = `:${cond.column.replace(/[^a-zA-Z0-9_]/g, '') || 'val'}`"
                >
                  :param
                </button>
                <button
                  type="button"
                  class="padi-badge-indigo cursor-pointer rounded-borders q-px-xs"
                  @click="cond.val = '@request.auth.id'"
                >
                  @auth.id
                </button>
                <button
                  type="button"
                  class="padi-badge-emerald cursor-pointer rounded-borders q-px-xs"
                  @click="cond.val = `'active'`"
                >
                  'active'
                </button>
                <button
                  type="button"
                  class="padi-badge-amber cursor-pointer rounded-borders q-px-xs"
                  @click="cond.val = '1'"
                >
                  1
                </button>
              </div>
            </div>

            <!-- Datalist for Column Auto-Complete -->
            <datalist id="available-cols-datalist">
              <option v-for="c in allAvailableColumns" :key="c" :value="c" />
            </datalist>

            <!-- Raw WHERE Fallback Accordion -->
            <div class="q-pt-xs padi-border-t">
              <label class="row items-center justify-between cursor-pointer text-caption text-padi-dim">
                <span>Advanced: Custom Raw WHERE Clause</span>
                <input v-model="useRawWhere" type="checkbox" />
              </label>
              <input
                v-if="useRawWhere"
                v-model="rawWhereClause"
                placeholder="e.g. (status = 'active' AND role = 'admin') OR id = 1"
                class="padi-input full-width font-mono rounded-borders q-mt-xs q-px-sm text-caption"
              />
            </div>
          </div>

          <!-- Card 5: Grouping, Having & Order By -->
          <div v-if="queryOp === 'SELECT' || queryOp === 'COUNT'" class="qb-card q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-sm">
            <div class="row q-col-gutter-md q-row-gutter-md">
              <!-- Group By & Having -->
              <div :class="queryOp === 'SELECT' ? 'col-12 col-md-6' : 'col-12'" class="q-gutter-y-xs">
                <label class="block text-caption text-weight-bold text-padi-sec">
                  <i class="fa-solid fa-layer-group text-purple-3 q-mr-xs"></i>
                  GROUP BY <code>.group_by()</code>
                </label>
                <input
                  v-model="groupByClause"
                  placeholder="e.g. users.id, users.role"
                  class="padi-input full-width font-mono rounded-borders q-px-sm text-caption"
                />
                <input
                  v-model="havingClause"
                  placeholder="HAVING e.g. COUNT(*) > 1"
                  class="padi-input full-width font-mono rounded-borders q-px-sm text-caption q-mt-xs"
                />
              </div>

              <!-- Order By -->
              <div v-if="queryOp === 'SELECT'" class="col-12 col-md-6 q-gutter-y-xs">
                <div class="row items-center justify-between">
                  <label class="text-caption text-weight-bold text-padi-sec">
                    <i class="fa-solid fa-arrow-down-a-z text-amber q-mr-xs"></i>
                    ORDER BY <code>.order_by()</code>
                  </label>
                  <div class="row items-center q-gutter-x-xs">
                    <button
                      type="button"
                      class="cursor-pointer rounded-borders q-px-xs text-caption-10 font-mono"
                      :class="useDynamicOrderBy ? 'padi-badge-emerald' : 'padi-badge-cyan'"
                      title="Allow client to pass ?sort_by=id&order=desc"
                      @click="toggleDynamicOrderBy"
                    >
                      {{ useDynamicOrderBy ? '✓ Using :sort_by & :order' : 'Use :sort_by & :order' }}
                    </button>
                    <button
                      v-if="!useDynamicOrderBy"
                      type="button"
                      class="padi-badge-amber cursor-pointer rounded-borders q-px-xs text-caption-10"
                      @click="addOrderBy"
                    >
                      + Add Sort
                    </button>
                  </div>
                </div>

                <div v-if="useDynamicOrderBy" class="q-pa-xs padi-bg-card padi-border rounded-borders q-gutter-y-xs">
                  <div class="text-caption-10 font-mono text-padi-dim">
                    Allowed <code>:sort_by</code> columns (<code>:order</code> = <code>asc</code> / <code>desc</code>):
                  </div>
                  <div class="text-caption-10 text-padi-muted">
                    Select only columns clients may sort via <code>?sort_by=...&amp;order=asc|desc</code>. Unselected columns are ignored (safe from SQL injection).
                  </div>
                  <div class="row q-gutter-xs">
                    <button
                      v-for="col in primaryTableColumns"
                      :key="col"
                      type="button"
                      class="qb-col-chip font-mono cursor-pointer rounded-borders"
                      :class="dynamicSortColumns.includes(col) ? 'padi-badge-amber' : 'padi-badge-slate'"
                      @click="toggleDynamicSortColumn(col)"
                    >
                      {{ col }}
                    </button>
                  </div>
                </div>

                <template v-else>
                  <div v-for="(ord, idx) in orderBys" :key="idx" class="row items-center q-gutter-x-xs no-wrap">
                  <select
                    v-model="ord.column"
                    class="padi-select col font-mono rounded-borders q-px-xs text-caption text-weight-bold"
                    title="Select table field to sort"
                  >
                    <optgroup :label="`Primary: ${selectedTable}`">
                      <option v-for="c in primaryColumnsWithPrefix" :key="c" :value="c">
                        {{ c }}
                      </option>
                    </optgroup>
                    <optgroup
                      v-for="j in joins"
                      :key="j.table"
                      :label="`Joined: ${j.table}${j.alias ? ' (' + j.alias + ')' : ''}`"
                    >
                      <option v-for="c in getJoinedColumnsPrefixed(j)" :key="c" :value="c">
                        {{ c }}
                      </option>
                    </optgroup>
                  </select>
                  <select v-model="ord.direction" class="padi-select font-mono rounded-borders text-caption text-weight-bold">
                    <option value="ASC">ASC</option>
                    <option value="DESC">DESC</option>
                  </select>
                  <button
                    type="button"
                    class="padi-btn-danger rounded-borders q-px-xs q-py-xs shrink-0"
                    title="Remove sort"
                    @click="orderBys.splice(idx, 1)"
                  >
                    <i class="fa-solid fa-xmark text-caption-11"></i>
                  </button>
                  </div>
                </template>
              </div>
            </div>
          </div>

          <!-- Card 6: Output & Pagination -->
          <div v-if="queryOp === 'SELECT'" class="qb-card q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-sm">
            <div class="row items-center justify-between q-gutter-y-xs">
              <span class="text-caption text-weight-bold text-padi-sec">
                <i class="fa-solid fa-list-ol text-cyan q-mr-xs"></i>
                Output &amp; Pagination
              </span>
              <div class="row items-center q-gutter-x-xs">
                <button
                  type="button"
                  class="cursor-pointer rounded-borders q-px-sm q-py-xs text-caption-11 font-mono"
                  :class="isAllRowsMode ? 'padi-badge-emerald' : 'padi-badge-slate'"
                  title="Return up to 5,000 rows without pagination"
                  @click="setNoLimitPreset"
                >
                  {{ isAllRowsMode ? '✓ All Rows' : 'All Rows' }}
                </button>
                <button
                  type="button"
                  class="cursor-pointer rounded-borders q-px-sm q-py-xs text-caption-11 font-mono"
                  :class="!singleRowOutput && limitVal === ':limit' && offsetVal === ':offset' ? 'padi-badge-emerald' : 'padi-badge-cyan'"
                  title="Paginate results using ?page=1&perPage=30"
                  @click="togglePaginationParams"
                >
                  {{ !singleRowOutput && limitVal === ':limit' && offsetVal === ':offset' ? '✓ Paginated' : 'Paginated' }}
                </button>
                <button
                  type="button"
                  class="cursor-pointer rounded-borders q-px-sm q-py-xs text-caption-11 font-mono"
                  :class="singleRowOutput ? 'padi-badge-amber' : 'padi-badge-slate'"
                  title="Return a single JSON object { } (LIMIT 1)"
                  @click="toggleSingleRowPreset"
                >
                  {{ singleRowOutput ? '✓ Single { }' : 'Single { }' }}
                </button>
              </div>
            </div>

            <div class="row items-center justify-between q-gutter-y-xs">
              <div class="text-caption-11 text-padi-muted">
                <span v-if="singleRowOutput">
                  Returns <strong>1 object <code>{ }</code></strong> (automatically sets <code>LIMIT 1</code>).
                </span>
                <span v-else-if="isPaginatedSelect">
                  Automatically paginates via <code>?page=1&amp;perPage=30</code> and includes <code>meta</code>.
                </span>
                <span v-else-if="isAllRowsMode">
                  Returns up to <strong>5,000 rows</strong> as <code>[ ]</code> (supports <code>?limit=5000</code>).
                </span>
                <span v-else>
                  Custom range: <code>LIMIT {{ limitVal || '-' }}</code> / <code>OFFSET {{ offsetVal || '0' }}</code>.
                </span>
              </div>
              <button
                type="button"
                class="cursor-pointer padi-badge-slate rounded-borders q-px-xs text-caption-10 font-mono"
                @click="showCustomLimitOffset = !showCustomLimitOffset"
              >
                {{ showCustomLimitOffset ? 'Hide Custom' : 'Custom LIMIT/OFFSET' }}
              </button>
            </div>

            <div v-if="showCustomLimitOffset" class="row q-col-gutter-sm items-center q-pt-xs">
              <div class="col-6">
                <label class="block text-caption-10 text-padi-muted q-mb-xs">Max Rows (LIMIT)</label>
                <input v-model="limitVal" placeholder="Empty = all, or :limit" class="padi-input full-width font-mono rounded-borders q-px-sm text-caption" />
              </div>
              <div class="col-6">
                <label class="block text-caption-10 text-padi-muted q-mb-xs">Start Offset (OFFSET)</label>
                <input v-model="offsetVal" placeholder="0 or :offset" class="padi-input full-width font-mono rounded-borders q-px-sm text-caption" />
              </div>
            </div>
          </div>
        </div>

        <!-- RIGHT COLUMN: Generated SQL Query & Live Test Runner (5 cols on lg+) -->
        <div class="col-12 col-lg-5 q-gutter-y-md">
          <!-- Card 1: Generated Output (Active Record JS / Raw SQL JS / Raw SQL) -->
          <div class="qb-card q-pa-md padi-bg-surface padi-border q-gutter-y-sm rounded-borders">
            <div class="row items-center justify-between wrap q-gutter-xs">
              <div class="row items-center q-gutter-x-xs">
                <i class="fa-solid fa-code text-emerald"></i>
                <span class="text-caption text-weight-bolder text-uppercase text-padi-main">Generated Output</span>
              </div>

              <div class="row items-center q-gutter-x-xs">
                <span v-if="isTransactionActive" class="padi-badge-amber font-mono rounded-borders text-caption-10">
                  <i class="fa-solid fa-shield-halved q-mr-xs"></i>Tx ON
                </span>
                <div class="row items-center no-wrap padi-bg-card padi-border rounded-borders" style="padding: 2px; gap: 2px">
                  <button
                    type="button"
                    class="cursor-pointer rounded-borders font-mono text-caption-10"
                    style="padding: 2px 7px; border: none"
                    :class="previewTab === 'ar_js' ? 'padi-btn-emerald' : 'bg-transparent text-padi-muted'"
                    @click="previewTab = 'ar_js'; outputMode = 'ar'"
                  >
                    AR (JS)
                  </button>
                  <button
                    type="button"
                    class="cursor-pointer rounded-borders font-mono text-caption-10"
                    style="padding: 2px 7px; border: none"
                    :class="previewTab === 'sql_js' ? 'padi-btn-cyan' : 'bg-transparent text-padi-muted'"
                    @click="previewTab = 'sql_js'; outputMode = 'sql'"
                  >
                    SQL (JS)
                  </button>
                  <button
                    type="button"
                    class="cursor-pointer rounded-borders font-mono text-caption-10"
                    style="padding: 2px 7px; border: none"
                    :class="previewTab === 'sql' ? 'padi-btn-outline text-amber' : 'bg-transparent text-padi-muted'"
                    @click="previewTab = 'sql'"
                  >
                    Raw SQL
                  </button>
                </div>
                <button
                  type="button"
                  class="padi-btn-outline rounded-borders text-caption-10"
                  style="padding: 2px 8px; min-height: unset"
                  :title="`Copy ${previewTab === 'ar_js' ? 'Active Record (JS)' : previewTab === 'sql_js' ? 'Raw SQL (JS)' : 'Raw SQL'}`"
                  @click="copyPreviewCode"
                >
                  <i class="fa-regular fa-copy text-cyan text-caption-10"></i>
                  <span>Copy {{ previewTab === 'ar_js' ? 'AR' : previewTab === 'sql_js' ? 'SQL (JS)' : 'SQL' }}</span>
                </button>
              </div>
            </div>

            <!-- Code Display Area -->
            <textarea
              :value="generatedPreviewCode"
              rows="13"
              readonly
              class="qb-sql-textarea padi-textarea full-width font-mono padi-bg-code rounded-borders"
              :class="previewTab === 'ar_js' ? 'text-emerald' : 'text-cyan'"
            ></textarea>
          </div>

          <!-- Card 2: Live Parameters Binder (if query has :params) -->
          <div v-if="detectedParams.length > 0" class="qb-card q-pa-md padi-bg-surface padi-border q-gutter-y-xs rounded-borders">
            <div class="row items-center justify-between">
              <span class="text-caption text-weight-bold text-padi-main">
                <i class="fa-solid fa-tags text-purple-3 q-mr-xs"></i>
                Bound Execution Parameters
              </span>
              <div class="row items-center q-gutter-x-xs">
                <button
                  type="button"
                  class="padi-badge-slate cursor-pointer rounded-borders text-caption-10"
                  title="Isi otomatis nilai contoh untuk semua parameter"
                  @click="autoFillSampleParams"
                >
                  <i class="fa-solid fa-wand-magic-sparkles q-mr-xs"></i>Auto-Fill
                </button>
                <button
                  type="button"
                  class="padi-badge-cyan cursor-pointer rounded-borders text-caption-10"
                  title="Copy JSON params siap pakai"
                  @click="copyParamsJson"
                >
                  <i class="fa-regular fa-copy q-mr-xs"></i>Copy JSON
                </button>
              </div>
            </div>

            <div class="row q-col-gutter-xs">
              <div v-for="param in primaryDetectedParams" :key="param" class="col-12 col-sm-6">
                <label class="block text-caption-10 font-mono text-cyan q-mb-none">{{ param }}</label>
                <input
                  v-model="liveParamValues[param]"
                  :placeholder="String(buildSampleParamValue(param.startsWith(':') ? param.slice(1) : param))"
                  class="padi-input full-width font-mono rounded-borders q-px-xs text-caption"
                />
              </div>
            </div>

            <!-- Interactive Multi-Row Editor for Batch Array Child Tables -->
            <template v-for="(item, tIdx) in extraInsertTables" :key="`batch_${tIdx}`">
              <div
                v-if="item.action === 'INSERT' && item.isBatchArray"
                class="q-pt-xs padi-border-t q-gutter-y-xs"
              >
                <div class="row items-center justify-between">
                  <div class="row items-center q-gutter-x-xs">
                    <span class="text-caption-10 font-mono text-weight-bold text-cyan">
                      {{ item.table }}[]
                    </span>
                    <span class="padi-badge-cyan font-mono text-caption-10 rounded-borders">
                      {{ (item.batchRows || []).length }} item(s)
                    </span>
                  </div>
                  <button
                    type="button"
                    class="padi-badge-cyan cursor-pointer row items-center no-wrap q-gutter-x-xs rounded-borders q-px-sm q-py-xs text-caption-10"
                    @click="addBatchRow(item)"
                  >
                    <i class="fa-solid fa-plus text-caption-10"></i>
                    <span>Add Row</span>
                  </button>
                </div>

                <div
                  v-for="(row, rIdx) in (item.batchRows || [])"
                  :key="rIdx"
                  class="q-pa-xs padi-bg-card padi-border rounded-borders q-gutter-y-xs"
                >
                  <div class="row items-center justify-between">
                    <span class="text-caption-10 font-mono text-amber text-weight-bold">
                      {{ item.table }} #{{ rIdx + 1 }}
                    </span>
                    <button
                      v-if="(item.batchRows || []).length > 1"
                      type="button"
                      class="padi-btn-danger rounded-borders q-px-xs q-py-xs"
                      title="Remove Row"
                      @click="removeBatchRow(item, rIdx)"
                    >
                      <i class="fa-solid fa-xmark text-caption-10"></i>
                    </button>
                  </div>
                  <div class="row q-col-gutter-xs">
                    <div
                      v-for="col in getEditableBatchCols(item)"
                      :key="col"
                      class="col-12 col-sm-6"
                    >
                      <label class="block text-caption-10 font-mono text-padi-muted q-mb-none">{{ col }}</label>
                      <input
                        v-model="row[col]"
                        :placeholder="String(buildSampleParamValue(col))"
                        class="padi-input full-width font-mono rounded-borders q-px-xs text-caption"
                      />
                    </div>
                  </div>
                </div>
              </div>
            </template>

            <div v-if="extraInsertTables.length > 0" class="q-pt-xs padi-border-t">
              <div class="text-caption-10 font-mono text-amber q-mb-xs">
                JS Function Body Preview (Nested JSON):
              </div>
              <pre
                class="q-pa-xs padi-bg-code padi-border text-emerald font-mono text-caption-10 rounded-borders overflow-auto"
                style="margin: 0; max-height: 150px; white-space: pre-wrap"
              >{{ nestedJsBodyPreview }}</pre>
            </div>
          </div>

          <!-- Unified Actions Bar (below Generated Output & Bound Parameters) -->
          <div class="qb-card q-pa-sm padi-bg-surface padi-border rounded-borders">
            <div class="row q-col-gutter-xs items-stretch">
              <div class="col-12 col-sm-6">
                <button
                  type="button"
                  class="padi-btn-indigo full-width full-height justify-center rounded-borders q-py-xs"
                  title="Convert query into a server-side JS Function"
                  @click="sendToCustomApi"
                >
                  <i class="fa-solid fa-bolt text-caption-11"></i>
                  <span>Create JS Function</span>
                </button>
              </div>
              <div class="col-12 col-sm-6">
                <button
                  type="button"
                  class="padi-btn-emerald full-width full-height justify-center rounded-borders q-py-xs"
                  :disabled="executingQuery"
                  @click="runQuery"
                >
                  <i class="fa-solid fa-play text-caption-10"></i>
                  <span>{{ executingQuery ? 'Running...' : 'Run Query' }}</span>
                </button>
              </div>
            </div>
          </div>

          <!-- Card 3: Execution Result & Live Test Runner -->
          <div class="qb-card q-pa-md padi-bg-surface padi-border q-gutter-y-sm rounded-borders">
            <div class="row items-center justify-between">
              <div class="row items-center q-gutter-x-xs">
                <i class="fa-solid fa-terminal text-cyan"></i>
                <span class="text-caption text-weight-bolder text-uppercase text-padi-sec">
                  Live Test Result
                </span>
                <span
                  v-if="executionDurationMs !== null"
                  class="padi-badge-slate font-mono text-caption-10"
                >
                  {{ executionDurationMs }}ms
                </span>
              </div>
              <button
                type="button"
                class="padi-btn-emerald rounded-borders q-px-sm q-py-xs"
                :disabled="executingQuery"
                @click="runQuery"
              >
                <i class="fa-solid fa-play text-caption-10"></i>
                <span>Execute Live</span>
              </button>
            </div>

            <pre
              class="qb-result-pre q-pa-md padi-bg-code padi-border font-mono overflow-auto q-my-none rounded-borders"
              :class="queryError ? 'text-rose' : 'text-emerald'"
            >{{ queryResult }}</pre>
          </div>
        </div>
      </div>
    </main>
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { useQuasar, copyToClipboard } from 'quasar'
import { useCollectionsStore } from '../../stores/collections'
import { apiFetch } from '../../utils/api'
import {
  buildSampleParamValue as buildTypedSampleParam,
  coerceParamValue,
} from '../../utils/sampleParams'

const router = useRouter()
const route = useRoute()
const $q = useQuasar()
const collectionsStore = useCollectionsStore()

// Output Mode ('ar' = Active Record JS, 'sql' = Raw SQL JS)
const outputMode = ref('ar')
const previewTab = ref('ar_js')

// Primary Table & Query Operation
const selectedTable = ref(collectionsStore.activeCollection?.name || 'users')
const tableAlias = ref('')
const queryOp = ref('SELECT')
const isDistinct = ref(false)

// Columns
const selectedColumns = ref([])
const showCustomColInput = ref(false)
const customColExpression = ref('')
const customColumns = ref([])

// Relations & JOINs
const joins = ref([])

// Active Record Filter Conditions
const conditions = ref([])
const useRawWhere = ref(false)
const rawWhereClause = ref('')

// Grouping & Ordering
const groupByClause = ref('')
const havingClause = ref('')
const orderBys = ref([
  {
    column: `${selectedTable.value || 'users'}.id`,
    direction: 'DESC',
  },
])
const useDynamicOrderBy = ref(false)
const dynamicSortColumns = ref(['id'])

// Pagination
const limitVal = ref(':limit')
const offsetVal = ref(':offset')
const showCustomLimitOffset = ref(false)

// Live Execution State
const liveParamValues = ref({})
const executingQuery = ref(false)
const executionDurationMs = ref(null)
const queryError = ref(false)
const queryResult = ref('-- Click "Run Query" or "Execute Live" to test query --')

onMounted(async () => {
  if (collectionsStore.collections.length === 0) {
    await collectionsStore.fetchCollections()
    selectAllColumns()
  }
  if (!selectedTable.value && collectionsStore.collections.length > 0) {
    selectedTable.value = collectionsStore.collections[0].name
  }
  dynamicSortColumns.value = getDefaultDynamicSortColumns()
})

// Helper to get columns strictly from the actual table schema
function getTableColumns(tableName) {
  if (!tableName) return ['id']
  const col = collectionsStore.collections.find((c) => c.name === tableName)
  if (!col) return ['id']
  const fields = (col.schema || [])
    .map((f) => (typeof f === 'string' ? f : f?.name))
    .filter(Boolean)
  const hasId = fields.includes('id')
  return hasId ? fields : ['id', ...fields]
}

// Compute available columns for the primary table
const primaryTableColumns = computed(() => {
  return getTableColumns(selectedTable.value)
})

// Primary columns prefixed with alias or table name
const primaryColumnsWithPrefix = computed(() => {
  const prefix = tableAlias.value.trim() ? `${tableAlias.value.trim()}.` : `${selectedTable.value}.`
  return primaryTableColumns.value.map((c) => `${prefix}${c}`)
})

// Helper to get columns for a joined table prefixed with its alias
function getJoinedColumnsPrefixed(j) {
  if (!j || !j.table) return []
  const prefix = j.alias?.trim() ? `${j.alias.trim()}.` : `${j.table}.`
  return getTableColumns(j.table).map((c) => `${prefix}${c}`)
}

// Compute all available columns including joined tables
const allAvailableColumns = computed(() => {
  const primaryCols = primaryColumnsWithPrefix.value
  const joinedCols = []
  for (const j of joins.value) {
    if (!j.table) continue
    joinedCols.push(...getJoinedColumnsPrefixed(j))
  }
  return [...primaryCols, ...joinedCols, ...customColumns.value]
})

// Automatically synchronize selected columns and default condition when primary table changes
watch(
  selectedTable,
  (newTbl) => {
    selectAllColumns()
    dynamicSortColumns.value = getDefaultDynamicSortColumns()
    const pCols = primaryColumnsWithPrefix.value
    for (const cond of conditions.value) {
      if (!pCols.includes(cond.column)) {
        cond.column = pCols[0] || `${newTbl}.id`
      }
    }
    for (const ord of orderBys.value) {
      if (!pCols.includes(ord.column)) {
        ord.column = pCols.find((c) => c.endsWith('.id')) || pCols[0] || `${newTbl}.id`
      }
    }
    for (const j of joins.value) {
      onJoinTableChange(j)
    }
  },
  { immediate: true }
)

const lastPrimaryPrefix = ref(tableAlias.value.trim() || selectedTable.value)

// When primary table alias changes, update all references in SELECT, JOIN ON, WHERE, and ORDER BY
watch(tableAlias, (newAlias) => {
  const currentPrefix = newAlias.trim() || selectedTable.value
  const oldPrefix = lastPrimaryPrefix.value

  if (oldPrefix !== currentPrefix) {
    selectedColumns.value = selectedColumns.value.map((col) => {
      if (col.startsWith(`${oldPrefix}.`)) {
        return `${currentPrefix}.${col.slice(oldPrefix.length + 1)}`
      }
      return col
    })

    for (const j of joins.value) {
      if (j.fromColumn && j.fromColumn.startsWith(`${oldPrefix}.`)) {
        j.fromColumn = `${currentPrefix}.${j.fromColumn.slice(oldPrefix.length + 1)}`
      }
    }

    for (const cond of conditions.value) {
      if (cond.column && cond.column.startsWith(`${oldPrefix}.`)) {
        cond.column = `${currentPrefix}.${cond.column.slice(oldPrefix.length + 1)}`
      }
    }

    for (const ord of orderBys.value) {
      if (ord.column && ord.column.startsWith(`${oldPrefix}.`)) {
        ord.column = `${currentPrefix}.${ord.column.slice(oldPrefix.length + 1)}`
      }
    }

    lastPrimaryPrefix.value = currentPrefix
  }
})

// Watch joins deeply to automatically synchronize alias changes across SELECT, ON, WHERE, and ORDER BY
watch(
  joins,
  (newJoins) => {
    for (const j of newJoins) {
      if (!j.table) continue
      const currentPrefix = j.alias?.trim() || j.table
      const lastPrefix = j._lastPrefix || j.table

      if (lastPrefix !== currentPrefix) {
        // 1. Update j.toColumn if it used the old prefix
        if (j.toColumn && j.toColumn.startsWith(`${lastPrefix}.`)) {
          const colName = j.toColumn.slice(lastPrefix.length + 1)
          j.toColumn = `${currentPrefix}.${colName}`
        }

        // 2. Update selectedColumns
        selectedColumns.value = selectedColumns.value.map((col) => {
          if (col.startsWith(`${lastPrefix}.`)) {
            return `${currentPrefix}.${col.slice(lastPrefix.length + 1)}`
          }
          return col
        })

        // 3. Update conditions
        for (const cond of conditions.value) {
          if (cond.column && cond.column.startsWith(`${lastPrefix}.`)) {
            cond.column = `${currentPrefix}.${cond.column.slice(lastPrefix.length + 1)}`
          }
        }

        // 4. Update orderBys
        for (const ord of orderBys.value) {
          if (ord.column && ord.column.startsWith(`${lastPrefix}.`)) {
            ord.column = `${currentPrefix}.${ord.column.slice(lastPrefix.length + 1)}`
          }
        }

        // 5. Update _lastPrefix
        j._lastPrefix = currentPrefix
      }
    }
  },
  { deep: true }
)

function selectAllColumns() {
  const prefix = tableAlias.value.trim() ? `${tableAlias.value.trim()}.` : `${selectedTable.value}.`
  selectedColumns.value = primaryTableColumns.value.map((c) => `${prefix}${c}`)
}

function toggleColumn(col) {
  const idx = selectedColumns.value.indexOf(col)
  if (idx >= 0) selectedColumns.value.splice(idx, 1)
  else selectedColumns.value.push(col)
}

function addCustomColumn() {
  const expr = customColExpression.value.trim()
  if (!expr) return
  if (!customColumns.value.includes(expr)) {
    customColumns.value.push(expr)
    selectedColumns.value.push(expr)
  }
  customColExpression.value = ''
  showCustomColInput.value = false
}

// Multi-Table INSERT & Transaction state
const extraInsertTables = ref([])
const useTransaction = ref(false)
const returnMutatedRow = ref(true)
const singleRowOutput = ref(false)
const apiMethod = computed(() => {
  if (queryOp.value === 'INSERT') return 'POST'
  if (queryOp.value === 'UPDATE') return 'PATCH'
  if (queryOp.value === 'DELETE') return 'DELETE'
  return 'GET'
})

const isTransactionActive = computed(() => {
  return (
    useTransaction.value ||
    extraInsertTables.value.length > 0 ||
    (queryOp.value === 'INSERT' && returnMutatedRow.value) ||
    (queryOp.value === 'UPDATE' && returnMutatedRow.value)
  )
})

function syncApiDefaultsForOp() {
  if (queryOp.value === 'SELECT') {
    singleRowOutput.value = limitVal.value.trim() === '1'
  } else if (queryOp.value === 'COUNT') {
    singleRowOutput.value = true
  } else if (queryOp.value === 'INSERT' || queryOp.value === 'UPDATE') {
    singleRowOutput.value = true
    useTransaction.value = true
  } else if (queryOp.value === 'DELETE') {
    singleRowOutput.value = false
    useTransaction.value = true
  }
}

watch([queryOp, selectedTable], () => {
  syncApiDefaultsForOp()
}, { immediate: true })

function toggleSingleRowPreset() {
  if (singleRowOutput.value) {
    setNoLimitPreset()
    return
  } else {
    singleRowOutput.value = true
    limitVal.value = '1'
    offsetVal.value = '0'
    const pPrefix = tableAlias.value.trim() || selectedTable.value
    if (conditions.value.length === 0) {
      conditions.value.push({
        logic: 'AND',
        column: `${pPrefix}.id`,
        op: '=',
        val: ':id',
      })
    }
  }
  syncApiDefaultsForOp()
}

const SYSTEM_NON_EDITABLE_COLS = [
  'id',
  'created',
  'updated',
  'created_at',
  'updated_at',
  'created_by',
  'updated_by',
  'password_hash',
  'passwordhash',
  'remember_token',
  'tokenkey',
]

function generatePadiId() {
  const chars = 'abcdefghijklmnopqrstuvwxyz0123456789'
  let id = ''
  for (let i = 0; i < 15; i++) {
    id += chars[Math.floor(Math.random() * chars.length)]
  }
  return id
}

function getInsertableColumns(tableName) {
  return getTableColumns(tableName).filter(
    (c) => !SYSTEM_NON_EDITABLE_COLS.includes(c.toLowerCase())
  )
}

function detectFkColumn(targetTable, primaryTable) {
  const cols = getInsertableColumns(targetTable)
  const p = (primaryTable || '').toLowerCase()
  const candidates = new Set([p])
  if (p.endsWith('ies') && p.length > 3) candidates.add(`${p.slice(0, -3)}y`)
  if (p.endsWith('es') && p.length > 2) candidates.add(p.slice(0, -2))
  if (p.endsWith('s') && p.length > 1) candidates.add(p.slice(0, -1))

  return (
    cols.find((c) => {
      const lc = c.toLowerCase()
      for (const base of candidates) {
        if (lc === `${base}_id` || lc === `${base}id`) return true
      }
      return lc === 'record_id' || lc === 'user_id'
    }) || ''
  )
}

function getEditableBatchCols(item) {
  const cols = item.columns && item.columns.length > 0 ? item.columns : getInsertableColumns(item.table)
  return cols.filter((c) => !(item.action === 'INSERT' && queryOp.value === 'INSERT' && item.fkColumn === c))
}

function buildSampleRowForExtraTable(item) {
  const row = {}
  for (const col of getEditableBatchCols(item)) {
    row[col] = String(buildSampleParamValue(col))
  }
  return row
}

function addBatchRow(item) {
  if (!Array.isArray(item.batchRows)) item.batchRows = []
  item.batchRows.push(buildSampleRowForExtraTable(item))
}

function removeBatchRow(item, rIdx) {
  if (Array.isArray(item.batchRows) && item.batchRows.length > 1) {
    item.batchRows.splice(rIdx, 1)
  }
}

function addInsertTable() {
  const avail = collectionsStore.collections.filter((c) => c.name !== selectedTable.value)
  const defaultTarget = avail.length > 0 ? avail[0].name : selectedTable.value
  const cols = getInsertableColumns(defaultTarget)
  const fkColumn = detectFkColumn(defaultTarget, selectedTable.value)
  const defaultAction = ['INSERT', 'UPDATE', 'DELETE'].includes(queryOp.value) ? queryOp.value : 'INSERT'
  const entry = {
    action: defaultAction,
    table: defaultTarget,
    fkColumn,
    whereColumn: fkColumn || 'id',
    isBatchArray: defaultAction === 'INSERT',
    columns: [...cols],
    batchRows: [],
  }
  entry.batchRows = [buildSampleRowForExtraTable(entry)]
  extraInsertTables.value.push(entry)
}

function removeInsertTable(idx) {
  extraInsertTables.value.splice(idx, 1)
}

function onInsertTableChange(item) {
  item.columns = [...getInsertableColumns(item.table)]
  item.fkColumn = detectFkColumn(item.table, selectedTable.value)
  item.whereColumn = item.fkColumn || 'id'
  item.batchRows = [buildSampleRowForExtraTable(item)]
}

function toggleInsertTableColumn(item, col) {
  const idx = item.columns.indexOf(col)
  if (idx >= 0) {
    item.columns.splice(idx, 1)
  } else {
    item.columns.push(col)
    if (Array.isArray(item.batchRows)) {
      for (const r of item.batchRows) {
        if (r[col] === undefined) r[col] = String(buildSampleParamValue(col))
      }
    }
  }
}

// JOIN Management
function addJoin() {
  const avail = collectionsStore.collections.filter((c) => c.name !== selectedTable.value)
  const defaultTarget = avail.length > 0 ? avail[0].name : selectedTable.value
  const pPrefix = tableAlias.value.trim() || selectedTable.value
  const jAlias = defaultTarget.slice(0, 1)

  const pCols = primaryColumnsWithPrefix.value
  const fromCol = pCols.find((c) => c.endsWith('.id')) || pCols[0] || `${pPrefix}.id`

  const targetCols = getTableColumns(defaultTarget)
  const matchingFk = targetCols.find(
    (f) =>
      f === `${selectedTable.value}_id` ||
      f === `${selectedTable.value}Id` ||
      f === `${selectedTable.value}id` ||
      f.includes(selectedTable.value)
  )
  const toCol = matchingFk ? `${jAlias}.${matchingFk}` : `${jAlias}.${targetCols[0] || 'id'}`

  joins.value.push({
    type: 'LEFT JOIN',
    table: defaultTarget,
    alias: jAlias,
    _lastPrefix: jAlias || defaultTarget,
    op: '=',
    fromColumn: fromCol,
    toColumn: toCol,
  })
}

function removeJoin(idx) {
  joins.value.splice(idx, 1)
}

function onJoinTableChange(j) {
  const pPrefix = tableAlias.value.trim() || selectedTable.value
  const jAlias = j.alias?.trim() || j.table
  j._lastPrefix = jAlias
  const pCols = primaryColumnsWithPrefix.value
  j.fromColumn = pCols.find((c) => c.endsWith('.id')) || pCols[0] || `${pPrefix}.id`

  const targetCols = getTableColumns(j.table)
  const matchingFk = targetCols.find(
    (f) =>
      f === `${selectedTable.value}_id` ||
      f === `${selectedTable.value}Id` ||
      f === `${selectedTable.value}id` ||
      f.includes(selectedTable.value)
  )
  j.toColumn = matchingFk ? `${jAlias}.${matchingFk}` : `${jAlias}.${targetCols[0] || 'id'}`
}

// Active Record Condition Management
function addCondition(logic = 'AND') {
  const defaultCol = primaryColumnsWithPrefix.value[0] || 'id'
  conditions.value.push({
    logic,
    column: defaultCol,
    op: '=',
    val: ':val',
  })
}

function removeCondition(idx) {
  conditions.value.splice(idx, 1)
}

// Order By Management
function addOrderBy() {
  const defaultCol = primaryColumnsWithPrefix.value.find((c) => c.endsWith('.id')) || primaryColumnsWithPrefix.value[0] || 'id'
  orderBys.value.push({
    column: defaultCol,
    direction: 'DESC',
  })
}

// Detect parameterized variables in SQL (e.g. :status, :id)
const detectedParams = computed(() => {
  const sql = generatedSql.value
  const matches = sql.match(/(?<!:):[a-zA-Z_][a-zA-Z0-9_]*/g) || []
  const unique = Array.from(new Set(matches))
  if (!isPaginatedSelect.value) return unique

  const filtered = unique.filter((p) => p !== ':limit' && p !== ':offset')
  return [...filtered, ':page', ':perPage']
})

function getDefaultDynamicSortColumns() {
  const cols = primaryTableColumns.value
  if (cols.length <= 5) return [...cols]
  const preferred = cols.filter((c) => ['id', 'name', 'title', 'status', 'created', 'updated'].includes(c.toLowerCase()))
  return preferred.length > 0 ? preferred : cols.slice(0, 4)
}

function toggleDynamicOrderBy() {
  useDynamicOrderBy.value = !useDynamicOrderBy.value
  if (useDynamicOrderBy.value && dynamicSortColumns.value.length === 0) {
    dynamicSortColumns.value = getDefaultDynamicSortColumns()
  }
}

function toggleDynamicSortColumn(col) {
  const idx = dynamicSortColumns.value.indexOf(col)
  if (idx >= 0) {
    if (dynamicSortColumns.value.length > 1) {
      dynamicSortColumns.value.splice(idx, 1)
    }
  } else {
    dynamicSortColumns.value.push(col)
  }
}

function getSampleParamOptions() {
  const tableNames = [
    selectedTable.value,
    ...extraInsertTables.value.map((t) => t.table).filter(Boolean),
    ...joins.value.map((j) => j.table).filter(Boolean),
  ]
  const defaultSortCol = dynamicSortColumns.value.includes('id')
    ? 'id'
    : dynamicSortColumns.value[0] || 'id'

  return {
    collections: collectionsStore.collections,
    tableNames,
    defaultSortCol,
    dbEngine: collectionsStore.dbEngine,
  }
}

function buildSampleParamValue(cleanKey) {
  return buildTypedSampleParam(cleanKey, getSampleParamOptions())
}

const paramsJsonObject = computed(() => {
  const obj = {}
  const opts = getSampleParamOptions()
  for (const p of detectedParams.value) {
    const cleanKey = p.startsWith(':') ? p.slice(1) : p
    const existing = liveParamValues.value[p] ?? liveParamValues.value[cleanKey]
    obj[cleanKey] =
      existing !== undefined && existing !== ''
        ? coerceParamValue(existing, cleanKey, opts)
        : buildTypedSampleParam(cleanKey, opts)
  }
  return obj
})

const primaryDetectedParams = computed(() => {
  const hideAutoId = queryOp.value === 'INSERT' && previewTab.value === 'ar_js'
  const tbl = selectedTable.value || 'users'
  const hasBatchExtra = extraInsertTables.value.some((it) => it.action === 'INSERT' && it.isBatchArray)
  if (!hasBatchExtra) {
    return hideAutoId
      ? detectedParams.value.filter((p) => p !== ':id' && !p.endsWith('_id'))
      : detectedParams.value
  }

  const primarySet = new Set(getInsertableColumns(tbl).map((c) => `:${c}`))
  if (!hideAutoId && primaryTableColumns.value.includes('id')) {
    primarySet.add(':id')
  }
  for (const item of extraInsertTables.value) {
    if (!(item.action === 'INSERT' && item.isBatchArray)) {
      for (const c of item.columns || []) {
        primarySet.add(`:${c}`)
        primarySet.add(`:${item.table}_${c}`)
      }
      if (!hideAutoId && item.action === 'INSERT' && getTableColumns(item.table).includes('id')) {
        primarySet.add(`:${item.table}_id`)
      }
    }
  }
  return detectedParams.value.filter((p) => primarySet.has(p))
})

const paramsJsonPreview = computed(() => {
  return JSON.stringify(paramsJsonObject.value, null, 2)
})

const nestedJsBodyObject = computed(() => {
  if (extraInsertTables.value.length === 0) {
    return paramsJsonObject.value
  }

  const opts = getSampleParamOptions()
  const tbl = selectedTable.value || 'users'
  const obj = {}

  const allInsertCols = getInsertableColumns(tbl)
  const selectedPrimary = selectedColumns.value
    .map((c) => (c.includes('.') ? c.split('.').slice(1).join('.') : c))
    .filter((c) => allInsertCols.includes(c))
  const primaryCols =
    queryOp.value === 'INSERT' || queryOp.value === 'UPDATE'
      ? (selectedPrimary.length > 0 ? selectedPrimary : allInsertCols)
      : ['id']

  for (const col of primaryCols) {
    const existing = liveParamValues.value[`:${col}`] ?? liveParamValues.value[col]
    obj[col] =
      existing !== undefined && existing !== ''
        ? coerceParamValue(existing, col, opts)
        : buildTypedSampleParam(col, opts)
  }

  for (const item of extraInsertTables.value) {
    if (!item.table) continue
    const act = (item.action || queryOp.value || 'INSERT').toUpperCase()
    if (act === 'DELETE') {
      const wCol = item.whereColumn || 'id'
      obj[`${item.table}_${wCol}`] = buildTypedSampleParam(wCol, opts)
      continue
    }
    const childCols = item.columns.length > 0 ? item.columns : getInsertableColumns(item.table)
    if (act === 'INSERT' && item.isBatchArray) {
      const sourceRows = Array.isArray(item.batchRows) && item.batchRows.length > 0
        ? item.batchRows
        : [buildSampleRowForExtraTable(item)]
      obj[item.table] = sourceRows.map((rawRow) => {
        const mapped = {}
        for (const col of childCols) {
          if (queryOp.value === 'INSERT' && item.fkColumn === col) continue
          const val = rawRow[col]
          mapped[col] =
            val !== undefined && val !== ''
              ? coerceParamValue(val, col, opts)
              : buildTypedSampleParam(col, opts)
        }
        return mapped
      })
      continue
    }

    const childObj = {}
    for (const col of childCols) {
      if (act === 'INSERT' && queryOp.value === 'INSERT' && item.fkColumn === col) {
        continue
      }
      const prefixedKey = `${item.table}_${col}`
      const existing =
        liveParamValues.value[`:${prefixedKey}`] ??
        liveParamValues.value[`:${col}`] ??
        liveParamValues.value[prefixedKey]
      childObj[col] =
        existing !== undefined && existing !== ''
          ? coerceParamValue(existing, col, opts)
          : buildTypedSampleParam(col, opts)
    }
    if (act === 'UPDATE') {
      const wCol = item.whereColumn || 'id'
      obj[`${item.table}_${wCol}`] = buildTypedSampleParam(wCol, opts)
    }
    obj[item.table] = childObj
  }

  return obj
})

const nestedJsBodyPreview = computed(() => {
  return JSON.stringify(nestedJsBodyObject.value, null, 2)
})

function autoFillSampleParams() {
  for (const p of detectedParams.value) {
    const cleanKey = p.startsWith(':') ? p.slice(1) : p
    liveParamValues.value[p] = String(buildSampleParamValue(cleanKey))
  }
  for (const item of extraInsertTables.value) {
    if (item.action === 'INSERT' && item.isBatchArray) {
      if (!Array.isArray(item.batchRows) || item.batchRows.length === 0) {
        item.batchRows = [buildSampleRowForExtraTable(item)]
      } else {
        for (const r of item.batchRows) {
          for (const col of getEditableBatchCols(item)) {
            if (r[col] === undefined || r[col] === '') {
              r[col] = String(buildSampleParamValue(col))
            }
          }
        }
      }
    }
  }
}

async function copyParamsJson() {
  const text = extraInsertTables.value.length > 0 ? nestedJsBodyPreview.value : paramsJsonPreview.value
  await copyToClipboard(text)
  $q.notify({
    type: 'positive',
    message: extraInsertTables.value.length > 0 ? 'Nested JS Body JSON copied!' : 'JSON Params copied to clipboard!',
  })
}

// Build WHERE Clause string
const compiledWhereClause = computed(() => {
  if (useRawWhere.value && rawWhereClause.value.trim()) {
    return rawWhereClause.value.trim()
  }

  if (conditions.value.length === 0) return ''

  const parts = []
  conditions.value.forEach((c, idx) => {
    const col = c.column.trim() || 'id'
    const op = c.op || '='
    let val = c.val?.trim() || ''

    if (op === 'IS NULL' || op === 'IS NOT NULL') {
      val = ''
    }

    const condStr = val ? `${col} ${op} ${val}` : `${col} ${op}`

    if (idx === 0) {
      parts.push(condStr)
    } else {
      parts.push(`${c.logic} ${condStr}`)
    }
  })

  return parts.join(' ')
})

// Generate Standard ANSI SQL Query
const generatedSql = computed(() => {
  const tbl = selectedTable.value || 'users'
  const pAlias = tableAlias.value.trim() ? ` AS ${tableAlias.value.trim()}` : ''
  const pPrefix = tableAlias.value.trim() || tbl

  if (queryOp.value === 'COUNT') {
    const grp = groupByClause.value.trim()
    let sql = grp
      ? `SELECT ${grp}, COUNT(*) AS total\nFROM ${tbl}${pAlias}`
      : `SELECT COUNT(*) AS total\nFROM ${tbl}${pAlias}`
    for (const j of joins.value) {
      if (!j.table) continue
      const jAlias = j.alias?.trim() ? ` AS ${j.alias.trim()}` : ''
      if (j.type === 'CROSS JOIN') {
        sql += `\nCROSS JOIN ${j.table}${jAlias}`
      } else {
        sql += `\n${j.type} ${j.table}${jAlias} ON ${j.fromColumn} ${j.op || '='} ${j.toColumn}`
      }
    }
    if (compiledWhereClause.value) sql += `\nWHERE ${compiledWhereClause.value}`
    if (grp) sql += `\nGROUP BY ${grp}`
    if (havingClause.value.trim()) sql += `\nHAVING ${havingClause.value.trim()}`
    return sql + ';'
  }

  if (queryOp.value === 'INSERT' || queryOp.value === 'UPDATE' || queryOp.value === 'DELETE') {
    const usedParams = new Set()
    const statements = []

    if (queryOp.value === 'INSERT') {
      const allPrimaryInsertCols = getInsertableColumns(tbl)
      const selectedPrimaryCols = selectedColumns.value
        .map((c) => (c.includes('.') ? c.split('.').slice(1).join('.') : c))
        .filter((c) => allPrimaryInsertCols.includes(c))
      const baseInsCols = selectedPrimaryCols.length > 0 ? selectedPrimaryCols : allPrimaryInsertCols
      const insCols =
        primaryTableColumns.value.includes('id') && !baseInsCols.includes('id')
          ? ['id', ...baseInsCols]
          : baseInsCols
      insCols.forEach((c) => usedParams.add(c))
      const vals = insCols.map((c) => `:${c}`)
      const primaryInsert = `INSERT INTO ${tbl} (${insCols.join(', ')})\nVALUES (${vals.join(', ')});`
      statements.push(
        extraInsertTables.value.length > 0
          ? `-- Transactional Multi-Table Operation (Atomic: all succeed or all roll back)\n-- 1. INSERT into ${tbl}\n${primaryInsert}`
          : primaryInsert
      )
    } else if (queryOp.value === 'UPDATE') {
      const allUpdCols = getInsertableColumns(tbl)
      const selectedUpdCols = selectedColumns.value
        .map((c) => (c.includes('.') ? c.split('.').slice(1).join('.') : c))
        .filter((c) => allUpdCols.includes(c))
      const updCols = selectedUpdCols.length > 0 ? selectedUpdCols : allUpdCols
      updCols.forEach((c) => usedParams.add(c))
      usedParams.add('id')
      const sets = updCols.map((c) => `${c} = :${c}`).join(', ')
      const whereExpr = compiledWhereClause.value ? compiledWhereClause.value : 'id = :id'
      const primaryUpdate = `UPDATE ${tbl}\nSET ${sets}\nWHERE ${whereExpr};`
      statements.push(
        extraInsertTables.value.length > 0
          ? `-- Transactional Multi-Table Operation (Atomic: all succeed or all roll back)\n-- 1. UPDATE ${tbl}\n${primaryUpdate}`
          : primaryUpdate
      )
    } else {
      usedParams.add('id')
      const whereExpr = compiledWhereClause.value ? compiledWhereClause.value : 'id = :id'
      const primaryDelete = `DELETE FROM ${tbl}\nWHERE ${whereExpr};`
      statements.push(
        extraInsertTables.value.length > 0
          ? `-- Transactional Multi-Table Operation (Atomic: all succeed or all roll back)\n-- 1. DELETE from ${tbl}\n${primaryDelete}`
          : primaryDelete
      )
    }

    extraInsertTables.value.forEach((item, idx) => {
      if (!item.table) return
      const act = (item.action || queryOp.value || 'INSERT').toUpperCase()
      const stepNum = idx + 2
      if (act === 'INSERT') {
        const baseTargetCols = item.columns.length > 0 ? item.columns : getInsertableColumns(item.table)
        const targetCols =
          getTableColumns(item.table).includes('id') && !baseTargetCols.includes('id')
            ? ['id', ...baseTargetCols]
            : baseTargetCols
        if (targetCols.length === 0) return
        const targetVals = targetCols.map((col) => {
          if (queryOp.value === 'INSERT' && item.fkColumn && item.fkColumn === col) {
            return primaryTableColumns.value.includes('id') ? ':id' : '@last_insert_id'
          }
          const paramName = col === 'id' || usedParams.has(col) ? `${item.table}_${col}` : col
          usedParams.add(paramName)
          return `:${paramName}`
        })
        statements.push(
          `-- ${stepNum}. INSERT into ${item.table}\nINSERT INTO ${item.table} (${targetCols.join(', ')})\nVALUES (${targetVals.join(', ')});`
        )
      } else if (act === 'UPDATE') {
        const targetCols = item.columns.length > 0 ? item.columns : getInsertableColumns(item.table)
        if (targetCols.length === 0) return
        const wCol = item.whereColumn || 'id'
        const sets = targetCols.map((col) => {
          const paramName = usedParams.has(col) ? `${item.table}_${col}` : col
          usedParams.add(paramName)
          return `${col} = :${paramName}`
        }).join(', ')
        const wParam = usedParams.has(wCol) ? `${item.table}_${wCol}` : wCol
        usedParams.add(wParam)
        statements.push(
          `-- ${stepNum}. UPDATE ${item.table}\nUPDATE ${item.table}\nSET ${sets}\nWHERE ${wCol} = :${wParam};`
        )
      } else if (act === 'DELETE') {
        const wCol = item.whereColumn || 'id'
        const wParam = usedParams.has(wCol) ? `${item.table}_${wCol}` : wCol
        usedParams.add(wParam)
        statements.push(
          `-- ${stepNum}. DELETE from ${item.table}\nDELETE FROM ${item.table}\nWHERE ${wCol} = :${wParam};`
        )
      }
    })

    if (returnMutatedRow.value && queryOp.value === 'INSERT') {
      const idRef = primaryTableColumns.value.includes('id') ? ':id' : '@last_insert_id'
      statements.push(
        `-- Return newly created ${tbl} record\nSELECT ${primaryTableColumns.value.join(', ')} FROM ${tbl} WHERE id = ${idRef} LIMIT 1;`
      )
    } else if (returnMutatedRow.value && queryOp.value === 'UPDATE') {
      const whereExpr = compiledWhereClause.value ? compiledWhereClause.value : 'id = :id'
      statements.push(
        `-- Return updated ${tbl} record\nSELECT ${primaryTableColumns.value.join(', ')} FROM ${tbl} WHERE ${whereExpr} LIMIT 1;`
      )
    }

    const joined = statements.join('\n\n')
    return extraInsertTables.value.length === 0 && isTransactionActive.value && !joined.startsWith('--')
      ? `-- Transactional ${queryOp.value} (Atomic: commit or rollback)\n${joined}`
      : joined
  }

  // Standard SELECT (explicit columns, never SELECT *)
  const distinct = isDistinct.value ? 'DISTINCT ' : ''
  const cols =
    selectedColumns.value.length === 0
      ? primaryColumnsWithPrefix.value.join(', ')
      : selectedColumns.value.join(', ')
  let sql = `SELECT ${distinct}${cols}\nFROM ${tbl}${pAlias}`

  for (const j of joins.value) {
    if (!j.table) continue
    const jAlias = j.alias?.trim() ? ` AS ${j.alias.trim()}` : ''
    if (j.type === 'CROSS JOIN') {
      sql += `\nCROSS JOIN ${j.table}${jAlias}`
    } else {
      sql += `\n${j.type} ${j.table}${jAlias} ON ${j.fromColumn} ${j.op || '='} ${j.toColumn}`
    }
  }

  if (compiledWhereClause.value) sql += `\nWHERE ${compiledWhereClause.value}`

  if (groupByClause.value.trim()) sql += `\nGROUP BY ${groupByClause.value.trim()}`
  if (havingClause.value.trim()) sql += `\nHAVING ${havingClause.value.trim()}`

  if (useDynamicOrderBy.value && dynamicSortColumns.value.length > 0) {
    const sortCases = []
    for (const col of dynamicSortColumns.value) {
      sortCases.push(`  CASE WHEN :sort_by = '${col}' AND UPPER(COALESCE(:order, 'DESC')) = 'ASC' THEN ${pPrefix}.${col} END ASC`)
      sortCases.push(`  CASE WHEN :sort_by = '${col}' AND UPPER(COALESCE(:order, 'DESC')) = 'DESC' THEN ${pPrefix}.${col} END DESC`)
    }
    sortCases.push(`  ${pPrefix}.id DESC`)
    sql += `\nORDER BY\n${sortCases.join(',\n')}`
  } else if (orderBys.value.length > 0) {
    const orderParts = orderBys.value
      .filter((o) => o.column.trim())
      .map((o) => `${o.column.trim()} ${o.direction}`)
    if (orderParts.length > 0) {
      sql += `\nORDER BY ${orderParts.join(', ')}`
    }
  }

  if (limitVal.value.trim()) sql += `\nLIMIT ${limitVal.value.trim()}`
  if (offsetVal.value.trim() && offsetVal.value.trim() !== '0') sql += `\nOFFSET ${offsetVal.value.trim()}`

  return sql + ';'
})

function buildConfigHeader(methodStr) {
  const lines = [
    `  methods: [${JSON.stringify(methodStr)}],`,
    `  rule: '@request.auth.id != ""',`,
    `  timeoutMs: 10000,`,
    `  description: ${JSON.stringify(`Generated by Visual Builder (${queryOp.value} ${selectedTable.value || 'table'})`)},`,
  ]
  return `export const config = {\n${lines.join('\n')}\n};`
}

function buildSqlStatementRunner(rawStmt, executorName = 'ctx.db', rowPrefix = '') {
  const clean = rawStmt.replace(/^--.*$/gm, '').trim().replace(/;+$/, '')
  const paramNames = []
  const normalizedSql = clean
    .replace(/\{\{\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*\}\}/g, (_, name) => {
      paramNames.push(name)
      return '?'
    })
    .replace(/(^|[^:]):([a-zA-Z_][a-zA-Z0-9_]*)/g, (_, prefix, name) => {
      paramNames.push(name)
      return `${prefix}?`
    })
    .replace(/@last_insert_id|@last_id/gi, () => {
      paramNames.push('__LAST_ID__')
      return '?'
    })

  const paramExprs = paramNames.map((p) => {
    if (p === '__LAST_ID__') return 'primaryRes.lastInsertId'
    if (p === 'limit') return 'Number(req.query.limit ?? req.body?.limit ?? 30)'
    if (p === 'offset') return 'Number(req.query.offset ?? req.body?.offset ?? 0)'
    if (rowPrefix) return `${rowPrefix}.${p} ?? null`
    return `req.params.${p} ?? req.query.${p} ?? req.body?.${p} ?? null`
  })
  return { sqlLiteral: JSON.stringify(normalizedSql), paramsArray: `[${paramExprs.join(', ')}]`, executorName }
}

const generatedRawSqlJs = computed(() => {
  const cfg = buildConfigHeader(apiMethod.value)
  const rawSql = generatedSql.value
  const rawStmts = rawSql
    .split(';')
    .map((s) => s.replace(/^--.*$/gm, '').trim())
    .filter(Boolean)

  let bodyCode
  if (queryOp.value === 'SELECT' || queryOp.value === 'COUNT') {
    const stmt = rawStmts[0] || rawSql
    const { sqlLiteral, paramsArray } = buildSqlStatementRunner(stmt, 'ctx.db')
    if (singleRowOutput.value || queryOp.value === 'COUNT') {
      bodyCode = `  const row = ctx.db.queryOne(${sqlLiteral}, ${paramsArray});\n  return row || ctx.error("Record not found", 404);`
    } else if (isPaginatedSelect.value) {
      bodyCode = `  return ctx.db.paginate(${sqlLiteral}, ${paramsArray}, {\n    page: Number(req.query.page || 1),\n    perPage: Number(req.query.perPage || 30),\n  });`
    } else {
      bodyCode = `  const items = ctx.db.query(${sqlLiteral}, ${paramsArray});\n  return ctx.json({ items });`
    }
  } else if (isTransactionActive.value || rawStmts.length > 1) {
    const txLines = []
    rawStmts.forEach((stmt, idx) => {
      const upper = stmt.trim().toUpperCase()
      const extraItem = idx > 0 ? extraInsertTables.value[idx - 1] : null
      if (upper.startsWith('SELECT')) {
        const { sqlLiteral, paramsArray } = buildSqlStatementRunner(stmt, 'tx')
        txLines.push(`    const record = tx.queryOne(${sqlLiteral}, ${paramsArray});`)
      } else if (idx === 0) {
        const { sqlLiteral, paramsArray } = buildSqlStatementRunner(stmt, 'tx')
        txLines.push(`    const primaryRes = tx.execute(${sqlLiteral}, ${paramsArray});`)
      } else if (extraItem && extraItem.action === 'INSERT' && extraItem.isBatchArray) {
        const { sqlLiteral, paramsArray } = buildSqlStatementRunner(stmt, 'tx', 'row')
        const stepVar = `step${idx + 1}`
        txLines.push(`    const ${stepVar} = [];`)
        txLines.push(`    for (const row of (req.body?.${extraItem.table} || req.body?.items || [])) {`)
        txLines.push(`      ${stepVar}.push(tx.execute(${sqlLiteral}, ${paramsArray}));`)
        txLines.push(`    }`)
      } else {
        const { sqlLiteral, paramsArray } = buildSqlStatementRunner(stmt, 'tx')
        txLines.push(`    tx.execute(${sqlLiteral}, ${paramsArray});`)
      }
    })
    const hasSelect = rawStmts.some((s) => s.trim().toUpperCase().startsWith('SELECT'))
    txLines.push(hasSelect ? '    return record || { ok: true, id: primaryRes.lastInsertId };' : '    return { ok: true, rowsAffected: primaryRes.rowsAffected, id: primaryRes.lastInsertId };')
    const statusArg = queryOp.value === 'INSERT' ? ', 201' : ''
    bodyCode = `  const result = ctx.db.transaction((tx) => {\n${txLines.join('\n')}\n  });\n  return ctx.json(result${statusArg});`
  } else {
    const stmt = rawStmts[0] || rawSql
    const { sqlLiteral, paramsArray } = buildSqlStatementRunner(stmt, 'ctx.db')
    bodyCode = `  const res = ctx.db.execute(${sqlLiteral}, ${paramsArray});\n  return ctx.json({ ok: true, rowsAffected: res.rowsAffected, lastInsertId: res.lastInsertId });`
  }

  return `${cfg}\n\n/**\n * @param {import('./padibase').PadiRequest} req\n * @param {import('./padibase').PadiContext} ctx\n */\nexport default function handler(req, ctx) {\n${bodyCode}\n}\n`
})

const generatedActiveRecordJs = computed(() => {
  const tbl = selectedTable.value || 'users'
  const cfg = buildConfigHeader(apiMethod.value)
  const needsRawSqlFallback =
    (queryOp.value === 'SELECT' || queryOp.value === 'COUNT') &&
    (Boolean(groupByClause.value.trim()) ||
      Boolean(havingClause.value.trim()) ||
      customColumns.value.length > 0 ||
      isDistinct.value)

  if (needsRawSqlFallback) {
    return `// Note: GROUP BY / HAVING / aggregates / DISTINCT use ctx.db.paginate() for optimal SQL execution.\n${generatedRawSqlJs.value}`
  }

  let bodyCode
  if (queryOp.value === 'SELECT') {
    const chain = [`ctx.table(${JSON.stringify(tbl)})`]
    if (compiledWhereClause.value) {
      const arWhere = compiledWhereClause.value
        .replace(/\{\{\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*\}\}/g, (_, p) => `\${req.params.${p} ?? req.query.${p} ?? ''}`)
        .replace(/(^|[^:]):([a-zA-Z_][a-zA-Z0-9_]*)/g, (_, pre, p) => `${pre}\${req.params.${p} ?? req.query.${p} ?? ''}`)
      chain.push(`    .where(\`${arWhere}\`)`)
    }
    const expandTables = [...new Set(joins.value.map((j) => j.table).filter(Boolean))]
    if (expandTables.length > 0) {
      chain.push(`    .expand(${JSON.stringify(expandTables.join(','))})`)
    }
    const primaryColsOnly = selectedColumns.value
      .filter((c) => !c.includes('.') || c.startsWith(`${tableAlias.value.trim() || tbl}.`))
      .map((c) => (c.includes('.') ? c.split('.').slice(1).join('.') : c))
    if (primaryColsOnly.length > 0 && primaryColsOnly.length < primaryTableColumns.value.length) {
      chain.push(`    .fields(${JSON.stringify(primaryColsOnly.join(','))})`)
    }
    if (orderBys.value.length > 0) {
      const sortExpr = orderBys.value
        .filter((o) => o.column.trim())
        .map((o) => {
          const col = o.column.includes('.') ? o.column.split('.').slice(1).join('.') : o.column.trim()
          return o.direction === 'DESC' ? `-${col}` : col
        })
        .join(',')
      if (sortExpr) chain.push(`    .sort(${JSON.stringify(sortExpr)})`)
    }
    if (singleRowOutput.value) {
      bodyCode = `  const row = ${chain.join('\n')}\n    .first();\n  return row || ctx.error("Record not found", 404);`
    } else {
      chain.push('    .page(Number(req.query.page || 1))')
      chain.push(`    .perPage(Number(req.query.perPage || ${limitVal.value && !limitVal.value.startsWith(':') ? Number(limitVal.value) || 30 : 30}))`)
      bodyCode = `  return ${chain.join('\n')}\n    .list();`
    }
  } else if (queryOp.value === 'COUNT') {
    const filterArg = compiledWhereClause.value ? JSON.stringify(compiledWhereClause.value) : ''
    bodyCode = `  const total = ctx.table(${JSON.stringify(tbl)}).count(${filterArg});\n  return ctx.json({ total });`
  } else if (extraInsertTables.value.length > 0 || useTransaction.value) {
    const lines = []
    if (queryOp.value === 'INSERT') {
      lines.push(`    const primary = tx.table(${JSON.stringify(tbl)}).create(req.body);`)
    } else if (queryOp.value === 'UPDATE') {
      lines.push(`    const id = req.params.id ?? req.body?.id ?? req.query.id;`)
      lines.push(`    const primary = tx.table(${JSON.stringify(tbl)}).update(id, req.body);`)
    } else {
      lines.push(`    const id = req.params.id ?? req.body?.id ?? req.query.id;`)
      lines.push(`    const primary = tx.table(${JSON.stringify(tbl)}).delete(id);`)
    }

    extraInsertTables.value.forEach((item, idx) => {
      if (!item.table) return
      const act = (item.action || queryOp.value || 'INSERT').toUpperCase()
      const varName = `step${idx + 2}`
      if (act === 'INSERT') {
        if (item.isBatchArray) {
          const fkObj = queryOp.value === 'INSERT' && item.fkColumn
            ? `{ ...row, ${item.fkColumn}: primary.id }`
            : `row`
          lines.push(`    const ${varName} = (req.body?.${item.table} || req.body?.items || []).map((row) =>`)
          lines.push(`      tx.table(${JSON.stringify(item.table)}).create(${fkObj})`)
          lines.push(`    );`)
        } else {
          const fkLine = queryOp.value === 'INSERT' && item.fkColumn
            ? `{ ...(req.body?.${item.table} || {}), ${item.fkColumn}: primary.id }`
            : `req.body?.${item.table} || req.body`
          lines.push(`    const ${varName} = tx.table(${JSON.stringify(item.table)}).create(${fkLine});`)
        }
      } else if (act === 'UPDATE') {
        const wCol = item.whereColumn || 'id'
        lines.push(`    const ${varName} = tx.table(${JSON.stringify(item.table)}).update(req.body?.${item.table}_${wCol} ?? req.body?.${wCol}, req.body?.${item.table} || req.body);`)
      } else {
        const wCol = item.whereColumn || 'id'
        lines.push(`    const ${varName} = tx.table(${JSON.stringify(item.table)}).delete(req.body?.${item.table}_${wCol} ?? req.body?.${wCol});`)
      }
    })

    const extraNames = extraInsertTables.value.filter((x) => x.table).map((_, idx) => `step${idx + 2}`)
    const retObj = extraNames.length > 0 ? `{ primary, ${extraNames.join(', ')} }` : 'primary'
    const statusArg = queryOp.value === 'INSERT' ? ', 201' : ''
    bodyCode = `  // Note: Active Record mutations inside transaction auto-broadcast Realtime SSE after commit.\n  const result = ctx.db.transaction((tx) => {\n${lines.join('\n')}\n    return ${retObj};\n  });\n  return ctx.json(result${statusArg});`
  } else if (queryOp.value === 'INSERT') {
    bodyCode = `  const created = ctx.table(${JSON.stringify(tbl)}).create(req.body);\n  return ctx.json(created, 201);`
  } else if (queryOp.value === 'UPDATE') {
    bodyCode = `  const id = req.params.id ?? req.body?.id ?? req.query.id;\n  const updated = ctx.table(${JSON.stringify(tbl)}).update(id, req.body);\n  return ctx.json(updated);`
  } else {
    bodyCode = `  const id = req.params.id ?? req.body?.id ?? req.query.id;\n  const res = ctx.table(${JSON.stringify(tbl)}).delete(id);\n  return res.deleted ? ctx.json(res) : ctx.error("Record not found", 404);`
  }

  return `${cfg}\n\n/**\n * @param {import('./padibase').PadiRequest} req\n * @param {import('./padibase').PadiContext} ctx\n */\nexport default function handler(req, ctx) {\n${bodyCode}\n}\n`
})

const generatedPreviewCode = computed(() => {
  if (previewTab.value === 'ar_js') return generatedActiveRecordJs.value
  if (previewTab.value === 'sql_js') return generatedRawSqlJs.value
  return generatedSql.value
})

async function copyPreviewCode() {
  await copyToClipboard(generatedPreviewCode.value)
  const label =
    previewTab.value === 'ar_js'
      ? 'Active Record (JS)'
      : previewTab.value === 'sql_js'
        ? 'Raw SQL (JS)'
        : 'Raw SQL'
  $q.notify({
    type: 'positive',
    message: `${label} copied to clipboard`,
  })
}

function setNoLimitPreset() {
  singleRowOutput.value = false
  limitVal.value = ':limit'
  offsetVal.value = ''
  syncApiDefaultsForOp()
}

function togglePaginationParams() {
  if (!singleRowOutput.value && limitVal.value === ':limit' && offsetVal.value === ':offset') {
    setNoLimitPreset()
    return
  }
  singleRowOutput.value = false
  limitVal.value = ':limit'
  offsetVal.value = ':offset'
  syncApiDefaultsForOp()
}

const isPaginatedSelect = computed(() => {
  return (
    queryOp.value === 'SELECT' &&
    !singleRowOutput.value &&
    limitVal.value.trim() === ':limit' &&
    offsetVal.value.trim() === ':offset'
  )
})

const isAllRowsMode = computed(() => {
  return (
    queryOp.value === 'SELECT' &&
    !singleRowOutput.value &&
    !isPaginatedSelect.value &&
    !offsetVal.value.trim() &&
    (limitVal.value.trim() === ':limit' || !limitVal.value.trim())
  )
})

function sendToCustomApi() {
  const tbl = String(selectedTable.value || 'custom').replace(/[^a-zA-Z0-9_]/g, '_')
  const fnName = `${tbl}_${queryOp.value.toLowerCase()}`
  const code = outputMode.value === 'ar' ? generatedActiveRecordJs.value : generatedRawSqlJs.value
  const sampleBody = ['INSERT', 'UPDATE', 'DELETE'].includes(queryOp.value) ? nestedJsBodyObject.value : undefined
  sessionStorage.setItem('padi_qb_draft', JSON.stringify({ name: fnName, code, sampleBody }))
  router.push({
    path: '/endpoints',
    query: { fromQueryBuilder: '1' },
  })
}

// Live Execution Runner via PadiBase /api/transactions (Active Record) or /api/sql
async function runQuery() {
  executingQuery.value = true
  queryError.value = false
  const t0 = performance.now()

  try {
    const tbl = selectedTable.value || 'users'
    const isArMutation =
      ['INSERT', 'UPDATE', 'DELETE'].includes(queryOp.value) && previewTab.value === 'ar_js'

    if (isArMutation) {
      const bodyObj = nestedJsBodyObject.value || {}
      const excludedKeys = new Set()
      for (const item of extraInsertTables.value) {
        if (!item.table) continue
        excludedKeys.add(item.table)
        const wCol = item.whereColumn || 'id'
        excludedKeys.add(`${item.table}_${wCol}`)
      }

      const primaryData = {}
      for (const [k, v] of Object.entries(bodyObj)) {
        if (!excludedKeys.has(k)) {
          primaryData[k] = v
        }
      }

      const operations = []
      let primaryId = ''

      if (queryOp.value === 'INSERT') {
        const hasLinkedFk = extraInsertTables.value.some(
          (it) => it.table && (it.action || 'INSERT').toUpperCase() === 'INSERT' && it.fkColumn
        )
        if (hasLinkedFk) {
          primaryId = generatePadiId()
          primaryData.id = primaryId
        }
        operations.push({ action: 'create', collection: tbl, data: primaryData })
      } else if (queryOp.value === 'UPDATE') {
        const recId = String(liveParamValues.value[':id'] ?? paramsJsonObject.value.id ?? '')
        operations.push({ action: 'update', collection: tbl, id: recId, data: primaryData })
      } else {
        const recId = String(liveParamValues.value[':id'] ?? paramsJsonObject.value.id ?? '')
        operations.push({ action: 'delete', collection: tbl, id: recId })
      }

      for (const item of extraInsertTables.value) {
        if (!item.table) continue
        const act = (item.action || queryOp.value || 'INSERT').toUpperCase()
        if (act === 'INSERT' && item.isBatchArray) {
          const rows = Array.isArray(bodyObj[item.table]) ? bodyObj[item.table] : []
          for (const row of rows) {
            const rowData = { ...row }
            if (queryOp.value === 'INSERT' && item.fkColumn && primaryId) {
              rowData[item.fkColumn] = primaryId
            }
            operations.push({ action: 'create', collection: item.table, data: rowData })
          }
        } else if (act === 'INSERT') {
          const childData = { ...(bodyObj[item.table] || {}) }
          if (queryOp.value === 'INSERT' && item.fkColumn && primaryId) {
            childData[item.fkColumn] = primaryId
          }
          operations.push({ action: 'create', collection: item.table, data: childData })
        } else if (act === 'UPDATE') {
          const wCol = item.whereColumn || 'id'
          operations.push({
            action: 'update',
            collection: item.table,
            id: String(bodyObj[`${item.table}_${wCol}`] ?? ''),
            data: bodyObj[item.table] || {},
          })
        } else if (act === 'DELETE') {
          const wCol = item.whereColumn || 'id'
          operations.push({
            action: 'delete',
            collection: item.table,
            id: String(bodyObj[`${item.table}_${wCol}`] ?? ''),
          })
        }
      }

      const res = await apiFetch('/api/transactions', {
        method: 'POST',
        body: { operations },
      })
      executionDurationMs.value = Math.round(performance.now() - t0)
      queryResult.value = JSON.stringify(res, null, 2)
    } else {
      const params = { ...paramsJsonObject.value }
      if (queryOp.value === 'INSERT') {
        if (primaryTableColumns.value.includes('id') && !liveParamValues.value[':id']) {
          params.id = generatePadiId()
        }
        for (const item of extraInsertTables.value) {
          if (
            item.table &&
            (item.action || 'INSERT').toUpperCase() === 'INSERT' &&
            getTableColumns(item.table).includes('id') &&
            !liveParamValues.value[`:${item.table}_id`]
          ) {
            params[`${item.table}_id`] = generatePadiId()
          }
        }
      }

      const res = await apiFetch('/api/sql', {
        method: 'POST',
        fullResponse: isPaginatedSelect.value,
        body: {
          sql: generatedSql.value,
          params,
          transaction: isTransactionActive.value,
          single_row: Boolean(singleRowOutput.value),
        },
      })

      executionDurationMs.value = Math.round(performance.now() - t0)
      queryResult.value = JSON.stringify(res, null, 2)
    }
  } catch (e) {
    executionDurationMs.value = Math.round(performance.now() - t0)
    queryError.value = true
    queryResult.value = JSON.stringify({ error: e.message }, null, 2)
  } finally {
    executingQuery.value = false
  }
}
</script>

<style scoped lang="scss">
.qb-header {
  min-height: 58px;
  gap: 8px;
  flex-shrink: 0;
}

.qb-icon-box {
  width: 36px;
  height: 36px;
  border-radius: 10px;
  background: linear-gradient(135deg, #0891b2 0%, #10b981 100%);
}

.qb-card {
  border-radius: 14px;
}

.qb-alias-input {
  max-width: 70px;
}

.qb-op-group {
  border-radius: 10px;
  padding: 3px;
  gap: 4px;
}

.qb-op-btn {
  padding: 6px 4px;
  font-size: 11px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: #94a3b8;
  transition: all 0.15s ease;
  &--active {
    background: #059669;
    color: #ffffff;
  }
}

.qb-col-chip {
  padding: 3px 8px;
  font-size: 10px;
}

.qb-op-select {
  max-width: 95px;
}

.qb-join-op {
  max-width: 55px;
}


.qb-sql-textarea {
  padding: 12px;
  border-radius: 10px;
  font-size: 12px;
  line-height: 1.5;
}

.qb-result-pre {
  border-radius: 10px;
  max-height: 280px;
  max-width: 100%;
  font-size: 11px;
  white-space: pre-wrap;
  word-break: break-word;
  overflow-wrap: anywhere;
}

.max-h-160 {
  max-height: 160px;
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

.mode-icon-box--indigo {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  background: #4f46e5;
}
</style>
