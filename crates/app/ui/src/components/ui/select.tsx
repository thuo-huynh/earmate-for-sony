import * as S from "@radix-ui/react-select";
import { cn } from "../../lib/cn";

export type Option = { value: string; label: string };

export function Select({
  value, onChange, options, label, id, className,
}: { value: string; onChange(v: string): void; options: Option[]; label?: string; id?: string; className?: string }) {
  return (
    <S.Root value={value} onValueChange={onChange}>
      <S.Trigger
        id={id}
        aria-label={label}
        className={cn(
          "flex h-10 items-center justify-between gap-3 rounded-xl border border-line-2 bg-card-2 px-3.5 text-[13px] text-text",
          className,
        )}
      >
        <S.Value />
        <S.Icon aria-hidden className="text-muted">▾</S.Icon>
      </S.Trigger>
      <S.Portal>
        <S.Content position="popper" sideOffset={6} className="z-50 min-w-[var(--radix-select-trigger-width)] overflow-hidden rounded-xl border border-line-2 bg-card p-1 text-[13px] text-text shadow-xl">
          <S.Viewport>
            {options.map((o) => (
              <S.Item
                key={o.value}
                value={o.value}
                className="cursor-pointer rounded-lg px-3 py-2 outline-none data-[highlighted]:bg-accent-soft data-[state=checked]:font-semibold"
              >
                <S.ItemText>{o.label}</S.ItemText>
              </S.Item>
            ))}
          </S.Viewport>
        </S.Content>
      </S.Portal>
    </S.Root>
  );
}
