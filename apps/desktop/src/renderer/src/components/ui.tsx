import { forwardRef, useEffect, useRef, type ButtonHTMLAttributes, type ReactNode } from 'react'
import * as Dialog from '@radix-ui/react-dialog'
import * as Tooltip from '@radix-ui/react-tooltip'
import * as SwitchPrimitive from '@radix-ui/react-switch'
import { AlertTriangle, Copy, X } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { copyToClipboard, errorParts } from '../lib/api'
import { useToast } from '../state/toasts'

export function Keycap({ children }: { children: ReactNode }): React.JSX.Element {
  return <span className="keycap">{children}</span>
}

interface IconButtonProps extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'aria-label'> {
  label: string
  tooltip?: string
  children: ReactNode
}

export const IconButton = forwardRef<HTMLButtonElement, IconButtonProps>(function IconButton(
  { label, tooltip, children, className, ...rest },
  ref
) {
  const button = (
    <button ref={ref} type="button" className={`icon-btn ${className ?? ''}`} aria-label={label} {...rest}>
      {children}
    </button>
  )
  if (!tooltip) return button
  return (
    <Tooltip.Root>
      <Tooltip.Trigger asChild>{button}</Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Content className="tooltip-content" side="bottom" sideOffset={6}>
          {tooltip}
        </Tooltip.Content>
      </Tooltip.Portal>
    </Tooltip.Root>
  )
})

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger' | 'dangerQuiet'
  size?: 'md' | 'sm'
  icon?: ReactNode
  loading?: boolean
}

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(function Button(
  { variant = 'secondary', size = 'md', icon, loading, children, className, disabled, ...rest },
  ref
) {
  const variantClass =
    variant === 'primary'
      ? 'btn-primary'
      : variant === 'ghost'
        ? 'btn-ghost'
        : variant === 'danger'
          ? 'btn-danger'
          : variant === 'dangerQuiet'
            ? 'btn-danger-quiet'
            : 'btn-secondary'
  return (
    <button
      ref={ref}
      type="button"
      className={`btn ${variantClass} ${size === 'sm' ? 'btn-sm' : ''} ${className ?? ''}`}
      disabled={disabled || loading}
      {...rest}
    >
      {loading ? <span className="spinner" aria-hidden="true" /> : icon}
      {children}
    </button>
  )
})

export function Switch({
  checked,
  onCheckedChange,
  disabled,
  label,
  id
}: {
  checked: boolean
  onCheckedChange: (checked: boolean) => void
  disabled?: boolean
  label: string
  id?: string
}): React.JSX.Element {
  return (
    <SwitchPrimitive.Root
      id={id}
      className="switch"
      checked={checked}
      onCheckedChange={onCheckedChange}
      disabled={disabled}
      aria-label={label}
    >
      <SwitchPrimitive.Thumb className="sr-only" />
    </SwitchPrimitive.Root>
  )
}

export function Modal({
  open,
  onOpenChange,
  children,
  srTitle,
  srDescription,
  className = '',
  overlayClassName = '',
  onOpenAutoFocus,
  onCloseAutoFocus,
  onEscapeKeyDown,
  onPointerDownOutside
}: {
  open: boolean
  onOpenChange: (open: boolean) => void
  children: ReactNode
  srTitle: string
  srDescription?: string
  className?: string
  overlayClassName?: string
  onOpenAutoFocus?: (event: Event) => void
  onCloseAutoFocus?: (event: Event) => void
  onEscapeKeyDown?: (event: KeyboardEvent) => void
  onPointerDownOutside?: (event: Event) => void
}): React.JSX.Element {
  const previousFocus = useRef<HTMLElement | null>(null)
  useEffect(() => {
    if (!open) return
    const active = document.activeElement
    previousFocus.current = active instanceof HTMLElement ? active : null
    return () => {
      const target = previousFocus.current
      previousFocus.current = null
      if (!target || !target.isConnected) return
      window.requestAnimationFrame(() => {
        if (target.isConnected) target.focus({ preventScroll: true })
      })
    }
  }, [open])
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="scrim overlay-motion dialog-overlay" />
        <div className={`overlay-root ${overlayClassName}`}>
          <Dialog.Content
            className={className}
            onOpenAutoFocus={onOpenAutoFocus}
            onCloseAutoFocus={onCloseAutoFocus}
            onEscapeKeyDown={onEscapeKeyDown}
            onPointerDownOutside={onPointerDownOutside}
          >
            <Dialog.Title className="sr-only">{srTitle}</Dialog.Title>
            {srDescription ? <Dialog.Description className="sr-only">{srDescription}</Dialog.Description> : null}
            {children}
          </Dialog.Content>
        </div>
      </Dialog.Portal>
    </Dialog.Root>
  )
}

export function Spinner({ large = false }: { large?: boolean }): React.JSX.Element {
  return <span className={`spinner ${large ? 'spinner lg' : ''}`} aria-hidden="true" />
}

export function EmptyState({
  icon,
  title,
  desc,
  action
}: {
  icon?: ReactNode
  title: string
  desc?: string
  action?: ReactNode
}): React.JSX.Element {
  return (
    <div className="empty-state">
      {icon ? <div className="es-ico">{icon}</div> : null}
      <div className="es-title">{title}</div>
      {desc ? <div className="es-desc">{desc}</div> : null}
      {action}
    </div>
  )
}

export function ErrorBanner({
  code,
  message,
  onRetry,
  retryLabel,
  extra
}: {
  code: string
  message: string
  onRetry?: () => void
  retryLabel?: string
  extra?: ReactNode
}): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <div className="error-box" role="alert">
      <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
      <div className="msg">
        <span className="code">{code}</span> · {message}
      </div>
      {extra}
      {onRetry ? (
        <Button size="sm" variant="secondary" onClick={onRetry}>
          {retryLabel ?? t('retry')}
        </Button>
      ) : null}
    </div>
  )
}

export function useCopyFeedback(): (text: string, successMessage: string) => Promise<void> {
  const toast = useToast()
  const { t } = useTranslation()
  return async (text: string, successMessage: string) => {
    try {
      await copyToClipboard(text)
      toast.toast({ kind: 'success', title: successMessage })
    } catch (error) {
      const parts = errorParts(error)
      toast.toast({ kind: 'error', title: t('copyFailed'), description: `${parts.code} · ${parts.message}` })
    }
  }
}

export function CopyIconButton({
  text,
  label,
  onCopied,
  className = 'path-copy-btn'
}: {
  text: string
  label: string
  onCopied?: (text: string) => void
  className?: string
}): React.JSX.Element {
  const copy = useCopyFeedback()
  return (
    <Tooltip.Root>
      <Tooltip.Trigger asChild>
        <button
          type="button"
          className={className}
          aria-label={label}
          onClick={(event) => {
            event.stopPropagation()
            const successMessage = label.startsWith('Copy ')
              ? `Copied ${label.slice(5)}`
              : label.startsWith('复制')
                ? `已复制${label.slice(2)}`
                : label
            void copy(text, successMessage)
            onCopied?.(text)
          }}
        >
          <Copy size={13} aria-hidden="true" />
        </button>
      </Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Content className="tooltip-content" side="bottom" sideOffset={6}>
          {label}
        </Tooltip.Content>
      </Tooltip.Portal>
    </Tooltip.Root>
  )
}

export function DialogCloseButton({ onClick, label }: { onClick: () => void; label: string }): React.JSX.Element {
  return (
    <button type="button" className="icon-btn subtle" aria-label={label} onClick={onClick}>
      <X size={15} aria-hidden="true" />
    </button>
  )
}

export { Dialog }
