export const RULE_PUBLIC = 'public'
export const RULE_REQUIRE_AUTH = '@request.auth.id != ""'
export const DEFAULT_OWNER_COLUMN = 'created_by'

export function getOwnerRuleExpression(ownerCol = DEFAULT_OWNER_COLUMN) {
  return `@request.auth.id != "" && ${ownerCol || DEFAULT_OWNER_COLUMN} = @request.auth.id`
}

export function isPublicRuleExpression(expr) {
  return String(expr || '').trim() === RULE_PUBLIC
}

export function isRequireAuthExpression(expr) {
  const clean = String(expr || '').trim()
  return clean === RULE_REQUIRE_AUTH || clean === "@request.auth.id != ''"
}

export function isOwnerRuleExpression(expr, ownerCol = DEFAULT_OWNER_COLUMN) {
  return String(expr || '').trim() === getOwnerRuleExpression(ownerCol)
}

export function isRoleInRuleExpression(expr, roleName) {
  const val = String(expr || '')
  return val.includes(`"${roleName}"`) || val.includes(`'${roleName}'`)
}

export function toggleRoleInRuleExpression(currentExpr, roleName) {
  const current = String(currentExpr || '').trim()
  const token = `@request.auth.role = "${roleName}"`
  if (current.includes(token)) {
    return (
      current
        .replace(new RegExp(`\\s*\\|\\|\\s*${token}`, 'g'), '')
        .replace(new RegExp(`${token}\\s*\\|\\|\\s*`, 'g'), '')
        .replace(token, '')
        .trim() || RULE_PUBLIC
    )
  }
  if (!current || current === RULE_PUBLIC) {
    return token
  }
  return `${current} || ${token}`
}

export function normalizeRoleName(raw) {
  return String(raw || '')
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9_-]/g, '_')
}
