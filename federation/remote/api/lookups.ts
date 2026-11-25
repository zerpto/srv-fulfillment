import { useMemo } from "react";
import type { Client } from "./client";
import { shared } from "./in-flight";
import type { ApiResult } from "./result";
import {
  type Delivery,
  type DeliveryFilters,
  type GoodsReceipt,
  type Item,
  type MenuEntry,
  OPEN_ORDER_STATUSES,
  type OrderKind,
  type Party,
  type PurchaseOrder,
  type ReceiptFilters,
  type SalesOrder,
  type Warehouse,
} from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/**
 * One goods receipt; idle without an id. `include` embeds other services' records, which makes the
 * read fail with them (`503`): it is then read again on its own, and the page looks up the rest.
 */
export function useReceipt(id: string | undefined, include?: string) {
  const client = useClient();
  return useRemote(
    async (signal) => {
      const result = await client.receipt(id ?? "", include, signal);
      if (result.ok || !include || result.status !== 503) return result;
      return client.receipt(id ?? "", undefined, signal);
    },
    `receipt/${id ?? ""}/${include ?? ""}`,
    Boolean(id),
  );
}

/**
 * The posted receipts of these purchase orders, each once. Fails as a whole when one order's list
 * cannot be read: a partial list would understate what has arrived.
 */
export function useOrderReceipts(orderIds: string[]) {
  const client = useClient();
  return useRemote<GoodsReceipt[]>(
    async (signal) => {
      const results = await Promise.all(orderIds.map((id) => client.orderReceipts(id, signal)));
      const byId = new Map<string, GoodsReceipt>();
      for (const result of results) {
        if (!result.ok) return result;
        for (const receipt of result.data) byId.set(receipt.id, receipt);
      }
      return { ok: true, data: [...byId.values()] };
    },
    `order-receipts/${orderIds.join(",")}`,
    orderIds.length > 0,
  );
}

/** These purchase orders, by id. One that cannot be read (no permission, down) is left out. */
export function usePurchaseOrders(ids: string[]) {
  const client = useClient();
  return useRemote<PurchaseOrder[]>(
    async () => {
      const results = await Promise.all(ids.map((id) => cachedOrder(client, "purchasing", id)));
      return {
        ok: true,
        data: results.flatMap((result) => (result.ok ? [result.data as PurchaseOrder] : [])),
      };
    },
    `purchase-orders/${ids.join(",")}`,
    ids.length > 0,
  );
}

/** One warehouse; idle without an id. */
export function useWarehouse(id: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.warehouse(id ?? "", signal),
    `warehouse/${id ?? ""}`,
    Boolean(id),
  );
}

/** The posted receipts of one vendor: what has arrived on its orders. Idle without a vendor. */
export function useVendorReceipts(vendorId: string | undefined) {
  const client = useClient();
  return useRemote<GoodsReceipt[]>(
    (signal) => client.vendorReceipts(vendorId ?? "", signal),
    `vendor-receipts/${vendorId ?? ""}`,
    Boolean(vendorId),
  );
}

/** The posted deliveries of one sales order: what has left on it. Idle without an order. */
export function useOrderDeliveries(salesOrderId: string | undefined) {
  const client = useClient();
  return useRemote<Delivery[]>(
    (signal) => client.orderDeliveries(salesOrderId ?? "", signal),
    `order-deliveries/${salesOrderId ?? ""}`,
    Boolean(salesOrderId),
  );
}

/** How many receipts match, for a filter's count. `undefined` while unknown. */
export function useReceiptCount(filters: ReceiptFilters) {
  const client = useClient();
  return useRemote(
    (signal) => client.countReceipts(filters, signal),
    `count-receipts/${JSON.stringify(filters)}`,
  ).data;
}

/** How many deliveries match, for a filter's count. `undefined` while unknown. */
export function useDeliveryCount(filters: DeliveryFilters) {
  const client = useClient();
  return useRemote(
    (signal) => client.countDeliveries(filters, signal),
    `count-deliveries/${JSON.stringify(filters)}`,
  ).data;
}

