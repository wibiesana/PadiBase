/**
 * Finds a field schema definition across the given table names.
 * Supports exact matches, case-insensitive matches, and table-prefixed multi-table params.
 */
export function findFieldSchema(collections, tableNames, paramKey) {
  if (!Array.isArray(collections) || !paramKey) return null
  const tables = (tableNames || []).filter(Boolean)
  const keyLower = paramKey.toLowerCase()

  for (const tbl of tables) {
    const tblLower = String(tbl).toLowerCase()
    const col = collections.find((c) => String(c.name || '').toLowerCase() === tblLower)
    if (!col || !Array.isArray(col.schema)) continue

    const direct = col.schema.find(
      (f) => typeof f === 'object' && f?.name && f.name.toLowerCase() === keyLower
    )
    if (direct) return direct

    const prefix = `${tblLower}_`
    if (keyLower.startsWith(prefix)) {
      const stripped = keyLower.slice(prefix.length)
      const prefixed = col.schema.find(
        (f) => typeof f === 'object' && f?.name && f.name.toLowerCase() === stripped
      )
      if (prefixed) return prefixed
    }
  }
  return null
}

function isMysqlLike(dbEngine) {
  const eng = String(dbEngine || '').toUpperCase()
  return eng === 'MYSQL' || eng === 'MARIADB'
}

function resolveFieldCategory(cleanKey, options = {}) {
  const { collections = [], tableNames = [] } = options
  const k = String(cleanKey || '').toLowerCase()

  if (k === 'page' || k === 'perpage' || k === 'per_page' || k === 'limit' || k === 'offset') {
    return 'int'
  }

  const field = findFieldSchema(collections, tableNames, cleanKey)
  if (field) {
    const ft = String(field.field_type || field.type || field.sql_type || '').toLowerCase()
    if (ft === 'bool' || ft === 'boolean' || ft.includes('tinyint(1)')) return 'bool'
    if (ft === 'date' || ft === 'datetime' || ft === 'timestamp' || ft === 'timestamptz' || ft.includes('date') || ft.includes('time')) {
      return 'date'
    }
    if (ft === 'number' || ft === 'int' || ft === 'integer' || ft === 'bigint' || ft === 'tinyint' || ft === 'smallint' || ft === 'int4' || ft === 'int8' || ft.includes('int')) {
      return 'int'
    }
    if (ft === 'real' || ft === 'float' || ft === 'double' || ft === 'numeric' || ft.includes('decimal')) {
      return 'float'
    }
    if (ft === 'json' || ft === 'jsonb') return 'json'
    if (ft === 'uuid') return 'uuid'
    if (ft === 'email') return 'email'
    if (ft === 'relation') return 'int'
    if (ft === 'select' || ft === 'enum') return 'select'
    return 'text'
  }

  if (k === 'id' || k.endsWith('_id')) return 'int'
  if (k.endsWith('_at') || k.endsWith('_date') || k.includes('timestamp')) return 'date'
  if (k.startsWith('is_') || k.startsWith('has_') || k === 'verified' || k === 'emailvisibility' || k === 'active') {
    return 'bool'
  }
  return 'text'
}

function getSampleByNameHeuristics(cleanKey, k, dbEngine) {
  if (k === 'id' || k.endsWith('_id')) return 1
  if (k === 'email' || k.endsWith('_email') || k === 'email_address') return 'user@example.com'
  if (k.endsWith('_at') || k.endsWith('_date') || k.includes('timestamp')) {
    return new Date().toISOString().slice(0, 19).replace('T', ' ')
  }
  if (k.startsWith('is_') || k.startsWith('has_') || k === 'verified' || k === 'emailvisibility' || k === 'active') {
    return isMysqlLike(dbEngine) ? 1 : true
  }
  if (k === 'status' || k.endsWith('_status')) return 'active'
  if (k === 'role' || k.endsWith('_role')) return 'user'
  if (k === 'password') return 'Password123!'
  if (k.includes('amount') || k.includes('price') || k.includes('total')) return 100
  return `sample_${cleanKey}`
}

/**
 * Generates a sample parameter value by checking the collection field type first,
 * falling back to parameter name heuristics when no schema field matches.
 */
export function buildSampleParamValue(cleanKey, options = {}) {
  const { collections = [], tableNames = [], defaultSortCol = 'id', dbEngine = '' } = options
  const k = String(cleanKey || '').toLowerCase()

  if (k === 'sort_by') return defaultSortCol
  if (k === 'order' || k === 'sort_dir') return 'desc'
  if (k === 'page') return 1
  if (k === 'perpage' || k === 'per_page') return 30
  if (k === 'limit') return 5000
  if (k === 'offset') return 0

  const field = findFieldSchema(collections, tableNames, cleanKey)
  if (field) {
    const category = resolveFieldCategory(cleanKey, options)
    if (category === 'bool') return isMysqlLike(dbEngine) ? 1 : true
    if (category === 'date') return new Date().toISOString().slice(0, 19).replace('T', ' ')
    if (category === 'int') {
      if (k.includes('amount') || k.includes('price') || k.includes('total')) return 100
      return 1
    }
    if (category === 'float') return 100
    if (category === 'json') return '{}'
    if (category === 'uuid') return '00000000-0000-0000-0000-000000000000'
    if (category === 'email') return 'user@example.com'
    if (category === 'select') {
      const vals = field.options?.values
      if (Array.isArray(vals) && vals.length > 0) return vals[0]
    }
  }

  return getSampleByNameHeuristics(cleanKey, k, dbEngine)
}

/**
 * Coerces a string input value to the appropriate JS/JSON type based on field schema.
 */
export function coerceParamValue(rawVal, cleanKey, options = {}) {
  if (typeof rawVal !== 'string') return rawVal
  const trimmed = rawVal.trim()
  const category = resolveFieldCategory(cleanKey, options)

  if (category === 'bool') {
    const low = trimmed.toLowerCase()
    if (low === 'true' || low === '1') return isMysqlLike(options.dbEngine) ? 1 : true
    if (low === 'false' || low === '0') return isMysqlLike(options.dbEngine) ? 0 : false
  }
  if (category === 'int' || category === 'float') {
    if (trimmed !== '' && !Number.isNaN(Number(trimmed))) {
      return Number(trimmed)
    }
  }
  return rawVal
}
