import type { GoodsReceipt, GoodsReceiptLine, PurchaseOrder } from "../api/types";
import { parseQuantity, sumQuantities } from "./decimal";

/** What stayed of a receipt line: received less returned. Scaled as `parseQuantity` scales. */
const kept = (line: GoodsReceiptLine) =>
  sumQuantities([line.quantity]) - sumQuantities([line.returned_quantity ?? "0"]);

/** What these receipts brought in, by order line id. */
export function arrivedBy(receipts: GoodsReceipt[]) {
  const byLine = new Map<string, bigint>();
  for (const receipt of receipts) {
    for (const line of receipt.lines) {
      byLine.set(line.po_line_id, (byLine.get(line.po_line_id) ?? 0n) + kept(line));
    }
  }
  return byLine;
}

/** The order receipts were taken in: received date, then when they were entered. */
const sortKey = (receipt: GoodsReceipt) =>
  `${receipt.received_date}/${receipt.created_at ?? ""}/${receipt.number}`;

export function byReceiptOrder(a: GoodsReceipt, b: GoodsReceipt) {
  return sortKey(a).localeCompare(sortKey(b));
}

/**
 * What had arrived on each order line before `receipt`. A posted receipt counts the posted ones
 * received before it; a draft counts every posted one, as posting it would add to all of them.
 */
export function receivedBefore(receipt: GoodsReceipt, posted: GoodsReceipt[]) {
  return arrivedBy(
    posted.filter(
      (other) =>
        other.id !== receipt.id &&
        (receipt.status !== "posted" || byReceiptOrder(other, receipt) < 0),
    ),
  );
}

/** What is still to come on an order line after `before` and this receipt's `now`. */
export function outstandingAfter(ordered: string, before: bigint, now: bigint): bigint {
  const left = (parseQuantity(ordered) ?? 0n) - before - now;
  return left > 0n ? left : 0n;
}

/** What `receipt` itself brings in, by order line id. */
export const receivedNow = (receipt: GoodsReceipt) => arrivedBy([receipt]);

/**
 * How far the posted receipts have got on these orders. Lines without an item (services) are never
 * received, so they do not count.
 */
export function receivingState(orders: PurchaseOrder[], posted: GoodsReceipt[]) {
  if (posted.length === 0) return "open" as const;
  const arrived = arrivedBy(posted);
  const complete = orders.every((order) =>
    order.lines.every(
      (line) =>
        line.item_id === null ||
        outstandingAfter(line.quantity, arrived.get(line.id) ?? 0n, 0n) === 0n,
    ),
  );
  return complete ? ("done" as const) : ("partial" as const);
}
