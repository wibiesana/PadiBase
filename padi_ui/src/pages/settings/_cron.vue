<template>
  <div class="q-gutter-y-md">
    <!-- Top Header & Actions -->
    <div class="settings-card q-pa-lg padi-bg-card padi-border q-gutter-y-md rounded-borders">
      <div class="row items-center justify-between q-pb-sm padi-border-b q-gutter-sm">
        <div class="row items-center no-wrap q-gutter-x-sm">
          <div class="cron-icon-box row items-center justify-center padi-badge-emerald rounded-borders">
            <i class="fa-solid fa-clock text-caption-12"></i>
          </div>
          <div>
            <div class="text-subtitle2 text-weight-bolder text-padi-main">Cron &amp; Scheduled Tasks</div>
            <div class="text-caption text-padi-muted text-caption-11">
              Automate periodic SQL statements, data housekeeping, and HTTP API/webhook triggers.
            </div>
          </div>
        </div>
        <div class="row items-center q-gutter-x-sm">
          <button
            type="button"
            class="padi-btn-outline rounded-borders"
            :disabled="loadingJobs"
            @click="loadCronJobs"
          >
            <i class="fa-solid fa-rotate text-caption-10" :class="{ 'fa-spin': loadingJobs }"></i>
            <span>Refresh</span>
          </button>
          <button
            type="button"
            class="padi-btn-emerald rounded-borders"
            @click="openJobModal()"
          >
            <i class="fa-solid fa-plus text-caption-10"></i>
            <span>Add Scheduled Task</span>
          </button>
        </div>
      </div>

      <!-- Quick Stats Bar -->
      <div class="row q-col-gutter-sm">
        <div class="col-6 col-sm-3">
          <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
            <div class="text-caption-10 text-weight-bold text-uppercase text-padi-dim">Total Tasks</div>
            <div class="text-h6 text-weight-bolder text-padi-main font-mono q-mt-xs">{{ jobs.length }}</div>
          </div>
        </div>
        <div class="col-6 col-sm-3">
          <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
            <div class="text-caption-10 text-weight-bold text-uppercase text-padi-dim">Active Tasks</div>
            <div class="text-h6 text-weight-bolder text-emerald font-mono q-mt-xs">{{ activeCount }}</div>
          </div>
        </div>
        <div class="col-6 col-sm-3">
          <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
            <div class="text-caption-10 text-weight-bold text-uppercase text-padi-dim">Scheduler Engine</div>
            <div class="row items-center no-wrap q-gutter-x-xs q-mt-sm text-caption text-weight-bold text-padi-main">
              <span class="pulse-dot"></span>
              <span>15s Loop (Tokio)</span>
            </div>
          </div>
        </div>
        <div class="col-6 col-sm-3">
          <div class="q-pa-sm padi-bg-surface padi-border rounded-borders">
            <div class="text-caption-10 text-weight-bold text-uppercase text-padi-dim">Execution Support</div>
            <div class="row items-center no-wrap q-gutter-x-xs q-mt-sm">
              <span class="padi-badge-purple font-mono rounded-borders text-caption-10">SQL</span>
              <span class="text-padi-dim">&bull;</span>
              <span class="padi-badge-cyan font-mono rounded-borders text-caption-10">HTTP</span>
              <span class="text-padi-dim">&bull;</span>
              <span class="padi-badge-amber font-mono rounded-borders text-caption-10">FN</span>
            </div>
          </div>
        </div>
      </div>

      <!-- Loading State -->
      <div v-if="loadingJobs && jobs.length === 0" class="row items-center justify-center q-py-xl text-caption text-padi-muted q-gutter-x-sm">
        <i class="fa-solid fa-circle-notch fa-spin text-emerald"></i>
        <span>Loading scheduled tasks...</span>
      </div>

      <!-- Empty State -->
      <div v-else-if="jobs.length === 0" class="text-center q-py-xl q-gutter-y-sm">
        <div class="empty-icon-box row items-center justify-center padi-bg-surface padi-border rounded-borders q-mx-auto">
          <i class="fa-solid fa-clock-rotate-left text-padi-dim text-h6"></i>
        </div>
        <div class="text-subtitle2 text-weight-bold text-padi-main">No scheduled tasks configured yet</div>
        <div class="text-caption text-padi-muted text-caption-11 q-mx-auto" style="max-width: 440px">
          Create background cron jobs to periodically run SQL maintenance queries, clean up old records, or trigger external HTTP API webhooks.
        </div>
        <div class="row items-center justify-center q-gutter-sm q-pt-sm">
          <button
            type="button"
            class="padi-btn-outline rounded-borders text-caption-11"
            @click="openPresetModal('vacuum')"
          >
            <i class="fa-solid fa-broom text-amber text-caption-10"></i>
            <span>Preset: Daily VACUUM</span>
          </button>
          <button
            type="button"
            class="padi-btn-outline rounded-borders text-caption-11"
            @click="openPresetModal('health')"
          >
            <i class="fa-solid fa-heart-pulse text-cyan text-caption-10"></i>
            <span>Preset: Hourly Health Ping</span>
          </button>
        </div>
      </div>

      <!-- Tasks Table -->
      <div v-else class="overflow-auto">
        <table class="padi-spreadsheet-table">
          <thead>
            <tr>
              <th style="width: 72px">ACTIVE</th>
              <th>TASK DETAILS</th>
              <th>SCHEDULE</th>
              <th>NEXT RUN</th>
              <th>LAST EXECUTION</th>
              <th class="text-right">ACTIONS</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="job in jobs" :key="job.id">
              <td>
                <q-toggle
                  :model-value="job.enabled"
                  color="emerald"
                  dense
                  @update:model-value="(val) => toggleEnabled(job, val)"
                />
              </td>
              <td>
                <div class="row items-center no-wrap q-gutter-x-xs">
                  <span class="text-weight-bold text-padi-main">{{ job.name }}</span>
                  <span
                    v-if="(job.job_type || 'sql').toLowerCase() === 'sql'"
                    class="padi-badge-purple font-mono rounded-borders text-caption-10"
                  >
                    <i class="fa-solid fa-database q-mr-xs text-caption-9"></i>SQL
                  </span>
                  <span
                    v-else-if="(job.job_type || '').toLowerCase() === 'function'"
                    class="padi-badge-amber font-mono rounded-borders text-caption-10"
                  >
                    <i class="fa-solid fa-bolt q-mr-xs text-caption-9"></i>FN
                  </span>
                  <span
                    v-else
                    class="padi-badge-cyan font-mono rounded-borders text-caption-10"
                  >
                    <i class="fa-solid fa-globe q-mr-xs text-caption-9"></i>HTTP {{ job.http_method || 'GET' }}
                  </span>
                </div>
                <div
                  class="font-mono text-padi-dim text-caption-10 ellipsis q-mt-xs"
                  style="max-width: 280px"
                  :title="getDetailSnippet(job)"
                >
                  {{ getDetailSnippet(job) }}
                </div>
              </td>
              <td>
                <div class="font-mono text-weight-bold text-padi-sec">{{ job.schedule }}</div>
                <div class="text-padi-dim text-caption-10">{{ describeCronSchedule(job.schedule) }}</div>
              </td>
              <td class="font-mono text-caption-11">
                <span v-if="job.enabled && job.next_run_at" class="text-padi-sec">
                  {{ formatDateTime(job.next_run_at) }}
                </span>
                <span v-else class="text-padi-dim text-italic">Paused</span>
              </td>
              <td>
                <div>
                  <span
                    v-if="job.last_status === 'success'"
                    class="padi-badge-emerald font-mono rounded-borders text-caption-10"
                  >
                    <i class="fa-solid fa-circle-check q-mr-xs"></i>success ({{ job.last_duration_ms ?? 0 }}ms)
                  </span>
                  <span
                    v-else-if="job.last_status === 'failed'"
                    class="padi-badge-rose font-mono rounded-borders text-caption-10"
                    :title="job.last_error || ''"
                  >
                    <i class="fa-solid fa-triangle-exclamation q-mr-xs"></i>failed ({{ job.last_duration_ms ?? 0 }}ms)
                  </span>
                  <span v-else class="padi-badge-slate font-mono rounded-borders text-caption-10">
                    Never run
                  </span>
                </div>
                <div class="font-mono text-padi-dim text-caption-10 q-mt-xs">
                  {{ job.last_run_at ? formatDateTime(job.last_run_at) : '--' }}
                </div>
              </td>
              <td class="text-right">
                <div class="row items-center justify-end no-wrap q-gutter-x-xs">
                  <button
                    type="button"
                    class="padi-btn-outline rounded-borders text-caption-11"
                    title="Trigger manual execution now"
                    :disabled="runningJobId === job.id"
                    @click="runJobNow(job)"
                  >
                    <i
                      :class="runningJobId === job.id ? 'fa-solid fa-circle-notch fa-spin text-emerald' : 'fa-solid fa-play text-emerald'"
                    ></i>
                  </button>
                  <button
                    type="button"
                    class="padi-btn-outline rounded-borders text-caption-11"
                    title="View execution log & output"
                    @click="openResultModal(job)"
                  >
                    <i class="fa-solid fa-file-lines text-cyan"></i>
                  </button>
                  <button
                    type="button"
                    class="padi-btn-outline rounded-borders text-caption-11"
                    title="Edit task"
                    @click="openJobModal(job)"
                  >
                    <i class="fa-solid fa-pen text-indigo"></i>
                  </button>
                  <button
                    type="button"
                    class="padi-btn-danger rounded-borders text-caption-11"
                    title="Delete task"
                    @click="confirmDeleteJob(job)"
                  >
                    <i class="fa-solid fa-trash"></i>
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- Add / Edit Scheduled Task Drawer -->
    <q-dialog v-model="showJobModal" position="right" full-height>
      <q-card class="padi-drawer-card column full-height no-wrap cron-drawer-card">
        <div class="row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-surface shrink-0">
          <div class="row items-center q-gutter-x-sm">
            <div class="cron-icon-box row items-center justify-center padi-badge-emerald rounded-borders">
              <i class="fa-solid fa-clock text-caption-11"></i>
            </div>
            <div>
              <div class="text-subtitle2 text-weight-bold text-padi-main">
                {{ form.id ? 'Edit Scheduled Task' : 'Add Scheduled Task' }}
              </div>
              <div class="text-caption text-padi-muted text-caption-10">
                Run database SQL queries or call external API webhooks automatically.
              </div>
            </div>
          </div>
          <q-btn v-close-popup icon="fa-solid fa-xmark" flat round dense color="grey-5" />
        </div>

        <q-card-section class="col scroll q-gutter-y-md q-pa-lg">
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
              Task Name <span class="text-rose">*</span>
            </label>
            <input
              v-model="form.name"
              placeholder="e.g. Daily Database Cleanup or Webhook Sync"
              class="padi-input full-width rounded-borders"
            />
          </div>

          <div class="q-gutter-y-sm">
            <div class="row items-center justify-between">
              <label class="text-caption text-weight-bold text-padi-sec">
                Schedule Builder &amp; Cron Expression <span class="text-rose">*</span>
              </label>
              <span class="font-mono text-emerald text-caption-11 text-weight-bold">
                {{ describeCronSchedule(form.schedule) }}
              </span>
            </div>

            <!-- Mode Selector -->
            <div class="row items-center q-gutter-xs">
              <button
                v-for="m in scheduleModes"
                :key="m.id"
                type="button"
                class="rounded-borders text-caption-10"
                :class="scheduleMode === m.id ? 'padi-btn-emerald' : 'padi-btn-outline'"
                style="padding: 4px 9px"
                @click="setScheduleMode(m.id)"
              >
                {{ m.label }}
              </button>
            </div>

            <!-- Visual Builder Controls -->
            <div v-if="scheduleMode !== 'custom'" class="q-pa-sm padi-bg-surface padi-border rounded-borders q-gutter-y-sm">
              <!-- Interval -->
              <div v-if="scheduleMode === 'interval'" class="row q-col-gutter-sm items-center">
                <div class="col-4">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Every</label>
                  <select
                    v-model.number="builder.intervalVal"
                    class="padi-select full-width font-mono rounded-borders"
                    @change="applyBuilderToSchedule"
                  >
                    <option v-for="v in intervalValueOptions" :key="v" :value="v">{{ v }}</option>
                  </select>
                </div>
                <div class="col-8">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Unit</label>
                  <select
                    v-model="builder.intervalUnit"
                    class="padi-select full-width rounded-borders"
                    @change="onIntervalUnitChange"
                  >
                    <option value="m">Minutes</option>
                    <option value="h">Hours</option>
                  </select>
                </div>
              </div>

              <!-- Daily -->
              <div v-else-if="scheduleMode === 'daily'" class="row q-col-gutter-sm items-center">
                <div class="col-6">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Hour (0–23 UTC)</label>
                  <input
                    v-model.number="builder.hour"
                    type="number"
                    min="0"
                    max="23"
                    class="padi-input full-width font-mono rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="col-6">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Minute (0–59)</label>
                  <input
                    v-model.number="builder.minute"
                    type="number"
                    min="0"
                    max="59"
                    class="padi-input full-width font-mono rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
              </div>

              <!-- Specific Days (Weekly) -->
              <div v-else-if="scheduleMode === 'weekly'" class="q-gutter-y-sm">
                <div>
                  <div class="row items-center justify-between q-mb-xs">
                    <span class="text-caption-10 text-padi-dim">Select Day(s)</span>
                    <div class="row items-center q-gutter-x-xs">
                      <button
                        type="button"
                        class="padi-btn-outline rounded-borders text-caption-9"
                        style="padding: 2px 6px"
                        @click="setWeekdaySet([1, 2, 3, 4, 5])"
                      >
                        Weekdays (Mon–Fri)
                      </button>
                      <button
                        type="button"
                        class="padi-btn-outline rounded-borders text-caption-9"
                        style="padding: 2px 6px"
                        @click="setWeekdaySet([0, 6])"
                      >
                        Weekend (Sat–Sun)
                      </button>
                    </div>
                  </div>
                  <div class="row items-center q-gutter-xs">
                    <button
                      v-for="d in weekdayOptions"
                      :key="d.val"
                      type="button"
                      class="rounded-borders text-caption-10 font-mono"
                      :class="builder.weekdays.includes(d.val) ? 'padi-btn-emerald' : 'padi-btn-outline'"
                      style="padding: 4px 8px"
                      @click="toggleWeekday(d.val)"
                    >
                      {{ d.label }}
                    </button>
                  </div>
                </div>
                <div class="row q-col-gutter-sm">
                  <div class="col-6">
                    <label class="block text-caption-10 text-padi-dim q-mb-xs">Hour (0–23 UTC)</label>
                    <input
                      v-model.number="builder.hour"
                      type="number"
                      min="0"
                      max="23"
                      class="padi-input full-width font-mono rounded-borders"
                      @input="applyBuilderToSchedule"
                    />
                  </div>
                  <div class="col-6">
                    <label class="block text-caption-10 text-padi-dim q-mb-xs">Minute (0–59)</label>
                    <input
                      v-model.number="builder.minute"
                      type="number"
                      min="0"
                      max="59"
                      class="padi-input full-width font-mono rounded-borders"
                      @input="applyBuilderToSchedule"
                    />
                  </div>
                </div>
              </div>

              <!-- Monthly -->
              <div v-else-if="scheduleMode === 'monthly'" class="row q-col-gutter-sm">
                <div class="col-4">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Day (1–31)</label>
                  <input
                    v-model.number="builder.day"
                    type="number"
                    min="1"
                    max="31"
                    class="padi-input full-width font-mono rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="col-4">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Hour (0–23 UTC)</label>
                  <input
                    v-model.number="builder.hour"
                    type="number"
                    min="0"
                    max="23"
                    class="padi-input full-width font-mono rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="col-4">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Minute (0–59)</label>
                  <input
                    v-model.number="builder.minute"
                    type="number"
                    min="0"
                    max="59"
                    class="padi-input full-width font-mono rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
              </div>

              <!-- Yearly -->
              <div v-else-if="scheduleMode === 'yearly'" class="row q-col-gutter-sm">
                <div class="col-5">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Month</label>
                  <select
                    v-model.number="builder.month"
                    class="padi-select full-width rounded-borders"
                    @change="applyBuilderToSchedule"
                  >
                    <option v-for="mo in monthOptions" :key="mo.val" :value="mo.val">{{ mo.label }}</option>
                  </select>
                </div>
                <div class="col-3">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Day</label>
                  <input
                    v-model.number="builder.day"
                    type="number"
                    min="1"
                    max="31"
                    class="padi-input full-width font-mono rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="col-2">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Hr</label>
                  <input
                    v-model.number="builder.hour"
                    type="number"
                    min="0"
                    max="23"
                    class="padi-input full-width font-mono rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
                <div class="col-2">
                  <label class="block text-caption-10 text-padi-dim q-mb-xs">Min</label>
                  <input
                    v-model.number="builder.minute"
                    type="number"
                    min="0"
                    max="59"
                    class="padi-input full-width font-mono rounded-borders"
                    @input="applyBuilderToSchedule"
                  />
                </div>
              </div>

              <div class="text-caption-10 text-padi-dim">
                All times are evaluated in UTC (WIB = UTC+7).
              </div>
            </div>

            <!-- Raw Cron Expression Input -->
            <input
              v-model="form.schedule"
              placeholder="*/15 * * * * or @daily or @yearly"
              class="padi-input full-width font-mono rounded-borders"
              @input="onManualScheduleInput"
            />
            <div class="row items-center q-gutter-xs q-pt-xs">
              <button
                v-for="preset in schedulePresets"
                :key="preset.expr"
                type="button"
                class="padi-btn-outline rounded-borders text-caption-10"
                style="padding: 3px 8px"
                @click="applyPresetSchedule(preset.expr)"
              >
                {{ preset.label }}
              </button>
            </div>
            <div class="text-padi-dim text-caption-10">
              Format: <code class="font-mono text-padi-sec">min hour day month weekday</code> (0=Sun) or macros like
              <code class="font-mono text-padi-sec">@hourly</code>, <code class="font-mono text-padi-sec">@daily</code>,
              <code class="font-mono text-padi-sec">@yearly</code>, <code class="font-mono text-padi-sec">@every 30m</code>.
            </div>
          </div>

          <!-- Task Type Toggle -->
          <div>
            <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">Task Type</label>
            <div class="row q-col-gutter-sm">
              <div class="col-4">
                <button
                  type="button"
                  class="full-width rounded-borders row items-center justify-center q-gutter-x-xs"
                  :class="form.job_type === 'sql' ? 'padi-btn-emerald' : 'padi-btn-outline'"
                  @click="form.job_type = 'sql'"
                >
                  <i class="fa-solid fa-database text-caption-11"></i>
                  <span>SQL</span>
                </button>
              </div>
              <div class="col-4">
                <button
                  type="button"
                  class="full-width rounded-borders row items-center justify-center q-gutter-x-xs"
                  :class="form.job_type === 'http' ? 'padi-btn-cyan' : 'padi-btn-outline'"
                  @click="form.job_type = 'http'"
                >
                  <i class="fa-solid fa-globe text-caption-11"></i>
                  <span>HTTP API</span>
                </button>
              </div>
              <div class="col-4">
                <button
                  type="button"
                  class="full-width rounded-borders row items-center justify-center q-gutter-x-xs"
                  :class="form.job_type === 'function' ? 'padi-btn-amber' : 'padi-btn-outline'"
                  @click="form.job_type = 'function'"
                >
                  <i class="fa-solid fa-bolt text-caption-11"></i>
                  <span>JS Function</span>
                </button>
              </div>
            </div>
          </div>

          <!-- SQL Configuration Pane -->
          <div v-if="form.job_type === 'sql'" class="q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-xs">
            <div class="row items-center justify-between">
              <label class="text-caption text-weight-bold text-padi-sec">
                SQL Statement(s) <span class="text-rose">*</span>
              </label>
              <span class="text-caption-10 text-padi-dim">Multi-statement separated by semicolon (;)</span>
            </div>
            <textarea
              v-model="form.sql_query"
              rows="5"
              placeholder="DELETE FROM logs WHERE created_at < datetime('now', '-30 days');&#10;VACUUM;"
              class="padi-input full-width font-mono rounded-borders"
              style="resize: vertical"
            ></textarea>
            <div class="text-caption-10 text-padi-dim">
              Executed directly on the active database pool (SQLite / MySQL / Postgres).
            </div>
          </div>

          <!-- JS Function Configuration Pane -->
          <div v-else-if="form.job_type === 'function'" class="q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-sm">
            <div>
              <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                Server-Side Function <span class="text-rose">*</span>
              </label>
              <select
                v-if="availableFunctions.length > 0"
                v-model="form.function_name"
                class="padi-select full-width font-mono rounded-borders q-mb-xs"
              >
                <option value="" disabled>-- Select a function from padi_functions/ --</option>
                <option v-for="fn in availableFunctions" :key="fn.name" :value="fn.name">
                  {{ fn.name }}.js (/api/fn/{{ fn.name }})
                </option>
              </select>
              <input
                v-model="form.function_name"
                placeholder="e.g. cleanup or reports/daily_summary"
                class="padi-input full-width font-mono rounded-borders"
              />
            </div>
            <div>
              <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                JSON Payload (req.body, optional)
              </label>
              <textarea
                v-model="form.function_payload"
                rows="3"
                placeholder='{ "source": "cron" }'
                class="padi-input full-width font-mono rounded-borders"
              ></textarea>
            </div>
          </div>

          <!-- HTTP Configuration Pane -->
          <div v-else class="q-pa-md padi-bg-surface padi-border rounded-borders q-gutter-y-sm">
            <div class="row q-col-gutter-sm">
              <div class="col-4">
                <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">HTTP Method</label>
                <select v-model="form.http_method" class="padi-select full-width font-mono rounded-borders">
                  <option value="GET">GET</option>
                  <option value="POST">POST</option>
                  <option value="PUT">PUT</option>
                  <option value="DELETE">DELETE</option>
                  <option value="PATCH">PATCH</option>
                  <option value="HEAD">HEAD</option>
                </select>
              </div>
              <div class="col-8">
                <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                  Endpoint URL <span class="text-rose">*</span>
                </label>
                <input
                  v-model="form.http_url"
                  placeholder="/api/health or https://api.site.com/hook"
                  class="padi-input full-width font-mono rounded-borders"
                />
              </div>
            </div>
            <div class="text-caption-10 text-padi-dim">
              Relative paths starting with <code class="font-mono text-padi-sec">/api/...</code> automatically target this local PadiBase instance.
            </div>

            <div>
              <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                Headers (JSON Object, optional)
              </label>
              <textarea
                v-model="form.http_headers_raw"
                rows="2"
                placeholder='{ "Authorization": "Bearer token", "X-Key": "123" }'
                class="padi-input full-width font-mono rounded-borders"
              ></textarea>
            </div>

            <div>
              <label class="block text-caption text-weight-bold text-padi-sec q-mb-xs">
                Request Body (for POST/PUT/PATCH, optional)
              </label>
              <textarea
                v-model="form.http_body"
                rows="3"
                placeholder='{ "event": "cron_tick", "source": "padibase" }'
                class="padi-input full-width font-mono rounded-borders"
              ></textarea>
            </div>
          </div>

          <div class="row items-center q-gutter-x-sm">
            <q-toggle v-model="form.enabled" color="emerald" dense />
            <span class="text-caption text-padi-main cursor-pointer" @click="form.enabled = !form.enabled">
              Enable this task immediately
            </span>
          </div>
        </q-card-section>

        <div class="row items-center justify-end q-px-lg q-py-md padi-border-t padi-bg-surface shrink-0 q-gutter-x-sm">
          <button v-close-popup type="button" class="padi-btn-outline rounded-borders">
            Cancel
          </button>
          <button
            type="button"
            class="padi-btn-emerald rounded-borders"
            :disabled="savingJob"
            @click="saveJob"
          >
            <i class="fa-solid fa-floppy-disk text-caption-10"></i>
            <span>{{ savingJob ? 'Saving...' : 'Save Task' }}</span>
          </button>
        </div>
      </q-card>
    </q-dialog>

    <!-- Execution Log Drawer -->
    <q-dialog v-model="showResultModal" position="right" full-height>
      <q-card class="padi-drawer-card column full-height no-wrap cron-result-drawer-card">
        <div class="row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-surface shrink-0">
          <div class="row items-center q-gutter-x-sm">
            <div class="cron-icon-box row items-center justify-center padi-badge-emerald rounded-borders">
              <i class="fa-solid fa-terminal text-caption-11"></i>
            </div>
            <div>
              <div class="text-caption-10 text-weight-bold text-uppercase text-emerald">Execution Log</div>
              <div class="text-subtitle2 text-weight-bold text-padi-main font-mono">
                {{ selectedJob?.name || 'Task' }}
              </div>
            </div>
          </div>
          <q-btn v-close-popup icon="fa-solid fa-xmark" flat round dense color="grey-5" />
        </div>

        <q-card-section v-if="selectedJob" class="col scroll q-gutter-y-md q-pa-lg">
          <div class="row q-col-gutter-sm q-pa-sm padi-bg-surface padi-border rounded-borders">
            <div class="col-4">
              <div class="text-caption-10 text-weight-bold text-uppercase text-padi-dim">Status</div>
              <div
                class="font-mono text-weight-bold text-caption q-mt-xs"
                :class="
                  selectedJob.last_status === 'success'
                    ? 'text-emerald'
                    : selectedJob.last_status === 'failed'
                      ? 'text-rose'
                      : 'text-padi-dim'
                "
              >
                {{ (selectedJob.last_status || 'Never executed').toUpperCase() }}
              </div>
            </div>
            <div class="col-4">
              <div class="text-caption-10 text-weight-bold text-uppercase text-padi-dim">Duration</div>
              <div class="font-mono text-caption text-padi-main q-mt-xs">
                {{ selectedJob.last_duration_ms != null ? `${selectedJob.last_duration_ms} ms` : '--' }}
              </div>
            </div>
            <div class="col-4">
              <div class="text-caption-10 text-weight-bold text-uppercase text-padi-dim">Executed At</div>
              <div class="font-mono text-caption-11 text-padi-sec q-mt-xs">
                {{ selectedJob.last_run_at ? formatDateTime(selectedJob.last_run_at) : '--' }}
              </div>
            </div>
          </div>

          <div>
            <div class="text-caption text-weight-bold text-padi-sec q-mb-xs">Output / Result</div>
            <pre
              class="q-pa-md padi-bg-code padi-border text-emerald font-mono text-caption-11 rounded-borders overflow-auto"
              style="max-height: 220px; white-space: pre-wrap; margin: 0"
            >{{ selectedJob.last_result || (selectedJob.last_status ? '(No textual output)' : 'Task has not executed yet.') }}</pre>
          </div>

          <div v-if="selectedJob.last_error">
            <div class="text-caption text-weight-bold text-rose q-mb-xs">Error Details</div>
            <pre
              class="q-pa-md padi-bg-code padi-border text-rose font-mono text-caption-11 rounded-borders overflow-auto"
              style="max-height: 160px; white-space: pre-wrap; margin: 0"
            >{{ selectedJob.last_error }}</pre>
          </div>
        </q-card-section>

        <div class="row items-center justify-end q-px-lg q-py-md padi-border-t padi-bg-surface shrink-0">
          <button v-close-popup type="button" class="padi-btn-outline rounded-borders">Close</button>
        </div>
      </q-card>
    </q-dialog>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { useQuasar } from 'quasar'
