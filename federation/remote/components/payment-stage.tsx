import type { FlowStage } from "@zerpto/ui";
import { TAKEN_STATUSES } from "../api/billing";
import { useDocumentPayments } from "../api/payments";
import type { BillingDoc, BillingKind } from "../api/types";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatMoney, parseQuantity } from "../lib/decimal";
import { paymentPath } from "../router";

/**
 * The Payment step of a flow bar: the payments on a delivery's invoices (`ar`) or a goods receipt's
 * bills (`ap`), linked to their pages in the payment extension. The progress is judged from the
 * documents' amounts: done when each is paid in full (a draft is not), partial when something is
 * paid. Off when the invoices or bills, or the payments, cannot be read.
 */
export function usePaymentStage(
  kind: BillingKind,
  docs: BillingDoc[] | undefined,
  step: Pick<FlowStage, "key" | "label" | "icon">,
): FlowStage {
  const { locale } = useHost();
  const payments = useDocumentPayments(kind, docs);
  if (!docs || !payments) {
    return { ...step, state: "none", unavailable: true, documents: [] };
  }
  const documents = payments.map(({ payment, amount }) => ({
    id: payment.id,
    number: payment.number || payment.reference || formatDate(payment.payment_date, locale),
    date: formatDate(payment.payment_date, locale),
    amount: formatMoney(amount, payment.currency, locale),
    href: paymentPath(kind, payment.id),
  }));
  const paidInFull = docs.every(
    (doc) => TAKEN_STATUSES.has(doc.status) && parseQuantity(doc.amount_due) === 0n,
  );
  const paidInPart =
    documents.length > 0 ||
    docs.some((doc) => {
      const due = parseQuantity(doc.amount_due);
      const total = parseQuantity(doc.total);
      return TAKEN_STATUSES.has(doc.status) && due !== null && total !== null && due < total;
    });
  return {
    ...step,
    state: docs.length === 0 ? "none" : paidInFull ? "done" : paidInPart ? "partial" : "open",
    documents,
    // Several documents open a menu instead.
    href: documents.length === 1 ? documents[0].href : undefined,
  };
}
