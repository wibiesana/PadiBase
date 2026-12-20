<template>
  <div class="is-flex is-flex-direction-column is-gap-3">
    <!-- Top Header & Actions -->
    <div class="settings-card">
      <div class="settings-card-header">
        <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-2">
          <div class="cron-icon-box">
            <i class="fa-solid fa-clock"></i>
          </div>
          <div>
            <div class="cron-card-title">Cron &amp; Scheduled Tasks</div>
            <div class="cron-card-sub">
              Automate periodic SQL statements, data housekeeping, and HTTP API/webhook triggers.
            </div>
          </div>
        </div>
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-2">
          <button
            type="button"
            class="button is-dark is-outlined is-small rounded-borders"
            :disabled="loadingJobs"
            @click="loadCronJobs"
          >
            <i class="fa-solid fa-rotate text-caption-10" :class="{ 'fa-spin': loadingJobs }"></i>
            <span>Refresh</span>
          </button>
          <button
            type="button"
            class="button is-primary is-small rounded-borders"
            @click="openJobModal()"
          >
            <i class="fa-solid fa-plus text-caption-10"></i>
            <span>Add Scheduled Task</span>
          </button>
        </div>
      </div>

      <!-- Quick Stats Bar -->
      <div class="cron-stats-grid">
        <div class="cron-stat-tile">
          <div class="cron-stat-label">Total Tasks</div>
          <div class="cron-stat-value">{{ jobs.length }}</div>
        </div>
        <div class="cron-stat-tile">
          <div class="cron-stat-label">Active Tasks</div>
          <div class="cron-stat-value has-text-primary">{{ activeCount }}</div>
        </div>
        <div class="cron-stat-tile">
          <div class="cron-stat-label">Scheduler Engine</div>
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-2 mt-2 is-size-7 has-text-weight-bold">
            <span class="pulse-dot"></span>
            <span>15s Loop (Tokio)</span>
          </div>
        </div>
        <div class="cron-stat-tile">
          <div class="cron-stat-label">Execution Support</div>
          <div class="is-flex is-align-items-center is-flex-wrap-nowrap is-gap-1 mt-2">
            <span class="padi-badge-purple is-family-monospace rounded-borders text-caption-10">SQL</span>
            <span class="has-text-grey">&bull;</span>
            <span class="tag is-info is-light is-family-monospace rounded-borders text-caption-10">HTTP</span>
            <span class="has-text-grey">&bull;</span>
            <span class="tag is-warning is-light is-family-monospace rounded-borders text-caption-10">FN</span>
          </div>
        </div>
      </div>

      <!-- Loading State -->
      <div v-if="loadingJobs && jobs.length === 0" class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center py-6 is-size-7 has-text-grey-light is-gap-1">
        <i class="fa-solid fa-circle-notch fa-spin has-text-primary"></i>
        <span>Loading scheduled tasks...</span>
      </div>

      <!-- Empty State -->
      <div v-else-if="jobs.length === 0" class="has-text-centered py-6 is-gap-1">
        <div class="empty-icon-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center padi-bg-surface padi-border rounded-borders mx-auto">
          <i class="fa-solid fa-clock-rotate-left has-text-grey is-size-5"></i>
        </div>
        <div class="is-size-6 has-text-weight-bold">No scheduled tasks configured yet</div>
        <div class="is-size-7 has-text-grey-light text-caption-11 mx-auto" style="max-width: 440px">
          Create background cron jobs to periodically run SQL maintenance queries, clean up old records, or trigger external HTTP API webhooks.
        </div>
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center is-gap-1 pt-2">
          <button
            type="button"
            class="button is-dark is-outlined is-small rounded-borders text-caption-11"
            @click="openPresetModal('vacuum')"
          >
            <i class="fa-solid fa-broom has-text-warning text-caption-10"></i>
            <span>Preset: Daily VACUUM</span>
          </button>
          <button
            type="button"
            class="button is-dark is-outlined is-small rounded-borders text-caption-11"
            @click="openPresetModal('health')"
          >
            <i class="fa-solid fa-heart-pulse has-text-info text-caption-10"></i>
            <span>Preset: Hourly Health Ping</span>
          </button>
        </div>
      </div>

      <!-- Tasks Table -->
      <b-table
        v-else
        :data="jobs"
        striped
        hoverable
        narrowed
        mobile-cards
        class="padi-buefy-table"
      >
        <b-table-column field="enabled" label="ACTIVE" width="76" v-slot="props">
          <b-switch
            :model-value="props.row.enabled"
            type="is-primary"
            size="is-small"
            @update:model-value="(val) => toggleEnabled(props.row, val)"
          />
        </b-table-column>

        <b-table-column field="name" label="TASK DETAILS" v-slot="props">
          <div>
            <div class="is-flex is-align-items-center is-flex-wrap-wrap is-gap-1">
              <span class="has-text-weight-bold">{{ props.row.name }}</span>
              <span
                v-if="(props.row.job_type || 'sql').toLowerCase() === 'sql'"
                class="padi-badge-purple is-family-monospace rounded-borders text-caption-10"
              >
                <i class="fa-solid fa-database mr-1 text-caption-9"></i>SQL
              </span>
              <span
                v-else-if="(props.row.job_type || '').toLowerCase() === 'function'"
                class="tag is-warning is-light is-family-monospace rounded-borders text-caption-10"
              >
                <i class="fa-solid fa-bolt mr-1 text-caption-9"></i>FN
              </span>
              <span
                v-else
                class="tag is-info is-light is-family-monospace rounded-borders text-caption-10"
              >
                <i class="fa-solid fa-globe mr-1 text-caption-9"></i>HTTP {{ props.row.http_method || 'GET' }}
              </span>
            </div>
            <div
              class="is-family-monospace has-text-grey text-caption-10 ellipsis mt-1"
              style="max-width: 280px"
              :title="getDetailSnippet(props.row)"
            >
              {{ getDetailSnippet(props.row) }}
            </div>
          </div>
        </b-table-column>

        <b-table-column field="schedule" label="SCHEDULE" v-slot="props">
          <div>
            <div class="is-family-monospace has-text-weight-bold">{{ props.row.schedule }}</div>
            <div class="has-text-grey text-caption-10">{{ describeCronSchedule(props.row.schedule) }}</div>
          </div>
        </b-table-column>

        <b-table-column field="next_run_at" label="NEXT RUN" v-slot="props">
          <span v-if="props.row.enabled && props.row.next_run_at" class="is-family-monospace text-caption-11">
            {{ formatDateTime(props.row.next_run_at) }}
          </span>
          <span v-else class="has-text-grey text-italic text-caption-11">Paused</span>
        </b-table-column>

        <b-table-column field="last_status" label="LAST EXECUTION" v-slot="props">
          <div>
            <div>
              <span
                v-if="props.row.last_status === 'success'"
                class="tag is-primary is-light is-family-monospace rounded-borders text-caption-10"
              >
                <i class="fa-solid fa-circle-check mr-1"></i>success ({{ props.row.last_duration_ms ?? 0 }}ms)
              </span>
              <span
                v-else-if="props.row.last_status === 'failed'"
                class="tag is-danger is-light is-family-monospace rounded-borders text-caption-10"
                :title="props.row.last_error || ''"
              >
                <i class="fa-solid fa-triangle-exclamation mr-1"></i>failed ({{ props.row.last_duration_ms ?? 0 }}ms)
              </span>
              <span v-else class="tag is-light is-family-monospace rounded-borders text-caption-10">
                Never run
              </span>
            </div>
            <div class="is-family-monospace has-text-grey text-caption-10 mt-1">
              {{ props.row.last_run_at ? formatDateTime(props.row.last_run_at) : '--' }}
            </div>
          </div>
        </b-table-column>

        <b-table-column field="actions" label="ACTIONS" v-slot="props">
          <div class="is-flex is-align-items-center is-justify-content-flex-end is-flex-wrap-nowrap is-gap-1">
            <button
              type="button"
              class="button is-dark is-outlined is-small rounded-borders text-caption-11"
              title="Trigger manual execution now"
              :disabled="runningJobId === props.row.id"
              @click="runJobNow(props.row)"
            >
              <i
                :class="runningJobId === props.row.id ? 'fa-solid fa-circle-notch fa-spin text-emerald' : 'fa-solid fa-play has-text-primary'"
              ></i>
            </button>
            <button
              type="button"
              class="button is-dark is-outlined is-small rounded-borders text-caption-11"
              title="View execution log & output"
              @click="openResultModal(props.row)"
            >
              <i class="fa-solid fa-file-lines has-text-info"></i>
            </button>
            <button
              type="button"
              class="button is-dark is-outlined is-small rounded-borders text-caption-11"
              title="Edit task"
              @click="openJobModal(props.row)"
            >
              <i class="fa-solid fa-pen has-text-link"></i>
            </button>
            <button
              type="button"
              class="button is-danger is-small rounded-borders text-caption-11"
              title="Delete task"
              @click="confirmDeleteJob(props.row)"
            >
              <i class="fa-solid fa-trash"></i>
            </button>
          </div>
        </b-table-column>
      </b-table>
    </div>

    <!-- Add / Edit Scheduled Task Drawer -->
    <b-modal v-model="showJobModal"   has-modal-card :can-cancel="['escape', 'outside']" class="padi-buefy-drawer">
      <div class="padi-drawer-card is-flex is-flex-direction-column full-height is-flex-wrap-nowrap cron-drawer-card">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b padi-bg-surface is-flex-shrink-0">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <div class="cron-icon-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light rounded-borders">
              <i class="fa-solid fa-clock text-caption-11"></i>
            </div>
            <div>
              <div class="is-size-6 has-text-weight-bold">
                {{ form.id ? 'Edit Scheduled Task' : 'Add Scheduled Task' }}
              </div>
              <div class="is-size-7 has-text-grey-light text-caption-10">
                Run database SQL queries or call external API webhooks automatically.
              </div>
            </div>
          </div>
          <b-button outlined rounded size="is-small" type="is-dark" @click="showJobModal = false"><i class="fa-solid fa-xmark"></i></b-button>
        </div>

        <section class="is-flex-grow-1 scroll is-gap-2 p-5">
          <div>
            <label class="is-block is-size-7 has-text-weight-bold mb-1">
              Task Name <span class="has-text-danger">*</span>
            </label>
            <input
              v-model="form.name"
              placeholder="e.g. Daily Database Cleanup or Webhook Sync"
              class="input is-small is-fullwidth rounded-borders"
            />
          </div>

          <div class="is-gap-1">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between">
              <label class="is-size-7 has-text-weight-bold">
                Schedule Builder &amp; Cron Expression <span class="has-text-danger">*</span>
              </label>
              <span class="is-family-monospace has-text-primary text-caption-11 has-text-weight-bold">
                {{ describeCronSchedule(form.schedule) }}
              </span>
            </div>

            <!-- Mode Selector -->
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
              <button
                v-for="m in scheduleModes"
                :key="m.id"
                type="button"
                class="rounded-borders text-caption-10"
                :class="scheduleMode === m.id ? 'button is-primary is-small' : 'button is-dark is-outlined is-small'"
                style="padding: 4px 9px"
                @click="setScheduleMode(m.id)"
              >
                {{ m.label }}
              </button>
            </div>

            <!-- Visual Builder Controls -->
            <div v-if="scheduleMode !== 'custom'" class="p-2 padi-bg-surface padi-border rounded-borders is-gap-1">
              <!-- Interval -->
              <div v-if="scheduleMode === 'interval'" class="columns is-multiline is-variable is-2 is-align-items-center">
                <div class="column is-4">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Every</label>
                  <select
                    v-model.number="builder.intervalVal"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @change="applyBuilderToSchedule"
                  >
                    <option v-for="v in intervalValueOptions" :key="v" :value="v">{{ v }}</option>
                  </select>
                </div>
                <div class="col-8">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Unit</label>
                  <select
                    v-model="builder.intervalUnit"
                    class="input is-small is-fullwidth rounded-borders"
                    @change="onIntervalUnitChange"
                  >
                    <option value="m">Minutes</option>
                    <option value="h">Hours</option>
                  </select>
                </div>
              </div>

              <!-- Daily -->
              <div v-else-if="scheduleMode === 'daily'" class="columns is-multiline is-variable is-2 is-align-items-center">
                <div class="column is-6">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Hour (0–23 UTC)</label>
                  <input
                    v-model.number="builder.hour"
                    type="number"
                    min="0"
                    max="23"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="column is-6">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Minute (0–59)</label>
                  <input
                    v-model.number="builder.minute"
                    type="number"
                    min="0"
                    max="59"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
              </div>

              <!-- Specific Days (Weekly) -->
              <div v-else-if="scheduleMode === 'weekly'" class="is-gap-1">
                <div>
                  <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between mb-1">
                    <span class="text-caption-10 has-text-grey">Select Day(s)</span>
                    <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                      <button
                        type="button"
                        class="button is-dark is-outlined is-small rounded-borders text-caption-9"
                        style="padding: 2px 6px"
                        @click="setWeekdaySet([1, 2, 3, 4, 5])"
                      >
                        Weekdays (Mon–Fri)
                      </button>
                      <button
                        type="button"
                        class="button is-dark is-outlined is-small rounded-borders text-caption-9"
                        style="padding: 2px 6px"
                        @click="setWeekdaySet([0, 6])"
                      >
                        Weekend (Sat–Sun)
                      </button>
                    </div>
                  </div>
                  <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
                    <button
                      v-for="d in weekdayOptions"
                      :key="d.val"
                      type="button"
                      class="rounded-borders text-caption-10 is-family-monospace"
                      :class="builder.weekdays.includes(d.val) ? 'button is-primary is-small' : 'button is-dark is-outlined is-small'"
                      style="padding: 4px 8px"
                      @click="toggleWeekday(d.val)"
                    >
                      {{ d.label }}
                    </button>
                  </div>
                </div>
                <div class="columns is-multiline is-variable is-2">
                  <div class="column is-6">
                    <label class="is-block text-caption-10 has-text-grey mb-1">Hour (0–23 UTC)</label>
                    <input
                      v-model.number="builder.hour"
                      type="number"
                      min="0"
                      max="23"
                      class="input is-small is-fullwidth is-family-monospace rounded-borders"
                      @input="applyBuilderToSchedule"
                    />
                  </div>
                  <div class="column is-6">
                    <label class="is-block text-caption-10 has-text-grey mb-1">Minute (0–59)</label>
                    <input
                      v-model.number="builder.minute"
                      type="number"
                      min="0"
                      max="59"
                      class="input is-small is-fullwidth is-family-monospace rounded-borders"
                      @input="applyBuilderToSchedule"
                    />
                  </div>
                </div>
              </div>

              <!-- Monthly -->
              <div v-else-if="scheduleMode === 'monthly'" class="columns is-multiline is-variable is-2">
                <div class="column is-4">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Day (1–31)</label>
                  <input
                    v-model.number="builder.day"
                    type="number"
                    min="1"
                    max="31"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="column is-4">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Hour (0–23 UTC)</label>
                  <input
                    v-model.number="builder.hour"
                    type="number"
                    min="0"
                    max="23"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="column is-4">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Minute (0–59)</label>
                  <input
                    v-model.number="builder.minute"
                    type="number"
                    min="0"
                    max="59"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
              </div>

              <!-- Yearly -->
              <div v-else-if="scheduleMode === 'yearly'" class="is-flex is-flex-wrap-wrap is-gap-1">
                <div class="col-5">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Month</label>
                  <select
                    v-model.number="builder.month"
                    class="input is-small is-fullwidth rounded-borders"
                    @change="applyBuilderToSchedule"
                  >
                    <option v-for="mo in monthOptions" :key="mo.val" :value="mo.val">{{ mo.label }}</option>
                  </select>
                </div>
                <div class="col-3">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Day</label>
                  <input
                    v-model.number="builder.day"
                    type="number"
                    min="1"
                    max="31"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="col-2">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Hr</label>
                  <input
                    v-model.number="builder.hour"
                    type="number"
                    min="0"
                    max="23"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="col-2">
                  <label class="is-block text-caption-10 has-text-grey mb-1">Min</label>
                  <input
                    v-model.number="builder.minute"
                    type="number"
                    min="0"
                    max="59"
                    class="input is-small is-fullwidth is-family-monospace rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
              </div>

              <div class="text-caption-10 has-text-grey">
                All times are evaluated in UTC (WIB = UTC+7).
              </div>
            </div>

            <!-- Raw Cron Expression Input -->
            <input
              v-model="form.schedule"
              placeholder="*/15 * * * * or @daily or @yearly"
              class="input is-small is-fullwidth is-family-monospace rounded-borders"
              @input="onManualScheduleInput"
            />
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1 pt-1">
              <button
                v-for="preset in schedulePresets"
                :key="preset.expr"
                type="button"
                class="button is-dark is-outlined is-small rounded-borders text-caption-10"
                style="padding: 3px 8px"
                @click="applyPresetSchedule(preset.expr)"
              >
                {{ preset.label }}
              </button>
            </div>
            <div class="has-text-grey text-caption-10">
              Format: <code class="is-family-monospace">min hour day month weekday</code> (0=Sun) or macros like
              <code class="is-family-monospace">@hourly</code>, <code class="is-family-monospace">@daily</code>,
              <code class="is-family-monospace">@yearly</code>, <code class="is-family-monospace">@every 30m</code>.
            </div>
          </div>

          <!-- Task Type Toggle -->
          <div>
            <label class="is-block is-size-7 has-text-weight-bold mb-1">Task Type</label>
            <div class="columns is-multiline is-variable is-2">
              <div class="column is-4">
                <button
                  type="button"
                  class="is-fullwidth rounded-borders is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center is-gap-1"
                  :class="form.job_type === 'sql' ? 'button is-primary is-small' : 'button is-dark is-outlined is-small'"
                  @click="form.job_type = 'sql'"
                >
                  <i class="fa-solid fa-database text-caption-11"></i>
                  <span>SQL</span>
                </button>
              </div>
              <div class="column is-4">
                <button
                  type="button"
                  class="is-fullwidth rounded-borders is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center is-gap-1"
                  :class="form.job_type === 'http' ? 'button is-info is-small' : 'button is-dark is-outlined is-small'"
                  @click="form.job_type = 'http'"
                >
                  <i class="fa-solid fa-globe text-caption-11"></i>
                  <span>HTTP API</span>
                </button>
              </div>
              <div class="column is-4">
                <button
                  type="button"
                  class="is-fullwidth rounded-borders is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center is-gap-1"
                  :class="form.job_type === 'function' ? 'button is-warning is-small' : 'button is-dark is-outlined is-small'"
                  @click="form.job_type = 'function'"
                >
                  <i class="fa-solid fa-bolt text-caption-11"></i>
                  <span>JS Function</span>
                </button>
              </div>
            </div>
          </div>

          <!-- SQL Configuration Pane -->
          <div v-if="form.job_type === 'sql'" class="p-4 padi-bg-surface padi-border rounded-borders is-gap-1">
            <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between">
              <label class="is-size-7 has-text-weight-bold">
                SQL Statement(s) <span class="has-text-danger">*</span>
              </label>
              <span class="text-caption-10 has-text-grey">Multi-statement separated by semicolon (;)</span>
            </div>
            <textarea
              v-model="form.sql_query"
              rows="5"
              placeholder="DELETE FROM logs WHERE created_at < datetime('now', '-30 days');&#10;VACUUM;"
              class="input is-small is-fullwidth is-family-monospace rounded-borders"
              style="resize: vertical"
            ></textarea>
            <div class="text-caption-10 has-text-grey">
              Executed directly on the active database pool (SQLite / MySQL / Postgres).
            </div>
          </div>

          <!-- JS Function Configuration Pane -->
          <div v-else-if="form.job_type === 'function'" class="p-4 padi-bg-surface padi-border rounded-borders is-gap-1">
            <div>
              <label class="is-block is-size-7 has-text-weight-bold mb-1">
                Server-Side Function <span class="has-text-danger">*</span>
              </label>
              <select
                v-if="availableFunctions.length > 0"
                v-model="form.function_name"
                class="input is-small is-fullwidth is-family-monospace rounded-borders mb-1"
              >
                <option value="" disabled>-- Select a function from padi_functions/ --</option>
                <option v-for="fn in availableFunctions" :key="fn.name" :value="fn.name">
                  {{ fn.name }}.js (/api/fn/{{ fn.name }})
                </option>
              </select>
              <input
                v-model="form.function_name"
                placeholder="e.g. cleanup or reports/daily_summary"
                class="input is-small is-fullwidth is-family-monospace rounded-borders"
              />
            </div>
            <div>
              <label class="is-block is-size-7 has-text-weight-bold mb-1">
                JSON Payload (req.body, optional)
              </label>
              <textarea
                v-model="form.function_payload"
                rows="3"
                placeholder='{ "source": "cron" }'
                class="input is-small is-fullwidth is-family-monospace rounded-borders"
              ></textarea>
            </div>
          </div>

          <!-- HTTP Configuration Pane -->
          <div v-else class="p-4 padi-bg-surface padi-border rounded-borders is-gap-1">
            <div class="columns is-multiline is-variable is-2">
              <div class="column is-4">
                <label class="is-block is-size-7 has-text-weight-bold mb-1">HTTP Method</label>
                <select v-model="form.http_method" class="input is-small is-fullwidth is-family-monospace rounded-borders">
                  <option value="GET">GET</option>
                  <option value="POST">POST</option>
                  <option value="PUT">PUT</option>
                  <option value="DELETE">DELETE</option>
                  <option value="PATCH">PATCH</option>
                  <option value="HEAD">HEAD</option>
                </select>
              </div>
              <div class="col-8">
                <label class="is-block is-size-7 has-text-weight-bold mb-1">
                  Endpoint URL <span class="has-text-danger">*</span>
                </label>
                <input
                  v-model="form.http_url"
                  placeholder="/api/health or https://api.site.com/hook"
                  class="input is-small is-fullwidth is-family-monospace rounded-borders"
                />
              </div>
            </div>
            <div class="text-caption-10 has-text-grey">
              Relative paths starting with <code class="is-family-monospace">/api/...</code> automatically target this local PadiBase instance.
            </div>

            <div>
              <label class="is-block is-size-7 has-text-weight-bold mb-1">
                Headers (JSON Object, optional)
              </label>
              <textarea
                v-model="form.http_headers_raw"
                rows="2"
                placeholder='{ "Authorization": "Bearer token", "X-Key": "123" }'
                class="input is-small is-fullwidth is-family-monospace rounded-borders"
              ></textarea>
            </div>

            <div>
              <label class="is-block is-size-7 has-text-weight-bold mb-1">
                Request Body (for POST/PUT/PATCH, optional)
              </label>
              <textarea
                v-model="form.http_body"
                rows="3"
                placeholder='{ "event": "cron_tick", "source": "padibase" }'
                class="input is-small is-fullwidth is-family-monospace rounded-borders"
              ></textarea>
            </div>
          </div>

          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <b-switch v-model="form.enabled" type="is-primary" size="is-small"  />
            <span class="is-size-7 is-clickable" @click="form.enabled = !form.enabled">
              Enable this task immediately
            </span>
          </div>
        </section>

        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-flex-end px-5 py-4 padi-border-t padi-bg-surface is-flex-shrink-0 is-gap-1">
          <button  type="button" class="button is-dark is-outlined is-small rounded-borders">
            Cancel
          </button>
          <button
            type="button"
            class="button is-primary is-small rounded-borders"
            :disabled="savingJob"
            @click="saveJob"
          >
            <i class="fa-solid fa-floppy-disk text-caption-10"></i>
            <span>{{ savingJob ? 'Saving...' : 'Save Task' }}</span>
          </button>
        </div>
      </div>
    </b-modal>

    <!-- Execution Log Drawer -->
    <b-modal v-model="showResultModal"   has-modal-card :can-cancel="['escape', 'outside']" class="padi-buefy-drawer">
      <div class="padi-drawer-card is-flex is-flex-direction-column full-height is-flex-wrap-nowrap cron-result-drawer-card">
        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-space-between px-5 py-4 padi-border-b padi-bg-surface is-flex-shrink-0">
          <div class="is-flex is-flex-wrap-wrap is-align-items-center is-gap-1">
            <div class="cron-icon-box is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-center tag is-primary is-light rounded-borders">
              <i class="fa-solid fa-terminal text-caption-11"></i>
            </div>
            <div>
              <div class="text-caption-10 has-text-weight-bold is-uppercase has-text-primary">Execution Log</div>
              <div class="is-size-6 has-text-weight-bold is-family-monospace">
                {{ selectedJob?.name || 'Task' }}
              </div>
            </div>
          </div>
          <b-button outlined rounded size="is-small" type="is-dark" @click="showResultModal = false"><i class="fa-solid fa-xmark"></i></b-button>
        </div>

        <section v-if="selectedJob" class="is-flex-grow-1 scroll is-gap-2 p-5">
          <div class="columns is-multiline is-variable is-2 p-2 padi-bg-surface padi-border rounded-borders">
            <div class="column is-4">
              <div class="text-caption-10 has-text-weight-bold is-uppercase has-text-grey">Status</div>
              <div
                class="is-family-monospace has-text-weight-bold is-size-7 mt-1"
                :class="selectedJob.last_status === 'success' ? 'has-text-primary' : selectedJob.last_status === 'failed' ? 'has-text-danger' : 'has-text-grey'"
              >
                {{ (selectedJob.last_status || 'Never executed').toUpperCase() }}
              </div>
            </div>
            <div class="column is-4">
              <div class="text-caption-10 has-text-weight-bold is-uppercase has-text-grey">Duration</div>
              <div class="is-family-monospace is-size-7 mt-1">
                {{ selectedJob.last_duration_ms != null ? `${selectedJob.last_duration_ms} ms` : '--' }}
              </div>
            </div>
            <div class="column is-4">
              <div class="text-caption-10 has-text-weight-bold is-uppercase has-text-grey">Executed At</div>
              <div class="is-family-monospace text-caption-11 mt-1">
                {{ selectedJob.last_run_at ? formatDateTime(selectedJob.last_run_at) : '--' }}
              </div>
            </div>
          </div>

          <div>
            <div class="is-size-7 has-text-weight-bold mb-1">Output / Result</div>
            <pre
              class="p-4 padi-bg-code padi-border has-text-primary is-family-monospace text-caption-11 rounded-borders overflow-auto"
              style="max-height: 220px; white-space: pre-wrap; margin: 0"
            >{{ selectedJob.last_result || (selectedJob.last_status ? '(No textual output)' : 'Task has not executed yet.') }}</pre>
          </div>

          <div v-if="selectedJob.last_error">
            <div class="is-size-7 has-text-weight-bold has-text-danger mb-1">Error Details</div>
            <pre
              class="p-4 padi-bg-code padi-border has-text-danger is-family-monospace text-caption-11 rounded-borders overflow-auto"
              style="max-height: 160px; white-space: pre-wrap; margin: 0"
            >{{ selectedJob.last_error }}</pre>
          </div>
        </section>

        <div class="is-flex is-flex-wrap-wrap is-align-items-center is-justify-content-flex-end px-5 py-4 padi-border-t padi-bg-surface is-flex-shrink-0">
          <button type="button" class="button is-dark is-outlined is-small rounded-borders" @click="showResultModal = false">Close</button>
        </div>
      </div>
    </b-modal>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { useBuefyUi } from '@/utils/buefyUi'
