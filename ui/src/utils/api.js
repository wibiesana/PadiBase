// PadiBase REST API Client Utility

export function getAdminToken() {
  return sessionStorage.getItem('padi_admin_token') || localStorage.getItem('padi_admin_token') || ''
}

export function setAdminToken(token, remember = true) {
  if (token) {
    sessionStorage.setItem('padi_admin_token', token)
    // Not remembered: keep the session only for this browser tab/window.
    if (remember) localStorage.setItem('padi_admin_token', token)
    else localStorage.removeItem('padi_admin_token')
  } else {
    sessionStorage.removeItem('padi_admin_token')
    localStorage.removeItem('padi_admin_token')
  }
}

export function getAdminUser() {
  try {
    const raw = sessionStorage.getItem('padi_admin_user') || localStorage.getItem('padi_admin_user')
    return raw ? JSON.parse(raw) : null
  } catch {
    return null
  }
}

export function setAdminUser(user, remember = true) {
  if (user) {
    const str = JSON.stringify(user)
    sessionStorage.setItem('padi_admin_user', str)
    if (remember) localStorage.setItem('padi_admin_user', str)
    else localStorage.removeItem('padi_admin_user')
  } else {
    sessionStorage.removeItem('padi_admin_user')
    localStorage.removeItem('padi_admin_user')
  }
}

let unauthorizedHandler = null

export function registerUnauthorizedHandler(fn) {
  unauthorizedHandler = typeof fn === 'function' ? fn : null
}

export async function apiFetch(url, options = {}) {
  const token = getAdminToken()
  const headers = new Headers(options.headers || {})

  if (token && !headers.has('Authorization')) {
    headers.set('Authorization', `Bearer ${token}`)
  }

  let body = options.body
  const isFormData = body instanceof FormData
  if (!isFormData && body && typeof body === 'object' && !headers.has('Content-Type')) {
    headers.set('Content-Type', 'application/json')
    body = JSON.stringify(body)
  } else if (!isFormData && typeof body === 'string' && !headers.has('Content-Type')) {
    headers.set('Content-Type', 'application/json')
  }

  const fetchOpts = { ...options, headers }
  if (body !== undefined) {
    fetchOpts.body = body
  }

  const res = await fetch(url, fetchOpts)

  if (res.status === 401 && !options.skipAuthRedirect) {
    setAdminToken('')
    setAdminUser(null)
    if (unauthorizedHandler) {
      try {
        unauthorizedHandler()
      } catch {
        // ignore
      }
    }
    if (!window.location.pathname.endsWith('/login')) {
      window.location.assign(`${import.meta.env.BASE_URL || '/_padibase/'}login`)
    }
    throw new Error('Unauthorized or session expired')
  }

  const rawText = await res.text().catch(() => '')
  let data = {}
  if (rawText) {
    try {
      data = JSON.parse(rawText)
    } catch {
      data = {}
    }
  }

  if (!res.ok) {
    const errorMsg =
      data.message || data.error || rawText.trim() || `Request failed with status ${res.status}`
    const err = new Error(errorMsg)
    err.status = res.status
    err.data = data
    throw err
  }

  if (options.fullResponse) {
    return data
  }

  if (data.item !== undefined) {
    if (data.meta && typeof data.meta === 'object' && Array.isArray(data.item)) {
      data.item.meta = data.meta
      data.item.totalItems = data.meta.total ?? data.meta.total_items
      data.item.totalPages = data.meta.last_page ?? data.meta.total_pages
      data.item.page = data.meta.current_page ?? data.meta.page
      data.item.perPage = data.meta.per_page ?? data.meta.perPage
    }
    return data.item
  }

  return data.data !== undefined ? data.data : data
}

export const request = apiFetch

export const api = {
  get: (url, opts) => apiFetch(url, { method: 'GET', ...opts }),
  post: (url, body, opts) => apiFetch(url, { method: 'POST', body, ...opts }),
  patch: (url, body, opts) => apiFetch(url, { method: 'PATCH', body, ...opts }),
  put: (url, body, opts) => apiFetch(url, { method: 'PUT', body, ...opts }),
  delete: (url, opts) => apiFetch(url, { method: 'DELETE', ...opts }),
}

export default api
