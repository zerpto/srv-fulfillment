import { ListBulletIcon, ShoppingCartIcon } from "@heroicons/react/20/solid";
import {
  type Column,
  DataTable,
  DocCard,
  DocFooter,
  EmptyState,
  lineTable,
  SegmentedControl,
} from "@zerpto/ui";
import clsx from "clsx";
import { useState } from "react";
import type { GoodsReceipt, GoodsReceiptLine, Item, PurchaseOrder } from "../api/types";
import { useHost } from "../host";
import { formatDate } from "../lib/dates";
import { formatAmount, formatQuantity, parseQuantity } from "../lib/decimal";
import { orderLinesById, valueOf } from "../lib/order-value";
import { outstandingAfter, receivedBefore, receivedNow } from "../lib/receipt-progress";
import { ItemCell, matchesQuery, staticList, TABLE_BODY, TableSearchBar } from "./line-table";
import { Dash } from "./soon";

/** One receipt line, with what is known of its order line and item. */
type LineRow = {
  line: GoodsReceiptLine;
  order: PurchaseOrder | undefined;
  name: string;
  item: Item | undefined;
  ordered: string | undefined;
  /** `undefined` when the order or its receipts could not be read. */
  before: bigint | undefined;
  outstanding: bigint | undefined;
  /** At the order's price, before tax. */
  amount: bigint | undefined;
};

/** A table row: one line, or every line of one item. */
type Row = { no: number; key: string; parts: LineRow[] };

type GroupBy = "order" | "item";

const muted = "text-zinc-600 dark:text-zinc-300";

/**
 * What arrived, line by line, against its order: ordered, received before, this receipt, what is
 * still to come and what it is worth at the order's price. A receipt that covers several orders
 * shows a table per order under its heading and subtotal, or one row per item with its orders in
 * their own column.
 */
