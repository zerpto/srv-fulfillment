import {
  ArrowDownTrayIcon,
  CheckIcon,
  DocumentPlusIcon,
  ListBulletIcon,
  PencilSquareIcon,
  TruckIcon,
} from "@heroicons/react/20/solid";
import {
  Alert,
  Button,
  type Column,
  CopyButton,
  DataTable,
  DocAside,
  DocAsideSection,
  DocCard,
  DocFigure,
  DocFooter,
  DocumentPage,
  EmptyState,
  FactRows,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import { useDeliveryBilling } from "../api/billing";
import { useItems, useOrder, useOrderDeliveries, useParty, useWarehouse } from "../api/lookups";
import type { Delivery } from "../api/types";
import { usePost } from "../api/use-post";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatAmount, formatQuantity, parseQuantity, sumQuantities } from "../lib/decimal";
import { orderLinesById, valueOf } from "../lib/order-value";
import { access } from "../permissions";
import { paths } from "../router";
import { DeliveryFlow } from "./delivery-flow";
import { ItemCell, matchesQuery, staticList, TABLE_BODY } from "./line-table";
import { Notice } from "./notice";
import { addressText, CustomerLine } from "./party-lines";
import { PostStatusBadge } from "./status-badges";
import { Dash, SoonButton, SoonCard, SoonFigure, SoonValue } from "./soon";

type LineRow = {
  no: number;
  id: string;
  name: string;
  sku: string | undefined;
  unit: string | undefined;
  quantity: string;
  price: bigint | null;
  amount: bigint | undefined;
};

/**
 * A delivery as a document: header with the customer and the next step, figures and flow; the
 * lines with their totals; the facts beside them. Read only. Amounts are the sales order's.
 */
