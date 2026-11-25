import {
  DocumentPlusIcon,
  PencilSquareIcon,
  TruckIcon,
  XCircleIcon,
} from "@heroicons/react/20/solid";
import {
  Alert,
  ConfirmDialog,
  DocAside,
  DocAsideSection,
  DocFigure,
  DocumentPage,
  FactRows,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import { useReceiptBilling } from "../api/billing";
import {
  useItems,
  useOrderReceipts,
  useParty,
  usePurchaseOrders,
  useWarehouse,
} from "../api/lookups";
import type { GoodsReceipt } from "../api/types";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatAmount, formatQuantity, sumQuantities } from "../lib/decimal";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { valueOf } from "../lib/order-value";
import { access } from "../permissions";
import { paths } from "../router";
import { Notice } from "./notice";
import { VendorLine } from "./party-lines";
import { ReceiptFlow } from "./receipt-flow";
import { ReceiptLines } from "./receipt-lines";
import { BillingBadge, PostStatusBadge } from "./status-badges";
import { Dash, SoonCard, SoonValue } from "./soon";

/**
 * A goods receipt as a document: header with the vendor, figures and flow; the lines against their
 * orders and the files; the facts beside them. Read only: changes, and posting a draft, are on the
 * edit page.
 *
 * The vendor, warehouse and orders are other services' records. Each comes embedded in the receipt
 * or is read on its own; what cannot be read is left out and the rest of the page works.
 */
