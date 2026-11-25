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
  LockedSourceList,
  RichPicker,
  SelectField,
  type SourceItem,
  SourcePicker,
  TableTotals,
  TextField,
} from "@zerpto/ui";
import { useMemo, useState } from "react";
import {
  useItems,
  useOpenOrders,
  useOrder,
  useParty,
  usePurchaseOrders,
  useVendorReceipts,
  useVendors,
  useWarehouses,
} from "../api/lookups";
import { type GoodsReceipt, OPEN_ORDER_STATUSES, type PurchaseOrder } from "../api/types";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import { usePost } from "../api/use-post";
import { useHost } from "../host";
import { formatDate, today } from "../lib/dates";
import {
  formatAmount,
  formatMoney,
  formatQuantity,
  parseQuantity,
  quantityText,
  sumQuantities,
} from "../lib/decimal";
import { setFlash } from "../lib/flash";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { valueOf } from "../lib/order-value";
import { arrivedBy, outstandingAfter } from "../lib/receipt-progress";
import { paths } from "../router";
import { ReceiptFlow } from "./receipt-flow";
import { TABLE_BODY } from "./line-table";
import { PageError, PageSkeleton } from "./page-states";
import { VendorLine } from "./party-lines";
import { usePartyOptions } from "./picker-options";
import { SoonCard, SoonTextArea, SoonTextField } from "./soon";
import { SourceBlocked } from "./source-blocked";
import { PostStatusBadge } from "./status-badges";

type OrderLine = PurchaseOrder["lines"][number];

type Line = {
  line: OrderLine;
  order: PurchaseOrder;
  before: bigint;
  /** Still to come: the most that can be received. */
  max: bigint;
  qty: string;
};

/**
 * A new goods receipt, or (with `receipt`) the same page editing a draft: pick the vendor, then its
 * open orders, and type what arrived. "Save draft" keeps it; "Post receipt" saves it and then posts
 * it. Files cannot be added yet.
 *
 * With `presetOrder` (`?order=`) the order is the source and is locked: the vendor comes from it,
 * and the flow bar shows this receipt as the pending step. An existing draft shows its vendor and
 * orders as read-only lines.
 */
