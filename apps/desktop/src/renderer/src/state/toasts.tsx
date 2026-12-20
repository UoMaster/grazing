import { createContext, useCallback, useContext, useMemo, useRef, useState, type ReactNode } from 'react'
import * as Toast from '@radix-ui/react-toast'
import { X } from 'lucide-react'
import { useTranslation } from 'react-i18next'

export type ToastKind = 'info' | 'success' | 'error'

export interface ToastAction {
  label: string
  onClick: () => void | Promise<void>
}

export interface ToastInput {
  kind: ToastKind
  title: string
  description?: string
  actions?: ToastAction[]
  duration?: number
  testId?: string
}

interface ToastItem extends ToastInput {
  id: number
}

interface ToastContextValue {
  toast: (input: ToastInput) => number
  dismiss: (id: number) => void
}

const ToastContext = createContext<ToastContextValue | null>(null)

export function useToast(): ToastContextValue {
  const value = useContext(ToastContext)
  if (!value) throw new Error('useToast must be used within ToastProvider')
  return value
}

export function ToastProvider({ children }: { children: ReactNode }): React.JSX.Element {
  const { t } = useTranslation()
  const [items, setItems] = useState<ToastItem[]>([])
  const sequence = useRef(1)

  const dismiss = useCallback((id: number) => {
    setItems((current) => current.filter((item) => item.id !== id))
  }, [])

  const toast = useCallback((input: ToastInput): number => {
    const id = sequence.current
    sequence.current += 1
    setItems((current) => [...current.slice(-3), { ...input, id }])
    return id
  }, [])

  const value = useMemo(() => ({ toast, dismiss }), [toast, dismiss])

  return (
    <ToastContext.Provider value={value}>
      <Toast.Provider swipeDirection="down" duration={3600} label={t('appName')}>
        {children}
        {items.map((item) => (
          <Toast.Root
            key={item.id}
            className={`toast toast-${item.kind}`}
            type={item.kind === 'error' ? 'foreground' : 'background'}
            duration={item.duration ?? (item.kind === 'error' ? Infinity : 3600)}
            onOpenChange={(open) => {
              if (!open) dismiss(item.id)
            }}
            data-testid={item.testId ?? 'toast'}
            data-kind={item.kind}
          >
            <div className="toast-body">
              <div className="toast-text">
                <Toast.Title className="toast-title">{item.title}</Toast.Title>
                {item.description ? <Toast.Description className="toast-desc">{item.description}</Toast.Description> : null}
              </div>
              {item.actions && item.actions.length > 0 ? (
                <div className="toast-actions">
                  {item.actions.map((action) => (
                    <button
                      key={action.label}
                      type="button"
                      className="toast-action"
                      onClick={() => {
                        void action.onClick()
                        dismiss(item.id)
                      }}
                    >
                      {action.label}
                    </button>
                  ))}
                </div>
              ) : null}
              <Toast.Close className="toast-close" aria-label={t('dismiss')}>
                <X size={14} aria-hidden="true" />
              </Toast.Close>
            </div>
          </Toast.Root>
        ))}
        <Toast.Viewport className="toast-viewport" />
      </Toast.Provider>
    </ToastContext.Provider>
  )
}