export function ReceiptView({
  receipt,
  notice,
  onNotice,
  reload,
}: {
  receipt: GoodsReceipt;
  /** Left by an action on this page; kept by the caller, as a reload remounts the view. */
  notice: string | null;
  onNotice: (message: string | null) => void;
  reload: () => void;
}) {
  const { t, permissions, locale } = useHost();
  const td = t.receipt;
  const { manage } = access(permissions, "purchasing");
  const client = useClient();
  const errorMessage = useErrorMessage();
  const [cancelling, setCancelling] = useState(false);
  const [cancelKey, setCancelKey] = useState(newIdempotencyKey);
  const [problem, setProblem] = useState<string | null>(null);

  const vendorQuery = useParty("vendors", receipt.vendor ? undefined : receipt.vendor_id);
  const vendor = receipt.vendor ?? vendorQuery.data;
  const warehouseQuery = useWarehouse(receipt.warehouse ? undefined : receipt.warehouse_id);
  const warehouse = receipt.warehouse ?? warehouseQuery.data;
  const ordersQuery = usePurchaseOrders(receipt.purchase_orders ? [] : receipt.purchase_order_ids);
  const orders = receipt.purchase_orders ?? ordersQuery.data ?? [];
  const items = useItems();
  const posted = useOrderReceipts(receipt.purchase_order_ids).data;
  const billing = useReceiptBilling(receipt);
  const bills = billing.docs?.map((doc) => doc.number).join(", ");

  const draft = receipt.status === "draft";
  const billed = receipt.billing_status === "billed";
  const date = formatDate(receipt.received_date, locale);
  const units = formatQuantity(sumQuantities(receipt.lines.map((line) => line.quantity)), locale);
  const value = valueOf(
    receipt.lines.map((line) => ({ orderLineId: line.po_line_id, quantity: line.quantity })),
    orders,
  );

  async function cancel() {
    const result = await client.actOnReceipt(receipt.id, "cancel", cancelKey);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setCancelKey(newIdempotencyKey());
      setProblem(errorMessage(result));
      return true;
    }
    setCancelKey(newIdempotencyKey());
    onNotice(td.cancelled(receipt.number));
    reload();
    return true;
  }

  return (
    <>
      <DocumentPage
        icon={TruckIcon}
        kind={t.stages.goodsReceipt}
        title={receipt.number}
        pills={
          <>
            <PostStatusBadge status={receipt.status} />
            {receipt.status === "posted" && <BillingBadge status={receipt.billing_status} />}
          </>
        }
        action={
          draft && manage ? (
            <TextLink href={paths.editReceipt(receipt.id)} variant="primary">
              <PencilSquareIcon aria-hidden="true" className="size-4" />
              {t.common.edit}
            </TextLink>
          ) : receipt.status === "posted" && !billed && billing.createRoute ? (
            <TextLink
              href={`${billing.createRoute}?${new URLSearchParams({ receipt: receipt.id })}`}
              variant="primary"
            >
              <DocumentPlusIcon aria-hidden="true" className="size-4" />
              {td.createBill}
            </TextLink>
          ) : undefined
        }
        onPrint={() => window.print()}
        menu={
          draft && manage
            ? [
                {
                  label: td.cancel,
                  icon: XCircleIcon,
                  tone: "danger",
                  onClick: () => setCancelling(true),
                },
              ]
            : undefined
        }
        party={<VendorLine vendor={vendor} failure={vendorQuery.error} />}
        figures={
          <>
            <DocFigure
              label={td.receivedValue}
              value={value ? `${value.currency} ${formatAmount(value.amount, locale)}` : <Dash />}
              note={orders.length > 1 ? td.beforeTaxCovers(orders.length) : td.beforeTax}
            />
            <DocFigure
              label={td.quantity}
              value={t.fields.units(units)}
              note={t.fields.lines(receipt.lines.length)}
            />
            <DocFigure label={td.receivedOn} value={date} note={warehouse?.name} />
            <DocFigure
              label={td.billedInto}
              value={bills || "—"}
              note={
                // With bills listed, "not billed yet" would contradict them.
                bills
                  ? undefined
                  : billed
                    ? td.allBilled
                    : receipt.status === "posted"
                      ? td.notBilledYet
                      : td.notPosted
              }
            />
          </>
        }
        flow={<ReceiptFlow receipt={receipt} orders={orders} posted={posted} />}
        main={
          <>
            <Notice message={notice} onDismiss={() => onNotice(null)} />
            {problem && <Alert>{problem}</Alert>}
            <ReceiptLines receipt={receipt} orders={orders} items={items.byId} posted={posted} />
            <SoonCard title={t.files.title} note={t.soon.files} />
          </>
        }
        aside={
          <DocAside title={td.about}>
            {orders.length > 0 && (
              <DocAsideSection title={td.fromOrders(orders.length)}>
                <FactRows
                  rows={orders.map((order) => [
                    formatDate(order.order_date, locale),
                    <span key={order.id} className="font-mono">
                      {order.number}
                    </span>,
                  ])}
                />
              </DocAsideSection>
            )}
            <DocAsideSection title={td.receiving}>
              <FactRows
                rows={[
                  [t.fields.warehouse, warehouse?.name ?? "—"],
                  [td.receivedAt, date],
                  [td.receivedBy, <SoonValue key="by" hint={t.soon.noField} />],
                ]}
              />
            </DocAsideSection>
            <DocAsideSection title={td.delivery}>
              <FactRows
                rows={[
                  [td.deliveryNote, <SoonValue key="note" hint={t.soon.noField} />],
                  [td.vehicle, <SoonValue key="vehicle" hint={t.soon.noField} />],
                ]}
              />
            </DocAsideSection>
          </DocAside>
        }
        after={
          <SoonCard title={t.activity.title} note={t.soon.activity}>
            {receipt.created_at && (
              <p className="mt-1 text-xs text-zinc-500 dark:text-zinc-400">
                {td.createdOn(formatDate(receipt.created_at, locale))}
              </p>
            )}
          </SoonCard>
        }
      />

      <ConfirmDialog
        open={cancelling}
        onClose={() => setCancelling(false)}
        title={td.cancelTitle(receipt.number)}
        description={td.cancelBody}
        confirmLabel={td.cancel}
        onConfirm={cancel}
      />
    </>
  );
}