export function DeliveryView({
  delivery,
  notice,
  onNotice,
  reload,
}: {
  delivery: Delivery;
  /** Left by an action on this page; kept by the caller, as a reload remounts the view. */
  notice: string | null;
  onNotice: (message: string | null) => void;
  reload: () => void;
}) {
  const { t, permissions, locale } = useHost();
  const td = t.delivery;
  const { manage } = access(permissions, "sales");
  const { post, busy } = usePost("delivery");
  const [problem, setProblem] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const items = useItems();
  const warehouse = useWarehouse(delivery.warehouse_id).data;
  const order = useOrder("sales", delivery.sales_order_id);
  const customer = useParty("customers", order.data?.customer_id);
  const posted = useOrderDeliveries(delivery.sales_order_id).data;
  const billing = useDeliveryBilling(delivery);
  const invoices = billing.docs?.map((doc) => doc.number).join(", ");

  const draft = delivery.status === "draft";
  const date = formatDate(delivery.delivery_date, locale);
  const units = formatQuantity(sumQuantities(delivery.lines.map((line) => line.quantity)), locale);
  const orders = order.data ? [order.data] : [];
  const parts = delivery.lines.map((line) => ({
    orderLineId: line.so_line_id,
    quantity: line.quantity,
  }));
  const subtotal = valueOf(parts, orders);
  const tax = valueOf(parts, orders, "line_tax");
  const currency = order.data?.currency ?? "IDR";
  const money = (amount: bigint | undefined) =>
    amount === undefined ? "—" : `${currency} ${formatAmount(amount, locale)}`;
  const total = subtotal && tax ? subtotal.amount + tax.amount : undefined;
  const address = addressText(customer.data?.address);
  const days = customer.data?.payment_terms_days;

  const orderLines = orderLinesById(orders);
  const rows: LineRow[] = delivery.lines.map((line, index) => {
    const found = orderLines.get(line.so_line_id)?.line;
    const item = items.byId.get(line.item_id);
    return {
      no: index + 1,
      id: line.id,
      name: item?.name ?? found?.description ?? t.fields.unknownItem,
      sku: item?.sku,
      unit: item?.unit ?? undefined,
      quantity: line.quantity,
      price: parseQuantity(found?.unit_price),
      amount: valueOf([{ orderLineId: line.so_line_id, quantity: line.quantity }], orders)?.amount,
    };
  });

  const columns: Column<LineRow>[] = [
    {
      id: "item",
      header: td.item,
      frozen: true,
      cell: (row) => <ItemCell no={row.no} name={row.name} code={row.sku} />,
    },
    {
      id: "code",
      header: td.code,
      hideBelow: "xl",
      cell: (row) => (
        <span className="font-mono text-[11px] text-zinc-500 dark:text-zinc-400">
          {row.sku ?? "—"}
        </span>
      ),
    },
    {
      id: "order",
      header: td.salesOrder,
      hideBelow: "lg",
      cell: () => <span className="font-mono">{order.data?.number ?? "—"}</span>,
    },
    {
      id: "qty",
      header: td.qty,
      align: "right",
      cell: (row) => (
        <>
          <span className="text-zinc-900 dark:text-white">
            {formatQuantity(row.quantity, locale)}
          </span>{" "}
          <span className="text-zinc-500 dark:text-zinc-400">{row.unit}</span>
        </>
      ),
    },
    {
      id: "price",
      header: td.unitPrice(currency),
      align: "right",
      hideBelow: "md",
      cell: (row) => (row.price === null ? <Dash /> : formatAmount(row.price, locale)),
    },
    {
      id: "amount",
      header: td.amount(currency),
      align: "right",
      cell: (row) =>
        row.amount === undefined ? (
          <Dash />
        ) : (
          <span className="font-medium text-zinc-900 dark:text-white">
            {formatAmount(row.amount, locale)}
          </span>
        ),
    },
  ];

  async function postDelivery() {
    setProblem(null);
    const result = await post(delivery.id);
    if (!result.ok) return setProblem(result.message);
    onNotice(td.posted(delivery.number));
    reload();
  }

  return (
    <DocumentPage
      icon={TruckIcon}
      kind={t.stages.delivery}
      title={delivery.number}
      pills={<PostStatusBadge status={delivery.status} />}
      action={
        draft ? (
          manage ? (
            <Button loading={busy === delivery.id} onClick={postDelivery}>
              <CheckIcon aria-hidden="true" className="size-4" />
              {td.post}
            </Button>
          ) : undefined
        ) : delivery.status === "posted" && billing.createRoute ? (
          <TextLink
            href={`${billing.createRoute}?${new URLSearchParams({
              order: delivery.sales_order_id,
              delivery: delivery.id,
            })}`}
            variant="primary"
          >
            <DocumentPlusIcon aria-hidden="true" className="size-4" />
            {td.createInvoice}
          </TextLink>
        ) : undefined
      }
      tools={
        <>
          {draft && manage && (
            <TextLink href={paths.editDelivery(delivery.id)} variant="secondary">
              <PencilSquareIcon aria-hidden="true" className="size-4" />
              {t.common.edit}
            </TextLink>
          )}
          <SoonButton icon={ArrowDownTrayIcon} hint={t.soon.downloadPdf}>
            {td.downloadPdf}
          </SoonButton>
        </>
      }
      onPrint={() => window.print()}
      party={
        <CustomerLine
          customer={customer.data}
          failure={order.error ?? customer.error}
          currency={currency}
          full
        />
      }
      figures={
        <>
          <DocFigure
            label={td.deliveredValue}
            value={total === undefined ? <Dash /> : money(total)}
            note={t.fields.items(delivery.lines.length)}
          />
          <DocFigure label={td.units} value={units} note={warehouse?.name} />
          {invoices === undefined ? (
            <SoonFigure label={td.invoice} hint={t.soon.otherService} />
          ) : (
            <DocFigure
              label={td.invoice}
              value={invoices || "—"}
              note={invoices ? undefined : td.notInvoicedYet}
            />
          )}
          <DocFigure label={td.deliveredOn} value={date} />
        </>
      }
      flow={<DeliveryFlow delivery={delivery} order={order.data} posted={posted} />}
      main={
        <>
          <Notice message={notice} onDismiss={() => onNotice(null)} />
          {problem && <Alert>{problem}</Alert>}
          <DocCard
            title={td.items}
            subtitle={t.fields.items(delivery.lines.length)}
            bodyClassName={TABLE_BODY}
          >
            <DataTable
              list={staticList(rows.filter((row) => matchesQuery(query, row.name, row.sku)))}
              columns={columns}
              rowKey={(row) => row.id}
              empty={<EmptyState icon={ListBulletIcon} title={td.noLines} />}
              filtered={query.trim() !== ""}
              isSearchable
              searchValue={query}
              onSearchChange={setQuery}
              searchPlaceholder={td.search}
              searchLabel={td.search}
            />
            <DocFooter
              notesTitle={td.notes}
              notes={[t.soon.noField]}
              totals={[
                { label: td.subtotal, value: money(subtotal?.amount) },
                { label: td.tax, value: money(tax?.amount) },
                { label: td.total, value: money(total), emphasis: "grand" },
              ]}
              totalsNote={td.atOrderPrice}
            />
          </DocCard>
        </>
      }
      aside={
        <DocAside title={td.about}>
          <DocAsideSection title={td.dates}>
            <FactRows rows={[[td.date, date]]} />
          </DocAsideSection>
          <DocAsideSection title={td.commercial}>
            <FactRows
              rows={[
                [td.paymentTerms, typeof days === "number" ? t.fields.days(days) : "—"],
                [td.currency, order.data?.currency ?? "—"],
                [td.salesperson, <SoonValue key="salesperson" hint={t.soon.noFigure} />],
              ]}
            />
          </DocAsideSection>
          <DocAsideSection title={td.shipping}>
            <FactRows
              rows={[
                [t.fields.warehouse, warehouse?.name ?? "—"],
                [t.deliveryForm.courier, <SoonValue key="courier" hint={t.soon.noField} />],
                [td.tracking, <SoonValue key="tracking" hint={t.soon.noField} />],
                [td.recipient, <SoonValue key="recipient" hint={t.soon.noField} />],
              ]}
            />
          </DocAsideSection>
          {customer.data && address && (
            <DocAsideSection title={td.shipTo} actions={<CopyButton value={address} />}>
              <p className="text-sm font-semibold text-zinc-900 dark:text-white">
                {customer.data.name}
              </p>
              <p className="mt-0.5 text-sm text-zinc-600 dark:text-zinc-300">{address}</p>
            </DocAsideSection>
          )}
          <DocAsideSection title={td.linked}>
            <FactRows
              rows={[
                [
                  t.stages.salesOrder,
                  <span key="order" className="font-mono">
                    {order.data?.number ?? "—"}
                  </span>,
                ],
                [
                  t.stages.invoice,
                  invoices === undefined ? (
                    <SoonValue key="invoice" hint={t.soon.otherService} />
                  ) : (
                    <span key="invoice" className="font-mono">
                      {invoices || "—"}
                    </span>
                  ),
                ],
              ]}
            />
          </DocAsideSection>
        </DocAside>
      }
      after={<SoonCard title={t.activity.title} note={t.soon.activity} />}
    />
  );
}
