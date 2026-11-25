/**
 * What goods are worth at their order's price. No document of this service carries an amount, so
 * it is the order line's `line_subtotal` shared out by quantity, which is the unit cost the service
 * books a receipt at. A line or order that cannot be read gives `null`, never a guess.
 */
import type { PurchaseOrder, SalesOrder } from "../api/types";
import { parseQuantity, proportion } from "./decimal";

type Order = PurchaseOrder | SalesOrder;

export type Value = { amount: bigint; currency: string };

/** The order lines of these orders, by id, each with its order. */
export function orderLinesById<O extends Order>(orders: O[]) {
  return new Map(
    orders.flatMap((order) =>
      order.lines.map((line) => [line.id, { order, line: line as O["lines"][number] }] as const),
    ),
  );
}

/**
 * The value before tax (or, with `line_tax`, the tax) of these quantities of order lines; `null`
 * when any of them is unknown or the orders are in different currencies.
 */
export function valueOf(
  parts: { orderLineId: string; quantity: string | bigint }[],
  orders: Order[],
  field: "line_subtotal" | "line_tax" = "line_subtotal",
): Value | null {
  const lines = orderLinesById(orders);
  let amount = 0n;
  let currency: string | undefined;
  for (const part of parts) {
    const found = lines.get(part.orderLineId);
    if (!found) return null;
    const quantity =
      typeof part.quantity === "bigint" ? part.quantity : (parseQuantity(part.quantity) ?? 0n);
    const share = proportion(found.line[field], quantity, found.line.quantity);
    if (share === null || (currency && currency !== found.order.currency)) return null;
    currency = found.order.currency;
    amount += share;
  }
  return currency ? { amount, currency } : null;
}
