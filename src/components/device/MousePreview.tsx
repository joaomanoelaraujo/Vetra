/** Stylized top-down illustration of the connected mouse — not a photo of
 * the real Attack Shark X11 (no product photography is bundled with this
 * project; see DESIGN.md for why the visual language here is line art, not
 * realism). Shape is a generic symmetric gaming-mouse silhouette, close
 * enough to read as "a gaming mouse" without claiming to be an exact
 * rendering of this one specific model. */

const BODY_STROKE = "var(--color-secondary)";
const SEAM_STROKE = "var(--color-border)";

export function MousePreview({
  connected,
  charging,
  accentColor,
}: {
  connected: boolean;
  charging: boolean;
  /** Color for the DPI-indicator dot — typically the battery-level color,
   * so the preview doubles as an at-a-glance status light. */
  accentColor: string;
}) {
  const bodyOpacity = connected ? 1 : 0.35;

  return (
    <svg viewBox="0 0 160 220" className="h-full w-full" aria-hidden>
      <g style={{ opacity: bodyOpacity, transition: "opacity 180ms ease-out" }}>
        {/* Body */}
        <path
          d="M 80 8
             C 118 8 140 32 142 78
             L 142 140
             C 142 185 115 212 80 212
             C 45 212 18 185 18 140
             L 18 78
             C 20 32 42 8 80 8 Z"
          fill="var(--color-surface)"
          stroke={BODY_STROKE}
          strokeWidth="2"
        />
        {/* Left/right click seam */}
        <path d="M 80 10 L 80 92" stroke={SEAM_STROKE} strokeWidth="1.5" />
        <path d="M 22 88 C 40 96 120 96 138 88" fill="none" stroke={SEAM_STROKE} strokeWidth="1.5" />

        {/* Scroll wheel */}
        <rect x="72" y="34" width="16" height="30" rx="8" fill="var(--color-surface-hover)" stroke={BODY_STROKE} strokeWidth="1.5" />

        {/* Side buttons (left side, thumb rest) */}
        <rect x="14" y="108" width="10" height="20" rx="4" fill="var(--color-surface-hover)" stroke={BODY_STROKE} strokeWidth="1.2" />
        <rect x="14" y="134" width="10" height="20" rx="4" fill="var(--color-surface-hover)" stroke={BODY_STROKE} strokeWidth="1.2" />

        {/* DPI indicator */}
        <circle cx="80" cy="120" r="5" fill={connected ? accentColor : "var(--color-tertiary)"} />
        {connected && charging && (
          <path
            d="M 82 102 L 75 116 L 80 116 L 78 132 L 87 114 L 81 114 Z"
            fill="var(--color-accent)"
            opacity="0.9"
          />
        )}
      </g>
    </svg>
  );
}
