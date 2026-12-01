// The Open Architect mark, the same geometry as assets/brand/logo-mark.svg.
// Colors come from the --color-brand-* tokens so it follows the theme.

/** The brand mark: a model element's frame, open at one corner, where its resize handle sits. */
export function LogoMark({ size = 64 }: { size?: number }) {
  return (
    <svg
      className="logo-mark"
      viewBox="0 0 256 256"
      width={size}
      height={size}
      aria-hidden="true"
      focusable="false"
    >
      <path className="logo-mark__ink" d="M32 32H208V144H176V64H64V176H144V208H32z" />
      <path className="logo-mark__handle" d="M160 160h64v64h-64z" />
    </svg>
  );
}
