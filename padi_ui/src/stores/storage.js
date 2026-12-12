import { defineStore } from 'pinia'
import { apiFetch } from '../utils/api'

export const useStorageStore = defineStore('storage', {
  state: () => ({
    buckets: [],
    files: [],
    totalFiles: 0,
    totalBytes: 0,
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

    filteredFiles: (state) => {
      return state.files.filter((f) => {
        if (state.selectedBucket !== '__all__' && f.collection !== state.selectedBucket) {
          return false
        }
        if (state.typeFilter !== 'all') {
          const mime = (f.mime_type || '').toLowerCase()
          if (state.typeFilter === 'image' && !f.is_image) return false
          if (state.typeFilter === 'pdf' && !mime.includes('pdf') && !mime.includes('document')) {
            return false
          }
          if (state.typeFilter === 'media' && !mime.startsWith('video/') && !mime.startsWith('audio/')) {
            return false
          }
          if (
            state.typeFilter === 'other' &&
            (f.is_image || mime.includes('pdf') || mime.startsWith('video/') || mime.startsWith('audio/'))
          ) {
            return false
          }
        }
        if (state.fileSearch.trim()) {
          const q = state.fileSearch.trim().toLowerCase()
          return (
            (f.file_name || '').toLowerCase().includes(q) ||
            (f.collection || '').toLowerCase().includes(q) ||
            (f.record_id || '').toLowerCase().includes(q)
          )
        }
        return true
      })
    },
  },

  actions: {
    async fetchStorage() {
      this.loading = true
      try {
        const res = await apiFetch('/api/storage')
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
      } catch {
        this.buckets = []
        this.files = []
      } finally {
        this.loading = false
      }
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
      const fname = encodeURIComponent(file.file_name || file.name)
      const hasRecordId = file.record_id && file.record_id !== '-' && file.record_id !== '_'
      const url = hasRecordId
        ? `/api/files/${col}/${encodeURIComponent(file.record_id)}/${fname}`
        : `/api/storage/${col}/${fname}`
      await apiFetch(url, {
        method: 'DELETE',
      })
      await this.fetchStorage()
    },
  },
})