/** How many open orders a vendor or customer has; `undefined` when it cannot be read. */
export function useOpenOrderCount(kind: OrderKind, partyId: string) {
  const open = useOpenOrders(kind, partyId);
  return open.isPending || open.isError ? undefined : open.rows.length;
}

/** The active vendors, for a picker and for names in the receipts list. */
export function useVendors(enabled = true) {
  const client = useClient();
  return useRemote((signal) => client.vendors(signal), "vendors", enabled);
}

/** The active customers, for the delivery form's picker. */
export function useCustomers(enabled = true) {
  const client = useClient();
  return useRemote((signal) => client.customers(signal), "customers", enabled);
}

/** Vendors and customers read once per page view: many rows of a list name the same one. */
const partyCache = new Map<string, Promise<ApiResult<Party>>>();

function cachedParty(client: Client, kind: "vendors" | "customers", id: string) {
  const key = `${kind}/${id}`;
  let pending = partyCache.get(key);
  if (!pending) {
    pending = client.party(kind, id).then((result) => {
      // A failure is not kept: the next row or page asks again.
      if (!result.ok) partyCache.delete(key);
      return result;
    });
    partyCache.set(key, pending);
  }
  return pending;
}

/** One vendor or customer (shared between the rows that name it); idle without an id. */
export function useParty(kind: "vendors" | "customers", id: string | undefined) {
  const client = useClient();
  return useRemote(
    () => cachedParty(client, kind, id ?? ""),
    `party/${kind}/${id ?? ""}`,
    Boolean(id),
  );
}

/** The names of these vendors or customers, by id. One that cannot be read is left out. */
export function usePartyNames(kind: "vendors" | "customers", ids: string[]) {
  const client = useClient();
  const wanted = [...new Set(ids)].sort();
  const query = useRemote<[string, string][]>(
    async () => {
      const results = await Promise.all(wanted.map((id) => cachedParty(client, kind, id)));
      return {
        ok: true,
        data: results.flatMap((result): [string, string][] =>
          result.ok ? [[result.data.id, result.data.name]] : [],
        ),
      };
    },
    `party-names/${kind}/${wanted.join(",")}`,
    wanted.length > 0,
  );
  return new Map(query.data ?? []);
}

/** The active warehouses, and their names by id. */
export function useWarehouses() {
  const client = useClient();
  const query = useRemote((signal) => client.warehouses(signal), "warehouses");
  const byId = useMemo(
    () => new Map<string, Warehouse>((query.data ?? []).map((row) => [row.id, row])),
    [query.data],
  );
  return { ...query, byId };
}

/** The items, by id: names for the lines, and each item's default warehouse. */
export function useItems() {
  const client = useClient();
  const query = useRemote((signal) => client.items(signal), "items");
  const byId = useMemo(
    () => new Map<string, Item>((query.data ?? []).map((row) => [row.id, row])),
    [query.data],
  );
  return { ...query, byId };
}

type OrderOf<K extends OrderKind> = K extends "purchasing" ? PurchaseOrder : SalesOrder;

/**
 * The orders that can still take a receipt (approved, partially received purchase orders) or a
 * delivery (confirmed, partially delivered sales orders): one call per status, first 100 each.
 */
export function useOpenOrders<K extends OrderKind>(kind: K, partyId?: string, enabled = true) {
  const client = useClient();
  const [first, second] = OPEN_ORDER_STATUSES[kind];
  const a = useRemote(
    (signal) => client.orders(kind, first, partyId, signal),
    `orders/${kind}/${first}/${partyId ?? ""}`,
    enabled,
  );
  const b = useRemote(
    (signal) => client.orders(kind, second, partyId, signal),
    `orders/${kind}/${second}/${partyId ?? ""}`,
    enabled,
  );
  const rows = useMemo(
    () => [...(a.data ?? []), ...(b.data ?? [])] as OrderOf<K>[],
    [a.data, b.data],
  );
  return {
    rows,
    isPending: a.isPending || b.isPending,
    isError: a.isError || b.isError,
    error: a.error ?? b.error,
    refetch: () => {
      a.refetch();
      b.refetch();
    },
  };
}

