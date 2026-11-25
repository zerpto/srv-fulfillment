import { Radio, RadioGroup } from "@headlessui/react";
import { useHost } from "../host";
import { SoonBadge } from "./soon";

/**
 * `SegmentedControl` in its compact size, with tabs that are shown but off (with the "Soon" badge):
 * the shared one has no disabled option.
 */
export function FilterBar<V extends string>({
  label,
  value,
  onChange,
  options,
}: {
  label: string;
  value: V;
  onChange: (value: V) => void;
  options: { value: V; label: string; disabled?: boolean; hint?: string }[];
}) {
  const { t } = useHost();
  return (
    <RadioGroup
      aria-label={label}
      value={value}
      onChange={onChange}
      className="inline-flex max-w-full overflow-x-auto rounded-md bg-zinc-100 p-0.5 ring-1 ring-zinc-200 ring-inset dark:bg-white/5 dark:ring-white/10"
    >
      {options.map((option) => (
        <Radio
          key={option.value}
          value={option.value}
          disabled={option.disabled}
          title={option.disabled ? (option.hint ?? t.soon.noField) : undefined}
          className="data-focus:outline-brand-600 flex cursor-pointer items-center gap-1.5 rounded-[5px] px-2.5 py-0.5 text-xs font-medium whitespace-nowrap text-zinc-600 transition focus:outline-none data-checked:bg-white data-checked:text-zinc-900 data-checked:shadow-sm data-disabled:cursor-not-allowed data-disabled:opacity-60 data-focus:outline-2 data-focus:outline-offset-2 dark:text-zinc-400 dark:data-checked:bg-zinc-800 dark:data-checked:text-white"
        >
          {option.label}
          {option.disabled && <SoonBadge />}
        </Radio>
      ))}
    </RadioGroup>
  );
}