import { apiFetch } from '../../utils/api'
import ConfirmDialog from '../../components/ConfirmDialog.vue'

const ui = useBuefyUi()

const jobs = ref([])
const availableFunctions = ref([])
const loadingJobs = ref(false)
const savingJob = ref(false)
const runningJobId = ref('')
const showJobModal = ref(false)
const showResultModal = ref(false)
const selectedJob = ref(null)

const scheduleModes = [
  { id: 'interval', label: 'Interval' },
  { id: 'daily', label: 'Daily' },
  { id: 'weekly', label: 'Specific Days' },
  { id: 'monthly', label: 'Monthly' },
  { id: 'yearly', label: 'Yearly' },
  { id: 'custom', label: 'Custom' },
]

const weekdayOptions = [
  { val: 0, label: 'Sun' },
  { val: 1, label: 'Mon' },
  { val: 2, label: 'Tue' },
  { val: 3, label: 'Wed' },
  { val: 4, label: 'Thu' },
  { val: 5, label: 'Fri' },
  { val: 6, label: 'Sat' },
]

const monthOptions = [
  { val: 1, label: 'January' },
  { val: 2, label: 'February' },
  { val: 3, label: 'March' },
  { val: 4, label: 'April' },
  { val: 5, label: 'May' },
  { val: 6, label: 'June' },
  { val: 7, label: 'July' },
  { val: 8, label: 'August' },
  { val: 9, label: 'September' },
  { val: 10, label: 'October' },
  { val: 11, label: 'November' },
  { val: 12, label: 'December' },
]

