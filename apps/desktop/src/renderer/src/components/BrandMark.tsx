export function BrandMark({ size = 18 }: { size?: number }): React.JSX.Element {
  return (
    <span className="logo-mark" style={{ width: size, height: size, flexBasis: size, borderRadius: Math.max(4, Math.round(size / 3.6)) }} aria-hidden="true">
      <svg width={Math.round(size * 0.72)} height={Math.round(size * 0.72)} viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round">
        <path d="M5 13.4c.2-3.5 1.8-6 4.4-7.9" />
        <path d="M8.9 13.6c.2-2.6 1.4-4.6 3.5-6.1" />
        <path d="M12.7 13.6v-2.8" />
      </svg>
    </span>
  )
}
