<template>
  <div class="padi-code-editor" :style="{ '--ce-rows': String(rows) }">
    <div v-if="lineNumbers" ref="gutterRef" class="padi-ce-gutter" aria-hidden="true">
      <div v-for="n in lineCount" :key="n" class="padi-ce-ln">{{ n }}</div>
    </div>

    <div class="padi-ce-stage">
      <pre ref="preRef" class="padi-ce-highlight" aria-hidden="true"><code v-html="highlightedHtml"></code></pre>
      <textarea
        ref="textareaRef"
        :value="modelValue"
        :placeholder="placeholder"
        :readonly="readonly"
        :spellcheck="false"
        autocapitalize="off"
        autocomplete="off"
        autocorrect="off"
        class="padi-ce-input"
        @input="onInput"
        @scroll="syncScroll"
        @keydown="onKeydown"
      ></textarea>
    </div>
  </div>
</template>

<script setup>
import { computed, ref } from 'vue'

const props = defineProps({
  modelValue: {
    type: String,
    default: '',
  },
  lang: {
    type: String,
    default: 'js', // 'js' | 'javascript' | 'html' | 'sql' | 'json'
  },
  readonly: {
    type: Boolean,
    default: false,
  },
  rows: {
    type: [Number, String],
    default: 12,
  },
  placeholder: {
    type: String,
    default: '',
  },
  lineNumbers: {
    type: Boolean,
    default: true,
  },
})

const emit = defineEmits(['update:modelValue', 'input', 'save'])

const textareaRef = ref(null)
const preRef = ref(null)
const gutterRef = ref(null)

const lineCount = computed(() => Math.max(1, String(props.modelValue || '').split('\n').length))

function escapeHtml(str) {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
}

