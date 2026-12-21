export default function Logo({ size = 28, color = "currentColor" }) {
  return (
    <svg width={size} height={size} viewBox="0 0 32 32" aria-hidden="true" focusable="false">
      <circle cx="14" cy="14" r="8.5" fill="none" stroke={color} strokeWidth="3" />
      <path d="M20.5 20.5L28 28" stroke={color} strokeWidth="3" strokeLinecap="round" />
    </svg>
  );
}
