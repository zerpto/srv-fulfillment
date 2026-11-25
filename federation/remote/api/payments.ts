/**
 * The customer payments of a delivery's invoices and the vendor payments of a goods receipt's bills,
 * read from the payment service through its public list endpoints. Shown, never stored.
 */
import { useHost } from "../host";
import { quantityText, sumQuantities } from "../lib/decimal";
import { readsPayments } from "../permissions";
import { TAKEN_STATUSES } from "./billing";
import type { ApiResult } from "./result";
import type { BillingDoc, BillingKind, Payment } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/** A payment and what it put on the documents asked for, which may be less than its amount. */
export type AppliedPayment = { payment: Payment; amount: string };

/**
 * The posted payments allocated to these invoices (`ar`) or bills (`ap`), each once, oldest first.
 * The API is asked by customer or vendor and every page is read. An invoice or bill may cover other
 * deliveries or receipts too: what is paid is the document, so nothing is split between them. A down
 * payment not applied to one of them is not included. `undefined` when they cannot be shown: the
 * documents are unknown, no permission, still loading or failed. That is not "none".
 */
export function useDocumentPayments(
  kind: BillingKind,
  docs: BillingDoc[] | undefined,
): AppliedPayment[] | undefined {
  const { permissions } = useHost();
  const client = useClient();
  // Only a document that has taken effect can be paid: nothing is read for a draft.
  const owed = (docs ?? []).filter((doc) => TAKEN_STATUSES.has(doc.status));
  const ids = owed.map((doc) => doc.id).sort();
  const parties = [
    ...new Set(owed.flatMap((doc) => (kind === "ar" ? doc.customer_id : doc.vendor_id) ?? [])),
  ].sort();

  async function load(signal: AbortSignal): Promise<ApiResult<AppliedPayment[]>> {
    const wanted = new Set(ids);
    const found: AppliedPayment[] = [];
    for (const party of parties) {
      const result = await client.payments(kind, party, signal);
      if (!result.ok) return result;
      for (const payment of result.data) {
        if (payment.status && payment.status !== "posted") continue;
        const applied = payment.allocations.filter((part) => wanted.has(part.invoice_id));
        if (applied.length === 0) continue;
        const amount = quantityText(sumQuantities(applied.map((part) => part.amount)));
        found.push({ payment, amount });
      }
    }
    found.sort((a, b) => a.payment.payment_date.localeCompare(b.payment.payment_date));
    return { ok: true, data: found };
  }

  return useRemote(
    load,
    `payments/${kind}/${parties.join(",")}/${ids.join(",")}`,
    readsPayments(permissions, kind) && docs !== undefined,
  ).data;
}
