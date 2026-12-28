import { apiFetch } from './api.js'

/**
 * Convert snake_case, kebab-case, or space-separated strings into PascalCase.
 */
export function pascalCase(str) {
  return String(str || '')
    .split(/[_\-\s]+/)
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join('')
}

/**
 * Heuristically derive singular name from a plural collection/table name,
 * matching `padiBase/src/core/api_collection.rs::singular_name`.
 */
export function singularName(str) {
  const lower = String(str || '').toLowerCase()
  if (!lower) return 'record'
  if (lower.endsWith('ies') && lower.length > 3) {
    return `${lower.slice(0, -3)}y`
  }
  if (
    (lower.endsWith('shes') ||
      lower.endsWith('ches') ||
      lower.endsWith('xes') ||
      lower.endsWith('sses')) &&
    lower.length > 2
  ) {
    return lower.slice(0, -2)
  }
  if (!lower.endsWith('ss') && lower.endsWith('s') && lower.length > 1) {
    return lower.slice(0, -1)
  }
  return lower
}

/**
 * Determine whether a collection is an Auth collection.
 */
export function isAuthCollection(col) {
  if (!col) return false
  const t = String(col.type || col.collection_type || '').toLowerCase()
  return t === 'auth' || String(col.name || '').toLowerCase() === 'users'
}

/**
 * Generate a realistic sample value for a collection schema field.
 */
export function sampleValueForField(field) {
  const nameLower = String(field?.name || '').toLowerCase()
  const fType = String(field?.type || field?.field_type || 'text').toLowerCase()

  if (
    ['number', 'int', 'integer', 'bigint', 'smallint', 'tinyint', 'real', 'float', 'double', 'decimal', 'numeric'].includes(
      fType
    )
  ) {
    if (
      nameLower.includes('price') ||
      nameLower.includes('amount') ||
      nameLower.includes('cost') ||
      nameLower.includes('salary') ||
      nameLower.includes('fee') ||
      nameLower.includes('rate')
    ) {
      return 99.99
    }
    if (
      nameLower.includes('qty') ||
      nameLower.includes('quantity') ||
      nameLower.includes('stock') ||
      nameLower.includes('count') ||
      nameLower.includes('age')
    ) {
      return 10
    }
    if (nameLower.includes('year')) return 2026
    return 1
  }

  if (fType === 'bool' || fType === 'boolean') return true
  if (fType === 'email') return 'sample@example.com'
  if (fType === 'url') return 'https://example.com/sample.png'
  if (['date', 'datetime', 'timestamp', 'timestamptz', 'time'].includes(fType)) {
    return '2026-01-01'
  }
  if (fType === 'select' || fType === 'enum') {
    const vals = field?.options?.values
    if (Array.isArray(vals) && vals.length > 0 && typeof vals[0] === 'string') {
      return vals[0]
    }
    return 'option_1'
  }
  if (fType === 'json' || fType === 'jsonb') return { key: 'sample_value' }
  if (['file', 'blob', 'bytea', 'binary'].includes(fType)) return 'sample_attachment.jpg'
  if (['relation', 'fk', 'foreign_key'].includes(fType) || nameLower.endsWith('_id')) {
    return 1
  }

  // Text / string heuristics
  if (nameLower.includes('email')) return 'sample@example.com'
  if (nameLower.includes('password')) return 'Secret123!@#'
  if (nameLower.includes('phone') || nameLower.includes('telp')) return '08123456789'
  if (nameLower.includes('address') || nameLower.includes('alamat')) {
    return 'Jl. Sudirman No. 123, Jakarta'
  }
  if (nameLower.includes('desc') || nameLower.includes('note')) {
    return `Sample description for ${field.name}`
  }
  if (
    nameLower.endsWith('_url') ||
    nameLower.includes('avatar') ||
    nameLower.includes('photo')
  ) {
    return 'https://example.com/avatar.jpg'
  }
  return `Sample ${pascalCase(field?.name || 'value')}`
}

/**
 * Generate sample Create and Update JSON payloads for a table/collection.
 */
export function generateSamplePayloads(col) {
  const createPayload = {}
  const updatePayload = {}

  if (isAuthCollection(col)) {
    createPayload.username = 'user123'
    createPayload.email = 'user@example.com'
    createPayload.password = 'Password123!@#'
    createPayload.passwordConfirm = 'Password123!@#'
    updatePayload.username = 'user123_updated'
  }

  const fields = Array.isArray(col?.schema) ? col.schema : []
  for (const f of fields) {
    if (!f?.name) continue
    if (['id', 'created_at', 'updated_at', 'created', 'updated'].includes(f.name)) continue
    const val = sampleValueForField(f)
    createPayload[f.name] = val
    if (Object.keys(updatePayload).length < 3) {
      updatePayload[f.name] = val
    }
  }

  if (Object.keys(createPayload).length === 0) {
    createPayload.title = `Sample ${pascalCase(col?.name || 'Record')}`
    createPayload.description = 'PadiBase sample record'
  }
  if (Object.keys(updatePayload).length === 0) {
    updatePayload.title = `Updated ${pascalCase(col?.name || 'Record')}`
  }

  return { createPayload, updatePayload }
}

/**
 * Normalize a custom endpoint's live execution URL path.
 */
export function resolveCustomEndpointPath(rawPath, prefix = '') {
  let clean = String(rawPath || '').trim().replace(/^\/+/, '').replace(/\/+$/, '')
  if (!clean) clean = 'custom-endpoint'

  const lower = clean.toLowerCase()
  if (lower.startsWith('api/')) {
    return `/${clean}`
  }
  if (lower.startsWith('custom/')) {
    return `/api/${clean}`
  }
  if (prefix === '/') {
    return `/${clean}`
  }
  return `/api/${clean}`
}

function stripSqlCommentsAndLiterals(sql) {
  const src = String(sql || '')
  let out = ''
  let i = 0
  let inSingle = false

  while (i < src.length) {
    const c = src[i]
    const next = src[i + 1]

    if (!inSingle && c === '-' && next === '-') {
      while (i < src.length && src[i] !== '\n') i += 1
      out += ' '
      continue
    }
    if (!inSingle && c === '/' && next === '*') {
      i += 2
      while (i < src.length && !(src[i] === '*' && src[i + 1] === '/')) i += 1
      i += 2
      out += ' '
      continue
    }
    if (c === "'") {
      if (inSingle && next === "'") {
        i += 2
        continue
      }
      inSingle = !inSingle
      out += ' '
      i += 1
      continue
    }
    if (!inSingle) {
      out += c
    }
    i += 1
  }
  return out
}

