"use client";

import { useState } from "react";
import styles from "./SegmentedControl.module.css";

export type Option = { value: string; label: string };

// A row of toggle buttons where at most one is pressed. Pass `value` to own the
// state (null presses none), or `defaultValue` to let the control keep it.
export function SegmentedControl({
  label,
  options,
  value,
  defaultValue,
  onChange,
  disabled = false,
}: {
  label: string;
  options: readonly Option[];
  value?: string | null;
  defaultValue?: string;
  onChange?: (value: string) => void;
  disabled?: boolean;
}) {
  const [own, setOwn] = useState(defaultValue ?? options[0]?.value);
  const current = value !== undefined ? value : own;
  return (
    <fieldset className={styles.group} aria-label={label}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          className={styles.item}
          aria-pressed={option.value === current}
          disabled={disabled}
          onClick={() => {
            setOwn(option.value);
            onChange?.(option.value);
          }}
        >
          {option.label}
        </button>
      ))}
    </fieldset>
  );
}
