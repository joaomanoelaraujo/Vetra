import { useMemo, useState } from "react";

import type { BatterySample } from "../../lib/types";
import { formatRelativeTimestamp } from "../../lib/types";

const WIDTH = 600;
const HEIGHT = 120;
const PAD_X = 4;
const PAD_Y = 10;

interface Point {
  x: number;
  y: number;
  sample: BatterySample;
}

/** Single-series line chart of battery % over time. No legend (one series
 * names itself via the section title) — just the line, a subtle area fill,
 * and a hover crosshair + tooltip, per the project's charting guidelines. */
export function BatterySparkline({ samples }: { samples: BatterySample[] }) {
  const [hoverIndex, setHoverIndex] = useState<number | null>(null);

  const points = useMemo<Point[]>(() => {
    if (samples.length === 0) return [];
    const minTs = samples[0].timestamp;
    const maxTs = samples[samples.length - 1].timestamp;
    const span = Math.max(maxTs - minTs, 1);
    return samples.map((s) => ({
      x: PAD_X + ((s.timestamp - minTs) / span) * (WIDTH - PAD_X * 2),
      y: PAD_Y + (1 - s.percentage / 100) * (HEIGHT - PAD_Y * 2),
      sample: s,
    }));
  }, [samples]);

  if (points.length < 2) {
    return null;
  }

  const linePath = points.map((p, i) => `${i === 0 ? "M" : "L"}${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(" ");
  const areaPath = `${linePath} L${points[points.length - 1].x.toFixed(1)},${HEIGHT} L${points[0].x.toFixed(1)},${HEIGHT} Z`;

  function handleMove(e: React.MouseEvent<SVGSVGElement>) {
    const rect = e.currentTarget.getBoundingClientRect();
    const ratio = (e.clientX - rect.left) / rect.width;
    const index = Math.round(ratio * (points.length - 1));
    setHoverIndex(Math.min(Math.max(index, 0), points.length - 1));
  }

  const hovered = hoverIndex !== null ? points[hoverIndex] : null;

  return (
    <div className="relative">
      <svg
        viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
        preserveAspectRatio="none"
        className="h-28 w-full"
        onMouseMove={handleMove}
        onMouseLeave={() => setHoverIndex(null)}
      >
        <defs>
          <linearGradient id="battery-sparkline-fill" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor="var(--color-accent)" stopOpacity="0.22" />
            <stop offset="100%" stopColor="var(--color-accent)" stopOpacity="0" />
          </linearGradient>
        </defs>
        <path d={areaPath} fill="url(#battery-sparkline-fill)" stroke="none" />
        <path d={linePath} fill="none" stroke="var(--color-accent)" strokeWidth={2} strokeLinecap="round" strokeLinejoin="round" />
        {hovered && (
          <line x1={hovered.x} y1={0} x2={hovered.x} y2={HEIGHT} stroke="var(--color-border-strong)" strokeWidth={1} />
        )}
        {hovered && <circle cx={hovered.x} cy={hovered.y} r={3} fill="var(--color-accent)" />}
      </svg>
      {hovered && (
        <div
          className="pointer-events-none absolute top-0 -translate-x-1/2 rounded-md border border-border bg-surface px-2 py-1 text-xs shadow-[var(--shadow-elevated)]"
          style={{ left: `${(hovered.x / WIDTH) * 100}%` }}
        >
          <span className="font-medium text-primary">{hovered.sample.percentage}%</span>
          <span className="ml-1.5 text-tertiary">{formatRelativeTimestamp(hovered.sample.timestamp)}</span>
          {hovered.sample.charging && <span className="ml-1.5 text-success">carregando</span>}
        </div>
      )}
    </div>
  );
}