function sampleValueForParamName(name) {
  const lower = String(name || '').toLowerCase()
  if (lower === 'limit' || lower === 'per_page' || lower === 'perpage') return 10
  if (lower === 'page') return 1
  if (lower === 'offset') return 0
  if (lower === 'id' || lower.endsWith('_id')) return 1
  if (lower.includes('email')) return 'user@example.com'
  if (
    lower.startsWith('min_') ||
    lower.startsWith('max_') ||
    lower.includes('amount') ||
    lower.includes('price') ||
    lower.includes('qty')
  ) {
    return 100
  }
  return `sample_${name}`
}

const SYSTEM_SQL_PARAMS = new Set([
  'auth_id',
  'auth_email',
  'auth_role',
  'request.auth.id',
  'request.auth.email',
  'request.auth.role',
  'last_insert_id',
  'last_id',
])

/**
 * Extract path params, query params, and JSON body params for a Custom API endpoint.
 */
export function extractCustomEndpointParams(resolvedPath, sql, method = 'GET') {
  const pathStr = String(resolvedPath || '')
  const pathParams = []
  const pathParamSet = new Set()

  // Match :param or {param} in path
  const pathRegex = /(?::([a-zA-Z_][a-zA-Z0-9_]*)|\{([a-zA-Z_][a-zA-Z0-9_]*)\})/g
  let m
  while ((m = pathRegex.exec(pathStr)) !== null) {
    const pName = m[1] || m[2]
    if (pName && !pathParamSet.has(pName)) {
      pathParamSet.add(pName)
      pathParams.push({
        name: pName,
        example: String(sampleValueForParamName(pName)),
        description: `Path parameter '${pName}'`,
      })
    }
  }

  // Normalize pathTemplate to `{param}`
  const pathTemplate = pathStr.replace(/:([a-zA-Z_][a-zA-Z0-9_]*)/g, '{$1}')

  const cleanedSql = stripSqlCommentsAndLiterals(sql)
  const sqlParams = []
  const sqlParamSet = new Set()

  // Match :param (not preceded by `:`, skipping Postgres `::cast`)
  const colonRegex = /(^|[^:]):([a-zA-Z_][a-zA-Z0-9_]*)/g
  while ((m = colonRegex.exec(cleanedSql)) !== null) {
    const pName = m[2]
    if (
      pName &&
      !SYSTEM_SQL_PARAMS.has(pName.toLowerCase()) &&
      !pathParamSet.has(pName) &&
      !sqlParamSet.has(pName)
    ) {
      sqlParamSet.add(pName)
      sqlParams.push(pName)
    }
  }

  // Match {{param}}
  const braceRegex = /\{\{\s*([a-zA-Z_][a-zA-Z0-9_.]*)\s*\}\}/g
  while ((m = braceRegex.exec(cleanedSql)) !== null) {
    const pName = m[1]
    if (
      pName &&
      !SYSTEM_SQL_PARAMS.has(pName.toLowerCase()) &&
      !pathParamSet.has(pName) &&
      !sqlParamSet.has(pName)
    ) {
      sqlParamSet.add(pName)
      sqlParams.push(pName)
    }
  }

  let resolvedMethod = String(method || 'GET').trim().toUpperCase()
  if (!resolvedMethod || resolvedMethod === 'ANY' || resolvedMethod === '*') {
    const trimmedSql = String(sql || '').trim().toUpperCase()
    if (/^(INSERT|UPDATE|DELETE|REPLACE)\b/.test(trimmedSql)) {
      resolvedMethod = 'POST'
    } else {
      resolvedMethod = 'GET'
    }
  }

  const query = []
  let bodyJson = null
  let bodyType = 'none'

  if (['GET', 'DELETE', 'HEAD'].includes(resolvedMethod)) {
    for (const pName of sqlParams) {
      query.push({
        key: pName,
        value: String(sampleValueForParamName(pName)),
        disabled: false,
        description: `SQL parameter :${pName}`,
      })
    }
  } else {
    bodyType = 'json'
    bodyJson = {}
    for (const pName of sqlParams) {
      bodyJson[pName] = sampleValueForParamName(pName)
    }
  }

  return {
    method: resolvedMethod,
    pathTemplate,
    pathParams,
    query,
    bodyType,
    bodyJson,
  }
}

function makeEndpoint({
  id,
  name,
  method,
  pathTemplate,
  pathParams = [],
  query = [],
  headers = [],
  bodyType = 'none',
  bodyJson = null,
  formData = [],
  authRequired = true,
  description = '',
  testScript = null,
}) {
  const postmanPath = pathTemplate.replace(/\{([a-zA-Z0-9_]+)\}/g, '{{$1}}')
  const insomniaPath = pathTemplate.replace(/\{([a-zA-Z0-9_]+)\}/g, '{{ _.$1 }}')
  const openApiPath = pathTemplate

  return {
    id,
    name,
    method: String(method || 'GET').toUpperCase(),
    pathTemplate,
    postmanPath,
    insomniaPath,
    openApiPath,
    pathParams,
    query,
    headers,
    bodyType,
    bodyJson,
    formData,
    authRequired,
    description,
    testScript,
  }
}