/** Orders read once per page view: many rows of a list name the same order. */
const orderCache = new Map<string, Promise<ApiResult<PurchaseOrder | SalesOrder>>>();

function cachedOrder(client: Client, kind: OrderKind, id: string) {
  const key = `${kind}/${id}`;
  let pending = orderCache.get(key);
  if (!pending) {
    pending = client.order(kind, id).then((result) => {
      // A failure is not kept: the next row or page asks again.
      if (!result.ok) orderCache.delete(key);
      return result;
    });
    orderCache.set(key, pending);
  }
  return pending;
}

/**
 * One purchase or sales order (shared between the rows that name it); idle without an id. A form
 * that acts on the order's status and lines passes `fresh`: the order may have changed on its own
 * screens since it was last read here.
 */
export function useOrder<K extends OrderKind>(kind: K, id: string | undefined, fresh = false) {
  const client = useClient();
  return useRemote(
    () => {
      if (fresh) orderCache.delete(`${kind}/${id ?? ""}`);
      return cachedOrder(client, kind, id ?? "") as Promise<ApiResult<OrderOf<K>>>;
    },
    `order/${kind}/${id ?? ""}`,
    Boolean(id),
  );
}

/** The order extension's menu entries, whose routes its order pages live under. */
const ORDER_MENU_KEYS: Record<OrderKind, string> = {
  purchasing: "zerpto.order.purchase-orders",
  sales: "zerpto.order.sales-orders",
};

/** Another extension's menu entry; `undefined` while unknown, unreadable or absent. */
export function useMenuEntry(key: string | undefined): MenuEntry | undefined {
  const client = useClient();
  const menu = useRemote(() => shared("menu", () => client.menu()), "menu", Boolean(key)).data;
  if (!menu) return undefined;
  return [...menu.items, ...menu.groups.flatMap((group) => group.items)].find(
    (item) => item.key === key,
  );
}

/**
 * Where an order's own page is: `<route>/<id>`, with `route` from the order extension's menu
 * entry (a convention between the extensions, not part of the IAM contract). `undefined` while the
 * menu loads, when it cannot be read, or when it has no such entry (the extension is not enabled,
 * or the user may not read the orders).
 */
export function useOrderHref(kind: OrderKind): (id: string) => string | undefined {
  const entry = useMenuEntry(ORDER_MENU_KEYS[kind]);
  return (id) => (entry ? `${entry.route}/${encodeURIComponent(id)}` : undefined);
}

/** Deliveries seen in a list or returned by a call, by id. Lives as long as the page. */
const deliveryCache = new Map<string, Delivery>();

export function rememberDeliveries(rows: Delivery[]) {
  for (const row of rows) deliveryCache.set(row.id, row);
}

/** How far the detail page looks through the list for a delivery it has not seen. */
const SCAN_PAGES = 20;

/**
 * One delivery. The API has no `GET /v1/sales/deliveries/{id}`, so it comes from what the list
 * already loaded, or else from paging through `GET /v1/sales/deliveries` until it is found.
 * Answers `404` when it is not there.
 */
export function useDelivery(id: string) {
  const client = useClient();
  return useRemote<Delivery>(async (signal) => {
    const known = deliveryCache.get(id);
    if (known) return { ok: true, data: known };
    for (let page = 1; page <= SCAN_PAGES; page += 1) {
      const result = await client.deliveries({ sort: "-created_at" }, page, 100, signal);
      if (!result.ok) return result;
      rememberDeliveries(result.data.data);
      const found = result.data.data.find((row) => row.id === id);
      if (found) return { ok: true, data: found };
      if (page >= result.data.meta.pagination.total_pages) break;
    }
    return { ok: false, code: "api_error", status: 404, message: "" };
  }, `delivery/${id}`);
}
