import { defineStore } from 'pinia'
import { apiFetch } from '../utils/api.js'

/**
 * Normalize a collection payload to canonical Rust `Collection` JSON keys without
 * sending duplicate Serde alias fields (e.g. `type` + `collection_type`) that
 * cause Axum 422 Unprocessable Entity deserialization errors.
 */
export function sanitizeCollectionPayload(raw = {}) {
  const name = String(raw.name || '').trim().toLowerCase()
  const rawType = String(raw.type || raw.collection_type || 'base').toLowerCase()
  const type = name === 'users' || rawType === 'auth' ? 'auth' : rawType === 'view' ? 'view' : 'base'

  const schema = Array.isArray(raw.schema)
    ? raw.schema.map((f) => ({
        name: String(f?.name || '').trim(),
        type: String(f?.type || f?.field_type || 'text').toLowerCase(),
        required: Boolean(f?.required),
        unique: Boolean(f?.unique),
        options: f?.options && typeof f.options === 'object' ? f.options : {},
      }))
    : []

  return {
    id: raw.id || '',
    name,
    type,
    description: raw.description ?? raw.comment ?? '',
    schema,
    realtime: raw.realtime !== false,
    autoLoadRelations: Boolean(raw.autoLoadRelations ?? raw.auto_load_relations ?? false),
    blameable: raw.blameable !== false,
    listRule: raw.listRule ?? raw.list_rule ?? null,
    allRule: raw.allRule ?? raw.all_rule ?? null,
    viewRule: raw.viewRule ?? raw.view_rule ?? null,
    createRule: raw.createRule ?? raw.create_rule ?? null,
    updateRule: raw.updateRule ?? raw.update_rule ?? null,
    deleteRule: raw.deleteRule ?? raw.delete_rule ?? null,
    resourceFields: raw.resourceFields ?? raw.resource_fields ?? null,
    resourceRelations: raw.resourceRelations ?? raw.resource_relations ?? null,
    resourceRelationFields:
      raw.resourceRelationFields ??
      raw.resource_relation_fields ??
      raw.relationFields ??
      raw.relation_fields ??
      null,
    listFields: raw.listFields ?? raw.list_fields ?? null,
    allFields: raw.allFields ?? raw.all_fields ?? null,
    viewFields: raw.viewFields ?? raw.view_fields ?? null,
    listRelations: raw.listRelations ?? raw.list_relations ?? null,
    allRelations: raw.allRelations ?? raw.all_relations ?? null,
    viewRelations: raw.viewRelations ?? raw.view_relations ?? null,
  }
}

