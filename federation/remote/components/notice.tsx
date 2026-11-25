import { Alert } from "@zerpto/ui";
import { useState } from "react";
import { useHost } from "../host";
import { takeFlash } from "../lib/flash";

/**
 * The notice the previous page left (created, posted, cancelled), once, with a way to dismiss it.
 * `message` shows a notice set on this page instead.
 */
export function Notice({
  message,
  onDismiss,
}: {
  message?: string | null;
  onDismiss?: () => void;
}) {
  const { t } = useHost();
  const [flash, setFlash] = useState<string | null>(takeFlash);
  const text = message ?? flash;
  if (!text) return null;
  return (
    <Alert tone="info" className="mb-3">
      <span className="flex items-center justify-between gap-3">
        {text}
        <button
          type="button"
          onClick={() => {
            setFlash(null);
            onDismiss?.();
          }}
          className="text-xs underline underline-offset-2"
        >
          {t.common.dismiss}
        </button>
      </span>
    </Alert>
  );
}
