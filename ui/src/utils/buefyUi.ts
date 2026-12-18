import { useToast, useDialog, useLoading } from 'buefy'

type NotifyType = 'positive' | 'negative' | 'warning' | 'info' | string

interface NotifyOptions {
  type?: NotifyType
  message?: string
  caption?: string
  timeout?: number
  position?: string
  color?: string
}

function mapBuefyType(type?: NotifyType): string {
  switch (type) {
    case 'positive':
      return 'is-success'
    case 'negative':
      return 'is-danger'
    case 'warning':
      return 'is-warning'
    case 'info':
      return 'is-info'
    default:
      return type && type.startsWith('is-') ? type : 'is-dark'
  }
}

export function useBuefyUi() {
  const toast = useToast()
  const dialogApi = useDialog()
  const loadingApi = useLoading()
  return {
    dark: {
      isActive: true,
      set: (val: boolean) => {
        const html = document.documentElement
        if (val) {
          html.setAttribute('data-theme', 'dark')
          html.classList.add('theme-dark')
        } else {
          html.setAttribute('data-theme', 'light')
          html.classList.remove('theme-dark')
        }
      },
    },
    notify: (opts: NotifyOptions | string) => {
      const normalized: NotifyOptions = typeof opts === 'string' ? { message: opts } : opts || {}
      const text = normalized.caption
        ? `${normalized.message || ''}${normalized.message ? ' — ' : ''}${normalized.caption}`
        : normalized.message || ''
      toast.open({
        message: text,
        type: mapBuefyType(normalized.type),
        duration: normalized.timeout ?? 2800,
        position: 'is-bottom-right',
        queue: false,
      })
    },
    dialog: (opts: {
      title?: string
      message?: string
      cancel?: boolean | string
      ok?: string | { label?: string; color?: string }
      prompt?: { model?: string; type?: string }
      component?: unknown
      componentProps?: {
        title?: string
        message?: string
        warningNote?: string
        variant?: 'danger' | 'warning' | 'info'
        okLabel?: string
        cancelLabel?: string
        prompt?: boolean
        promptPlaceholder?: string
        confirmKeyword?: string
      }
    }) => {
      let onOkCb: ((val?: unknown) => void) | null = null
      let onCancelCb: (() => void) | null = null
      const chain = {
        onOk(cb: (val?: unknown) => void) {
          onOkCb = cb
          return chain
        },
        onCancel(cb: () => void) {
          onCancelCb = cb
          return chain
        },
        onDismiss(cb: () => void) {
          void cb
          return chain
        },
      }
      const cp = opts.componentProps
      const title = cp?.title || opts.title || 'Confirm'
      const rawMsg = cp?.message || opts.message || ''
      const fullMessage = cp?.warningNote
        ? `${rawMsg}<br><br><span class="tag is-danger is-light">${cp.warningNote}</span>`
        : rawMsg
      const okLabel = cp?.okLabel || (typeof opts.ok === 'string' ? opts.ok : opts.ok?.label) || 'OK'
      const cancelLabel = cp?.cancelLabel || (typeof opts.cancel === 'string' ? opts.cancel : 'Cancel')
      const variantType =
        cp?.variant === 'warning'
          ? 'is-warning'
          : cp?.variant === 'info'
            ? 'is-primary'
            : cp?.variant === 'danger'
              ? 'is-danger'
              : 'is-primary'

      if (cp?.prompt || opts.prompt) {
        dialogApi.prompt({
          title,
          message: fullMessage,
          confirmText: okLabel,
          cancelText: cancelLabel,
          type: variantType,
          inputAttrs: {
            type: opts.prompt?.type || 'text',
            value: opts.prompt?.model || '',
            placeholder: cp?.promptPlaceholder || '',
          },
          onConfirm: (value: string) => {
            if (cp?.confirmKeyword && value.trim().toLowerCase() !== cp.confirmKeyword.trim().toLowerCase()) {
              toast.open({
                message: `Please type "${cp.confirmKeyword}" to confirm.`,
                type: 'is-danger',
              })
              onCancelCb?.()
              return
            }
            onOkCb?.(value)
          },
          onCancel: () => onCancelCb?.(),
        })
      } else {
        dialogApi.confirm({
          title,
          message: fullMessage,
          confirmText: okLabel,
          cancelText: cancelLabel,
          type: variantType,
          hasIcon: true,
          onConfirm: () => onOkCb?.(true),
          onCancel: () => onCancelCb?.(),
        })
      }
      return chain
    },
    loading: {
      show: () => loadingApi.open({ isFullPage: true }),
      hide: () => {},
    },
  }
}

export async function copyToClipboard(text: string): Promise<void> {
  if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
    await navigator.clipboard.writeText(text)
    return
  }
  const el = document.createElement('textarea')
  el.value = text
  el.style.position = 'fixed'
  el.style.opacity = '0'
  document.body.appendChild(el)
  el.select()
  document.execCommand('copy')
  document.body.removeChild(el)
}

export default useBuefyUi
