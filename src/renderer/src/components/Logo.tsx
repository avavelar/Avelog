export function Logo({ size = 28 }: { size?: number }): React.JSX.Element {
  return (
    <svg width={size} height={size} viewBox="0 0 48 48" fill="none" aria-hidden="true">
      <defs>
        <linearGradient id="avelog-logo" x1="6" y1="4" x2="42" y2="44" gradientUnits="userSpaceOnUse">
          <stop stopColor="#a99cff" />
          <stop offset="0.5" stopColor="#7c6cff" />
          <stop offset="1" stopColor="#3f7dff" />
        </linearGradient>
      </defs>
      <rect x="2" y="2" width="44" height="44" rx="12" fill="url(#avelog-logo)" />
      <rect x="2" y="2" width="44" height="44" rx="12" stroke="rgba(255,255,255,0.18)" strokeWidth="1" />
      <path
        d="M13 16.5L20 23.5L13 30.5"
        stroke="white"
        strokeWidth="3.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <rect x="24" y="28" width="11" height="3.4" rx="1.7" fill="white" />
      <circle cx="36" cy="12" r="2.6" fill="rgba(255,255,255,0.55)" />
    </svg>
  )
}