const schedulePresets = [
  { label: 'Every 5m', expr: '*/5 * * * *' },
  { label: 'Every 15m', expr: '*/15 * * * *' },
  { label: 'Hourly', expr: '0 * * * *' },
  { label: 'Daily', expr: '0 0 * * *' },
  { label: 'Weekdays', expr: '0 0 * * 1-5' },
  { label: 'Weekly', expr: '0 0 * * 0' },
  { label: 'Monthly', expr: '0 0 1 * *' },
  { label: 'Yearly', expr: '0 0 1 1 *' },
]

const scheduleMode = ref('interval')
const builder = ref({
  intervalVal: 15,
  intervalUnit: 'm',
  minute: 0,
  hour: 0,
  day: 1,
  month: 1,
  weekdays: [1],
})

const intervalValueOptions = computed(() =>
  builder.value.intervalUnit === 'm' ? [1, 5, 10, 15, 30] : [1, 2, 3, 4, 6, 12]
)

const defaultForm = () => ({
  id: '',
  name: '',
  schedule: '*/15 * * * *',
  job_type: 'sql',
  enabled: true,
  sql_query: '',
  http_method: 'GET',
  http_url: '',
  http_headers_raw: '',
  http_body: '',
  function_name: '',
  function_payload: '',
})

const form = ref(defaultForm())

