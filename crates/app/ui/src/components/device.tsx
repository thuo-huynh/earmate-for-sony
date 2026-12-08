// Pieces that show the headphones: picture, battery rings and status.
import type { Device, Level } from "../bridge";
import { useT } from "../lib/i18n";
import { cn } from "../lib/cn";
import { Headphones } from "./icons";

export function DevicePicture({ device, size = 196 }: { device: Device; size?: number }) {
  return (
    <div
      className="flex shrink-0 items-center justify-center rounded-full border border-line-2 bg-card-2"
      style={{ width: size, height: size }}
    >
      {device.image ? (
        <img src={`/devices/${device.image}`} alt={device.name} style={{ width: size * 0.86 }} draggable={false} />
      ) : (
        <Headphones width={size * 0.4} height={size * 0.4} className="text-muted" aria-label={device.name} />
      )}
    </div>
  );
}

function Ring({ label, level }: { label: string; level: Level }) {
  const t = useT();
  const pct = level.percent ?? 0;
  const c = 2 * Math.PI * 27;
  const color = level.charging ? "var(--warn)" : pct < 20 ? "#e5484d" : "var(--ok)";
  const spoken = `${label} ${level.percent ?? "?"}%${level.charging ? `, ${t.charging}` : ""}`;
  return (
    <div className="flex flex-col items-center gap-1.5">
      <svg width="64" height="64" viewBox="0 0 64 64" role="img" aria-label={spoken}>
        <circle cx="32" cy="32" r="27" fill="none" stroke="var(--line)" strokeWidth="6" />
        <circle
          cx="32" cy="32" r="27" fill="none" stroke={color} strokeWidth="6" strokeLinecap="round"
          strokeDasharray={c} strokeDashoffset={c * (1 - pct / 100)} transform="rotate(-90 32 32)"
          style={{ transition: "stroke-dashoffset 600ms ease" }}
        />
        <text x="32" y="37" textAnchor="middle" fill="var(--text)" fontSize="15" fontWeight="600">
          {level.percent ?? "–"}
        </text>
      </svg>
      <span aria-hidden className={cn("text-xs", level.charging ? "text-warn" : "text-muted")}>
        {label}{level.charging ? ` · ${t.charging}` : ""}
      </span>
    </div>
  );
}

export function Battery({ device }: { device: Device }) {
  const t = useT();
  const b = device.battery;
  const rings: [string, Level][] = [];
  if (b.single) rings.push([t.headphones, b.single]);
  if (b.left) rings.push([t.left, b.left]);
  if (b.right) rings.push([t.right, b.right]);
  if (b.case) rings.push([t.case, b.case]);
  if (!rings.length) return null;
  return (
    <section aria-label={t.battery} className="grid w-full gap-1 text-center" style={{ gridTemplateColumns: `repeat(${rings.length}, minmax(0, 1fr))` }}>
      {rings.map(([label, level]) => <Ring key={label} label={label} level={level} />)}
    </section>
  );
}

export function Dot({ className }: { className?: string }) {
  return <span aria-hidden className={cn("inline-block h-[7px] w-[7px] rounded-full bg-current", className)} />;
}
