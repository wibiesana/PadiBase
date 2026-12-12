<template>
  <div class="col column no-wrap overflow-hidden q-pa-md padi-bg-sub">
    <div class="rt-panel col column no-wrap overflow-hidden padi-bg-surface padi-border rounded-borders">
      <!-- Top Header -->
      <header class="rt-header row items-center justify-between q-px-lg q-py-md padi-border-b padi-bg-surface">
        <div class="row items-center no-wrap q-gutter-x-sm">
          <div class="rt-icon-box row items-center justify-center padi-badge-cyan shrink-0 rounded-borders">
            <i class="fa-solid fa-wave-square text-subtitle2"></i>
          </div>
          <div>
            <div class="row items-center no-wrap q-gutter-x-xs">
              <span class="text-weight-bolder text-padi-main text-subtitle2">
                Realtime Event Stream Monitor
              </span>
              <span
                class="font-mono row items-center no-wrap q-gutter-x-xs rounded-borders"
                :class="connected ? 'padi-badge-emerald' : 'padi-badge-rose'"
              >
                <span
                  class="rt-status-dot"
                  :class="connected ? 'rt-status-dot--live' : 'rt-status-dot--dead'"
                ></span>
                <span>{{ paused ? 'Paused' : connected ? 'Live' : 'Disconnected' }}</span>
              </span>
            </div>
            <div class="text-padi-muted text-caption-11">
              Live SSE mutations streamed directly from <code class="text-emerald font-mono">/api/realtime</code>
            </div>
          </div>
        </div>

        <div class="row items-center no-wrap q-gutter-x-xs">
          <button type="button" class="padi-btn-outline rounded-borders" @click="paused = !paused">
            <i :class="paused ? 'fa-solid fa-play text-emerald' : 'fa-solid fa-pause text-amber'"></i>
            <span>{{ paused ? 'Resume' : 'Pause' }}</span>
          </button>
          <button type="button" class="padi-btn-outline rounded-borders" @click="prettyJson = !prettyJson">
            <i class="fa-solid fa-code text-cyan"></i>
            <span>{{ prettyJson ? 'Pretty JSON' : 'Compact' }}</span>
          </button>
          <button type="button" class="padi-btn-danger rounded-borders" @click="events = []">
            <i class="fa-regular fa-trash-can"></i>
            <span>Clear</span>
          </button>
        </div>
      </header>

      <!-- Subheader: Filters, Search & Counter Stats -->
      <div class="rt-subheader row wrap items-center justify-between q-px-md q-py-sm q-gutter-y-xs padi-border-b padi-bg-card">
        <div class="row items-center no-wrap q-gutter-x-sm">
          <div class="rt-search-wrap padi-search-wrap">
            <i class="fa-solid fa-magnifying-glass search-icon"></i>
            <input
              v-model="filterText"
              type="text"
              placeholder="Filter by record ID, table, or content..."
              class="padi-input font-mono rounded-borders"
            />
          </div>

          <div class="rt-filter-group row items-center padi-bg-surface padi-border rounded-borders">
            <button
              v-for="act in ['all', 'create', 'update', 'delete']"
              :key="act"
              type="button"
              class="rt-filter-btn cursor-pointer text-capitalize font-mono rounded-borders"
              :class="{ 'rt-filter-btn--active': actionFilter === act }"
              @click="actionFilter = act"
            >
              {{ act }}
            </button>
          </div>
        </div>

        <div class="row items-center no-wrap q-gutter-x-xs font-mono text-caption-11">
          <span class="padi-badge-slate rounded-borders">
            Total: <strong class="text-white">{{ events.length }}</strong>
          </span>
          <span class="padi-badge-emerald rounded-borders">
            C: <strong>{{ actionCounts.create }}</strong>
          </span>
          <span class="padi-badge-amber rounded-borders">
            U: <strong>{{ actionCounts.update }}</strong>
          </span>
          <span class="padi-badge-rose rounded-borders">
            D: <strong>{{ actionCounts.delete }}</strong>
          </span>
        </div>
      </div>

      <!-- Full-height Scrollable Event Stream Container -->
      <div class="col overflow-auto q-pa-lg padi-bg-code font-mono">
        <div
          v-if="filteredEvents.length === 0"
          class="column items-center justify-center full-height text-center q-py-xl"
        >
          <div class="rt-empty-icon-box row items-center justify-center padi-bg-surface padi-border text-cyan q-mb-md rounded-borders">
            <i class="fa-solid fa-wave-square"></i>
          </div>
          <div class="text-subtitle2 text-weight-bold text-padi-main">Realtime Monitor Ready</div>
          <div class="rt-empty-desc text-caption text-padi-muted q-mt-xs">
            Listening for live <code class="text-emerald">create</code>,
            <code class="text-amber">update</code>, and <code class="text-rose">delete</code> mutations
            streamed via SSE.
          </div>
        </div>

        <div v-else class="q-gutter-y-sm">
          <div
            v-for="ev in filteredEvents"
            :key="ev.id"
            class="rt-event-card q-pa-md padi-bg-surface padi-border rounded-borders"
          >
            <div class="row items-center justify-between q-mb-xs">
              <div class="row items-center q-gutter-x-sm">
                <span
                  :class="
                    ev.action === 'create'
                      ? 'padi-badge-emerald'
                      : ev.action === 'delete'
                        ? 'padi-badge-rose'
                        : 'padi-badge-amber'
                  "
                  class="text-uppercase rounded-borders"
                >
                  {{ ev.action || 'EVENT' }}
                </span>
                <span class="text-weight-bold text-padi-main">{{ ev.collection || 'system' }}</span>
              </div>
              <span class="text-padi-dim text-caption-11">{{ ev.time }}</span>
            </div>
            <pre class="rt-event-pre q-my-none text-emerald overflow-auto font-mono">{{ prettyJson ? ev.prettyText : ev.compactText }}</pre>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, onBeforeUnmount } from 'vue'