function buildTableEndpoints(col) {
  const cName = col.name
  const singular = singularName(cName)
  const titleName = pascalCase(cName)
  const idVarKey = `${singular}_id`
  const { createPayload, updatePayload } = generateSamplePayloads(col)

  const recordIdTestScript = [
    'try {',
    '    if (pm.response.code === 201 || pm.response.code === 200) {',
    '        const res = pm.response.json();',
    '        const item = res.item || res.data?.item || res.data || res;',
    '        const id = item?.id || res.id;',
    '        if (id) {',
    `            pm.collectionVariables.set('${idVarKey}', id);`,
    "            pm.collectionVariables.set('record_id', id);",
    '        }',
    '    }',
    '} catch (e) {',
    "    console.warn('Script bypassed:', e);",
    '}',
  ].join('\n')

  const items = []

  if (isAuthCollection(col)) {
    const authTestScript = [
      'try {',
      '    if (pm.response.code === 200 || pm.response.code === 201) {',
      '        const res = pm.response.json();',
      '        const item = res.item || res.data?.item || res.data || res;',
      '        const token = item?.token || res.data?.token || res.token;',
      '        const rec = item?.record || res.data?.record || res.record || item;',
      "        if (token) pm.collectionVariables.set('auth_token', token);",
      '        const id = rec?.id;',
      '        if (id) {',
      `            pm.collectionVariables.set('${idVarKey}', id);`,
      "            pm.collectionVariables.set('user_id', id);",
      '        }',
      '    }',
      '} catch (e) {',
      "    console.warn('Auth script bypassed:', e);",
      '}',
    ].join('\n')

    items.push(
      makeEndpoint({
        id: `${cName}_register`,
        name: `📝 Register (${titleName})`,
        method: 'POST',
        pathTemplate: `/api/${cName}/register`,
        bodyType: 'json',
        bodyJson: {
          email: 'user@example.com',
          username: 'user123',
          name: 'Sample User',
          password: 'Password123!@#',
          passwordConfirm: 'Password123!@#',
        },
        authRequired: false,
        description: `Register a new account in auth table '${cName}' and receive a JWT token.`,
        testScript: authTestScript,
      }),
      makeEndpoint({
        id: `${cName}_login`,
        name: `🔐 Auth With Password / Login (${titleName})`,
        method: 'POST',
        pathTemplate: `/api/${cName}/auth-with-password`,
        bodyType: 'json',
        bodyJson: {
          identity: 'user@example.com',
          password: 'Password123!@#',
        },
        authRequired: false,
        description: `Authenticate an account in '${cName}' with email or username and password. Automatically stores auth_token.`,
        testScript: authTestScript,
      }),
      makeEndpoint({
        id: `${cName}_me`,
        name: `👤 Get Current Profile / Refresh Token (${titleName})`,
        method: 'GET',
        pathTemplate: `/api/${cName}/me`,
        authRequired: true,
        description: `Fetch the currently authenticated user profile and refreshed JWT token in '${cName}'.`,
      }),
      makeEndpoint({
        id: `${cName}_me_patch`,
        name: `✏️ Update Current Profile (${titleName})`,
        method: 'PATCH',
        pathTemplate: `/api/${cName}/me`,
        bodyType: 'json',
        bodyJson: {
          name: 'Updated User Name',
        },
        authRequired: true,
        description: `Update profile fields of the currently authenticated user in '${cName}'.`,
      }),
      makeEndpoint({
        id: `${cName}_logout`,
        name: `🚪 Logout (${titleName})`,
        method: 'POST',
        pathTemplate: `/api/${cName}/logout`,
        authRequired: true,
        description: `Revoke active session token for the logged-in user in '${cName}'.`,
      }),
      makeEndpoint({
        id: `${cName}_forgot`,
        name: `🔑 Forgot Password (${titleName})`,
        method: 'POST',
        pathTemplate: `/api/${cName}/forgot-password`,
        bodyType: 'json',
        bodyJson: { email: 'user@example.com' },
        authRequired: false,
        description: `Request a one-time password reset token for '${cName}'.`,
      }),
      makeEndpoint({
        id: `${cName}_reset`,
        name: `🔄 Reset Password (${titleName})`,
        method: 'POST',
        pathTemplate: `/api/${cName}/reset-password`,
        bodyType: 'json',
        bodyJson: {
          token: 'PASTE_RESET_TOKEN_HERE',
          password: 'NewPassword123!@#',
          passwordConfirm: 'NewPassword123!@#',
        },
        authRequired: false,
        description: `Confirm password reset using a reset token for '${cName}'.`,
      }),
      makeEndpoint({
        id: `${cName}_change_pw`,
        name: `🔒 Change Password (${titleName})`,
        method: 'POST',
        pathTemplate: `/api/${cName}/change-password`,
        bodyType: 'json',
        bodyJson: {
          oldPassword: 'Password123!@#',
          newPassword: 'UpdatedPass123!@#',
          passwordConfirm: 'UpdatedPass123!@#',
        },
        authRequired: true,
        description: `Change password for the currently logged-in user in '${cName}'.`,
      })
    )
  }

  items.push(
    makeEndpoint({
      id: `${cName}_list`,
      name: `List ${titleName} (Paginated)`,
      method: 'GET',
      pathTemplate: `/api/${cName}`,
      query: [
        { key: 'page', value: '1', disabled: false, description: 'Page number' },
        { key: 'perPage', value: '30', disabled: false, description: 'Records per page' },
        { key: 'sort', value: '-created', disabled: false, description: 'Sort order (prefix - for DESC)' },
        { key: 'filter', value: '', disabled: true, description: 'Optional filter expression' },
        { key: 'expand', value: '', disabled: true, description: 'Comma-separated relation columns' },
      ],
      authRequired: String(col.list_rule ?? col.listRule ?? 'public') !== 'public',
      description: `Fetch paginated records for '${cName}' with sorting, filtering, and relation expansion.`,
    }),
    makeEndpoint({
      id: `${cName}_all`,
      name: `List All ${titleName}`,
      method: 'GET',
      pathTemplate: `/api/${cName}/all`,
      query: [
        { key: 'sort_by', value: 'id', disabled: false, description: 'Column to sort by' },
        { key: 'order', value: 'desc', disabled: false, description: 'asc or desc' },
        { key: 'filter', value: '', disabled: true, description: 'Optional filter expression' },
      ],
      authRequired: String(col.all_rule ?? col.allRule ?? 'public') !== 'public',
      description: `Retrieve all records from '${cName}' without pagination.`,
    }),
    makeEndpoint({
      id: `${cName}_get_one`,
      name: `Get ${titleName} By ID`,
      method: 'GET',
      pathTemplate: `/api/${cName}/{${idVarKey}}`,
      pathParams: [{ name: idVarKey, example: '1', description: `Record ID in '${cName}'` }],
      authRequired: String(col.view_rule ?? col.viewRule ?? 'public') !== 'public',
      description: `Get a single record from '${cName}' by its unique ID.`,
    }),
    makeEndpoint({
      id: `${cName}_create`,
      name: `Create ${titleName}`,
      method: 'POST',
      pathTemplate: `/api/${cName}`,
      bodyType: 'json',
      bodyJson: createPayload,
      authRequired: String(col.create_rule ?? col.createRule ?? '@request.auth.id != ""') !== 'public',
      description: `Insert a new record into '${cName}'. Automatically saves the created ID into variable '${idVarKey}'.`,
      testScript: recordIdTestScript,
    }),
    makeEndpoint({
      id: `${cName}_update`,
      name: `Update ${titleName}`,
      method: 'PATCH',
      pathTemplate: `/api/${cName}/{${idVarKey}}`,
      pathParams: [{ name: idVarKey, example: '1', description: `Record ID in '${cName}'` }],
      bodyType: 'json',
      bodyJson: updatePayload,
      authRequired: String(col.update_rule ?? col.updateRule ?? '@request.auth.id != ""') !== 'public',
      description: `Partially update an existing record in '${cName}' by ID.`,
    }),
    makeEndpoint({
      id: `${cName}_delete`,
      name: `Delete ${titleName}`,
      method: 'DELETE',
      pathTemplate: `/api/${cName}/{${idVarKey}}`,
      pathParams: [{ name: idVarKey, example: '1', description: `Record ID in '${cName}'` }],
      authRequired: String(col.delete_rule ?? col.deleteRule ?? '@request.auth.id != ""') !== 'public',
      description: `Delete an existing record in '${cName}' by ID.`,
    })
  )

  return items
}

