import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import { type ApiResult, type Listed, send } from "./result";
import type {
  BillingDoc,
  BillingKind,
  Delivery,
  DeliveryFilters,
  DeliveryInput,
  GoodsReceipt,
  GoodsReceiptInput,
  GoodsReceiptUpdate,
  Item,
  Menu,
  OrderKind,
  Pagination,
  Party,
  Payment,
  PurchaseOrder,
  ReceiptFilters,
  SalesOrder,
  Warehouse,
} from "./types";

const RECEIPTS = "/v1/purchasing/receipts";
const DELIVERIES = "/v1/sales/deliveries";
const JSON_HEADERS = { "Content-Type": "application/json" };

/** What a full detail page embeds, so it needs no call per vendor, warehouse or order. */
export const RECEIPT_INCLUDE = "vendor,warehouse,purchase_orders,purchase_orders.items";

type Page<T> = Listed<T, { pagination: Pagination }>;

function ordersPath(kind: OrderKind) {
  return kind === "purchasing" ? "/v1/purchasing/orders" : "/v1/sales/orders";
}

function dateRange(query: URLSearchParams, from?: string, to?: string) {
  if (from) query.set("created_after", `${from}T00:00:00Z`);
  if (to) query.set("created_before", `${to}T23:59:59Z`);
}

/**
 * The calls of the fulfillment screens, over the host's `apiFetch` (which adds and renews the
 * access token: this code never sees it). Typed by hand from the spec; to be replaced by
 * `@zerpto/sdk`. Reads of other services go to their public REST endpoints, never to their data.
 */