export function ReceiptForm({
  receipt,
  presetOrder = "",
}: {
  /** Edits this draft instead of creating a receipt: saved with PATCH. */
  receipt?: GoodsReceipt;
  /** The order the page's address names (`?order=`); its vendor is resolved from it. */
  presetOrder?: string;
}) {
  const { t, locale, navigate } = useHost();
  const tf = t.receiptForm;
  const td = t.receipt;
  const client = useClient();
  const errorMessage = useErrorMessage();
  const { post } = usePost("receipt");

  const [chosenVendor, setChosenVendor] = useState(receipt?.vendor_id ?? "");
  const [orderIds, setOrderIds] = useState<string[]>(
    receipt ? receipt.purchase_order_ids : presetOrder ? [presetOrder] : [],
  );
  const [typed, setTyped] = useState<Record<string, string>>({});
  const [date, setDate] = useState(receipt ? receipt.received_date : today);
  const [warehouse, setWarehouse] = useState(receipt?.warehouse_id ?? "");
  const [key, setKey] = useState(newIdempotencyKey);
  const [saving, setSaving] = useState<"draft" | "post" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [showErrors, setShowErrors] = useState(false);
  const lockedOrder = !receipt && Boolean(presetOrder);

  // A preset order arrives without a vendor: it is read from the order.
  const preset = useOrder("purchasing", !receipt && presetOrder ? presetOrder : undefined, true);
  const vendorId = chosenVendor || preset.data?.vendor_id || "";

  const vendors = useVendors();
  const vendor = useParty("vendors", vendorId || undefined);
  const warehouses = useWarehouses();
  const items = useItems();
  const open = useOpenOrders("purchasing", vendorId || undefined, Boolean(vendorId));
  // The draft's own orders, which may no longer count as open.
  const own = usePurchaseOrders(receipt?.purchase_order_ids ?? []);
  const posted = useVendorReceipts(vendorId || undefined);

  const orders = useMemo(() => {
    const byId = new Map<string, PurchaseOrder>();
    const known = [...open.rows, ...(own.data ?? []), ...(preset.data ? [preset.data] : [])];
    for (const order of known) {
      if (order.vendor_id === vendorId) byId.set(order.id, order);
    }
    return byId;
  }, [open.rows, own.data, preset.data, vendorId]);
  const arrived = useMemo(() => arrivedBy(posted.data ?? []), [posted.data]);
  const saved = useMemo(
    () =>
      new Map(
        receipt?.lines.map((line) => [
          line.po_line_id,
          quantityText(parseQuantity(line.quantity) ?? 0n),
        ]),
      ),
    [receipt],
  );

  const leftOn = (line: OrderLine) =>
    outstandingAfter(line.quantity, arrived.get(line.id) ?? 0n, 0n);
  const unitsLeft = (order: PurchaseOrder) =>
    order.lines.reduce((sum, line) => (line.item_id ? sum + leftOn(line) : sum), 0n);

  // What has arrived must be known before any line is offered.
  const lines: Line[] = (posted.data ? orderIds : []).flatMap((orderId) => {
    const order = orders.get(orderId);
    if (!order) return [];
    const onDraft = receipt?.purchase_order_ids.includes(orderId);
    return order.lines.flatMap((line) => {
      const max = leftOn(line);
      if (!line.item_id || (max === 0n && !saved.has(line.id))) return [];
      return [
        {
          line,
          order,
          before: arrived.get(line.id) ?? 0n,
          max,
          qty: typed[line.id] ?? (onDraft ? (saved.get(line.id) ?? "") : quantityText(max)),
        },
      ];
    });
  });

  const problemOf = (row: Line) => {
    if (row.qty.trim() === "") return undefined;
    const value = parseQuantity(row.qty);
    if (value === null) return t.form.quantityInvalid;
    return value > row.max ? tf.overOutstanding : undefined;
  };
  const amountIn = (row: Line) => parseQuantity(row.qty) ?? 0n;
  const entered = lines.filter((row) => amountIn(row) > 0n);
  const units = lines.reduce((sum, row) => sum + amountIn(row), 0n);
  const stillToCome = lines.reduce((sum, row) => {
    const left = row.max - amountIn(row);
    return left > 0n ? sum + left : sum;
  }, 0n);
  const currency = lines[0]?.order.currency ?? "IDR";
  const total = valueOf(
    entered.map((row) => ({ orderLineId: row.line.id, quantity: amountIn(row) })),
    [...orders.values()],
  );
  const totalText =
    entered.length === 0
      ? `${currency} 0`
      : total
        ? `${total.currency} ${formatAmount(total.amount, locale)}`
        : "—";

  // The first item's own warehouse, when it has one that is still active.
  const warehouseOptions = (warehouses.data ?? []).map((row) => ({
    value: row.id,
    label: `${row.name} (${row.code})`,
  }));
  const firstItem = lines[0] ? items.byId.get(lines[0].line.item_id ?? "") : undefined;
  const warehouseId =
    warehouse ||
    warehouseOptions.find((option) => option.value === firstItem?.default_warehouse_id)?.value ||
    "";

  // A chosen order that could not be read would silently drop its lines on saving.
  const missingOrder = orderIds.some((id) => !orders.has(id));
  const valid =
    !missingOrder &&
    Boolean(vendorId) &&
    entered.length > 0 &&
    lines.every((row) => !problemOf(row)) &&
    Boolean(warehouseId) &&
    Boolean(date);

  async function save(thenPost: boolean) {
    setShowErrors(true);
    if (!valid || saving) return;
    setSaving(thenPost ? "post" : "draft");
    setError(null);
    const body = {
      vendor_id: vendorId,
      warehouse_id: warehouseId,
      received_date: date,
      lines: entered.map((row) => ({
        po_line_id: row.line.id,
        quantity: quantityText(amountIn(row)),
      })),
    };
    const result = receipt
      ? await client.updateReceipt(receipt.id, body)
      : await client.createReceipt(body, key);
    if (!result.ok) {
      setSaving(null);
      if (!receipt && shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      setError(receipt && result.status === 409 ? t.errors.notDraft : errorMessage(result));
      return;
    }
    const { id, number } = result.data;
    if (thenPost) {
      const done = await post(id);
      setFlash(done.ok ? td.posted(number) : `${td.postFailed(number)} ${done.message}`);
    } else {
      setFlash(receipt ? td.updated(number) : td.created(number));
    }
    // Replaces the form, so "back" returns to where it was opened from (the order, for `?order=`).
    navigate(paths.receipt(id), { replace: true });
  }

  const setAll = (all: boolean) =>
    setTyped((current) => ({
      ...current,
      ...Object.fromEntries(
        lines.map((row) => [row.line.id, all ? quantityText(row.max) : ""] as const),
      ),
    }));

  const number = (value: string | bigint) => formatQuantity(value, locale);
  const plain = (content: React.ReactNode) => <span className="block px-3 py-2">{content}</span>;
  const columns: EditableColumn<Line>[] = [
    {
      id: "item",
      header: td.item,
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
      header: td.code,
      cell: ({ row }) =>
        plain(
          <span className="font-mono text-[11px]">
            {items.byId.get(row.line.item_id ?? "")?.sku ?? "—"}
          </span>,
        ),
    },
    {
      id: "order",
      header: td.order,
      cell: ({ row }) => plain(<span className="font-mono">{row.order.number}</span>),
    },
    {
      id: "ordered",
      header: td.ordered,
      align: "right",
      cell: ({ row }) => plain(number(row.line.quantity)),
    },
    {
      id: "before",
      header: td.receivedBefore,
      align: "right",
      cell: ({ row }) => plain(number(row.before)),
    },
    {
      id: "max",
      header: td.outstanding,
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
          placeholder="0"
          label={tf.now}
          disabled={saving !== null}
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
    {
      id: "price",
      header: tf.unitPrice(currency),
      align: "right",
      cell: ({ row }) => {
        const price = parseQuantity(row.line.unit_price);
        return plain(price === null ? "—" : formatAmount(price, locale));
      },
    },
    {
      id: "value",
      header: tf.value(currency),
      align: "right",
      cell: ({ row }) => {
        const value = valueOf([{ orderLineId: row.line.id, quantity: amountIn(row) }], [row.order]);
        return plain(
          <span className="font-medium text-zinc-900 dark:text-white">
            {value ? formatAmount(value.amount, locale) : "—"}
          </span>,
        );
      },
    },
  ];

  const sourceOptions = [...orders.values()]
    .filter((order) => orderIds.includes(order.id) || unitsLeft(order) > 0n)
    .map((order) => ({
      id: order.id,
      number: order.number,
      meta: tf.orderMeta(formatDate(order.order_date, locale), number(unitsLeft(order))),
      value: formatMoney(order.total, order.currency, locale),
      checked: orderIds.includes(order.id),
      locked: lockedOrder && order.id === presetOrder,
    }));

  // What an existing draft takes from each of its orders, when it covers several.
  const draftSources: SourceItem[] = (receipt?.purchase_order_ids ?? []).flatMap((orderId) => {
    const order = orders.get(orderId);
    if (!order) return [];
    const mine = receipt?.lines.filter((line) =>
      order.lines.some((orderLine) => orderLine.id === line.po_line_id),
    );
    const part = valueOf(
      (mine ?? []).map((line) => ({ orderLineId: line.po_line_id, quantity: line.quantity })),
      [order],
    );
    return [
      {
        id: order.id,
        number: order.number,
        meta: formatDate(order.order_date, locale),
        value: formatMoney(order.total, order.currency, locale),
        taken:
          (receipt?.purchase_order_ids.length ?? 0) > 1 && part
            ? tf.takes(
                number(sumQuantities((mine ?? []).map((line) => line.quantity))),
                `${part.currency} ${formatAmount(part.amount, locale)}`,
              )
            : undefined,
      },
    ];
  });

  const vendorOptions = usePartyOptions(vendors.data, "vendor");
  const ordersPending = Boolean(vendorId) && (open.isPending || posted.isPending);
  const lookupsFailed =
    open.isError ||
    posted.isError ||
    warehouses.isError ||
    items.isError ||
    vendors.isError ||
    (Boolean(vendorId) && missingOrder && !open.isPending && !own.isPending);

  // A locked order must be read before the form says anything about it. An order that is unknown
  // or forbidden is explained below; any other failure can be retried.
  if (lockedOrder) {
    const status = preset.error?.status;
    const failed =
      preset.isError && status !== 403 && status !== 404 ? preset : posted.isError ? posted : null;
    if (failed) return <PageError error={failed.error} onRetry={() => failed.refetch()} />;
    if (preset.isPending || posted.isPending) return <PageSkeleton />;
  }

  // The page's address names an order that cannot start a receipt.
  const presetOrderData = preset.data;
  const blocked = !lockedOrder
    ? null
    : preset.isError
      ? tf.blockedUnknown
      : presetOrderData &&
          (!OPEN_ORDER_STATUSES.purchasing.includes(presetOrderData.status) ||
            (posted.data && unitsLeft(presetOrderData) === 0n))
        ? tf.blockedNotOpen
        : null;
  if (blocked) {
    return (
      <SourceBlocked
        title={tf.blockedTitle(presetOrderData?.number ?? t.stages.purchaseOrder)}
        message={blocked}
        href={presetOrderData ? paths.receiptsOf(presetOrder) : paths.receipts}
      />
    );
  }

  const flowOrders = receipt
    ? receipt.purchase_order_ids.flatMap((orderId) => orders.get(orderId) ?? [])
    : presetOrderData
      ? [presetOrderData]
      : [];

  return (
    <form noValidate onSubmit={(event) => event.preventDefault()}>
      <DocumentPage
        icon={TruckIcon}
        kind={t.stages.goodsReceipt}
        title={receipt ? receipt.number : tf.newTitle}
        pills={<PostStatusBadge status="draft" />}
        action={
          <Button onClick={() => save(true)} loading={saving === "post"} disabled={saving !== null}>
            <CheckIcon aria-hidden="true" className="size-4" />
            {tf.post}
          </Button>
        }
        tools={
          <>
            <Button
              variant="secondary"
              onClick={() => save(false)}
              loading={saving === "draft"}
              disabled={saving !== null}
            >
              {tf.saveDraft}
            </Button>
            <Button
              variant="ghost"
              onClick={() => navigate(receipt ? paths.receipt(receipt.id) : paths.receipts)}
              disabled={saving !== null}
            >
              {t.common.cancel}
            </Button>
          </>
        }
        flow={
          receipt ? (
            <ReceiptFlow receipt={receipt} orders={flowOrders} posted={posted.data} />
          ) : lockedOrder ? (
            <ReceiptFlow pending orders={flowOrders} posted={posted.data} />
          ) : undefined
        }
        party={
          <div className="flex flex-col gap-3">
            {!receipt && !lockedOrder && (
              <RichPicker
                label={t.party.vendor}
                size="lg"
                autoFocus
                value={vendorId}
                onChange={(id) => {
                  setChosenVendor(id);
                  setOrderIds([]);
                }}
                options={vendorOptions}
                placeholder={tf.vendorPlaceholder}
                emptyText={tf.noVendors}
                error={showErrors && !vendorId ? t.form.vendorRequired : undefined}
                disabled={saving !== null}
              />
            )}
            {vendorId && <VendorLine vendor={vendor.data} failure={vendor.error} />}
            {receipt ? (
              draftSources.length > 0 && (
                <LockedSourceList label={tf.orders} items={draftSources} hint={tf.editLockedHint} />
              )
            ) : (
              <SourcePicker
                label={tf.orders}
                empty={!vendorId ? tf.pickVendor : ordersPending ? t.common.loading : tf.noOrders}
                selectLabel={tf.selectOrder}
                options={sourceOptions}
                lockedHint={tf.lockedHint}
                onToggle={(id, checked) =>
                  setOrderIds(
                    checked ? [...orderIds, id] : orderIds.filter((other) => other !== id),
                  )
                }
              />
            )}
          </div>
        }
        figures={
          <>
            <DocFigure label={td.receivedValue} value={totalText} note={td.beforeTax} />
            <DocFigure
              label={td.quantity}
              value={t.fields.units(number(units))}
              note={t.fields.lines(entered.length)}
            />
            <DocFigure
              label={tf.stillToCome}
              value={t.fields.units(number(stillToCome))}
              note={tf.afterThis}
            />
          </>
        }
        main={
          <>
            {lookupsFailed && <Alert tone="info">{t.form.lookupFailed}</Alert>}
            {error && <Alert>{error}</Alert>}
            <DocCard
              title={td.items}
              subtitle={lines.length ? t.fields.lines(lines.length) : tf.pickOrder}
              actions={
                lines.length > 0 && (
                  <>
                    <Button variant="ghost" size="sm" onClick={() => setAll(false)}>
                      {tf.clear}
                    </Button>
                    <Button variant="secondary" size="sm" onClick={() => setAll(true)}>
                      {tf.receiveAll}
                    </Button>
                  </>
                )
              }
              bodyClassName={TABLE_BODY}
            >
              <EditableTable
                columns={columns}
                rows={lines}
                rowKey={(row) => row.line.id}
                frozenWidth="18rem"
                error={showErrors && entered.length === 0 ? tf.nothing : undefined}
                footer={
                  <TableTotals rows={[{ label: td.totalValue, value: totalText, strong: true }]} />
                }
              />
            </DocCard>
            <SoonTextArea label={td.warehouseNotes} hint={t.soon.noField} />
            <SoonCard title={t.files.title} note={t.soon.files} />
          </>
        }
        aside={
          <DocAside title={tf.details}>
            <DocAsideSection title={td.receiving}>
              <div className="flex flex-col gap-3">
                <SelectField
                  label={t.fields.warehouse}
                  value={warehouseId || undefined}
                  placeholder={t.common.choose}
                  onChange={setWarehouse}
                  options={warehouseOptions}
                  error={showErrors && !warehouseId ? t.form.warehouseRequired : undefined}
                  disabled={saving !== null}
                />
                <TextField
                  label={td.receivedOn}
                  type="date"
                  value={date}
                  onChange={(event) => setDate(event.target.value)}
                  error={showErrors && !date ? t.form.dateRequired : undefined}
                  disabled={saving !== null}
                />
                <SoonTextField label={tf.time} type="time" hint={t.soon.noField} />
                <SoonTextField label={td.receivedBy} hint={t.soon.noField} />
              </div>
            </DocAsideSection>
            <DocAsideSection title={td.delivery}>
              <div className="flex flex-col gap-3">
                <SoonTextField label={tf.deliveryNoteNo} hint={t.soon.noField} />
                <SoonTextField label={td.vehicle} hint={t.soon.noField} />
              </div>
            </DocAsideSection>
          </DocAside>
        }
      />
    </form>
  );
}