function buildSystemFolder(collections) {
  const sampleTable = collections[0]?.name || 'posts'

  const adminLoginTest = [
    'try {',
    '    if (pm.response.code === 200) {',
    '        const res = pm.response.json();',
    '        const item = res.item || res.data || res;',
    '        const token = item?.token || res.data?.token || res.token;',
    '        if (token) {',
    "            pm.collectionVariables.set('auth_token', token);",
    "            pm.collectionVariables.set('admin_token', token);",
    '        }',
    '    }',
    '} catch (e) {',
    "    console.warn('Admin auth script bypassed:', e);",
    '}',
  ].join('\n')

  return [
    {
      id: 'folder_system_health',
      name: '⚡ System & Health',
      tag: 'System & Health',
      description: 'Core server health, API discovery, and SSE realtime stream endpoints.',
      endpoints: [
        makeEndpoint({
          id: 'sys_health',
          name: 'Health Check',
          method: 'GET',
          pathTemplate: '/api/health',
          authRequired: false,
          description: 'Verify that PadiBase server and database engine are healthy and operational.',
        }),
        makeEndpoint({
          id: 'sys_root',
          name: 'API Root & Summary',
          method: 'GET',
          pathTemplate: '/api',
          authRequired: false,
          description: 'Discover server identity, active database driver, and available core endpoints.',
        }),
        makeEndpoint({
          id: 'sys_realtime',
          name: 'SSE Realtime Event Stream',
          method: 'GET',
          pathTemplate: '/api/realtime',
          headers: [{ key: 'Accept', value: 'text/event-stream' }],
          authRequired: false,
          description: 'Subscribe to Server-Sent Events (SSE) realtime broadcast for create, update, and delete actions.',
        }),
      ],
    },
    {
      id: 'folder_admin_gateway',
      name: '🔐 Admin Gateway & Settings',
      tag: 'Admin & Settings',
      description: 'Superuser authentication, admin accounts, and system settings.',
      endpoints: [
        makeEndpoint({
          id: 'adm_has_admins',
          name: 'Check Has Admins',
          method: 'GET',
          pathTemplate: '/api/admins/has-admins',
          authRequired: false,
          description: 'Check if at least one Superuser exists in the system.',
        }),
        makeEndpoint({
          id: 'adm_login',
          name: 'Admin Auth with Password (Login)',
          method: 'POST',
          pathTemplate: '/api/admins/auth-with-password',
          bodyType: 'json',
          bodyJson: {
            identity: '{{admin_email}}',
            password: '{{admin_password}}',
          },
          authRequired: false,
          description: "Authenticate Superuser with email and password. Automatically sets 'auth_token' and 'admin_token'.",
          testScript: adminLoginTest,
        }),
        makeEndpoint({
          id: 'adm_list',
          name: 'List Admins',
          method: 'GET',
          pathTemplate: '/api/admins',
          authRequired: true,
          description: 'List all superuser accounts (Requires Admin Bearer Token).',
        }),
        makeEndpoint({
          id: 'adm_create',
          name: 'Create Superuser Admin',
          method: 'POST',
          pathTemplate: '/api/admins',
          bodyType: 'json',
          bodyJson: {
            email: 'new_admin@example.com',
            password: 'Password_Admin_123!',
          },
          authRequired: true,
          description: 'Create a new Superuser (Requires Admin Bearer Token or initial setup).',
        }),
        makeEndpoint({
          id: 'adm_delete',
          name: 'Delete Superuser Admin',
          method: 'DELETE',
          pathTemplate: '/api/admins/{record_id}',
          pathParams: [{ name: 'record_id', example: '1', description: 'Admin ID' }],
          authRequired: true,
          description: 'Delete a superuser account by ID.',
        }),
        makeEndpoint({
          id: 'adm_get_settings',
          name: 'Get System Settings',
          method: 'GET',
          pathTemplate: '/api/settings',
          authRequired: true,
          description: 'Get PadiBase system configuration & metadata.',
        }),
        makeEndpoint({
          id: 'adm_update_settings',
          name: 'Update System Settings',
          method: 'PATCH',
          pathTemplate: '/api/settings',
          bodyType: 'json',
          bodyJson: {
            meta: {
              appName: 'PadiBase Custom App',
              appUrl: 'http://127.0.0.1:8085',
            },
          },
          authRequired: true,
          description: 'Update system settings.',
        }),
      ],
    },
    {
      id: 'folder_tables_schema',
      name: '📦 Tables Schema Management',
      tag: 'Tables Schema',
      description: 'Inspect, create, update, delete, and synchronize database table schemas.',
      endpoints: [
        makeEndpoint({
          id: 'tbl_list',
          name: 'List All Tables',
          method: 'GET',
          pathTemplate: '/api/tables',
          authRequired: true,
          description: 'List all tables and their schema definitions.',
        }),
        makeEndpoint({
          id: 'tbl_sync',
          name: 'Sync Tables With Database',
          method: 'POST',
          pathTemplate: '/api/tables/sync',
          authRequired: true,
          description: 'Introspect database tables and automatically synchronize schema definitions.',
        }),
        makeEndpoint({
          id: 'tbl_create',
          name: 'Create Table',
          method: 'POST',
          pathTemplate: '/api/tables',
          bodyType: 'json',
          bodyJson: {
            name: 'posts',
            type: 'base',
            realtime: true,
            schema: [
              { name: 'title', type: 'text', required: true },
              { name: 'content', type: 'text', required: false },
              { name: 'published', type: 'bool', required: false },
            ],
          },
          authRequired: true,
          description: 'Create a new Base or Auth table and generate the SQL table automatically.',
        }),
        makeEndpoint({
          id: 'tbl_get',
          name: `Get Table Schema (${sampleTable})`,
          method: 'GET',
          pathTemplate: `/api/tables/${sampleTable}`,
          authRequired: true,
          description: `Get detailed schema and rule definitions for table '${sampleTable}'.`,
        }),
        makeEndpoint({
          id: 'tbl_patch',
          name: `Update Table Schema (${sampleTable})`,
          method: 'PATCH',
          pathTemplate: `/api/tables/${sampleTable}`,
          bodyType: 'json',
          bodyJson: {
            listRule: 'public',
            viewRule: 'public',
          },
          authRequired: true,
          description: `Update schema or access rules for table '${sampleTable}'.`,
        }),
        makeEndpoint({
          id: 'tbl_delete',
          name: `Delete Table (${sampleTable})`,
          method: 'DELETE',
          pathTemplate: `/api/tables/${sampleTable}`,
          authRequired: true,
          description: `Drop table '${sampleTable}' and remove its schema definition.`,
        }),
      ],
    },
  ]
}