export const useCollectionsStore = defineStore('collections', {
  state: () => ({
    collections: [],
    activeCollection: null,
    records: [],
    totalRecords: 0,
    page: 1,
    perPage: 25,
    filterQuery: '',
    sortField: '',
    sortOrder: 'asc',
    loadingRecords: false,
    dbEngine: localStorage.getItem('padi_db_engine') || 'MARIADB',
    appEnv: localStorage.getItem('padi_app_env') || 'development',
    isProduction: localStorage.getItem('padi_is_production') === 'true',
  }),

  actions: {
    async fetchCollections() {
      try {
        // Query backend health once for real-time database engine detection
        if (!this._healthChecked) {
          this._healthChecked = true
          try {
            const health = await apiFetch('/api/health', { skipAuthRedirect: true })
            const detectedDb = health?.database || health?.data?.database
            if (detectedDb) {
              this.dbEngine = String(detectedDb).toUpperCase()
              localStorage.setItem('padi_db_engine', this.dbEngine)
            }
            const detectedEnv = health?.app_env || health?.data?.app_env
            if (detectedEnv) {
              this.appEnv = String(detectedEnv).toLowerCase()
              localStorage.setItem('padi_app_env', this.appEnv)
            }
            const detectedProd = health?.is_production ?? health?.data?.is_production
            if (typeof detectedProd === 'boolean') {
              this.isProduction = detectedProd
              localStorage.setItem('padi_is_production', String(detectedProd))
            }
          } catch {
            // ignore health error
          }
        }

        const res = await apiFetch('/api/collections')
        const rawList = Array.isArray(res) ? res : res?.collections || res?.items || []
        const list = rawList.map((c) => {
          const typeVal = String(c.type || c.collection_type || '').toLowerCase()
          const isAuth = typeVal === 'auth' || String(c.name || '').toLowerCase() === 'users'
          const resolvedType = isAuth ? 'auth' : (typeVal || 'base')
          return {
            ...c,
            type: resolvedType,
            collection_type: resolvedType,
          }
        })
        this.collections = list
        if (res?.engine) {
          this.dbEngine = String(res.engine).toUpperCase()
          localStorage.setItem('padi_db_engine', this.dbEngine)
        }
        if (!this.activeCollection && this.collections.length > 0) {
          await this.selectCollection(this.collections[0].name)
        } else if (this.activeCollection) {
          const updated = this.collections.find((c) => c.name === this.activeCollection.name)
          if (updated) this.activeCollection = updated
        }
      } catch {
        this.collections = []
      }
    },

    setDbEngine(engine) {
      if (!engine) return
      this.dbEngine = String(engine).toUpperCase()
      localStorage.setItem('padi_db_engine', this.dbEngine)
    },

    async selectCollection(name) {
      const col = this.collections.find((c) => c.name === name)
      if (!col) return
      this.activeCollection = col
      this.page = 1
      this.filterQuery = ''
      this.sortField = ''
      this.sortOrder = 'asc'
      await this.fetchRecords()
    },

    async toggleSort(field) {
      if (!field) return
      if (this.sortField === field) {
        if (this.sortOrder === 'asc') {
          this.sortOrder = 'desc'
        } else if (this.sortOrder === 'desc') {
          // Clear sort on 3rd click to return to default natural ordering
          this.sortField = ''
          this.sortOrder = 'asc'
        }
      } else {
        this.sortField = field
        this.sortOrder = 'asc'
      }
      this.page = 1
      await this.fetchRecords()
    },

    async clearSort() {
      this.sortField = ''
      this.sortOrder = 'asc'
      this.page = 1
      await this.fetchRecords()
    },

    async fetchRecords() {
      if (!this.activeCollection) return
      if (this._recordsAbort) {
        this._recordsAbort.abort()
      }
      const controller = new AbortController()
      this._recordsAbort = controller
      const seq = (this._recordsFetchSeq = (this._recordsFetchSeq || 0) + 1)
      this.loadingRecords = true
      try {
        const name = encodeURIComponent(this.activeCollection.name)
        let url = `/api/${name}?page=${this.page}&per_page=${this.perPage}`
        if (this.filterQuery.trim()) {
          url += `&filter=${encodeURIComponent(this.filterQuery.trim())}`
        }
        if (this.sortField) {
          const sortVal = this.sortOrder === 'desc' ? `-${this.sortField}` : this.sortField
          url += `&sort=${encodeURIComponent(sortVal)}`
        }
        const res = await apiFetch(url, { fullResponse: true, signal: controller.signal })
        if (seq !== this._recordsFetchSeq) return
        if (Array.isArray(res)) {
          this.records = res
          this.totalRecords = res.totalItems ?? res.total ?? res.meta?.total ?? res.length
        } else {
          const items = res?.items || res?.item || res?.data || res?.records || []
          this.records = Array.isArray(items) ? items : []
          const total =
            res?.meta?.total ??
            res?.totalItems ??
            res?.total_items ??
            res?.total ??
            res?.count ??
            items.totalItems ??
            this.records.length
          this.totalRecords = Number(total) || this.records.length
        }
      } catch (err) {
        if (err?.name === 'AbortError' || seq !== this._recordsFetchSeq) return
        this.records = []
        this.totalRecords = 0
      } finally {
        if (seq === this._recordsFetchSeq) {
          this.loadingRecords = false
        }
      }
    },

    async syncDatabase() {
      await apiFetch('/api/collections/sync', { method: 'POST' })
      await this.fetchCollections()
    },

    async createRecord(collectionName, payload) {
      await apiFetch(`/api/${encodeURIComponent(collectionName)}`, {
        method: 'POST',
        body: payload,
      })
      await this.fetchRecords()
    },

    async updateRecord(collectionName, id, payload) {
      await apiFetch(`/api/${encodeURIComponent(collectionName)}/${encodeURIComponent(id)}`, {
        method: 'PATCH',
        body: payload,
      })
      await this.fetchRecords()
    },

    async deleteRecord(collectionName, id) {
      await apiFetch(`/api/${encodeURIComponent(collectionName)}/${encodeURIComponent(id)}`, {
        method: 'DELETE',
      })
      await this.fetchRecords()
    },

    async saveCollectionSchema(schemaData, isNew) {
      const cleanPayload = sanitizeCollectionPayload(schemaData)
      if (isNew) {
        await apiFetch('/api/collections', {
          method: 'POST',
          body: cleanPayload,
        })
      } else {
        await apiFetch(`/api/collections/${encodeURIComponent(cleanPayload.name)}`, {
          method: 'PATCH',
          body: cleanPayload,
        })
      }
      await this.fetchCollections()
      await this.selectCollection(cleanPayload.name)
    },

    async patchCollection(name, payload) {
      const cleanPayload = sanitizeCollectionPayload({ ...payload, name: payload?.name || name })
      await apiFetch(`/api/collections/${encodeURIComponent(name)}`, {
        method: 'PATCH',
        body: cleanPayload,
      })
      await this.fetchCollections()
    },

    async deleteCollection(name) {
      await apiFetch(`/api/collections/${encodeURIComponent(name)}`, {
        method: 'DELETE',
      })
      this.activeCollection = null
      await this.fetchCollections()
    },
  },
})