import { apiFetch } from '../../utils/api'
import ConfirmDialog from '../../components/ConfirmDialog.vue'

const $q = useQuasar()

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
    $q.notify({ type: 'negative', message: e.message || 'Failed to load cron jobs' })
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
    $q.notify({ type: 'warning', message: 'Please enter a task name' })
    return
  }
  if (!schedule) {
    $q.notify({ type: 'warning', message: 'Please enter a cron schedule expression' })
    return
  }

  let httpHeaders = null
  const rawHeaders = form.value.http_headers_raw.trim()
  if (jobType === 'http' && rawHeaders) {
    try {
      const parsed = JSON.parse(rawHeaders)
      if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
        $q.notify({ type: 'warning', message: 'HTTP Headers must be a JSON object' })
        return
      }
      httpHeaders = parsed
    } catch {
      $q.notify({ type: 'warning', message: 'HTTP Headers must be valid JSON' })
      return
    }
  }

  const sqlQuery = form.value.sql_query.trim()
  const httpUrl = form.value.http_url.trim()
  const fnName = form.value.function_name.trim()

  if (jobType === 'sql' && !sqlQuery) {
    $q.notify({ type: 'warning', message: 'Please provide at least one SQL statement' })
    return
  }
  if (jobType === 'http' && !httpUrl) {
    $q.notify({ type: 'warning', message: 'Please enter an endpoint URL for HTTP task' })
    return
  }
  if (jobType === 'function' && !fnName) {
    $q.notify({ type: 'warning', message: 'Please select or enter a function name' })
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
    $q.notify({ type: 'positive', message: `Cron task "${name}" saved successfully!` })
    await loadCronJobs()
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to save task' })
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
    $q.notify({ type: 'positive', message: `Task ${enabled ? 'enabled' : 'disabled'}` })
    await loadCronJobs()
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to toggle task status' })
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
    $q.notify({ type: 'positive', message: `Cron job executed successfully in ${dur}ms!` })
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Cron job execution failed' })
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
  $q.dialog({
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
    $q.notify({ type: 'positive', message: `Task "${job.name}" deleted successfully` })
    await loadCronJobs()
  } catch (e) {
    $q.notify({ type: 'negative', message: e.message || 'Failed to delete task' })
  }
}

defineExpose({ loadCronJobs })
</script>

<style scoped lang="scss">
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

.cron-icon-box {
  width: 28px;
  height: 28px;
  border-radius: 8px;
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
  background-color: #10b981;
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