const activeCount = computed(() => jobs.value.filter((j) => j.enabled).length)

onMounted(() => {
  loadCronJobs()
  loadAvailableFunctions()
})

async function loadAvailableFunctions() {
  try {
    const res = await apiFetch('/api/functions')
    availableFunctions.value = Array.isArray(res) ? res : res?.items || []
  } catch {
    availableFunctions.value = []
  }
}

function pad2(n) {
  return String(Math.max(0, Number(n) || 0)).padStart(2, '0')
}

function clampInt(val, min, max, fallback) {
  const n = Number.parseInt(val, 10)
  if (Number.isNaN(n)) return fallback
  return Math.min(max, Math.max(min, n))
}

function parseDowToken(spec) {
  const days = new Set()
  for (const part of spec.split(',')) {
    const trimmed = part.trim()
    if (!trimmed) continue
    if (trimmed.includes('-')) {
      const [sStr, eStr] = trimmed.split('-')
      const s = Number.parseInt(sStr, 10)
      const e = Number.parseInt(eStr, 10)
      if (!Number.isNaN(s) && !Number.isNaN(e) && s <= e && s >= 0 && e <= 7) {
        for (let i = s; i <= e; i++) days.add(i === 7 ? 0 : i)
      }
    } else {
      const n = Number.parseInt(trimmed, 10)
      if (!Number.isNaN(n) && n >= 0 && n <= 7) {
        days.add(n === 7 ? 0 : n)
      }
    }
  }
  return Array.from(days).sort((a, b) => a - b)
}