function highlightHtml(code) {
  // Single-pass tokenizer for HTML comments, tags, attributes, strings, entities & {templateVars}
  const tokenRe =
    /(<!--[\s\S]*?-->)|(<\/?[a-zA-Z][\w:-]*)([\s\S]*?)(\/?>)|(\{[a-zA-Z_][a-zA-Z0-9_]*\})|(&[a-zA-Z0-9#]+;)/g

  let out = ''
  let lastIndex = 0
  let m

  while ((m = tokenRe.exec(code)) !== null) {
    if (m.index > lastIndex) {
      out += escapeHtml(code.slice(lastIndex, m.index))
    }

    if (m[1]) {
      out += `<span class="tok-comment">${escapeHtml(m[1])}</span>`
    } else if (m[2]) {
      const tagOpen = m[2]
      const attrs = m[3] || ''
      const tagClose = m[4] || ''
      const highlightedAttrs = highlightHtmlAttrs(attrs)
      out += `<span class="tok-tag">${escapeHtml(tagOpen)}</span>${highlightedAttrs}<span class="tok-tag">${escapeHtml(tagClose)}</span>`
    } else if (m[5]) {
      out += `<span class="tok-var">${escapeHtml(m[5])}</span>`
    } else if (m[6]) {
      out += `<span class="tok-entity">${escapeHtml(m[6])}</span>`
    }

    lastIndex = tokenRe.lastIndex
  }

  if (lastIndex < code.length) {
    out += escapeHtml(code.slice(lastIndex))
  }

  return out
}

function highlightHtmlAttrs(attrs) {
  if (!attrs) return ''
  const attrRe = /([a-zA-Z_:][\w:.-]*)(\s*=\s*)("[^"]*"|'[^']*'|[^\s"'=<>`]+)|([a-zA-Z_:][\w:.-]+)/g
  let out = ''
  let lastIndex = 0
  let m

  while ((m = attrRe.exec(attrs)) !== null) {
    if (m.index > lastIndex) {
      out += escapeHtml(attrs.slice(lastIndex, m.index))
    }
    if (m[1]) {
      const highlightedVal = m[3].replace(
        /(\{[a-zA-Z_][a-zA-Z0-9_]*\})/g,
        '\u0000VAR$1\u0001'
      )
      const safeVal = escapeHtml(highlightedVal)
        .replace(/\u0000VAR([\s\S]*?)\u0001/g, '<span class="tok-var">$1</span>')
      out += `<span class="tok-attr">${escapeHtml(m[1])}</span><span class="tok-punct">${escapeHtml(m[2])}</span><span class="tok-string">${safeVal}</span>`
    } else if (m[4]) {
      out += `<span class="tok-attr">${escapeHtml(m[4])}</span>`
    }
    lastIndex = attrRe.lastIndex
  }

  if (lastIndex < attrs.length) {
    out += escapeHtml(attrs.slice(lastIndex))
  }

  return out
}

function highlightJs(code) {
  const tokenRe =
    /(\/\/[^\n]*|\/\*[\s\S]*?\*\/)|(`(?:\\[\s\S]|[^`\\])*`|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*')|\b(export|import|from|default|const|let|var|function|return|if|else|for|while|do|switch|case|break|continue|try|catch|finally|throw|new|typeof|instanceof|in|of|async|await|class|extends|true|false|null|undefined)\b|\b(\d+(?:\.\d+)?)\b|\b([a-zA-Z_$][\w$]*)(?=\s*\()/g

  let out = ''
  let lastIndex = 0
  let m

  while ((m = tokenRe.exec(code)) !== null) {
    if (m.index > lastIndex) {
      out += escapeHtml(code.slice(lastIndex, m.index))
    }

    if (m[1]) {
      out += `<span class="tok-comment">${escapeHtml(m[1])}</span>`
    } else if (m[2]) {
      out += `<span class="tok-string">${escapeHtml(m[2])}</span>`
    } else if (m[3]) {
      const kw = m[3]
      const cls =
        kw === 'true' || kw === 'false' || kw === 'null' || kw === 'undefined'
          ? 'tok-bool'
          : 'tok-keyword'
      out += `<span class="${cls}">${escapeHtml(kw)}</span>`
    } else if (m[4]) {
      out += `<span class="tok-number">${escapeHtml(m[4])}</span>`
    } else if (m[5]) {
      out += `<span class="tok-fn">${escapeHtml(m[5])}</span>`
    }

    lastIndex = tokenRe.lastIndex
  }

  if (lastIndex < code.length) {
    out += escapeHtml(code.slice(lastIndex))
  }

  return out
}

function highlightSql(code) {
  const tokenRe =
    /(--[^\n]*|\/\*[\s\S]*?\*\/)|('(?:''|[^'])*'|"(?:""|[^"])*")|\b(SELECT|DISTINCT|FROM|WHERE|AND|OR|NOT|IN|IS|NULL|LIKE|BETWEEN|ORDER|BY|ASC|DESC|GROUP|HAVING|LIMIT|OFFSET|JOIN|LEFT|RIGHT|INNER|OUTER|CROSS|ON|AS|INSERT|INTO|VALUES|UPDATE|SET|DELETE|CREATE|ALTER|DROP|TABLE|UNION|ALL|CASE|WHEN|THEN|ELSE|END|COUNT|SUM|AVG|MIN|MAX|COALESCE|ROUND|GROUP_CONCAT|JSON_OBJECT|TRUE|FALSE)\b|(:[a-zA-Z_][\w]*|\?)|\b(\d+(?:\.\d+)?)\b/gi

  let out = ''
  let lastIndex = 0
  let m

  while ((m = tokenRe.exec(code)) !== null) {
    if (m.index > lastIndex) {
      out += escapeHtml(code.slice(lastIndex, m.index))
    }

    if (m[1]) {
      out += `<span class="tok-comment">${escapeHtml(m[1])}</span>`
    } else if (m[2]) {
      out += `<span class="tok-string">${escapeHtml(m[2])}</span>`
    } else if (m[3]) {
      const kw = m[3].toUpperCase()
      const cls = kw === 'TRUE' || kw === 'FALSE' || kw === 'NULL' ? 'tok-bool' : 'tok-keyword'
      out += `<span class="${cls}">${escapeHtml(m[3])}</span>`
    } else if (m[4]) {
      out += `<span class="tok-var">${escapeHtml(m[4])}</span>`
    } else if (m[5]) {
      out += `<span class="tok-number">${escapeHtml(m[5])}</span>`
    }

    lastIndex = tokenRe.lastIndex
  }

  if (lastIndex < code.length) {
    out += escapeHtml(code.slice(lastIndex))
  }

  return out
}

function highlightJson(code) {
  const tokenRe =
    /("(?:\\.|[^"\\\n])*")(\s*:)?|\b(true|false|null)\b|(-?\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?\b)|([{}\[\],:])/g

  let out = ''
  let lastIndex = 0
  let m

  while ((m = tokenRe.exec(code)) !== null) {
    if (m.index > lastIndex) {
      out += escapeHtml(code.slice(lastIndex, m.index))
    }

    if (m[1]) {
      if (m[2]) {
        out += `<span class="tok-tag">${escapeHtml(m[1])}</span><span class="tok-punct">${escapeHtml(m[2])}</span>`
      } else {
        out += `<span class="tok-string">${escapeHtml(m[1])}</span>`
      }
    } else if (m[3]) {
      out += `<span class="tok-bool">${escapeHtml(m[3])}</span>`
    } else if (m[4]) {
      out += `<span class="tok-number">${escapeHtml(m[4])}</span>`
    } else if (m[5]) {
      out += `<span class="tok-punct">${escapeHtml(m[5])}</span>`
    }

    lastIndex = tokenRe.lastIndex
  }

  if (lastIndex < code.length) {
    out += escapeHtml(code.slice(lastIndex))
  }

  return out
}

const highlightedHtml = computed(() => {
  const raw = String(props.modelValue || '')
  const lang = String(props.lang || '').toLowerCase()
  const rendered =
    lang === 'html'
      ? highlightHtml(raw)
      : lang === 'sql'
        ? highlightSql(raw)
        : lang === 'json'
          ? highlightJson(raw)
          : highlightJs(raw)
  // Trailing newline keeps bottom line height aligned with textarea
  return rendered.endsWith('\n') ? rendered + ' ' : rendered + '\n'
})

function onInput(e) {
  const val = e.target.value
  emit('update:modelValue', val)
  emit('input', e)
  syncScroll()
}

function syncScroll() {
  const ta = textareaRef.value
  const pre = preRef.value
  if (!ta || !pre) return
  pre.scrollTop = ta.scrollTop
  pre.scrollLeft = ta.scrollLeft
  if (gutterRef.value) {
    gutterRef.value.scrollTop = ta.scrollTop
  }
}

function onKeydown(e) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
    e.preventDefault()
    emit('save')
    return
  }
  if (e.key === 'Tab' && !props.readonly) {
    e.preventDefault()
    const ta = textareaRef.value
    if (!ta) return
    const start = ta.selectionStart
    const end = ta.selectionEnd
    const value = String(props.modelValue || '')
    const next = value.substring(0, start) + '  ' + value.substring(end)
    emit('update:modelValue', next)
    emit('input', { target: ta })
    requestAnimationFrame(() => {
      ta.selectionStart = ta.selectionEnd = start + 2
      syncScroll()
    })
  }
}

defineExpose({
  focus: () => textareaRef.value?.focus(),
  insertAtCursor: (text) => {
    const ta = textareaRef.value
    if (!ta) {
      emit('update:modelValue', `${props.modelValue || ''}${text}`)
      return
    }
    const start = ta.selectionStart ?? props.modelValue.length
    const end = ta.selectionEnd ?? start
    const val = String(props.modelValue || '')
    const next = val.slice(0, start) + text + val.slice(end)
    emit('update:modelValue', next)
    emit('input', { target: ta })
    requestAnimationFrame(() => {
      ta.focus()
      ta.selectionStart = ta.selectionEnd = start + text.length
      syncScroll()
    })
  },
})
</script>

<style scoped>
.padi-code-editor {
  display: flex;
  width: 100%;
  background: #0b1120;
  border: 1px solid rgba(148, 163, 184, 0.22);
  border-radius: 8px;
  overflow: hidden;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Liberation Mono', monospace;
  font-size: 12.5px;
  line-height: 1.55;
  height: calc(var(--ce-rows, 12) * 1.55em + 24px);
  min-height: 180px;
}

.padi-code-editor:focus-within {
  border-color: rgba(56, 189, 248, 0.55);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.14);
}

.padi-ce-gutter {
  flex: 0 0 auto;
  min-width: 38px;
  padding: 12px 8px;
  text-align: right;
  color: #475569;
  background: rgba(15, 23, 42, 0.75);
  border-right: 1px solid rgba(148, 163, 184, 0.12);
  user-select: none;
  overflow: hidden;
  font-size: 12px;
  line-height: 1.55;
}

.padi-ce-ln {
  height: 1.55em;
}

.padi-ce-stage {
  position: relative;
  flex: 1 1 auto;
  min-width: 0;
  height: 100%;
}

.padi-ce-highlight,
.padi-ce-input {
  position: absolute;
  inset: 0;
  margin: 0;
  padding: 12px 14px;
  width: 100%;
  height: 100%;
  border: 0;
  outline: none;
  font-family: inherit;
  font-size: inherit;
  line-height: inherit;
  letter-spacing: normal;
  tab-size: 2;
  white-space: pre-wrap;
  word-wrap: break-word;
  overflow-wrap: break-word;
  box-sizing: border-box;
}

.padi-ce-highlight {
  background: transparent;
  color: #e2e8f0;
  overflow: hidden;
  pointer-events: none;
}

.padi-ce-highlight code {
  font-family: inherit;
  font-size: inherit;
  line-height: inherit;
  background: transparent;
  padding: 0;
  color: inherit;
}

.padi-ce-input {
  background: transparent;
  color: transparent;
  caret-color: #f8fafc;
  resize: none;
  overflow: auto;
}

.padi-ce-input::selection {
  background: rgba(56, 189, 248, 0.28);
}

.padi-ce-input::placeholder {
  color: #475569;
}

/* Syntax Token Colors */
.padi-ce-highlight :deep(.tok-tag) {
  color: #38bdf8;
}
.padi-ce-highlight :deep(.tok-attr) {
  color: #a78bfa;
}
.padi-ce-highlight :deep(.tok-punct) {
  color: #64748b;
}
.padi-ce-highlight :deep(.tok-string) {
  color: #34d399;
}
.padi-ce-highlight :deep(.tok-var) {
  color: #fbbf24;
  font-weight: 600;
}
.padi-ce-highlight :deep(.tok-entity) {
  color: #fb923c;
}
.padi-ce-highlight :deep(.tok-keyword) {
  color: #c084fc;
  font-weight: 600;
}
.padi-ce-highlight :deep(.tok-bool) {
  color: #fb923c;
}
.padi-ce-highlight :deep(.tok-number) {
  color: #fbbf24;
}
.padi-ce-highlight :deep(.tok-fn) {
  color: #60a5fa;
}
.padi-ce-highlight :deep(.tok-comment) {
  color: #64748b;
  font-style: italic;
}
</style>