function buildCustomApisFolder(customEndpoints) {
  const endpoints = []

  for (let idx = 0; idx < customEndpoints.length; idx += 1) {
    const fn = customEndpoints[idx]
    const rawPath = fn.route || fn.endpoint || fn.path || `/api/fn/${fn.name || 'fn'}`
    const resolved = rawPath.startsWith('/') ? rawPath : `/${rawPath}`
    const pathTemplate = resolved.replace(/:([a-zA-Z_][a-zA-Z0-9_]*)/g, '{$1}')

    const pathParams = []
    for (const seg of resolved.split('/')) {
      let pName = ''
      if (seg.startsWith('{') && seg.endsWith('}')) pName = seg.slice(1, -1)
      else if (seg.startsWith(':')) pName = seg.slice(1)
      if (pName && !pathParams.some((p) => p.name === pName)) {
        pathParams.push({
          name: pName,
          example: String(sampleValueForParamName(pName)),
          description: `Path parameter '${pName}'`,
        })
      }
    }

    const method = (Array.isArray(fn.methods) && fn.methods[0]) || fn.method || 'POST'
    const authRule = String(fn.rule ?? fn.authRule ?? 'public').trim()
    const isPublic =
      !authRule ||
      ['public', '*', 'anyone', 'allow_all'].includes(authRule.toLowerCase())

    const descParts = []
    if (fn.description) descParts.push(fn.description)
    if (fn.path) descParts.push(`File: padi_functions/${fn.path}`)
    if (fn.route && fn.endpoint) descParts.push(`Fallback: ${fn.endpoint}`)
    descParts.push(`Access Rule: ${authRule || 'public'}`)

    endpoints.push(
      makeEndpoint({
        id: fn.id || `js_fn_${idx}`,
        name: fn.name ? `${fn.name}.js` : resolved,
        method: method.toUpperCase(),
        pathTemplate,
        pathParams,
        query: [],
        bodyType: ['GET', 'DELETE', 'HEAD'].includes(method.toUpperCase()) ? 'none' : 'json',
        bodyJson: ['GET', 'DELETE', 'HEAD'].includes(method.toUpperCase()) ? undefined : {},
        authRequired: !isPublic,
        description: descParts.join(' | '),
      })
    )
  }

  return {
    id: 'folder_custom_apis',
    name: '⚡ JS Functions & Route Overrides',
    tag: 'JS Functions',
    description: 'Hot-reloaded server-side JS Functions in padi_functions/*.js and custom route overrides.',
    endpoints,
  }
}

function buildStorageFolder(storageBuckets) {
  const bucketNames = (Array.isArray(storageBuckets) ? storageBuckets : [])
    .map((b) => (typeof b === 'string' ? b : b?.name))
    .filter(Boolean)
  const effectiveBuckets = bucketNames.length > 0 ? bucketNames : ['avatar']

  const endpoints = [
    makeEndpoint({
      id: 'stg_list',
      name: 'List Storage Buckets & Files',
      method: 'GET',
      pathTemplate: '/api/storage',
      authRequired: true,
      description: 'List all storage buckets and uploaded files.',
    }),
    makeEndpoint({
      id: 'stg_create_bucket',
      name: 'Create Storage Bucket',
      method: 'POST',
      pathTemplate: '/api/storage/buckets',
      bodyType: 'json',
      bodyJson: { name: 'assets' },
      authRequired: true,
      description: 'Create a new storage bucket directory.',
    }),
  ]

  for (const bucket of effectiveBuckets) {
    const bLabel = pascalCase(bucket)
    endpoints.push(
      makeEndpoint({
        id: `stg_upload_${bucket}`,
        name: `Upload File to '${bucket}'`,
        method: 'POST',
        pathTemplate: `/api/storage/${bucket}`,
        bodyType: 'formdata',
        formData: [
          {
            key: 'file',
            type: 'file',
            description: `File to upload into bucket '${bucket}'`,
          },
        ],
        authRequired: true,
        description: `Upload a file via multipart/form-data to storage bucket '${bucket}'.`,
      }),
      makeEndpoint({
        id: `stg_get_${bucket}`,
        name: `Get File from '${bucket}' (${bLabel})`,
        method: 'GET',
        pathTemplate: `/api/storage/${bucket}/{filename}`,
        pathParams: [
          { name: 'filename', example: 'sample.png', description: `File name inside bucket '${bucket}'` },
        ],
        authRequired: false,
        description: `Download or view a file stored in bucket '${bucket}'.`,
      }),
      makeEndpoint({
        id: `stg_delete_${bucket}`,
        name: `Delete File from '${bucket}'`,
        method: 'DELETE',
        pathTemplate: `/api/storage/${bucket}/{filename}`,
        pathParams: [
          { name: 'filename', example: 'sample.png', description: `File name inside bucket '${bucket}'` },
        ],
        authRequired: true,
        description: `Delete a file from bucket '${bucket}'.`,
      })
    )
  }

  return {
    id: 'folder_storage',
    name: '🗂️ Storage & Files',
    tag: 'Storage & Files',
    description: 'Storage buckets management, multipart file uploads, and asset downloads.',
    endpoints,
  }
}