import { getAdminToken } from '../../utils/api'

const events = ref([])
const connected = ref(false)
const paused = ref(false)
const prettyJson = ref(true)
const filterText = ref('')
const actionFilter = ref('all')
const MAX_EVENTS = 300
let eventSource = null
let nextEventId = 1

const filteredEvents = computed(() => {
  const q = filterText.value.trim().toLowerCase()
  return events.value.filter((ev) => {
    if (actionFilter.value !== 'all' && ev.action !== actionFilter.value) return false
    if (q) {
      return ev._searchText.includes(q)
    }
    return true
  })
})

const actionCounts = computed(() => {
  const counts = { create: 0, update: 0, delete: 0 }
  for (const e of events.value) {
    if (e.action === 'create') counts.create++
    else if (e.action === 'update') counts.update++
    else if (e.action === 'delete') counts.delete++
  }
  return counts
})

onMounted(() => {
  try {
    const token = getAdminToken()
    const sseUrl = token ? `/api/realtime?token=${encodeURIComponent(token)}` : '/api/realtime'
    eventSource = new EventSource(sseUrl)
    eventSource.onopen = () => {
      connected.value = true
    }
    eventSource.onerror = () => {
      connected.value = false
    }
    eventSource.onmessage = (e) => {
      if (paused.value) return
      let parsed = e.data
      try {
        parsed = JSON.parse(e.data)
      } catch {
        // raw string
      }
      const action = (parsed?.action || 'message').toLowerCase()
      const collection = parsed?.table || parsed?.collection || 'system'
      const time = new Date().toLocaleTimeString()
      const compactText = typeof parsed === 'string' ? parsed : JSON.stringify(parsed)
      const prettyText = typeof parsed === 'string' ? parsed : JSON.stringify(parsed, null, 2)
      events.value.unshift({
        id: nextEventId++,
        time,
        action,
        collection,
        payload: parsed,
        compactText,
        prettyText,
        _searchText: `${time} ${action} ${collection} ${compactText}`.toLowerCase(),
      })
      if (events.value.length > MAX_EVENTS) {
        events.value.length = MAX_EVENTS
      }
    }
  } catch {
    connected.value = false
  }
})

onBeforeUnmount(() => {
  if (eventSource) {
    eventSource.close()
  }
})
</script>

<style scoped lang="scss">
.rt-panel {
  border-radius: 16px;
}

.rt-header {
  gap: 8px;
  flex-shrink: 0;
}

.rt-icon-box {
  width: 38px;
  height: 38px;
  border-radius: 12px;
}

.rt-status-dot {
  width: 6px;
  height: 6px;
  border-radius: 9999px;
  display: inline-block;
  &--live {
    background-color: #10b981;
  }
  &--dead {
    background-color: #f43f5e;
  }
}

.rt-subheader {
  gap: 8px;
  flex-shrink: 0;
}

.rt-search-wrap {
  width: 260px;
}

.rt-filter-group {
  border-radius: 10px;
  padding: 2px;
}

.rt-filter-btn {
  padding: 4px 10px;
  font-size: 11px;
  font-weight: 700;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: #94a3b8;
  transition: all 0.15s ease;
  &--active {
    background: #1e293b;
    color: #ffffff;
  }
}

.rt-empty-icon-box {
  width: 56px;
  height: 56px;
  border-radius: 16px;
  font-size: 22px;
}

.rt-empty-desc {
  max-width: 420px;
}

.rt-event-card {
  border-radius: 12px;
}

.rt-event-pre {
  font-size: 11px;
  line-height: 1.45;
}

.text-caption-11 {
  font-size: 11px;
}
</style>