function formatWeekdaysLabel(days) {
  if (!days.length) return ''
  const key = days.join(',')
  if (key === '1,2,3,4,5') return 'Weekdays (Mon–Fri)'
  if (key === '0,6') return 'Weekend (Sat–Sun)'
  return days.map((d) => weekdayOptions.find((w) => w.val === d)?.label || d).join(', ')
}

function setScheduleMode(mode) {
  scheduleMode.value = mode
  if (mode !== 'custom') {
    applyBuilderToSchedule()
  }
}

function onIntervalUnitChange() {
  if (builder.value.intervalUnit === 'm' && ![1, 5, 10, 15, 30].includes(builder.value.intervalVal)) {
    builder.value.intervalVal = 15
  } else if (builder.value.intervalUnit === 'h' && ![1, 2, 3, 4, 6, 12].includes(builder.value.intervalVal)) {
    builder.value.intervalVal = 1
  }
  applyBuilderToSchedule()
}

function toggleWeekday(dayVal) {
  const list = builder.value.weekdays
  if (list.includes(dayVal)) {
    if (list.length <= 1) return
    builder.value.weekdays = list.filter((d) => d !== dayVal)
  } else {
    builder.value.weekdays = [...list, dayVal].sort((a, b) => a - b)
  }
  applyBuilderToSchedule()
}

