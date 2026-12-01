"use client";

import { useState } from "react";
import { Select } from "../../system";

// Select owns no state, so the design page needs a client to hold it.
export function SelectDemo({ disabled = false }: { disabled?: boolean }) {
  const [theme, setTheme] = useState("plain");
  return (
    <Select
      label={disabled ? "Theme, disabled" : "Theme"}
      value={theme}
      onChange={setTheme}
      disabled={disabled}
      options={[
        { value: "plain", label: "Plain" },
        { value: "rosette", label: "Rosette" },
        { value: "blueprint", label: "Blueprint" },
      ]}
    />
  );
}
