import { useRef, useState } from "react";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { rememberDeliveries } from "./lookups";
import type { Delivery, GoodsReceipt } from "./types";
import { useClient } from "./use-client";
import { useErrorMessage } from "./use-error-message";

type Posted<T> = { ok: true; data: T } | { ok: false; message: string };

/**
 * Posts a draft receipt or delivery (`POST .../{id}/confirm`). `busy` is the id being posted. The
 * same `Idempotency-Key` is kept per document for a retry after an unknown outcome, and replaced
 * after a final answer.
 */
export function usePost<K extends "receipt" | "delivery">(kind: K) {
  type Doc = K extends "receipt" ? GoodsReceipt : Delivery;
  const client = useClient();
  const errorMessage = useErrorMessage();
  const keys = useRef(new Map<string, string>());
  const [busy, setBusy] = useState<string | null>(null);

  async function post(id: string): Promise<Posted<Doc>> {
    const key = keys.current.get(id) ?? newIdempotencyKey();
    keys.current.set(id, key);
    setBusy(id);
    const result =
      kind === "receipt"
        ? await client.actOnReceipt(id, "confirm", key)
        : await client.postDelivery(id, key);
    setBusy(null);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) keys.current.delete(id);
      return { ok: false, message: errorMessage(result) };
    }
    keys.current.delete(id);
    if (kind === "delivery") rememberDeliveries([result.data as Delivery]);
    return { ok: true, data: result.data as Doc };
  }

  return { post, busy };
}