function setWeekdaySet(days) {
  builder.value.weekdays = [...days].sort((a, b) => a - b)
  applyBuilderToSchedule()
}

function applyBuilderToSchedule() {
  const b = builder.value
  const min = clampInt(b.minute, 0, 59, 0)
  const hr = clampInt(b.hour, 0, 23, 0)
  const day = clampInt(b.day, 1, 31, 1)
  const month = clampInt(b.month, 1, 12, 1)

  if (scheduleMode.value === 'interval') {
    const val = clampInt(b.intervalVal, 1, 59, 15)
    if (b.intervalUnit === 'm') {
      form.value.schedule = val === 1 ? '* * * * *' : `*/${val} * * * *`
    } else {
      form.value.schedule = val === 1 ? '0 * * * *' : `0 */${val} * * *`
    }
  } else if (scheduleMode.value === 'daily') {
    form.value.schedule = `${min} ${hr} * * *`
  } else if (scheduleMode.value === 'weekly') {
    const sorted = [...(b.weekdays.length ? b.weekdays : [1])].sort((a, bVal) => a - bVal)
    const dowExpr = sorted.join(',') === '1,2,3,4,5' ? '1-5' : sorted.join(',')
    form.value.schedule = `${min} ${hr} * * ${dowExpr}`
  } else if (scheduleMode.value === 'monthly') {
    form.value.schedule = `${min} ${hr} ${day} * *`
  } else if (scheduleMode.value === 'yearly') {
    form.value.schedule = `${min} ${hr} ${day} ${month} *`
  }
}

function syncBuilderFromSchedule(expr) {
  const raw = (expr || '').trim().toLowerCase()
  let normalized = raw
  if (raw === '@yearly' || raw === '@annually') normalized = '0 0 1 1 *'
  else if (raw === '@monthly') normalized = '0 0 1 * *'
  else if (raw === '@weekly') normalized = '0 0 * * 0'
  else if (raw === '@daily' || raw === '@midnight') normalized = '0 0 * * *'
  else if (raw === '@hourly') normalized = '0 * * * *'
  else if (raw.startsWith('@every ')) {
    const rest = raw.slice(7).trim()
    if (rest.endsWith('m')) normalized = `*/${Number.parseInt(rest, 10)} * * * *`
    else if (rest.endsWith('h')) normalized = `0 */${Number.parseInt(rest, 10)} * * *`
  }

  const parts = normalized.split(/\s+/)
  if (parts.length !== 5) {
    scheduleMode.value = 'custom'
    return
  }

  const [m, h, d, mo, dow] = parts
  if (m === '*' && h === '*' && d === '*' && mo === '*' && dow === '*') {
    scheduleMode.value = 'interval'
    builder.value.intervalUnit = 'm'
    builder.value.intervalVal = 1
    return
  }
  if (/^\*\/(\d+)$/.test(m) && h === '*' && d === '*' && mo === '*' && dow === '*') {
    const val = Number.parseInt(m.slice(2), 10)
    if ([1, 5, 10, 15, 30].includes(val)) {
      scheduleMode.value = 'interval'
      builder.value.intervalUnit = 'm'
      builder.value.intervalVal = val
      return
    }
  }
  if (m === '0' && h === '*' && d === '*' && mo === '*' && dow === '*') {
    scheduleMode.value = 'interval'
    builder.value.intervalUnit = 'h'
    builder.value.intervalVal = 1
    return
  }
  if (m === '0' && /^\*\/(\d+)$/.test(h) && d === '*' && mo === '*' && dow === '*') {
    const val = Number.parseInt(h.slice(2), 10)
    if ([1, 2, 3, 4, 6, 12].includes(val)) {
      scheduleMode.value = 'interval'
      builder.value.intervalUnit = 'h'
      builder.value.intervalVal = val
      return
    }
  }

  const isNum = (v) => /^\d+$/.test(v)
  if (isNum(m) && isNum(h)) {
    const min = clampInt(m, 0, 59, 0)
    const hr = clampInt(h, 0, 23, 0)

    if (d === '*' && mo === '*' && dow === '*') {
      scheduleMode.value = 'daily'
      builder.value.minute = min
      builder.value.hour = hr
      return
    }
    if (d === '*' && mo === '*' && dow !== '*') {
      const days = parseDowToken(dow)
      if (days.length > 0) {
        scheduleMode.value = 'weekly'
        builder.value.minute = min
        builder.value.hour = hr
        builder.value.weekdays = days
        return
      }
    }
    if (isNum(d) && mo === '*' && dow === '*') {
      scheduleMode.value = 'monthly'
      builder.value.minute = min
      builder.value.hour = hr
      builder.value.day = clampInt(d, 1, 31, 1)
      return
    }
    if (isNum(d) && isNum(mo) && dow === '*') {
      scheduleMode.value = 'yearly'
      builder.value.minute = min
      builder.value.hour = hr
      builder.value.day = clampInt(d, 1, 31, 1)
      builder.value.month = clampInt(mo, 1, 12, 1)
      return
    }
  }

  scheduleMode.value = 'custom'
}

