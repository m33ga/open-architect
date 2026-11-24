// The Open Architect mark, the same geometry as assets/brand/logo-mark.svg.
// Colors come from the --color-brand-* tokens so it follows the theme.

/** The brand mark: an A whose counter is an open aggregation diamond, standing on two nodes. */
export function LogoMark({ size = 64 }: { size?: number }) {
  return (
    <svg
      className="logo-mark"
      viewBox="0 0 64 64"
      width={size}
      height={size}
      aria-hidden="true"
      focusable="false"
    >
      <path
        className="logo-mark__ink"
        fillRule="evenodd"
        d="M32 5 58.24 46h-9L40 31.56 32 44.06 24 31.56 14.76 46h-9zM32 19.06 25.6 29.06 32 39.06 38.4 29.06z"
      />
      <path className="logo-mark__node" d="M3 46h18v13H3zM43 46h18v13H43z" />
    </svg>
  );
}
