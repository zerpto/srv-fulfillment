/**
 * The invoices of a delivery and the bills of a goods receipt, read from the invoicing service
 * through its public list endpoints, and where its pages are (its menu entries). Shown, never
 * stored.
 */
import { useHost } from "../host";
import { billingAccess } from "../permissions";
import { shared } from "./in-flight";
import { useMenuEntry, useOrder } from "./lookups";
import type { ApiResult } from "./result";
import type { BillingDoc, BillingKind, Delivery, GoodsReceipt } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

/** Statuses of an invoice or bill that has taken effect. */
export const TAKEN_STATUSES = new Set(["posted", "partially_paid", "paid"]);

/** The invoicing extension's menu entries. */
const MENU_KEYS: Record<BillingKind, string> = {
  ar: "zerpto.invoicing.invoices",
  ap: "zerpto.invoicing.bills",
};

/** The query of its lists, and of its list pages, that narrows them to one document. */
const FILTERS = {
  ar: { api: "delivery_id", page: "delivery" },
  ap: { api: "goods_receipt_id", page: "receipt" },
} as const;

/**
 * How far a list is read, 100 at a time. One page is enough when the service filters; an older one
 * ignores the filter and answers everything of the customer or vendor.
 */
const MAX_PAGES = 20;

/** The delivery or receipt whose invoices or bills are asked for. */
type Source = {
  id: string;
  lineIds: string[];
  /** The customer or vendor, which narrows the list; unknown is left out. */
  partyId: string | undefined;
  partyPending: boolean;
};

export type Billing = {
  /**
   * The invoices or bills (drafts included, void left out). `undefined` when they cannot be shown:
   * no permission, no menu entry, still loading or failed. That is not "none".
   */
  docs: BillingDoc[] | undefined;
  href: (docId: string) => string | undefined;
  /** The invoicing list narrowed to this delivery or receipt. */
  listHref: string | undefined;
  /**
   * Where a new invoice or bill starts, only when one may be made: the user has `.manage`, the menu
   * gives a `create_route`, and nothing covers the document yet.
   */
  createRoute: string | undefined;
};

function useBilling(kind: BillingKind, source: Source | undefined): Billing {
  const { permissions } = useHost();
  const client = useClient();
  const { read, manage } = billingAccess(permissions, kind);
  const entry = useMenuEntry(read && source ? MENU_KEYS[kind] : undefined);
  const id = source?.id ?? "";
  const partyId = source?.partyId;
  const key = `billing/${kind}/${id}/${partyId ?? ""}`;

  async function load(): Promise<ApiResult<BillingDoc[]>> {
    const lines = new Set(source?.lineIds);
    const found: BillingDoc[] = [];
    for (let page = 1; page <= MAX_PAGES; page += 1) {
      const result = await client.billingDocs(kind, { [FILTERS[kind].api]: id }, partyId, page);
      if (!result.ok) return result;
      // Checked here too: a service without the filter answers every document.
      found.push(
        ...result.data.data.filter(
          (doc) =>
            doc.status !== "void" &&
            (kind === "ar"
              ? doc.lines.some((line) => line.delivery_id === id)
              : doc.receipt_ids?.includes(id) ||
                doc.lines.some((line) => lines.has(line.receipt_line_id ?? ""))),
        ),
      );
      if (page >= result.data.meta.pagination.total_pages) return { ok: true, data: found };
    }
    // Part of the list would claim less is billed than there is.
    return { ok: false, code: "api_error", message: "" };
  }

  const query = useRemote(
    () => shared(key, load),
    key,
    Boolean(read && entry && source && !source.partyPending),
  );
  const docs = entry ? query.data : undefined;
  return {
    docs,
    href: (docId) => (entry ? `${entry.route}/${encodeURIComponent(docId)}` : undefined),
    listHref:
      entry && source
        ? `${entry.route}?${new URLSearchParams({ [FILTERS[kind].page]: source.id })}`
        : undefined,
    createRoute: manage && docs?.length === 0 ? (entry?.create_route ?? undefined) : undefined,
  };
}

/** The customer invoices of a delivery; the customer is its sales order's. */
export function useDeliveryBilling(delivery: Delivery | undefined): Billing {
  const order = useOrder("sales", delivery?.sales_order_id);
  return useBilling(
    "ar",
    delivery && {
      id: delivery.id,
      lineIds: delivery.lines.map((line) => line.id),
      partyId: order.data?.customer_id,
      partyPending: order.isPending,
    },
  );
}

/** The vendor bills of a goods receipt. */
export function useReceiptBilling(receipt: GoodsReceipt | undefined): Billing {
  return useBilling(
    "ap",
    receipt && {
      id: receipt.id,
      lineIds: receipt.lines.map((line) => line.id),
      partyId: receipt.vendor_id,
      partyPending: false,
    },
  );
}