function buildOpsFolder(customEndpoints) {
  const sampleFnName = customEndpoints[0]?.name || 'hello'

  return {
    id: 'folder_ops_sql_backups',
    name: '🔄 Transactions, JS Functions & Backups',
    tag: 'Transactions & Backups',
    description: 'Atomic multi-operation transactions, raw SQL execution, JS function management, and backups.',
    endpoints: [
      makeEndpoint({
        id: 'ops_tx',
        name: 'Execute Atomic Batch Transaction',
        method: 'POST',
        pathTemplate: '/api/transactions',
        bodyType: 'json',
        bodyJson: {
          operations: [
            { action: 'create', collection: 'posts', data: { title: 'Atomic Post 1' } },
            { action: 'create', collection: 'posts', data: { title: 'Atomic Post 2' } },
          ],
        },
        authRequired: true,
        description: 'Execute multiple create, update, delete, or admin SQL operations in a single atomic transaction.',
      }),
      makeEndpoint({
        id: 'ops_raw_sql',
        name: 'Execute Custom Raw SQL Query (Admin)',
        method: 'POST',
        pathTemplate: '/api/sql',
        bodyType: 'json',
        bodyJson: {
          sql: 'SELECT id, email, role FROM `users` WHERE `role` = ? LIMIT 10',
          params: ['user'],
          transaction: false,
        },
        authRequired: true,
        description: 'Run custom parameterized SQL queries directly as Superuser/Admin.',
      }),
      makeEndpoint({
        id: 'ops_fn_list',
        name: 'List JS Functions (Admin)',
        method: 'GET',
        pathTemplate: '/api/functions',
        authRequired: true,
        description: 'List all JS Functions in padi_functions/.',
      }),
      makeEndpoint({
        id: 'ops_fn_create',
        name: 'Save JS Function (Admin)',
        method: 'POST',
        pathTemplate: '/api/functions',
        bodyType: 'json',
        bodyJson: {
          name: 'summary',
          code: 'export const config = { methods: ["GET"], rule: "public" };\nexport default function handler(req, ctx) {\n  return ctx.db.queryOne("SELECT COUNT(*) AS total FROM users");\n}\n',
        },
        authRequired: true,
        description: 'Create or update a server-side JS Function file.',
      }),
      makeEndpoint({
        id: 'ops_fn_delete',
        name: 'Delete JS Function (Admin)',
        method: 'DELETE',
        pathTemplate: `/api/functions/${sampleFnName}`,
        authRequired: true,
        description: 'Delete a JS Function file by name.',
      }),
      makeEndpoint({
        id: 'ops_backups_list',
        name: 'List Backups',
        method: 'GET',
        pathTemplate: '/api/backups',
        authRequired: true,
        description: 'List available online backup snapshot zip files.',
      }),
      makeEndpoint({
        id: 'ops_backups_create',
        name: 'Create Online Backup Snapshot',
        method: 'POST',
        pathTemplate: '/api/backups',
        authRequired: true,
        description: 'Create an atomic online backup snapshot of the database and files.',
      }),
    ],
  }
}

/**
 * Build the canonical intermediate API specification used to generate
 * Postman v2.1, Insomnia v4, and OpenAPI 3.0.3 outputs consistently.
 */
export function buildCanonicalSpec(options = {}) {
  const {
    collections = [],
    customEndpoints = [],
    storageBuckets = [],
    baseUrl = 'http://127.0.0.1:8085',
    scope = 'all',
    singleCollection = null,
    includeSystem = false,
    includeTables = true,
    includeCustomApis = true,
    includeStorage = true,
  } = options

  const cleanBaseUrl = String(baseUrl || 'http://127.0.0.1:8085').replace(/\/+$/, '')
  const isSingle = scope === 'single' && Boolean(singleCollection)

  const targetCollections = isSingle ? [singleCollection] : collections
  const varMap = new Map([
    ['base_url', cleanBaseUrl],
    ['auth_token', ''],
    ['record_id', '1'],
    ['filename', 'sample.png'],
  ])
  if (includeSystem) {
    varMap.set('admin_token', '')
    varMap.set('admin_email', 'admin@example.com')
    varMap.set('admin_password', 'password_rahasia_123')
  }

  for (const col of targetCollections) {
    if (!col?.name) continue
    const idVar = `${singularName(col.name)}_id`
    if (!varMap.has(idVar)) {
      varMap.set(idVar, '1')
    }
  }

  const folders = []

  if (isSingle) {
    const col = singleCollection
    folders.push({
      id: `folder_table_${col.name}`,
      name: `📂 ${pascalCase(col.name)}`,
      tag: pascalCase(col.name),
      description: `CRUD, Auth, Batch, Realtime, Import, and Export endpoints for table '${col.name}'.`,
      endpoints: buildTableEndpoints(col),
    })
  } else {
    if (includeSystem) {
      folders.push(...buildSystemFolder(collections))
    }

    if (includeCustomApis) {
      const customFolder = buildCustomApisFolder(customEndpoints)
      if (customFolder.endpoints.length > 0) {
        for (const ep of customFolder.endpoints) {
          for (const pp of ep.pathParams) {
            if (!varMap.has(pp.name)) {
              varMap.set(pp.name, pp.example || '1')
            }
          }
        }
        folders.push(customFolder)
      }
    }

    if (includeStorage) {
      folders.push(buildStorageFolder(storageBuckets))
    }

    if (includeSystem) {
      folders.push(buildOpsFolder(customEndpoints))
    }

    if (includeTables) {
      for (const col of collections) {
        if (!col?.name) continue
        folders.push({
          id: `folder_table_${col.name}`,
          name: `📂 ${pascalCase(col.name)}`,
          tag: pascalCase(col.name),
          description: `CRUD, Auth, Batch, Import, and Export endpoints for table '${col.name}'.`,
          endpoints: buildTableEndpoints(col),
        })
      }
    }
  }

  const variables = Array.from(varMap.entries()).map(([key, value]) => ({ key, value }))
  const totalEndpoints = folders.reduce((sum, f) => sum + f.endpoints.length, 0)

  return {
    title: isSingle
      ? `${pascalCase(singleCollection.name)} API Collection (PadiBase)`
      : 'PadiBase API Collection (Full)',
    description: isSingle
      ? `REST Client API Collection for '${singleCollection.name}' generated by PadiBase Studio.`
      : 'Complete REST Client API Collection for PadiBase Studio covering all tables, auth routes, custom SQL APIs, storage buckets, transactions, and system endpoints.',
    baseUrl: cleanBaseUrl,
    isSingle,
    singleCollectionName: isSingle ? singleCollection.name : null,
    variables,
    folders,
    totalEndpoints,
  }
}