function applyPresetSchedule(expr) {
  form.value.schedule = expr
  syncBuilderFromSchedule(expr)
}

function onManualScheduleInput() {
  syncBuilderFromSchedule(form.value.schedule)
}

function describeCronSchedule(schedule) {
  if (!schedule) return ''
  const s = schedule.trim().toLowerCase()
  if (s === '@yearly' || s === '@annually') return 'Yearly on January 1 at 00:00 UTC'
  if (s === '@monthly') return 'Monthly on day 1 at 00:00 UTC'
  if (s === '@weekly') return 'Sun at 00:00 UTC'
  if (s === '@daily' || s === '@midnight') return 'Daily at 00:00 UTC'
  if (s === '@hourly') return 'Every hour at :00'
  if (s.startsWith('@every ')) return `Every ${s.slice(7).trim()}`

  const parts = s.split(/\s+/)
  if (parts.length !== 5) return 'Custom interval'
  const [m, h, d, mo, dow] = parts

  if (m === '*' && h === '*' && d === '*' && mo === '*' && dow === '*') return 'Every minute'
  if (/^\*\/(\d+)$/.test(m) && h === '*' && d === '*' && mo === '*' && dow === '*') {
    return `Every ${m.slice(2)} minutes`
  }
  if (m === '0' && h === '*' && d === '*' && mo === '*' && dow === '*') return 'Every hour at :00'
  if (m === '0' && /^\*\/(\d+)$/.test(h) && d === '*' && mo === '*' && dow === '*') {
    return `Every ${h.slice(2)} hours`
  }

  const isNum = (v) => /^\d+$/.test(v)
  if (isNum(m) && isNum(h)) {
    const timeStr = `${pad2(h)}:${pad2(m)} UTC`
    if (d === '*' && mo === '*' && dow === '*') {
      return `Daily at ${timeStr}`
    }
    if (d === '*' && mo === '*' && dow !== '*') {
      const days = parseDowToken(dow)
      if (days.length > 0) {
        return `${formatWeekdaysLabel(days)} at ${timeStr}`
      }
    }
    if (isNum(d) && mo === '*' && dow === '*') {
      return `Monthly on day ${Number.parseInt(d, 10)} at ${timeStr}`
    }
    if (isNum(d) && isNum(mo) && dow === '*') {
      const monthName = monthOptions.find((x) => x.val === Number.parseInt(mo, 10))?.label || `Month ${mo}`
      return `Yearly on ${monthName} ${Number.parseInt(d, 10)} at ${timeStr}`
    }
  }

  return 'Custom interval'
}

function getDetailSnippet(job) {
  const jt = (job.job_type || 'sql').toLowerCase()
  if (jt === 'sql') {
    const q = job.sql_query || ''
    return q.length > 70 ? `${q.slice(0, 70)}...` : q
  }
  if (jt === 'function') {
    return `/api/fn/${job.function_name || ''}`
  }
  return job.http_url || ''
}

function formatDateTime(iso) {
  if (!iso) return '--'
  const d = new Date(iso)
  return Number.isNaN(d.getTime()) ? iso : d.toLocaleString()
}

async function loadCronJobs() {
  loadingJobs.value = true
  try {
    const res = await apiFetch('/api/cron/jobs')
    const raw = Array.isArray(res) ? res : res?.items || []
    jobs.value = raw.map((item) => (item.job ? { ...item.job, next_run_at: item.next_run_at } : item))
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to load cron jobs' })
  } finally {
    loadingJobs.value = false
  }
}

function openJobModal(job = null) {
  if (job) {
    form.value = {
      id: job.id,
      name: job.name || '',
      schedule: job.schedule || '',
      job_type: (job.job_type || 'sql').toLowerCase(),
      enabled: job.enabled !== false,
      sql_query: job.sql_query || '',
      http_method: job.http_method || 'GET',
      http_url: job.http_url || '',
      http_headers_raw: job.http_headers ? JSON.stringify(job.http_headers, null, 2) : '',
      http_body: job.http_body || '',
      function_name: job.function_name || '',
      function_payload: job.function_payload || '',
    }
  } else {
    form.value = defaultForm()
  }
  syncBuilderFromSchedule(form.value.schedule)
  showJobModal.value = true
}

function openPresetModal(preset) {
  form.value = defaultForm()
  if (preset === 'vacuum') {
    form.value.name = 'Daily Database Vacuum & Optimize'
    form.value.schedule = '0 3 * * *'
    form.value.job_type = 'sql'
    form.value.sql_query = 'VACUUM; ANALYZE;'
  } else if (preset === 'health') {
    form.value.name = 'Hourly Health Check Ping'
    form.value.schedule = '0 * * * *'
    form.value.job_type = 'http'
    form.value.http_method = 'GET'
    form.value.http_url = '/api/health'
  }
  syncBuilderFromSchedule(form.value.schedule)
  showJobModal.value = true
}