export function createClient(apiFetch: ExtensionApiFetch) {
  async function unwrap<T>(result: Promise<ApiResult<{ data: T }>>): Promise<ApiResult<T>> {
    const done = await result;
    return done.ok ? { ok: true, data: done.data.data } : done;
  }

  function post<T>(path: string, idempotencyKey: string, body?: unknown) {
    return unwrap<T>(
      send(apiFetch, path, {
        method: "POST",
        headers:
          body === undefined
            ? { "Idempotency-Key": idempotencyKey }
            : { ...JSON_HEADERS, "Idempotency-Key": idempotencyKey },
        body: body === undefined ? undefined : JSON.stringify(body),
      }),
    );
  }

  /** Every record of a list, 100 at a time. */
  async function everyPage<T>(
    path: string,
    params: Record<string, string>,
    signal?: AbortSignal,
  ): Promise<ApiResult<T[]>> {
    const all: T[] = [];
    for (let page = 1; ; page += 1) {
      const query = new URLSearchParams({ ...params, page: String(page), per_page: "100" });
      const result = await send<Page<T>>(apiFetch, `${path}?${query}`, { signal });
      if (!result.ok) return result;
      all.push(...result.data.data);
      const { total_pages } = result.data.meta.pagination;
      if (result.data.data.length === 0 || page >= total_pages) return { ok: true, data: all };
    }
  }

  const receipt = (id: string) => `${RECEIPTS}/${encodeURIComponent(id)}`;

  return {
    /** GET /v1/purchasing/receipts: one page. */
    receipts(
      filters: ReceiptFilters,
      page: number,
      perPage: number,
      signal?: AbortSignal,
    ): Promise<ApiResult<Page<GoodsReceipt>>> {
      const query = new URLSearchParams({
        page: String(page),
        per_page: String(perPage),
        sort: filters.sort,
      });
      if (filters.status) query.set("status", filters.status);
      if (filters.billingStatus) query.set("billing_status", filters.billingStatus);
      if (filters.vendorId) query.set("vendor_id", filters.vendorId);
      if (filters.purchaseOrderId) query.set("purchase_order_id", filters.purchaseOrderId);
      dateRange(query, filters.from, filters.to);
      return send(apiFetch, `${RECEIPTS}?${query}`, { signal });
    },

    /** GET /v1/purchasing/receipts/{id}, with `include` for the detail page. */
    receipt(id: string, include?: string, signal?: AbortSignal): Promise<ApiResult<GoodsReceipt>> {
      const query = include ? `?${new URLSearchParams({ include })}` : "";
      return unwrap(send(apiFetch, `${receipt(id)}${query}`, { signal }));
    },

    /** GET /v1/purchasing/receipts: every posted receipt of one purchase order, page by page. */
    orderReceipts(
      purchaseOrderId: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<GoodsReceipt[]>> {
      return everyPage<GoodsReceipt>(
        RECEIPTS,
        { purchase_order_id: purchaseOrderId, status: "posted", sort: "created_at" },
        signal,
      );
    },

    /** GET /v1/purchasing/receipts: how many match (`meta.pagination.total_items`). */
    async countReceipts(filters: ReceiptFilters, signal?: AbortSignal): Promise<ApiResult<number>> {
      const result = await this.receipts(filters, 1, 1, signal);
      return result.ok ? { ok: true, data: result.data.meta.pagination.total_items } : result;
    },

    /** GET /v1/purchasing/receipts: every posted receipt of one vendor, page by page. */
    vendorReceipts(vendorId: string, signal?: AbortSignal): Promise<ApiResult<GoodsReceipt[]>> {
      return everyPage<GoodsReceipt>(
        RECEIPTS,
        { vendor_id: vendorId, status: "posted", sort: "created_at" },
        signal,
      );
    },

    /** POST /v1/purchasing/receipts. A retry with the same key returns the first result. */
    createReceipt(body: GoodsReceiptInput, idempotencyKey: string) {
      return post<GoodsReceipt>(RECEIPTS, idempotencyKey, body);
    },

    /** PATCH /v1/purchasing/receipts/{id}: a draft only. */
    updateReceipt(id: string, body: GoodsReceiptUpdate): Promise<ApiResult<GoodsReceipt>> {
      return unwrap(
        send(apiFetch, receipt(id), {
          method: "PATCH",
          headers: JSON_HEADERS,
          body: JSON.stringify(body),
        }),
      );
    },

    /** POST /v1/purchasing/receipts/{id}/confirm (post) or /cancel. */
    actOnReceipt(id: string, action: "confirm" | "cancel", idempotencyKey: string) {
      return post<GoodsReceipt>(`${receipt(id)}/${action}`, idempotencyKey);
    },

    /** GET /v1/sales/deliveries: one page. */
    deliveries(
      filters: DeliveryFilters,
      page: number,
      perPage: number,
      signal?: AbortSignal,
    ): Promise<ApiResult<Page<Delivery>>> {
      const query = new URLSearchParams({
        page: String(page),
        per_page: String(perPage),
        sort: filters.sort,
      });
      if (filters.status) query.set("status", filters.status);
      if (filters.salesOrderId) query.set("sales_order_id", filters.salesOrderId);
      if (filters.customerId) query.set("customer_id", filters.customerId);
      dateRange(query, filters.from, filters.to);
      return send(apiFetch, `${DELIVERIES}?${query}`, { signal });
    },

    /** GET /v1/sales/deliveries: how many match (`meta.pagination.total_items`). */
    async countDeliveries(
      filters: DeliveryFilters,
      signal?: AbortSignal,
    ): Promise<ApiResult<number>> {
      const result = await this.deliveries(filters, 1, 1, signal);
      return result.ok ? { ok: true, data: result.data.meta.pagination.total_items } : result;
    },

    /** GET /v1/sales/deliveries: every posted delivery of one sales order, page by page. */
    orderDeliveries(salesOrderId: string, signal?: AbortSignal): Promise<ApiResult<Delivery[]>> {
      return everyPage<Delivery>(
        DELIVERIES,
        { sales_order_id: salesOrderId, status: "posted", sort: "created_at" },
        signal,
      );
    },

    /** POST /v1/sales/deliveries. */
    createDelivery(body: DeliveryInput, idempotencyKey: string) {
      return post<Delivery>(DELIVERIES, idempotencyKey, body);
    },

    /** POST /v1/sales/deliveries/{id}/confirm (post). */
    postDelivery(id: string, idempotencyKey: string) {
      return post<Delivery>(`${DELIVERIES}/${encodeURIComponent(id)}/confirm`, idempotencyKey);
    },

    // Other services, through their public endpoints.

    /** GET /v1/{ar|ap}/invoices: one page of 100, narrowed by `filter` and the party. */
    billingDocs(
      kind: BillingKind,
      filter: Record<string, string>,
      partyId: string | undefined,
      page: number,
    ): Promise<ApiResult<Page<BillingDoc>>> {
      const query = new URLSearchParams({ ...filter, page: String(page), per_page: "100" });
      if (partyId) query.set(kind === "ar" ? "customer_id" : "vendor_id", partyId);
      return send(apiFetch, `/v1/${kind}/invoices?${query}`);
    },

    /**
     * GET /v1/{ar|ap}/payments: every payment of one customer, or every posted one of a vendor,
     * page by page.
     */
    payments(
      kind: BillingKind,
      partyId: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<Payment[]>> {
      const params: Record<string, string> =
        kind === "ar" ? { customer_id: partyId } : { vendor_id: partyId, status: "posted" };
      return everyPage<Payment>(`/v1/${kind}/payments`, params, signal);
    },

    /** GET /v1/iam/menu: what the user's enabled extensions show. */
    menu(signal?: AbortSignal): Promise<ApiResult<Menu>> {
      return unwrap(send(apiFetch, "/v1/iam/menu", { signal }));
    },

    /** GET /v1/partner/vendors: active ones for a picker (first 100). */
    vendors(signal?: AbortSignal): Promise<ApiResult<Party[]>> {
      const query = new URLSearchParams({ status: "active", per_page: "100", sort: "name" });
      return unwrap(send(apiFetch, `/v1/partner/vendors?${query}`, { signal }));
    },

    /** GET /v1/partner/customers: active ones for a picker (first 100). */
    customers(signal?: AbortSignal): Promise<ApiResult<Party[]>> {
      const query = new URLSearchParams({ status: "active", per_page: "100", sort: "name" });
      return unwrap(send(apiFetch, `/v1/partner/customers?${query}`, { signal }));
    },

    /** GET /v1/partner/{vendors|customers}/{id}. */
    party(
      kind: "vendors" | "customers",
      id: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<Party>> {
      return unwrap(send(apiFetch, `/v1/partner/${kind}/${encodeURIComponent(id)}`, { signal }));
    },

    /** GET /v1/inventory/warehouses: active ones (first 100). */
    warehouses(signal?: AbortSignal): Promise<ApiResult<Warehouse[]>> {
      const query = new URLSearchParams({ status: "active", per_page: "100" });
      return unwrap(send(apiFetch, `/v1/inventory/warehouses?${query}`, { signal }));
    },

    /** GET /v1/inventory/warehouses/{id}: one warehouse, archived ones included. */
    warehouse(id: string, signal?: AbortSignal): Promise<ApiResult<Warehouse>> {
      return unwrap(
        send(apiFetch, `/v1/inventory/warehouses/${encodeURIComponent(id)}`, { signal }),
      );
    },

    /** GET /v1/catalog/items: names and default warehouses (first 100). */
    items(signal?: AbortSignal): Promise<ApiResult<Item[]>> {
      const query = new URLSearchParams({ per_page: "100" });
      return unwrap(send(apiFetch, `/v1/catalog/items?${query}`, { signal }));
    },

    /** GET /v1/{purchasing|sales}/orders with one status, optionally of one vendor or customer. */
    orders<K extends OrderKind>(
      kind: K,
      status: string,
      partyId: string | undefined,
      signal?: AbortSignal,
    ): Promise<ApiResult<(K extends "purchasing" ? PurchaseOrder : SalesOrder)[]>> {
      const query = new URLSearchParams({ status, per_page: "100", sort: "-created_at" });
      if (partyId) query.set(kind === "purchasing" ? "vendor_id" : "customer_id", partyId);
      return unwrap(send(apiFetch, `${ordersPath(kind)}?${query}`, { signal }));
    },

    /** GET /v1/{purchasing|sales}/orders/{id}. */
    order<K extends OrderKind>(
      kind: K,
      id: string,
      signal?: AbortSignal,
    ): Promise<ApiResult<K extends "purchasing" ? PurchaseOrder : SalesOrder>> {
      return unwrap(send(apiFetch, `${ordersPath(kind)}/${encodeURIComponent(id)}`, { signal }));
    },
  };
}

export type Client = ReturnType<typeof createClient>;
