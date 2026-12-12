/**
 * Safe recursive-descent boolean rule evaluator for PadiBase API rules.
 * Replaces unsafe `new Function(...)` evaluation in rule simulation UI.
 *
 * Supported syntax:
 * - Logical operators: `&&`, `||`, parentheses `(...)`, unary `!`
 * - Comparison operators: `=`, `==`, `!=`, `~`, `!~`, `>=`, `<=`, `>`, `<`
 * - Literals: `'...'`, `"..."`, numbers, `true`, `false`, `null`
 * - Identifiers / context paths: `@request.auth.id`, `@request.auth.role`, `@request.auth.email`,
 *   `@request.auth.*`, or record field names (looked up in `context.record` or `context.vars`).
 */

function tokenizeRule(expr) {
  const tokens = [];
  let i = 0;
  const len = expr.length;

  while (i < len) {
    const ch = expr[i];
    if (/\s/.test(ch)) {
      i++;
      continue;
    }

    if (ch === '(' || ch === ')') {
      tokens.push({ type: ch, value: ch });
      i++;
      continue;
    }

    // Two-char operators
    const two = expr.slice(i, i + 2);
    if (two === '&&' || two === '||' || two === '==' || two === '!=' || two === '!~' || two === '>=' || two === '<=') {
      tokens.push({ type: 'op', value: two });
      i += 2;
      continue;
    }

    // Single-char operators
    if (ch === '=' || ch === '~' || ch === '>' || ch === '<') {
      tokens.push({ type: 'op', value: ch });
      i++;
      continue;
    }

    if (ch === '!') {
      tokens.push({ type: 'not', value: '!' });
      i++;
      continue;
    }

    // Quoted string
    if (ch === '"' || ch === "'") {
      const quote = ch;
      i++;
      let str = '';
      while (i < len && expr[i] !== quote) {
        if (expr[i] === '\\' && i + 1 < len) {
          i++;
          str += expr[i];
        } else {
          str += expr[i];
        }
        i++;
      }
      if (i < len && expr[i] === quote) i++;
      tokens.push({ type: 'string', value: str });
      continue;
    }

    // Number
    if (/[0-9]/.test(ch) || (ch === '-' && i + 1 < len && /[0-9]/.test(expr[i + 1]))) {
      let numStr = ch;
      i++;
      while (i < len && /[0-9.]/.test(expr[i])) {
        numStr += expr[i];
        i++;
      }
      const num = Number(numStr);
      tokens.push({ type: 'number', value: Number.isNaN(num) ? 0 : num });
      continue;
    }

    // Identifier / @request.auth.*
    if (/[a-zA-Z0-9_@.]/.test(ch)) {
      let ident = '';
      while (i < len && /[a-zA-Z0-9_@.]/.test(expr[i])) {
        ident += expr[i];
        i++;
      }
      if (ident === 'true') {
        tokens.push({ type: 'bool', value: true });
      } else if (ident === 'false') {
        tokens.push({ type: 'bool', value: false });
      } else if (ident === 'null') {
        tokens.push({ type: 'null', value: null });
      } else {
        tokens.push({ type: 'ident', value: ident });
      }
      continue;
    }

    // Unknown character: skip safely
    throw new Error(`Unexpected token '${ch}' in rule expression`);
  }

  return tokens;
}

function resolveIdentifier(ident, context) {
  if (context && Object.prototype.hasOwnProperty.call(context, ident)) {
    return context[ident];
  }
  if (ident.startsWith('@request.auth.') && context && context.auth) {
    const key = ident.slice('@request.auth.'.length);
    return context.auth[key] ?? '';
  }
  if (context && context.record && Object.prototype.hasOwnProperty.call(context.record, ident)) {
    return context.record[ident];
  }
  return undefined;
}

function compareValues(left, op, right) {
  if (op === '=' || op === '==') {
    return left == right
  }
  if (op === '!=') {
    return left != right
  }
  if (op === '~') {
    return String(left ?? '').toLowerCase().includes(String(right ?? '').toLowerCase());
  }
  if (op === '!~') {
    return !String(left ?? '').toLowerCase().includes(String(right ?? '').toLowerCase());
  }
  if (op === '>') return Number(left) > Number(right);
  if (op === '>=') return Number(left) >= Number(right);
  if (op === '<') return Number(left) < Number(right);
  if (op === '<=') return Number(left) <= Number(right);
  return false;
}

export function evaluateRuleSafely(expr, context = {}) {
  const trimmed = String(expr ?? '').trim();
  if (!trimmed) return true;

  const tokens = tokenizeRule(trimmed);
  let pos = 0;

  function peek() {
    return tokens[pos];
  }

  function consume() {
    return tokens[pos++];
  }

  function parseOr() {
    let left = parseAnd();
    while (peek()?.type === 'op' && peek()?.value === '||') {
      consume();
      const right = parseAnd();
      left = Boolean(left) || Boolean(right);
    }
    return left;
  }

  function parseAnd() {
    let left = parseUnary();
    while (peek()?.type === 'op' && peek()?.value === '&&') {
      consume();
      const right = parseUnary();
      left = Boolean(left) && Boolean(right);
    }
    return left;
  }

  function parseUnary() {
    if (peek()?.type === 'not') {
      consume();
      return !parseUnary();
    }
    return parseComparison();
  }

  function parsePrimary() {
    const tok = peek();
    if (!tok) return false;
    if (tok.type === '(') {
      consume();
      const val = parseOr();
      if (peek()?.type === ')') consume();
      return val;
    }
    if (tok.type === 'string' || tok.type === 'number' || tok.type === 'bool' || tok.type === 'null') {
      consume();
      return tok.value;
    }
    if (tok.type === 'ident') {
      consume();
      return resolveIdentifier(tok.value, context);
    }
    throw new Error(`Unexpected token '${tok.value}'`);
  }

  function parseComparison() {
    const left = parsePrimary();
    const tok = peek();
    if (tok?.type === 'op' && ['=', '==', '!=', '~', '!~', '>', '>=', '<', '<='].includes(tok.value)) {
      consume();
      const right = parsePrimary();
      return compareValues(left, tok.value, right);
    }
    return left;
  }

  return Boolean(parseOr());
}
