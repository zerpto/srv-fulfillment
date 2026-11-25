import type { FlowStage } from "@zerpto/ui";
import { type Billing, TAKEN_STATUSES } from "../api/billing";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatMoney } from "../lib/decimal";
import { BillingDocBadge } from "./status-badges";

/**
 * The Invoice or Bill step of a flow bar: the documents of this delivery or receipt. Without them
 * (`billing.docs` unknown) the step is off, as the other steps this page cannot read: it does not
 * say there is none. Done when every line is on a posted one.
 */
export function useBillingStage(
  billing: Billing,
  lineIds: string[],
  step: Pick<FlowStage, "key" | "label" | "icon">,
): FlowStage {
  const { t, locale } = useHost();
  const { docs } = billing;
  if (!docs) {
    return {
      ...step,
      label: `${step.label} · ${t.soon.badge}`,
      state: "none",
      unavailable: true,
      documents: [],
    };
  }
  const covered = new Set(
    docs
      .filter((doc) => TAKEN_STATUSES.has(doc.status))
      .flatMap((doc) => doc.lines)
      .map((line) => line.delivery_line_id ?? line.receipt_line_id),
  );
  const count = lineIds.filter((id) => covered.has(id)).length;
  return {
    ...step,
    state:
      docs.length === 0
        ? "none"
        : count === 0
          ? "open"
          : count === lineIds.length
            ? "done"
            : "partial",
    href: docs.length === 1 ? billing.href(docs[0].id) : undefined,
    listHref: billing.listHref,
    documents: docs.map((doc) => ({
      id: doc.id,
      number: doc.number,
      status: <BillingDocBadge status={doc.status} />,
      date: formatDate(doc.invoice_date, locale),
      amount: formatMoney(doc.total, doc.currency, locale),
      href: billing.href(doc.id),
    })),
  };
}
