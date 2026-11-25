import { CheckIcon, TruckIcon } from "@heroicons/react/20/solid";
import {
  Alert,
  Button,
  DocAside,
  DocAsideSection,
  DocCard,
  DocFigure,
  DocumentPage,
  type EditableColumn,
  EditableTable,
  LockedSource,
  RichPicker,
  SelectField,
  TextField,
} from "@zerpto/ui";
import { useState } from "react";
import {
  rememberDeliveries,
  useCustomers,
  useItems,
  useOpenOrders,
  useOrder,
  useOrderDeliveries,
  useParty,
  useWarehouses,
} from "../api/lookups";
import { type Delivery, OPEN_ORDER_STATUSES, type SalesOrder } from "../api/types";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import { useHost } from "../host";
import { formatDate, today } from "../lib/dates";
import {
  formatAmount,
  formatMoney,
  formatQuantity,
  parseQuantity,
  quantityText,
  remaining,
  sumQuantities,
} from "../lib/decimal";
import { setFlash } from "../lib/flash";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { valueOf } from "../lib/order-value";
import { paths } from "../router";
import { TABLE_BODY } from "./line-table";
import { DeliveryFlow } from "./delivery-flow";
import { PageError, PageSkeleton } from "./page-states";
import { CustomerLine } from "./party-lines";
import { usePartyOptions, useSalesOrderOptions } from "./picker-options";
import { SoonButton, SoonTextArea, SoonTextField } from "./soon";
import { SourceBlocked } from "./source-blocked";
import { PostStatusBadge } from "./status-badges";

type Line = {
  line: SalesOrder["lines"][number];
  /** Still to be delivered: the most that can go now. */
  max: bigint;
  qty: string;
};

/**
 * A new delivery against one sales order: pick the customer, then one of its orders that can still
 * be delivered; the order fills the lines and only the quantity of each is typed. With
 * `presetOrder` (`?order=`) the order is the locked source and the customer comes from it. With
 * `delivery`, the page shows that draft the same way, with the customer and order read only;
 * saving is off, as the API cannot change a delivery.
 */
