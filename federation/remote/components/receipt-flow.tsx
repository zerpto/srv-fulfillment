import {
  BanknotesIcon,
  DocumentTextIcon,
  ReceiptPercentIcon,
  ShoppingCartIcon,
  TruckIcon,
} from "@heroicons/react/24/outline";
import { FlowBar, type FlowStage } from "@zerpto/ui";
import { useReceiptBilling } from "../api/billing";
import { useOrderHref } from "../api/lookups";
import type { GoodsReceipt, PurchaseOrder } from "../api/types";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatMoney } from "../lib/decimal";
import { receivingState } from "../lib/receipt-progress";
import { paths } from "../router";
import { useBillingStage } from "./billing-stage";
import { usePaymentStage } from "./payment-stage";
import { OrderStatusBadge, PostStatusBadge } from "./status-badges";

/**
 * The whole purchase chain on the shared flow bar: quotation, the purchase orders, this receipt,
 * then the bill and the payment. The receipt step's progress counts every posted receipt of the
 * orders. Orders link to the order extension's pages when the menu has them. The payment step holds
 * the payments on the receipt's bills, not a down payment on an order that is applied to none of
 * them. A step this page cannot read stays visible but off. `pending` is a receipt not saved yet
 * (the new page): the current step, with no document.
 */
export function ReceiptFlow({
  receipt,
  orders,
  posted,
  pending = false,
}: {
  receipt?: GoodsReceipt;
  pending?: boolean;
  /** The orders that could be read. */
  orders: PurchaseOrder[];
  /** The orders' posted receipts; `undefined` while they are not known. */
  posted: GoodsReceipt[] | undefined;
}) {
  const { t, locale } = useHost();
  const ts = t.stages;
  const orderHref = useOrderHref("purchasing");
  const receipts = [
    ...(posted ?? []).filter((other) => other.id !== receipt?.id),
    ...(receipt ? [receipt] : []),
  ];
  const bills = useReceiptBilling(receipt);
  const billing = useBillingStage(bills, receipt?.lines.map((line) => line.id) ?? [], {
    key: "bill",
    label: ts.bill,
    icon: ReceiptPercentIcon,
  });
  const payment = usePaymentStage("ap", bills.docs, {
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
    unknown("quotation", ts.rfq, DocumentTextIcon),
    {
      key: "orders",
      label: ts.purchaseOrder,
      icon: ShoppingCartIcon,
      state: orders.length > 0 ? "done" : "none",
      unavailable: orders.length === 0,
      href: orders.length === 1 ? orderHref(orders[0].id) : undefined,
      documents: orders.map((order) => ({
        id: order.id,
        number: order.number,
        status: <OrderStatusBadge status={order.status} />,
        date: formatDate(order.order_date, locale),
        amount: formatMoney(order.total, order.currency, locale),
        href: orderHref(order.id),
      })),
    },
    {
      key: "receipts",
      label: ts.goodsReceipt,
      icon: TruckIcon,
      // Without the orders and their receipts, only this receipt's own status is known.
      state:
        orders.length > 0 && posted
          ? receivingState(
              orders,
              receipts.filter((other) => other.status === "posted"),
            )
          : receipt?.status === "posted"
            ? "done"
            : "open",
      // Only this page's receipt: the orders' other ones are reached through the order.
      href: receipt ? paths.receipt(receipt.id) : undefined,
      documents: receipt
        ? [
            {
              id: receipt.id,
              number: receipt.number,
              status: <PostStatusBadge status={receipt.status} />,
              date: formatDate(receipt.received_date, locale),
              href: paths.receipt(receipt.id),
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
      current="receipts"
      anchor={pending ? undefined : "receipts"}
      pending={pending ? "receipts" : undefined}
      compact
    />
  );
}
