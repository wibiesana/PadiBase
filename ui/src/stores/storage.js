import { defineStore } from 'pinia'
import { apiFetch } from '../utils/api'

export const useStorageStore = defineStore('storage', {
  state: () => ({
    buckets: [],
    files: [],
    totalFiles: 0,
    totalBytes: 0,
    filteredTotal: 0,
    page: 1,
    limit: 60,
    totalPages: 1,
    selectedBucket: '__all__',
    bucketSearch: '',
    fileSearch: '',
    typeFilter: 'all',
    viewMode: 'table',
    loading: false,
  }),

  getters: {
    filteredBuckets: (state) => {
      const q = state.bucketSearch.trim().toLowerCase()
      if (!q) return state.buckets
      return state.buckets.filter((b) => (b.name || '').toLowerCase().includes(q))
    },

    filteredFiles: (state) => state.files,
  },

  actions: {
    async fetchStorage(resetPage = false) {
      if (resetPage) {
        this.page = 1
      }
      this.loading = true
      try {
        const params = new URLSearchParams()
        if (this.selectedBucket && this.selectedBucket !== '__all__') {
          params.set('bucket', this.selectedBucket)
        }
        if (this.fileSearch.trim()) {
          params.set('search', this.fileSearch.trim())
        }
        if (this.typeFilter && this.typeFilter !== 'all') {
          params.set('type', this.typeFilter)
        }
        params.set('page', String(this.page))
        params.set('limit', String(this.limit))

        const res = await apiFetch(`/api/storage?${params.toString()}`)
        this.buckets = res?.buckets || []
        const rawFiles = Array.isArray(res?.files) ? res.files : []
        this.files = rawFiles.map((f) => {
          const fileName = f.file_name || f.name || ''
          const mimeType = f.mime_type || f.mime || ''
          const sizeBytes = f.size_bytes ?? f.size ?? 0
          const bucketName = f.bucket || f.collection || ''
          const isImage =
            typeof f.is_image === 'boolean'
              ? f.is_image
              : mimeType.toLowerCase().startsWith('image/')
          return {
            ...f,
            file_name: fileName,
            name: f.name || fileName,
            mime_type: mimeType,
            mime: f.mime || mimeType,
            size_bytes: sizeBytes,
            size: f.size ?? sizeBytes,
            bucket: bucketName,
            collection: f.collection || bucketName,
            is_image: isImage,
          }
        })
        this.totalFiles = res?.total_files ?? this.files.length
        this.totalBytes = res?.total_bytes ?? 0
        this.filteredTotal = res?.filtered_total ?? this.files.length
        this.totalPages = res?.total_pages ?? 1
        this.page = res?.page ?? this.page
      } catch {
        this.buckets = []
        this.files = []
        this.filteredTotal = 0
        this.totalPages = 1
      } finally {
        this.loading = false
      }
    },

    async setPage(nextPage) {
      this.page = Math.max(1, Math.min(nextPage, this.totalPages || 1))
      await this.fetchStorage()
    },

    async createBucket(name) {
      await apiFetch('/api/storage/buckets', {
        method: 'POST',
        body: { name },
      })
      await this.fetchStorage()
    },

    async deleteBucket(name) {
      await apiFetch(`/api/storage/buckets/${encodeURIComponent(name)}`, {
        method: 'DELETE',
      })
      if (this.selectedBucket === name) {
        this.selectedBucket = '__all__'
      }
      await this.fetchStorage()
    },

    async uploadFile(bucket, file) {
      const fd = new FormData()
      fd.append('file', file)
      await apiFetch(`/api/storage/${encodeURIComponent(bucket)}`, {
        method: 'POST',
        body: fd,
      })
      await this.fetchStorage()
    },

    async deleteFile(file) {
      const col = encodeURIComponent(file.collection || file.bucket)
      const fname = (file.file_name || file.name || '')
        .split('/')
        .map(encodeURIComponent)
        .join('/')
      await apiFetch(`/api/storage/${col}/${fname}`, {
        method: 'DELETE',
      })
      await this.fetchStorage()
    },
  },
})