export function DeliveryForm({
  delivery,
  presetOrder = "",
}: {
  delivery?: Delivery;
  presetOrder?: string;
}) {
  const { t, locale, navigate } = useHost();
  const tf = t.deliveryForm;
  const client = useClient();
  const errorMessage = useErrorMessage();
  const editing = Boolean(delivery);

  const [orderId, setOrderId] = useState(delivery?.sales_order_id ?? presetOrder);
  const [typed, setTyped] = useState<Record<string, string>>({});
  const [date, setDate] = useState(delivery ? delivery.delivery_date : today);
  const [warehouse, setWarehouse] = useState(delivery?.warehouse_id ?? "");
  const [key, setKey] = useState(newIdempotencyKey);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [showErrors, setShowErrors] = useState(false);
  const locked = editing || pending;

  const [chosenCustomer, setChosenCustomer] = useState("");
  const lockedOrder = !editing && Boolean(presetOrder);

  const order = useOrder("sales", orderId || undefined, !editing);
  const customerId = chosenCustomer || order.data?.customer_id || "";
  const open = useOpenOrders("sales", customerId || undefined, !editing && Boolean(customerId));
  const posted = useOrderDeliveries(orderId || undefined);
  const customer = useParty("customers", customerId || undefined);
  const customers = useCustomers(!editing && !lockedOrder);
  const customerOptions = usePartyOptions(customers.data, "customer");
  const warehouses = useWarehouses();
  const items = useItems();

  // The chosen order may no longer be open (preset, or the draft's own).
  const choices = open.rows.filter((row) => row.customer_id === customerId);
  if (order.data && !choices.some((row) => row.id === order.data?.id)) choices.push(order.data);
  const orderOptions = useSalesOrderOptions(choices);

  const saved = new Map(
    delivery?.lines.map((line) => [
      line.so_line_id,
      quantityText(parseQuantity(line.quantity) ?? 0n),
    ]),
  );
  const gone = (posted.data ?? [])
    .filter((other) => other.id !== delivery?.id)
    .flatMap((other) => other.lines);
  // What has left must be known before any line is offered.
  const lines: Line[] = (posted.data && order.data ? order.data.lines : []).flatMap((line) => {
    if (!line.item_id) return [];
    const delivered = sumQuantities(
      gone.filter((other) => other.so_line_id === line.id).map((other) => other.quantity),
    );
    const max = remaining(line.quantity, quantityText(delivered));
    if (max === 0n && !saved.has(line.id)) return [];
    return [
      {
        line,
        max,
        qty: typed[line.id] ?? (delivery ? (saved.get(line.id) ?? "0") : quantityText(max)),
      },
    ];
  });

  const amountIn = (row: Line) => parseQuantity(row.qty) ?? 0n;
  const problemOf = (row: Line) => {
    if (row.qty.trim() === "") return undefined;
    const value = parseQuantity(row.qty);
    if (value === null) return t.form.quantityInvalid;
    return value > row.max ? tf.aboveRemaining(formatQuantity(row.max, locale)) : undefined;
  };
  const entered = lines.filter((row) => amountIn(row) > 0n);
  const units = lines.reduce((sum, row) => sum + amountIn(row), 0n);
  const left = lines.reduce((sum, row) => {
    const rest = row.max - amountIn(row);
    return rest > 0n ? sum + rest : sum;
  }, 0n);
  const currency = order.data?.currency ?? "IDR";
  const value = valueOf(
    entered.map((row) => ({ orderLineId: row.line.id, quantity: amountIn(row) })),
    order.data ? [order.data] : [],
  );

  const warehouseOptions = (warehouses.data ?? []).map((row) => ({
    value: row.id,
    label: `${row.name} (${row.code})`,
  }));
  const firstItem = lines[0] ? items.byId.get(lines[0].line.item_id ?? "") : undefined;
  const warehouseId =
    warehouse ||
    warehouseOptions.find((option) => option.value === firstItem?.default_warehouse_id)?.value ||
    "";
  const early = Boolean(date && order.data && date < order.data.order_date);
  const valid =
    Boolean(orderId) &&
    entered.length > 0 &&
    lines.every((row) => !problemOf(row)) &&
    Boolean(warehouseId) &&
    Boolean(date) &&
    !early;

  async function create() {
    setShowErrors(true);
    if (editing || !valid || pending) return;
    setPending(true);
    setError(null);
    const result = await client.createDelivery(
      {
        sales_order_id: orderId,
        warehouse_id: warehouseId,
        delivery_date: date,
        lines: entered.map((row) => ({
          so_line_id: row.line.id,
          quantity: quantityText(amountIn(row)),
        })),
      },
      key,
    );
    if (!result.ok) {
      setPending(false);
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      setError(errorMessage(result));
      return;
    }
    rememberDeliveries([result.data]);
    setFlash(t.delivery.created(result.data.number));
    // Replaces the form, so "back" returns to where it was opened from (the order, for `?order=`).
    navigate(paths.delivery(result.data.id), { replace: true });
  }

  const number = (quantity: string | bigint) => formatQuantity(quantity, locale);
  const plain = (content: React.ReactNode) => <span className="block px-3 py-2">{content}</span>;
  const columns: EditableColumn<Line>[] = [
    {
      id: "item",
      header: tf.item,
      frozen: true,
      cell: ({ row }) => {
        const name = items.byId.get(row.line.item_id ?? "")?.name ?? row.line.description;
        return (
          <span className="block truncate py-2 pr-3" title={name}>
            <span className="font-medium text-zinc-900 dark:text-white">{name}</span>
          </span>
        );
      },
    },
    {
      id: "code",
      header: tf.code,
      cell: ({ row }) =>
        plain(
          <span className="font-mono text-[11px]">
            {items.byId.get(row.line.item_id ?? "")?.sku ?? "—"}
          </span>,
        ),
    },
    {
      id: "ordered",
      header: tf.ordered,
      align: "right",
      cell: ({ row }) => plain(number(row.line.quantity)),
    },
    {
      id: "max",
      header: tf.remaining,
      align: "right",
      cell: ({ row }) => plain(number(row.max)),
    },
    {
      id: "qty",
      header: tf.now,
      align: "right",
      className: "w-32",
      cell: ({ row }) => (
        <TextField
          seamless
          align="right"
          inputMode="decimal"
          label={tf.now}
          disabled={locked}
          value={row.qty}
          onChange={(event) =>
            setTyped((current) => ({ ...current, [row.line.id]: event.target.value }))
          }
          error={showErrors ? problemOf(row) : undefined}
        />
      ),
    },
    {
      id: "unit",
      header: tf.unit,
      cell: ({ row }) => plain(items.byId.get(row.line.item_id ?? "")?.unit ?? "—"),
    },
  ];

  const lookupsFailed =
    open.isError || order.isError || posted.isError || warehouses.isError || items.isError;
  // A locked order must be read before the form says anything about it. An order that is unknown
  // or forbidden is explained below; any other failure can be retried.
  if (lockedOrder) {
    const status = order.error?.status;
    const failed =
      order.isError && status !== 403 && status !== 404
        ? order
        : order.data && posted.isError
          ? posted
          : null;
    if (failed) return <PageError error={failed.error} onRetry={() => failed.refetch()} />;
    if (order.isPending || (order.data && posted.isPending)) return <PageSkeleton />;
  }
  const blocked = !lockedOrder
    ? null
    : order.isError
      ? tf.blockedUnknown
      : order.data &&
          (!OPEN_ORDER_STATUSES.sales.includes(order.data.status) ||
            (posted.data && lines.length === 0))
        ? tf.blockedNotOpen
        : null;
  if (blocked) {
    return (
      <SourceBlocked
        title={tf.blockedTitle(order.data?.number ?? t.stages.salesOrder)}
        message={blocked}
        href={order.data ? paths.deliveriesOf(presetOrder) : paths.deliveries}
      />
    );
  }
  const noStocked = order.data && order.data.lines.every((line) => !line.item_id);

  return (
    <form noValidate onSubmit={(event) => event.preventDefault()}>
      <DocumentPage
        icon={TruckIcon}
        kind={t.stages.delivery}
        title={delivery ? delivery.number : tf.newTitle}
        pills={<PostStatusBadge status="draft" />}
        action={
          editing ? (
            <SoonButton variant="primary" icon={CheckIcon} hint={t.soon.saveDelivery}>
              {tf.save}
            </SoonButton>
          ) : (
            <Button onClick={create} loading={pending} disabled={pending}>
              <CheckIcon aria-hidden="true" className="size-4" />
              {tf.create}
            </Button>
          )
        }
        tools={
          <Button
            variant="ghost"
            onClick={() => navigate(delivery ? paths.delivery(delivery.id) : paths.deliveries)}
            disabled={pending}
          >
            {t.common.cancel}
          </Button>
        }
        flow={
          delivery ? (
            <DeliveryFlow delivery={delivery} order={order.data} posted={posted.data} />
          ) : lockedOrder ? (
            <DeliveryFlow pending order={order.data} posted={posted.data} />
          ) : undefined
        }
        party={
          <div className="flex flex-col gap-3">
            {!editing && !lockedOrder && (
              <RichPicker
                label={t.party.customer}
                size="lg"
                autoFocus
                value={customerId}
                onChange={(id) => {
                  setChosenCustomer(id);
                  setOrderId("");
                  setTyped({});
                }}
                options={customerOptions}
                placeholder={tf.customerPlaceholder}
                emptyText={tf.noCustomers}
                error={showErrors && !customerId ? tf.customerRequired : undefined}
                disabled={pending}
              />
            )}
            {customerId && (
              <CustomerLine
                customer={customer.data}
                failure={order.error ?? customer.error}
                currency={currency}
              />
            )}
            {editing || lockedOrder ? (
              order.data && (
                <LockedSource
                  label={tf.salesOrder}
                  number={order.data.number}
                  meta={formatDate(order.data.order_date, locale)}
                  value={formatMoney(order.data.total, order.data.currency, locale)}
                  hint={editing ? tf.editLockedHint : tf.lockedHint}
                />
              )
            ) : (
              <RichPicker
                label={tf.salesOrder}
                size="md"
                value={orderId}
                onChange={(id) => {
                  setOrderId(id);
                  setTyped({});
                }}
                options={orderOptions}
                placeholder={tf.orderPlaceholder}
                emptyText={!customerId ? tf.pickCustomer : tf.noOpenOrders}
                error={showErrors && customerId && !orderId ? tf.orderRequired : undefined}
                disabled={pending || !customerId}
              />
            )}
          </div>
        }
        figures={
          <>
            <DocFigure
              label={tf.unitsNow}
              value={number(units)}
              note={t.fields.lines(entered.length)}
            />
            <DocFigure label={tf.leftAfter} value={number(left)} note={tf.leftAfterNote} />
            <DocFigure
              label={tf.goodsValue}
              value={
                entered.length === 0
                  ? `${currency} 0`
                  : value
                    ? `${value.currency} ${formatAmount(value.amount, locale)}`
                    : "—"
              }
              note={tf.beforeTax}
            />
            <DocFigure
              label={tf.expectedDelivery}
              value={order.data?.delivery_date ? formatDate(order.data.delivery_date, locale) : "—"}
              note={order.data?.number}
            />
          </>
        }
        main={
          <>
            {editing && <Alert tone="info">{tf.saveUnavailable}</Alert>}
            {lookupsFailed && <Alert tone="info">{t.form.lookupFailed}</Alert>}
            {noStocked && <Alert tone="info">{t.form.noStockedLines}</Alert>}
            {error && <Alert>{error}</Alert>}
            <DocCard
              title={tf.items}
              subtitle={lines.length ? t.fields.lines(lines.length) : tf.pickSource}
              bodyClassName={TABLE_BODY}
            >
              <EditableTable
                columns={columns}
                rows={lines}
                rowKey={(row) => row.line.id}
                frozenWidth="18rem"
                error={showErrors && orderId && entered.length === 0 ? tf.nothing : undefined}
              />
            </DocCard>
            <SoonTextArea label={tf.notes} hint={t.soon.noField} />
          </>
        }
        aside={
          <DocAside title={tf.details}>
            <DocAsideSection title={tf.shipment}>
              <div className="flex flex-col gap-3">
                <TextField
                  label={tf.deliveryDate}
                  type="date"
                  value={date}
                  onChange={(event) => setDate(event.target.value)}
                  error={
                    early
                      ? tf.dateBeforeSource
                      : showErrors && !date
                        ? t.form.dateRequired
                        : undefined
                  }
                  disabled={locked}
                />
                <SelectField
                  label={t.fields.warehouse}
                  value={warehouseId || undefined}
                  placeholder={t.common.choose}
                  onChange={setWarehouse}
                  options={warehouseOptions}
                  error={showErrors && !warehouseId ? t.form.warehouseRequired : undefined}
                  disabled={locked}
                />
                <SoonTextField label={tf.courier} hint={t.soon.noField} />
                <SoonTextField label={tf.tracking} hint={t.soon.noField} />
                <SoonTextField label={tf.recipient} hint={t.soon.noField} />
              </div>
            </DocAsideSection>
          </DocAside>
        }
      />
    </form>
  );
}
