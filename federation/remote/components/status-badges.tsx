import { Badge } from "@zerpto/ui";
import type { BillingStatus, DeliveryStatus, ReceiptStatus } from "../api/types";
import { useHost } from "../host";

/** Draft / posted / cancelled, shared by receipts and deliveries. */
export function PostStatusBadge({ status }: { status: ReceiptStatus | DeliveryStatus }) {
  const { t } = useHost();
  return (
    <Badge tone={status === "posted" ? "success" : "neutral"} dot>
      {t.status[status] ?? status}
    </Badge>
  );
}

/** Whether a vendor bill covers a goods receipt. */
export function BillingBadge({ status }: { status: BillingStatus }) {
  const { t } = useHost();
  return (
    <Badge tone={status === "billed" ? "success" : "neutral"} dot>
      {t.billing[status] ?? status}
    </Badge>
  );
}

const BILLING_DOC_TONES: Record<string, "neutral" | "brand" | "success" | "warning"> = {
  pending_approval: "warning",
  posted: "brand",
  partially_paid: "warning",
  paid: "success",
};

/** The status of a customer invoice or vendor bill. */
export function BillingDocBadge({ status }: { status: string }) {
  const { t } = useHost();
  return (
    <Badge tone={BILLING_DOC_TONES[status] ?? "neutral"} dot>
      {t.billingDocStatus[status] ?? status}
    </Badge>
  );
}

const ORDER_TONES: Record<string, "neutral" | "brand" | "success" | "warning"> = {
  approved: "brand",
  confirmed: "brand",
  partially_received: "warning",
  partially_delivered: "warning",
  received: "success",
  delivered: "success",
  invoiced: "success",
};

/** The status of the order a document is made from. */
export function OrderStatusBadge({ status }: { status: string }) {
  const { t } = useHost();
  return <Badge tone={ORDER_TONES[status] ?? "neutral"}>{t.orderStatus[status] ?? status}</Badge>;
}
