import { useOrder } from "../api/lookups";
import type { OrderKind } from "../api/types";

/**
 * The number of a purchase or sales order, read from the order service (shared between rows that
 * name the same order). Plain text: the order screens belong to another extension, and this one
 * does not link to their routes.
 */
export function OrderNumber({ kind, id }: { kind: OrderKind; id: string }) {
  const order = useOrder(kind, id);
  if (order.data) return <span>{order.data.number}</span>;
  if (order.isError) return <span className="text-zinc-500 dark:text-zinc-400">—</span>;
  return (
    <span className="inline-block h-3.5 w-20 animate-pulse rounded bg-zinc-200 align-middle dark:bg-white/10" />
  );
}

/** A receipt can cover several purchase orders; a delivery is always against one sales order. */
export function OrderNumbers({ kind, ids }: { kind: OrderKind; ids: string[] }) {
  return (
    <>
      {ids.map((id, index) => (
        <span key={id}>
          {index > 0 && ", "}
          <OrderNumber kind={kind} id={id} />
        </span>
      ))}
    </>
  );
}
