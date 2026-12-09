// Pieces that show the headphones: picture and status.
import type { Device } from "../bridge";
import { cn } from "../lib/cn";

export function DevicePicture({ device, size = 196 }: { device: Device; size?: number }) {
  return (
    <div
      className="flex shrink-0 items-center justify-center rounded-full border border-line-2 bg-card-2"
      style={{ width: size, height: size }}
    >
      <img src={`/devices/${device.image}`} alt={device.name} style={{ width: size * 0.86 }} draggable={false} />
    </div>
  );
}

export function Dot({ className }: { className?: string }) {
  return <span aria-hidden className={cn("inline-block h-[7px] w-[7px] rounded-full bg-current", className)} />;
}