export function ReceiptLines({
  receipt,
  orders,
  items,
  posted,
}: {
  receipt: GoodsReceipt;
  orders: PurchaseOrder[];
  items: Map<string, Item>;
  /** The posted receipts of the orders; `undefined` when they could not be read. */
  posted: GoodsReceipt[] | undefined;
}) {
  const { t, locale } = useHost();
  const td = t.receipt;
  const [groupBy, setGroupBy] = useState<GroupBy>("order");
  const [query, setQuery] = useState("");
  const orderCount = receipt.purchase_order_ids.length;
  const multi = orders.length > 1;
  const currency = orders[0]?.currency ?? "IDR";

  // A cancelled receipt brought nothing, so it has no place in the order's progress.
  const before = posted && receipt.status !== "cancelled" && receivedBefore(receipt, posted);
  const now = receivedNow(receipt);
  const orderLines = orderLinesById(orders);
  const lines: LineRow[] = receipt.lines.map((line) => {
    const found = orderLines.get(line.po_line_id);
    const item = found?.line.item ?? items.get(line.item_id);
    const earlier = before && found ? (before.get(line.po_line_id) ?? 0n) : undefined;
    return {
      line,
      order: found?.order,
      item,
      name: item?.name ?? found?.line.description ?? t.fields.unknownItem,
      ordered: found?.line.quantity,
      before: earlier,
      outstanding:
        found && earlier !== undefined
          ? outstandingAfter(found.line.quantity, earlier, now.get(line.po_line_id) ?? 0n)
          : undefined,
      amount: valueOf([{ orderLineId: line.po_line_id, quantity: line.quantity }], orders)?.amount,
    };
  });

  const returned = lines.some((row) => (parseQuantity(row.line.returned_quantity) ?? 0n) > 0n);
  const quantity = (value: string | bigint) => formatQuantity(value, locale);
  const withUnit = (row: LineRow, value: string) =>
    `${quantity(value)}${row.item?.unit ? ` ${row.item.unit}` : ""}`;
  const matches = (row: LineRow) => matchesQuery(query, row.name, row.item?.sku, row.order?.number);

  /** One value per order line of a row, one line high each, so the columns line up. */
  const stack = (row: Row, cell: (part: LineRow) => React.ReactNode, end = true) =>
    row.parts.length === 1 ? (
      cell(row.parts[0])
    ) : (
      <div className="space-y-0.5">
        {row.parts.map((part) => (
          <div
            key={part.line.id}
            className={clsx("flex h-5 items-center whitespace-nowrap", end && "justify-end")}
          >
            {cell(part)}
          </div>
        ))}
      </div>
    );

  const columns = (byItem: boolean): Column<Row>[] => [
    {
      id: "no",
      header: "#",
      narrow: true,
      cell: (row) => <span className="text-zinc-400 tabular-nums">{row.no}</span>,
    },
    {
      id: "item",
      header: td.item,
      cell: (row) => <ItemCell name={row.parts[0].name} code={row.parts[0].item?.sku} />,
    },
    {
      id: "code",
      header: td.code,
      hideBelow: "xl",
      cell: (row) => (
        <span className="font-mono text-[11px] text-zinc-500 dark:text-zinc-400">
          {row.parts[0].item?.sku ?? "—"}
        </span>
      ),
    },
    ...(byItem
      ? [
          {
            id: "order",
            header: td.order,
            cell: (row) =>
              stack(
                row,
                (part) => <span className="font-mono">{part.order?.number ?? "—"}</span>,
                false,
              ),
          } satisfies Column<Row>,
        ]
      : []),
    {
      id: "ordered",
      header: td.ordered,
      align: "right",
      hideBelow: "md",
      cell: (row) => (
        <span className={muted}>
          {stack(row, (part) => (part.ordered === undefined ? "—" : withUnit(part, part.ordered)))}
        </span>
      ),
    },
    {
      id: "before",
      header: td.receivedBefore,
      align: "right",
      hideBelow: "md",
      cell: (row) => (
        <span className={muted}>
          {stack(row, (part) => (part.before ? quantity(part.before) : "—"))}
        </span>
      ),
    },
    {
      id: "now",
      header: td.thisReceipt,
      align: "right",
      cell: (row) =>
        stack(row, (part) => (
          <span className={lineTable.chip}>{withUnit(part, part.line.quantity)}</span>
        )),
    },
    {
      id: "outstanding",
      header: td.outstanding,
      align: "right",
      hideBelow: "sm",
      cell: (row) =>
        stack(row, (part) =>
          part.outstanding === undefined ? (
            "—"
          ) : part.outstanding === 0n ? (
            <span className="text-accent-700 dark:text-accent-400">{td.complete}</span>
          ) : (
            <span className="font-medium text-zinc-900 dark:text-white">
              {quantity(part.outstanding)}
            </span>
          ),
        ),
    },
    ...(returned
      ? [
          {
            id: "returned",
            header: td.returned,
            align: "right",
            hideBelow: "sm",
            cell: (row) => stack(row, (part) => quantity(part.line.returned_quantity ?? "0")),
          } satisfies Column<Row>,
        ]
      : []),
    {
      id: "amount",
      header: td.amount(currency),
      align: "right",
      cell: (row) => (
        <span className="font-medium text-zinc-900 dark:text-white">
          {stack(row, (part) =>
            part.amount === undefined ? <Dash /> : formatAmount(part.amount, locale),
          )}
        </span>
      ),
    },
  ];

  // Numbered as on the receipt, so a search never renumbers the lines.
  const numbered: Row[] = lines.map((row, i) => ({ no: i + 1, key: row.line.id, parts: [row] }));
  // A line without an item stands on its own.
  const itemKey = (row: LineRow) => row.line.item_id ?? row.line.id;
  const byItem: Row[] = [...new Set(lines.map(itemKey))].map((key, i) => ({
    no: i + 1,
    key,
    parts: lines.filter((row) => itemKey(row) === key),
  }));

  const table = (
    rows: Row[],
    grouped: boolean,
    extra?: Partial<Parameters<typeof DataTable<Row>>[0]>,
  ) => (
    <DataTable
      list={staticList(rows.filter((row) => row.parts.some(matches)))}
      columns={columns(grouped)}
      rowKey={(row) => row.key}
      rowClassName={grouped ? () => "align-top" : undefined}
      empty={<EmptyState icon={ListBulletIcon} title={td.noLines} />}
      filtered={query.trim() !== ""}
      {...extra}
    />
  );
  const searchable = {
    isSearchable: true,
    searchValue: query,
    onSearchChange: setQuery,
    searchPlaceholder: td.search,
    searchLabel: td.search,
  };

  /** The value of one order's lines on this receipt. */
  const subtotal = (order: PurchaseOrder) => {
    const value = valueOf(
      lines
        .filter((row) => row.order === order)
        .map((row) => ({ orderLineId: row.line.po_line_id, quantity: row.line.quantity })),
      orders,
    );
    return value ? formatAmount(value.amount, locale) : "—";
  };
  const total = valueOf(
    receipt.lines.map((line) => ({ orderLineId: line.po_line_id, quantity: line.quantity })),
    orders,
  );

  /** A table per order under its heading; lines of an order that could not be read come last. */
  const orderGroups = () => {
    const groups = [...orders, undefined]
      .map((order) => ({
        order,
        rows: numbered.filter((row) => row.parts[0].order === order && matches(row.parts[0])),
        count: numbered.filter((row) => row.parts[0].order === order).length,
      }))
      .filter((group) => group.rows.length > 0);
    return (
      <>
        <TableSearchBar value={query} onChange={setQuery} placeholder={td.search} />
        {groups.length === 0
          ? table([], false)
          : groups.map(({ order, rows, count }) => (
              <div key={order?.id ?? "other"}>
                {table(rows, false, {
                  toolbar: order ? (
                    <>
                      <span className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-0.5 text-zinc-500 dark:text-zinc-400">
                        <ShoppingCartIcon aria-hidden="true" className="size-4 shrink-0" />
                        <span className="font-mono font-semibold text-zinc-900 dark:text-white">
                          {order.number}
                        </span>
                        <span className="text-xs">
                          {td.orderGroup(formatDate(order.order_date, locale), count)}
                        </span>
                      </span>
                      <span className="shrink-0 text-[13px] font-semibold text-zinc-900 tabular-nums dark:text-white">
                        {subtotal(order)}
                      </span>
                    </>
                  ) : undefined,
                })}
              </div>
            ))}
      </>
    );
  };

  const money = (amount: bigint) => `${currency} ${formatAmount(amount, locale)}`;

  return (
    <DocCard
      title={td.items}
      subtitle={
        orderCount > 1
          ? td.linesFromOrders(receipt.lines.length, orderCount)
          : t.fields.lines(receipt.lines.length)
      }
      actions={
        multi && (
          <SegmentedControl<GroupBy>
            size="sm"
            label={td.groupBy}
            value={groupBy}
            onChange={setGroupBy}
            options={[
              { value: "order", label: td.groupByOrder },
              { value: "item", label: td.groupByItem },
            ]}
          />
        )
      }
      bodyClassName={TABLE_BODY}
    >
      {!multi
        ? table(numbered, false, searchable)
        : groupBy === "item"
          ? table(byItem, true, searchable)
          : orderGroups()}
      <DocFooter
        notesTitle={td.warehouseNotes}
        notes={[t.soon.noField]}
        totals={[
          ...(multi
            ? orders.map((order) => ({ label: order.number, value: subtotal(order), mono: true }))
            : []),
          {
            label: td.totalValue,
            value: total ? money(total.amount) : "—",
            emphasis: "grand" as const,
          },
        ]}
        totalsNote={td.beforeTax}
      />
    </DocCard>
  );
}
