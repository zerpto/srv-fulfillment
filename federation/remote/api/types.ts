/**
 * The wire shapes of `contract.openapi/specs/services/fulfillment.yaml` and of the other services'
 * schemas the screens read (snake_case, as the API sends them). Written by hand because
 * `@zerpto/sdk` is not regenerated for fulfillment yet: replace this file and `client.ts` with the
 * SDK once it is.
 */

/** Decimal string such as `"60.00"`. Never a number. */
export type Decimal = string;

/** `FileAttachment`: the delivery note of a goods receipt. */
export type FileAttachment = {
  id: string;
  filename: string;
  content_type: string;
  /** Bytes. */
  size: number;
  /** Short-lived: read the receipt again for a new link once it expires. */
  download_url: string;
  created_at: string;
};

/** `GoodsReceiptEvidence`. */
export type GoodsReceiptEvidence = FileAttachment & { caption: string | null };

export const RECEIPT_STATUSES = ["draft", "posted", "cancelled"] as const;
export type ReceiptStatus = (typeof RECEIPT_STATUSES)[number];

export const BILLING_STATUSES = ["unbilled", "billed"] as const;
export type BillingStatus = (typeof BILLING_STATUSES)[number];

/** `GoodsReceiptLine`. */
export type GoodsReceiptLine = {
  id: string;
  po_line_id: string;
  item_id: string;
  quantity: Decimal;
  /** Sum over posted returns. */
  returned_quantity?: Decimal;
};

/** `GoodsReceipt`. `vendor`, `warehouse` and `purchase_orders` only with `?include=`. */
export type GoodsReceipt = {
  id: string;
  number: string;
  purchase_order_ids: string[];
  purchase_orders?: PurchaseOrder[] | null;
  vendor_id: string;
  vendor?: Party | null;
  warehouse_id: string;
  warehouse?: Warehouse | null;
  received_date: string;
  status: ReceiptStatus;
  billing_status: BillingStatus;
  bill_id?: string | null;
  lines: GoodsReceiptLine[];
  delivery_note: FileAttachment | null;
  evidences: GoodsReceiptEvidence[];
  journal_entry_id?: string | null;
  created_at?: string;
};

/** One line of `GoodsReceiptInput` / `GoodsReceiptUpdate`. */
export type ReceiptLineInput = { po_line_id: string; quantity: Decimal };

/** `GoodsReceiptInput`. */
export type GoodsReceiptInput = {
  vendor_id: string;
  warehouse_id: string;
  received_date: string;
  lines: ReceiptLineInput[];
};

/** `GoodsReceiptUpdate`: only what is sent changes; `lines` replaces the whole list. */
export type GoodsReceiptUpdate = Partial<GoodsReceiptInput>;

export const DELIVERY_STATUSES = ["draft", "posted"] as const;
export type DeliveryStatus = (typeof DELIVERY_STATUSES)[number];

/** `Delivery` (the delivery note of a sales order). */
export type Delivery = {
  id: string;
  number: string;
  sales_order_id: string;
  warehouse_id: string;
  delivery_date: string;
  status: DeliveryStatus;
  lines: { id: string; so_line_id: string; item_id: string; quantity: Decimal }[];
  journal_entry_id?: string | null;
  created_at?: string;
};

/** `DeliveryInput`. */
export type DeliveryInput = {
  sales_order_id: string;
  warehouse_id: string;
  delivery_date: string;
  lines: { so_line_id: string; quantity: Decimal }[];
};

/** `PageListMeta.pagination`. */
export type Pagination = {
  page: number;
  per_page: number;
  total_items: number;
  total_pages: number;
  self: string;
  first: string;
  prev: string | null;
  next: string | null;
  last: string;
};

/** What both lists sort by; `received_date` / `delivery_date` is the document's own date. */
export type ListSort =
  | "-created_at"
  | "created_at"
  | "-number"
  | "number"
  | "-received_date"
  | "received_date"
  | "-delivery_date"
  | "delivery_date";

export type ReceiptFilters = {
  status?: ReceiptStatus;
  billingStatus?: BillingStatus;
  vendorId?: string;
  purchaseOrderId?: string;
  sort: ListSort;
  /** `YYYY-MM-DD`, sent as the start / end of that day (UTC). */
  from?: string;
  to?: string;
};

export type DeliveryFilters = {
  status?: DeliveryStatus;
  salesOrderId?: string;
  customerId?: string;
  sort: ListSort;
  from?: string;
  to?: string;
};