function toPostmanItem(ep) {
  const segments = ep.postmanPath.replace(/^\/+/, '').split('/').filter(Boolean)
  const activeQueryPairs = (ep.query || [])
    .filter((q) => !q.disabled)
    .map((q) => `${q.key}=${q.value}`)
  const rawUrl =
    activeQueryPairs.length > 0
      ? `{{base_url}}${ep.postmanPath}?${activeQueryPairs.join('&')}`
      : `{{base_url}}${ep.postmanPath}`

  const urlObj = {
    raw: rawUrl,
    host: ['{{base_url}}'],
    path: segments,
  }

  if (ep.query && ep.query.length > 0) {
    urlObj.query = ep.query.map((q) => ({
      key: q.key,
      value: q.value,
      ...(q.disabled ? { disabled: true } : {}),
      ...(q.description ? { description: q.description } : {}),
    }))
  }

  const headers = [...(ep.headers || [])]
  if (ep.bodyType === 'json' && !headers.some((h) => h.key.toLowerCase() === 'content-type')) {
    headers.push({ key: 'Content-Type', value: 'application/json' })
  }

  const request = {
    method: ep.method,
    header: headers,
    url: urlObj,
    description: ep.description,
  }

  if (!ep.authRequired) {
    request.auth = { type: 'noauth' }
  }

  if (ep.bodyType === 'json' && ep.bodyJson !== null) {
    request.body = {
      mode: 'raw',
      raw: JSON.stringify(ep.bodyJson, null, 2),
      options: {
        raw: { language: 'json' },
      },
    }
  } else if (ep.bodyType === 'formdata') {
    request.body = {
      mode: 'formdata',
      formdata: (ep.formData || []).map((f) => ({
        key: f.key,
        type: f.type || 'file',
        description: f.description || '',
      })),
    }
  }

  const item = {
    name: ep.name,
    request,
  }

  if (ep.testScript) {
    item.event = [
      {
        listen: 'test',
        script: {
          exec: ep.testScript.split('\n'),
          type: 'text/javascript',
        },
      },
    ]
  }

  return item
}

/**
 * Generate a Postman Collection v2.1.0 JSON object (compatible with Postman,
 * Insomnia, Thunder Client, Bruno, Hoppscotch, and Apidog).
 */
export function generatePostmanCollection(spec) {
  const item = spec.isSingle
    ? (spec.folders[0]?.endpoints || []).map(toPostmanItem)
    : spec.folders.map((folder) => ({
        name: folder.name,
        description: folder.description,
        item: folder.endpoints.map(toPostmanItem),
      }))

  return {
    info: {
      name: spec.title,
      description: spec.description,
      schema: 'https://schema.getpostman.com/json/collection/v2.1.0/collection.json',
    },
    auth: {
      type: 'bearer',
      bearer: [
        {
          key: 'token',
          value: '{{auth_token}}',
          type: 'string',
        },
      ],
    },
    variable: spec.variables.map((v) => ({
      key: v.key,
      value: String(v.value),
      type: 'string',
    })),
    item,
  }
}

/**
 * Generate a Postman Environment JSON object so users can configure
 * `base_url` and `auth_token` once and have all authenticated requests inherit them.
 */
export function generatePostmanEnvironment(spec) {
  return {
    id: `padibase-env-${spec.isSingle ? spec.singleCollectionName : 'all'}`,
    name: `${spec.title} — Environment`,
    values: spec.variables.map((v) => ({
      key: v.key,
      value: String(v.value),
      type:
        v.key.includes('token') || v.key.includes('password')
          ? 'secret'
          : 'default',
      enabled: true,
    })),
    _postman_variable_scope: 'environment',
    _postman_exported_at: new Date().toISOString(),
    _postman_exported_using: 'PadiBase Studio',
  }
}

/**
 * Generate a native Insomnia v4 export JSON object with workspace,
 * environment variables, folders, and typed requests.
 */
export function generateInsomniaExport(spec) {
  const now = Date.now()
  const wsId = 'wrk_padibase_studio'
  const envId = 'env_padibase_base'

  const envData = {}
  for (const v of spec.variables) {
    envData[v.key] = String(v.value)
  }

  const resources = [
    {
      _id: wsId,
      parentId: null,
      modified: now,
      created: now,
      name: spec.title,
      description: spec.description,
      scope: 'collection',
      _type: 'workspace',
    },
    {
      _id: envId,
      parentId: wsId,
      modified: now,
      created: now,
      name: 'Base Environment',
      data: envData,
      dataPropertyOrder: {
        '&': spec.variables.map((v) => v.key),
      },
      isPrivate: false,
      _type: 'environment',
    },
    {
      _id: 'env_padibase_dev',
      parentId: envId,
      modified: now,
      created: now,
      name: 'Development',
      color: '#10b981',
      data: {
        base_url: spec.baseUrl,
        auth_token: '',
      },
      dataPropertyOrder: {
        '&': ['base_url', 'auth_token'],
      },
      isPrivate: false,
      _type: 'environment',
    },
  ]

  spec.folders.forEach((folder, fIdx) => {
    const groupId = `fld_${folder.id}_${fIdx}`
    resources.push({
      _id: groupId,
      parentId: wsId,
      modified: now,
      created: now,
      name: folder.name,
      description: folder.description,
      metaSortKey: fIdx * 100,
      _type: 'request_group',
    })

    folder.endpoints.forEach((ep, eIdx) => {
      const headers = (ep.headers || []).map((h) => ({
        name: h.key,
        value: h.value,
      }))

      let body = {}
      if (ep.bodyType === 'json' && ep.bodyJson !== null) {
        if (!headers.some((h) => h.name.toLowerCase() === 'content-type')) {
          headers.push({ name: 'Content-Type', value: 'application/json' })
        }
        body = {
          mimeType: 'application/json',
          text: JSON.stringify(ep.bodyJson, null, 2),
        }
      } else if (ep.bodyType === 'formdata') {
        body = {
          mimeType: 'multipart/form-data',
          params: (ep.formData || []).map((f) => ({
            name: f.key,
            type: f.type === 'file' ? 'file' : 'text',
            value: '',
            description: f.description || '',
          })),
        }
      }

      const parameters = (ep.query || []).map((q) => ({
        name: q.key,
        value: q.value,
        disabled: Boolean(q.disabled),
        description: q.description || '',
      }))

      resources.push({
        _id: `req_${ep.id}_${fIdx}_${eIdx}`,
        parentId: groupId,
        modified: now,
        created: now,
        url: `{{ _.base_url }}${ep.insomniaPath}`,
        name: ep.name,
        description: ep.description,
        method: ep.method,
        body,
        parameters,
        headers,
        authentication: ep.authRequired
          ? {
              type: 'bearer',
              token: '{{ _.auth_token }}',
            }
          : {},
        metaSortKey: eIdx * 10,
        _type: 'request',
      })
    })
  })

  return {
    _type: 'export',
    __export_format: 4,
    __export_date: new Date(now).toISOString(),
    __export_source: 'padibase.studio:v1',
    resources,
  }
}

