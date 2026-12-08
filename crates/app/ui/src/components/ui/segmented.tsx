import * as R from "@radix-ui/react-radio-group";
import { cn } from "../../lib/cn";

/** A small row of choices, such as Light / Dark. */
export function Segmented<V extends string>({
  label, value, options, onChange,
}: { label: string; value: V; options: { value: V; label: string }[]; onChange(v: V): void }) {
  return (
    <R.Root
      aria-label={label}
      value={value}
      onValueChange={(v) => onChange(v as V)}
      orientation="horizontal"
      className="flex rounded-xl border border-line bg-bg p-[3px]"
    >
      {options.map((o) => (
        <R.Item
          key={o.value}
          value={o.value}
          className={cn(
            "h-8 rounded-[9px] px-3.5 text-[13px] text-muted transition-colors",
            "data-[state=checked]:bg-accent-soft data-[state=checked]:font-semibold data-[state=checked]:text-text",
          )}
        >
          {o.label}
        </R.Item>
      ))}
    </R.Root>
  );
}