async function saveJob() {
  const name = form.value.name.trim()
  const schedule = form.value.schedule.trim()
  const jobType = form.value.job_type

  if (!name) {
    ui.notify({ type: 'warning', message: 'Please enter a task name' })
    return
  }
  if (!schedule) {
    ui.notify({ type: 'warning', message: 'Please enter a cron schedule expression' })
    return
  }

  let httpHeaders = null
  const rawHeaders = form.value.http_headers_raw.trim()
  if (jobType === 'http' && rawHeaders) {
    try {
      const parsed = JSON.parse(rawHeaders)
      if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
        ui.notify({ type: 'warning', message: 'HTTP Headers must be a JSON object' })
        return
      }
      httpHeaders = parsed
    } catch {
      ui.notify({ type: 'warning', message: 'HTTP Headers must be valid JSON' })
      return
    }
  }

  const sqlQuery = form.value.sql_query.trim()
  const httpUrl = form.value.http_url.trim()
  const fnName = form.value.function_name.trim()

  if (jobType === 'sql' && !sqlQuery) {
    ui.notify({ type: 'warning', message: 'Please provide at least one SQL statement' })
    return
  }
  if (jobType === 'http' && !httpUrl) {
    ui.notify({ type: 'warning', message: 'Please enter an endpoint URL for HTTP task' })
    return
  }
  if (jobType === 'function' && !fnName) {
    ui.notify({ type: 'warning', message: 'Please select or enter a function name' })
    return
  }

  const payload = {
    name,
    schedule,
    job_type: jobType,
    enabled: Boolean(form.value.enabled),
    sql_query: jobType === 'sql' ? sqlQuery : null,
    http_method: jobType === 'http' ? form.value.http_method : null,
    http_url: jobType === 'http' ? httpUrl : null,
    http_headers: jobType === 'http' ? httpHeaders : null,
    http_body: jobType === 'http' ? form.value.http_body : null,
    function_name: jobType === 'function' ? fnName : null,
    function_payload: jobType === 'function' ? form.value.function_payload : null,
  }

  savingJob.value = true
  try {
    if (form.value.id) {
      await apiFetch(`/api/cron/jobs/${encodeURIComponent(form.value.id)}`, {
        method: 'PATCH',
        body: payload,
      })
    } else {
      await apiFetch('/api/cron/jobs', {
        method: 'POST',
        body: payload,
      })
    }
    showJobModal.value = false
    ui.notify({ type: 'positive', message: `Cron task "${name}" saved successfully!` })
    await loadCronJobs()
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to save task' })
  } finally {
    savingJob.value = false
  }
}

async function toggleEnabled(job, enabled) {
  try {
    await apiFetch(`/api/cron/jobs/${encodeURIComponent(job.id)}`, {
      method: 'PATCH',
      body: { enabled },
    })
    ui.notify({ type: 'positive', message: `Task ${enabled ? 'enabled' : 'disabled'}` })
    await loadCronJobs()
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to toggle task status' })
    await loadCronJobs()
  }
}

async function runJobNow(job) {
  runningJobId.value = job.id
  try {
    const res = await apiFetch(`/api/cron/jobs/${encodeURIComponent(job.id)}/run`, {
      method: 'POST',
    })
    const dur = res?.duration_ms ?? 0
    ui.notify({ type: 'positive', message: `Cron job executed successfully in ${dur}ms!` })
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Cron job execution failed' })
  } finally {
    runningJobId.value = ''
    await loadCronJobs()
  }
}

function openResultModal(job) {
  selectedJob.value = job
  showResultModal.value = true
}

function confirmDeleteJob(job) {
  ui.dialog({
    component: ConfirmDialog,
    componentProps: {
      title: 'Delete Scheduled Task',
      message: `Are you sure you want to delete the scheduled task "${job.name}"?`,
      okLabel: 'Delete Task',
      variant: 'danger',
    },
  }).onOk(() => {
    deleteJob(job)
  })
}

async function deleteJob(job) {
  try {
    await apiFetch(`/api/cron/jobs/${encodeURIComponent(job.id)}`, {
      method: 'DELETE',
    })
    ui.notify({ type: 'positive', message: `Task "${job.name}" deleted successfully` })
    await loadCronJobs()
  } catch (e) {
    ui.notify({ type: 'negative', message: e.message || 'Failed to delete task' })
  }
}

defineExpose({ loadCronJobs })
</script>

<style scoped>
.cron-drawer-card {
  width: 580px;
  max-width: 95vw;
}

.cron-result-drawer-card {
  width: 520px;
  max-width: 95vw;
}

.settings-card {
  border-radius: 16px;
}

<style scoped>
.settings-card {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 20px 22px;
  border-radius: 16px;
  background: rgba(16, 27, 49, 0.72);
  border: 1px solid rgba(255, 255, 255, 0.08);
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.16);
}

.settings-card-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding-bottom: 14px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.07);
}

.cron-icon-box {
  width: 34px;
  height: 34px;
  border-radius: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
  background: rgba(245, 158, 11, 0.14);
  border: 1px solid rgba(251, 191, 36, 0.32);
  color: #fbbf24;
  flex-shrink: 0;
}

.cron-card-title {
  font-size: 0.92rem;
  font-weight: 700;
  color: #f1f5f9;
  line-height: 1.25;
}

.cron-card-sub {
  font-size: 11.5px;
  color: #94a3b8;
  margin-top: 2px;
}

.cron-stats-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

@media (max-width: 768px) {
  .cron-stats-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.cron-stat-tile {
  padding: 12px 14px;
  border-radius: 12px;
  background: rgba(9, 17, 31, 0.65);
  border: 1px solid rgba(255, 255, 255, 0.06);
}

.cron-stat-label {
  font-size: 10px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: #64748b;
}

.cron-stat-value {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 1.25rem;
  font-weight: 700;
  color: #e2e8f0;
  margin-top: 4px;
}

.empty-icon-box {
  width: 48px;
  height: 48px;
  border-radius: 14px;
}

.pulse-dot {
  width: 8px;
  height: 8px;
  border-radius: 9999px;
  background-color: var(--bulma-primary);
  display: inline-block;
  box-shadow: 0 0 8px rgba(16, 185, 129, 0.8);
}

.text-caption-12 {
  font-size: 12px;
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
</style>