function inferOpenApiSchema(val) {
  if (val === null || val === undefined) return { type: 'string' }
  if (Array.isArray(val)) {
    return {
      type: 'array',
      items: val.length > 0 ? inferOpenApiSchema(val[0]) : { type: 'object' },
    }
  }
  if (typeof val === 'boolean') return { type: 'boolean' }
  if (typeof val === 'number') {
    return Number.isInteger(val) ? { type: 'integer' } : { type: 'number' }
  }
  if (typeof val === 'object') {
    const properties = {}
    for (const [k, v] of Object.entries(val)) {
      properties[k] = inferOpenApiSchema(v)
    }
    return { type: 'object', properties }
  }
  return { type: 'string' }
}

/**
 * Generate an OpenAPI 3.0.3 JSON specification compatible with Swagger,
 * Scalar, Insomnia, Postman, Apidog, and client code generators.
 */
export function generateOpenApiSpec(spec) {
  const tags = []
  const tagSet = new Set()
  const paths = {}

  for (const folder of spec.folders) {
    const tagName = folder.tag || folder.name
    if (!tagSet.has(tagName)) {
      tagSet.add(tagName)
      tags.push({
        name: tagName,
        description: folder.description,
      })
    }

    for (const ep of folder.endpoints) {
      const pKey = ep.openApiPath
      if (!paths[pKey]) paths[pKey] = {}
      const methodKey = ep.method.toLowerCase()

      const parameters = []
      for (const pp of ep.pathParams || []) {
        parameters.push({
          name: pp.name,
          in: 'path',
          required: true,
          schema: { type: 'string' },
          example: pp.example || '1',
          description: pp.description || '',
        })
      }
      for (const q of ep.query || []) {
        parameters.push({
          name: q.key,
          in: 'query',
          required: false,
          schema: { type: 'string' },
          ...(q.value ? { example: q.value } : {}),
          ...(q.description ? { description: q.description } : {}),
        })
      }

      const operation = {
        tags: [tagName],
        summary: ep.name,
        description: ep.description,
        operationId: ep.id,
        ...(parameters.length > 0 ? { parameters } : {}),
        ...(ep.authRequired ? { security: [{ bearerAuth: [] }] } : { security: [] }),
        responses: {
          200: {
            description: 'Successful response',
          },
        },
      }

      if (ep.bodyType === 'json' && ep.bodyJson !== null) {
        operation.requestBody = {
          required: true,
          content: {
            'application/json': {
              schema: inferOpenApiSchema(ep.bodyJson),
              example: ep.bodyJson,
            },
          },
        }
      } else if (ep.bodyType === 'formdata') {
        const properties = {}
        for (const f of ep.formData || []) {
          properties[f.key] =
            f.type === 'file'
              ? { type: 'string', format: 'binary', description: f.description || '' }
              : { type: 'string', description: f.description || '' }
        }
        operation.requestBody = {
          required: true,
          content: {
            'multipart/form-data': {
              schema: {
                type: 'object',
                properties,
              },
            },
          },
        }
      }

      // First definition wins or Custom API overrides cleanly if already registered
      if (!paths[pKey][methodKey] || tagName === 'Custom APIs') {
        paths[pKey][methodKey] = operation
      }
    }
  }

  return {
    openapi: '3.0.3',
    info: {
      title: spec.title,
      version: '1.0.0',
      description: spec.description,
    },
    servers: [
      {
        url: spec.baseUrl,
        description: 'PadiBase Server',
      },
    ],
    tags,
    components: {
      securitySchemes: {
        bearerAuth: {
          type: 'http',
          scheme: 'bearer',
          bearerFormat: 'JWT',
        },
      },
    },
    paths,
  }
}

/**
 * Fetch all collections, custom endpoints, and storage buckets in parallel.
 */
export async function fetchAllExportData() {
  const [colsRes, epsRes, stgRes] = await Promise.allSettled([
    apiFetch('/api/tables'),
    apiFetch('/api/functions'),
    apiFetch('/api/storage'),
  ])

  let collections = []
  if (colsRes.status === 'fulfilled' && colsRes.value) {
    const raw = colsRes.value
    collections = Array.isArray(raw)
      ? raw
      : raw?.collections || raw?.items || raw?.item?.items || raw?.data?.items || []
  }

  let customEndpoints = []
  if (epsRes.status === 'fulfilled' && epsRes.value) {
    const raw = epsRes.value
    customEndpoints = Array.isArray(raw) ? raw : raw?.items || raw?.endpoints || raw?.item || []
  }

  let storageBuckets = []
  if (stgRes.status === 'fulfilled' && stgRes.value) {
    const raw = stgRes.value
    const buckets = raw?.buckets || []
    storageBuckets = buckets.map((b) => (typeof b === 'string' ? b : b?.name)).filter(Boolean)
  }

  return { collections, customEndpoints, storageBuckets }
}

/**
 * Trigger a JSON file download in the browser.
 */
export function triggerJsonDownload(dataObj, filename) {
  const blob = new Blob([JSON.stringify(dataObj, null, 2)], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = filename
  document.body.appendChild(a)
  a.click()
  document.body.removeChild(a)
  URL.revokeObjectURL(url)
}

/**
 * Build and download (or return when dryRun is true) an API collection export.
 */
export function exportApiCollection(options = {}) {
  const { format = 'postman', dryRun = false, ...specOptions } = options
  const spec = buildCanonicalSpec(specOptions)
  const fmt = String(format || 'postman').toLowerCase()

  let content
  let extSuffix

  if (fmt === 'insomnia') {
    content = generateInsomniaExport(spec)
    extSuffix = 'insomnia'
  } else if (fmt === 'openapi' || fmt === 'swagger') {
    content = generateOpenApiSpec(spec)
    extSuffix = 'openapi'
  } else if (fmt === 'postman_env') {
    content = generatePostmanEnvironment(spec)
    extSuffix = 'environment'
  } else {
    content = generatePostmanCollection(spec)
    extSuffix = 'postman'
  }

  const prefix = spec.isSingle
    ? `padibase_${spec.singleCollectionName}`
    : 'padibase_all_api'
  const filename =
    extSuffix === 'postman'
      ? spec.isSingle
        ? `${prefix}_api_collection.json`
        : `${prefix}_collection.json`
      : `${prefix}_${extSuffix}.json`

  if (!dryRun) {
    triggerJsonDownload(content, filename)
  }

  return {
    content,
    filename,
    stats: {
      foldersCount: spec.folders.length,
      endpointsCount: spec.totalEndpoints,
      variablesCount: spec.variables.length,
    },
  }
}
