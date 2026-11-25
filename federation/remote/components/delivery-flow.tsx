import {
  BanknotesIcon,
  ClipboardDocumentListIcon,
  DocumentTextIcon,
  ReceiptPercentIcon,
  TruckIcon,
} from "@heroicons/react/24/outline";
import { FlowBar, type FlowStage } from "@zerpto/ui";
import { useDeliveryBilling } from "../api/billing";
import { useOrderHref } from "../api/lookups";
import type { Delivery, SalesOrder } from "../api/types";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatMoney, parseQuantity, sumQuantities } from "../lib/decimal";
import { paths } from "../router";
import { useBillingStage } from "./billing-stage";
import { usePaymentStage } from "./payment-stage";
import { OrderStatusBadge, PostStatusBadge } from "./status-badges";

/** Whether the posted deliveries cover every stocked line of the order. */
function deliveringState(order: SalesOrder, posted: Delivery[]) {
  if (posted.length === 0) return "open" as const;
  const lines = posted.flatMap((delivery) => delivery.lines);
  const complete = order.lines.every(
    (line) =>
      line.item_id === null ||
      sumQuantities(lines.filter((l) => l.so_line_id === line.id).map((l) => l.quantity)) >=
        (parseQuantity(line.quantity) ?? 0n),
  );
  return complete ? ("done" as const) : ("partial" as const);
}

/**
 * The whole sales chain on the shared flow bar: quotation, the sales order, this delivery, then the
 * invoice and the payment. The delivery step's progress counts every posted delivery of the order.
 * A step this page cannot read stays visible but off; quotation and an unread invoice step carry the
 * "Soon" word in their label. `pending` is a delivery not saved yet (the new page): the current
 * step, with no document.
 */
export function DeliveryFlow({
  delivery,
  order,
  posted,
  pending = false,
}: {
  delivery?: Delivery;
  pending?: boolean;
  order: SalesOrder | undefined;
  /** The order's posted deliveries; `undefined` while they are not known. */
  posted: Delivery[] | undefined;
}) {
  const { t, locale } = useHost();
  const ts = t.stages;
  const orderHref = useOrderHref("sales");
  const deliveries = [
    ...(posted ?? []).filter((other) => other.id !== delivery?.id),
    ...(delivery ? [delivery] : []),
  ];
  const invoices = useDeliveryBilling(delivery);
  const billing = useBillingStage(invoices, delivery?.lines.map((line) => line.id) ?? [], {
    key: "invoice",
    label: ts.invoice,
    icon: ReceiptPercentIcon,
  });
  const payment = usePaymentStage("ar", invoices.docs, {
    key: "payment",
    label: ts.payment,
    icon: BanknotesIcon,
  });
  /** Another service's step: shown, off, with "Soon" (no route to it is agreed). */
  const unknown = (key: string, label: string, icon: FlowStage["icon"]): FlowStage => ({
    key,
    label: `${label} · ${t.soon.badge}`,
    icon,
    state: "none",
    unavailable: true,
    documents: [],
  });

  const stages: FlowStage[] = [
    unknown("quotation", ts.quotation, DocumentTextIcon),
    {
      key: "order",
      label: ts.salesOrder,
      icon: ClipboardDocumentListIcon,
      state: order ? "done" : "none",
      unavailable: !order,
      href: order ? orderHref(order.id) : undefined,
      documents: order
        ? [
            {
              id: order.id,
              number: order.number,
              status: <OrderStatusBadge status={order.status} />,
              date: formatDate(order.order_date, locale),
              amount: formatMoney(order.total, order.currency, locale),
              href: orderHref(order.id),
            },
          ]
        : [],
    },
    {
      key: "delivery",
      label: ts.delivery,
      icon: TruckIcon,
      state:
        order && posted
          ? deliveringState(
              order,
              deliveries.filter((other) => other.status === "posted"),
            )
          : delivery?.status === "posted"
            ? "done"
            : "open",
      // Only this page's delivery: the order's other ones are reached through the order.
      href: delivery ? paths.delivery(delivery.id) : undefined,
      documents: delivery
        ? [
            {
              id: delivery.id,
              number: delivery.number,
              status: <PostStatusBadge status={delivery.status} />,
              date: formatDate(delivery.delivery_date, locale),
              href: paths.delivery(delivery.id),
            },
          ]
        : [],
    },
    billing,
    payment,
  ];
  return (
    <FlowBar
      stages={stages}
      current="delivery"
      anchor={pending ? undefined : "delivery"}
      pending={pending ? "delivery" : undefined}
      compact
    />
  );
}