// The other services' records, as far as these screens read them. Shown, never stored.

/** The address of a vendor, customer or warehouse (`Address`). */
export type Address = {
  line1?: string | null;
  line2?: string | null;
  village?: string | null;
  sub_district?: string | null;
  district?: string | null;
  province?: string | null;
  postal_code?: string | null;
  country?: string | null;
};

/** A vendor or customer (`BusinessPartner`, partner service). */
export type Party = {
  id: string;
  code: string;
  name: string;
  status: "active" | "archived";
  email?: string | null;
  phone?: string | null;
  tax_id?: string | null;
  address?: Address | null;
  payment_terms_days?: number | null;
  /** Customers: a decimal string. */
  credit_limit?: Decimal | null;
};

/** `Warehouse` (inventory service). */
export type Warehouse = {
  id: string;
  code: string;
  name: string;
  status: "active" | "archived";
  address?: Address | null;
};

/** What the screens need of an `Item` (inventory service). */
export type Item = {
  id: string;
  sku: string;
  name: string;
  status?: "active" | "archived";
  unit?: string | null;
  is_stocked?: boolean;
  default_warehouse_id?: string | null;
};

type OrderLineBase = {
  id: string;
  item_id: string | null;
  description: string;
  quantity: Decimal;
  unit_price: Decimal;
  /** The line's amount before and after tax, for the whole ordered quantity. */
  line_subtotal?: Decimal;
  line_tax?: Decimal;
  /** Only with `?include=purchase_orders.items` on a receipt. */
  item?: Item | null;
};

/** `PurchaseOrder` (order service), as far as receiving reads it. */
export type PurchaseOrder = {
  id: string;
  number: string;
  vendor_id: string;
  status: string;
  order_date: string;
  expected_date?: string | null;
  currency: string;
  total: Decimal;
  lines: (OrderLineBase & { received_quantity: Decimal })[];
};

/** `SalesOrder` (order service), as far as delivering reads it. */
export type SalesOrder = {
  id: string;
  number: string;
  customer_id: string;
  status: string;
  order_date: string;
  delivery_date?: string | null;
  /** The quotation the order came from. */
  quotation_id?: string | null;
  currency: string;
  total: Decimal;
  lines: (OrderLineBase & { delivered_quantity: Decimal })[];
};

/** What the screens read of `GET /v1/iam/menu`: the sidebar entries, to link into other screens. */
export type Menu = {
  items: MenuEntry[];
  groups: { items: MenuEntry[] }[];
};

/**
 * `MenuItem`: `key` is `{tenant}.{extension}.{name}`. `create_route` is null when there is none or
 * the user is read only.
 */
export type MenuEntry = { key: string; route: string; create_route?: string | null };

/** Customer invoices (`ar`) and vendor bills (`ap`) of the invoicing service. */
export type BillingKind = "ar" | "ap";

/** `ArInvoice` / `ApInvoice`, as far as these screens read them. */
export type BillingDoc = {
  id: string;
  number: string;
  /** `draft`, `pending_approval` (bills), `posted`, `partially_paid`, `paid` or `void`. */
  status: string;
  invoice_date: string;
  currency: string;
  total: Decimal;
  /** What is still to pay. */
  amount_due: Decimal;
  /** Invoices only. */
  customer_id?: string;
  /** Bills only. */
  vendor_id?: string;
  /** Bills only: the goods receipts it bills. */
  receipt_ids?: string[];
  lines: {
    /** Invoices only. */
    delivery_id?: string | null;
    delivery_line_id?: string | null;
    /** Bills only. */
    receipt_line_id?: string | null;
  }[];
};

/** `ArPayment` or `ApPayment` (payment service), as far as the flow bars read them. */
export type Payment = {
  id: string;
  /** Customer payments only. */
  number?: string;
  /** `draft`, `posted`, `cancelled` or `void`; a service that lists posted ones only leaves it out. */
  status?: string;
  payment_date: string;
  currency: string;
  reference?: string | null;
  allocations: { invoice_id: string; amount: Decimal }[];
};

/** Purchase orders are received against, sales orders delivered against. */
export type OrderKind = "purchasing" | "sales";

/** The order statuses that can still take a receipt (purchasing) or a delivery (sales). */
export const OPEN_ORDER_STATUSES: Record<OrderKind, readonly [string, string]> = {
  purchasing: ["approved", "partially_received"],
  sales: ["confirmed", "partially_delivered"],
};
