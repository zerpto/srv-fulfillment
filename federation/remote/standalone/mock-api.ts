import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import { parseQuantity, quantityText } from "../lib/decimal";

/**
 * Stands in for the platform API: goods receipts and deliveries of this service, and the few
 * records of other services the screens read (vendors, customers, warehouses, items, orders). Kept
 * in memory while the page is open. Never part of the hosted build.
 */

const VENDOR = "vnd-0192f3c4-8a1e-7b52-9d36-5e7f1a2c4b80";
const CUSTOMER = "cus-0192f3c4-8a1e-7b52-9d36-5e7f1a2c4b81";
const WAREHOUSE = "whs-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25";
const WAREHOUSE_2 = "whs-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b26";
const PAPER = "itm-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25";
const INK = "itm-0192f3b2-7a90-7e15-9c3d-6f1a8e4b2d57";

type Row = Record<string, unknown> & { id: string };

const ADDRESS = {
  line1: "Jl. Kebon Sirih No. 10",
  line2: "Lantai 3",
  country: "ID",
  province: "DKI Jakarta",
  district: "Kota Administrasi Jakarta Pusat",
  sub_district: "Menteng",
  village: null,
  postal_code: "10310",
};

const vendors: Row[] = [
  {
    id: VENDOR,
    code: "VND-0042",
    name: "PT Sumber Makmur Abadi",
    email: "finance@sumbermakmur.co.id",
    phone: "+62 22 4231 8800",
    tax_id: "01.234.567.8-423.000",
    address: { ...ADDRESS, line1: "Jl. Asia Afrika No. 25", line2: null, province: "Jawa Barat" },
    payment_terms_days: 30,
    status: "active",
  },
];

const customers: Row[] = [
  {
    id: CUSTOMER,
    code: "C-001",
    name: "CV Maju Bersama",
    email: "ap@majubersama.co.id",
    phone: "+62 21 5790 1200",
    tax_id: "02.345.678.9-012.000",
    address: ADDRESS,
    payment_terms_days: 14,
    credit_limit: "150000000.00",
    status: "active",
  },
];

const warehouses: Row[] = [
  {
    id: WAREHOUSE,
    code: "WH-JKT-01",
    name: "Gudang Jakarta Pusat",
    status: "active",
    address: ADDRESS,
  },
  { id: WAREHOUSE_2, code: "WH-BDG-01", name: "Gudang Bandung", status: "active", address: null },
];

const items: Row[] = [
  {
    id: PAPER,
    sku: "KRT-A4-80",
    name: "Kertas A4 80 gsm",
    status: "active",
    unit: "rim",
    is_stocked: true,
    default_warehouse_id: WAREHOUSE,
  },
  {
    id: INK,
    sku: "TNT-HTM-1L",
    name: "Tinta printer hitam 1 L",
    status: "active",
    unit: "btl",
    is_stocked: true,
    default_warehouse_id: WAREHOUSE,
  },
];

function orderLine(
  id: string,
  itemId: string | null,
  description: string,
  quantity: string,
  done: Record<string, string>,
  [unitPrice, subtotal, tax]: [string, string, string],
) {
  return {
    id,
    item_id: itemId,
    description,
    quantity,
    unit_price: unitPrice,
    line_subtotal: subtotal,
    line_tax: tax,
    ...done,
  };
}

const purchaseOrders: Row[] = [
  {
    id: "po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19",
    number: "PO-2026-00017",
    vendor_id: VENDOR,
    status: "partially_received",
    order_date: "2026-10-10",
    expected_date: "2026-10-25",
    currency: "IDR",
    total: "7825500.00",
    lines: [
      orderLine(
        "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d20",
        PAPER,
        "Kertas A4 80 gsm",
        "100.00",
        {
          received_quantity: "60.00",
        },
        ["65000.00", "6500000.00", "715000.00"],
      ),
      orderLine(
        "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d21",
        INK,
        "Tinta printer hitam 1 L",
        "10.00",
        { received_quantity: "0.00" },
        ["55000.00", "550000.00", "60500.00"],
      ),
      orderLine(
        "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d22",
        null,
        "Ongkos kirim",
        "1.00",
        {
          received_quantity: "0.00",
        },
        ["0.00", "0.00", "0.00"],
      ),
    ],
  },
  {
    id: "po-0192f40e-8a2d-7f91-9b53-4e6c8a1d5f27",
    number: "PO-2026-00019",
    vendor_id: VENDOR,
    status: "approved",
    order_date: "2026-10-12",
    expected_date: "2026-10-17",
    currency: "IDR",
    total: "1026750.00",
    lines: [
      orderLine(
        "pol-0192f40e-8a2d-7f91-9b53-4e6c8a1d5f28",
        INK,
        "Tinta printer hitam 1 L",
        "5.00",
        { received_quantity: "0.00" },
        ["185000.00", "925000.00", "101750.00"],
      ),
    ],
  },
];

const salesOrders: Row[] = [
  {
    id: "so-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e30",
    number: "SO-2026-00031",
    customer_id: CUSTOMER,
    status: "partially_delivered",
    order_date: "2026-10-10",
    delivery_date: "2026-10-26",
    currency: "IDR",
    total: "6500000.00",
    lines: [
      orderLine(
        "sol-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e31",
        PAPER,
        "Kertas A4 80 gsm",
        "100.00",
        {
          delivered_quantity: "30.00",
        },
        ["65000.00", "6500000.00", "715000.00"],
      ),
    ],
  },
  {
    id: "so-0192f4b2-4d6e-7f73-9ca5-3e8b6a2d0f41",
    number: "SO-2026-00034",
    customer_id: CUSTOMER,
    status: "confirmed",
    order_date: "2026-10-20",
    delivery_date: null,
    currency: "IDR",
    total: "2500000.00",
    lines: [
      orderLine(
        "sol-0192f4b2-4d6e-7f73-9ca5-3e8b6a2d0f42",
        INK,
        "Tinta printer hitam 1 L",
        "10.00",
        { delivered_quantity: "0.00" },
        ["250000.00", "2500000.00", "275000.00"],
      ),
    ],
  },
];

/** A small picture standing in for an uploaded delivery note. */
const NOTE_IMAGE = `data:image/svg+xml;utf8,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="600" height="800"><rect width="100%" height="100%" fill="#fff"/><text x="40" y="80" font-family="sans-serif" font-size="32">SURAT JALAN 0381</text><text x="40" y="140" font-family="sans-serif" font-size="20">Kertas A4 80 gsm  60 rim</text></svg>',
)}`;

const receipts: Row[] = [
  {
    id: "gr-0192f3d8-6b2e-7a41-9c05-7e3d1f8a2b64",
    number: "GR-2026-00021",
    purchase_order_ids: ["po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19"],
    vendor_id: VENDOR,
    warehouse_id: WAREHOUSE,
    received_date: "2026-10-17",
    status: "posted",
    billing_status: "unbilled",
    bill_id: null,
    lines: [
      {
        id: "grl-0192f3d8-6b2e-7a41-9c05-7e3d1f8a2b65",
        po_line_id: "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d20",
        item_id: PAPER,
        quantity: "60.00",
        returned_quantity: "0.00",
      },
    ],
    delivery_note: {
      id: "grdn-0192f3e5-3a7c-7d14-8f62-9b0e5a2c7d41",
      filename: "surat-jalan-sumber-makmur-0381.svg",
      content_type: "image/svg+xml",
      size: 1842017,
      download_url: NOTE_IMAGE,
      created_at: "2026-10-17T08:05:00Z",
    },
    evidences: [
      {
        id: "gre-0192f3e6-7b4d-7e52-9a71-1c5d8a3f6b02",
        filename: "unboxing-kertas-a4.mp4",
        content_type: "video/mp4",
        size: 10452301,
        caption: "Video unboxing saat barang tiba.",
        download_url: NOTE_IMAGE,
        created_at: "2026-10-17T08:07:12Z",
      },
    ],
    journal_entry_id: "jen-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25",
    created_at: "2026-10-17T07:40:12Z",
  },
  {
    id: "gr-0192f3fa-1c85-7d36-8e49-2b5a9c7f0d13",
    number: "GR-2026-00022",
    purchase_order_ids: ["po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19"],
    vendor_id: VENDOR,
    warehouse_id: WAREHOUSE,
    received_date: "2026-10-19",
    status: "draft",
    billing_status: "unbilled",
    bill_id: null,
    lines: [
      {
        id: "grl-0192f3fa-1c85-7d36-8e49-2b5a9c7f0d14",
        po_line_id: "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d21",
        item_id: INK,
        quantity: "4.00",
        returned_quantity: "0.00",
      },
    ],
    delivery_note: null,
    evidences: [],
    journal_entry_id: null,
    created_at: "2026-10-19T02:05:33Z",
  },
  {
    // One delivery of the vendor against two orders.
    id: "gr-0192f40f-2d96-7e47-8f5a-3c6b0d8a1e24",
    number: "GR-2026-00023",
    purchase_order_ids: [
      "po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19",
      "po-0192f40e-8a2d-7f91-9b53-4e6c8a1d5f27",
    ],
    vendor_id: VENDOR,
    warehouse_id: WAREHOUSE,
    received_date: "2026-10-21",
    status: "draft",
    billing_status: "unbilled",
    bill_id: null,
    lines: [
      {
        id: "grl-0192f40f-2d96-7e47-8f5a-3c6b0d8a1e25",
        po_line_id: "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d20",
        item_id: PAPER,
        quantity: "40.00",
        returned_quantity: "0.00",
      },
      {
        id: "grl-0192f40f-2d96-7e47-8f5a-3c6b0d8a1e26",
        po_line_id: "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d21",
        item_id: INK,
        quantity: "6.00",
        returned_quantity: "0.00",
      },
      {
        id: "grl-0192f40f-2d96-7e47-8f5a-3c6b0d8a1e27",
        po_line_id: "pol-0192f40e-8a2d-7f91-9b53-4e6c8a1d5f28",
        item_id: INK,
        quantity: "5.00",
        returned_quantity: "0.00",
      },
    ],
    delivery_note: null,
    evidences: [],
    journal_entry_id: null,
    created_at: "2026-10-21T03:12:00Z",
  },
];

const deliveries: Row[] = [
  {
    id: "dn-0192f4c3-1b7e-7a58-9e24-6d3f8b1a5c10",
    number: "DN-2026-00018",
    sales_order_id: "so-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e30",
    warehouse_id: WAREHOUSE,
    delivery_date: "2026-10-18",
    status: "posted",
    lines: [
      {
        id: "dnl-0192f4c3-1b7e-7a58-9e24-6d3f8b1a5c11",
        so_line_id: "sol-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e31",
        item_id: PAPER,
        quantity: "30.00",
      },
    ],
    journal_entry_id: "jen-0192f4c5-8d2a-7b36-a1e9-4c7f2d6b3a58",
    created_at: "2026-10-18T06:30:12Z",
  },
  {
    id: "dn-0192f4d6-5e9c-7b13-8a40-2f6d1c8e7b21",
    number: "DN-2026-00019",
    sales_order_id: "so-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e30",
    warehouse_id: WAREHOUSE,
    delivery_date: "2026-10-26",
    status: "draft",
    lines: [
      {
        id: "dnl-0192f4d6-5e9c-7b13-8a40-2f6d1c8e7b22",
        so_line_id: "sol-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e31",
        item_id: PAPER,
        quantity: "20.00",
      },
    ],
    journal_entry_id: null,
    created_at: "2026-10-20T02:10:05Z",
  },
];

const invoices: Row[] = [
  {
    id: "inv-0192f4f2-4b8d-7c36-9a51-2e6c8f1d7a40",
    number: "INV-2026-00045",
    customer_id: CUSTOMER,
    status: "partially_paid",
    invoice_date: "2026-10-18",
    currency: "IDR",
    total: "2164500.00",
    amount_due: "1164500.00",
    lines: [
      {
        delivery_id: "dn-0192f4c3-1b7e-7a58-9e24-6d3f8b1a5c10",
        delivery_line_id: "dnl-0192f4c3-1b7e-7a58-9e24-6d3f8b1a5c11",
      },
    ],
  },
];

/** One bill of the first receipt, partly paid. */
const bills: Row[] = [
  {
    id: "bil-0192f4a8-2d6f-7b41-9e73-4c8a1f5d2b90",
    number: "BILL-2026-00027",
    vendor_id: VENDOR,
    status: "partially_paid",
    invoice_date: "2026-10-18",
    currency: "IDR",
    total: "4329000.00",
    amount_due: "2329000.00",
    receipt_ids: ["gr-0192f3d8-6b2e-7a41-9c05-7e3d1f8a2b64"],
    lines: [{ receipt_line_id: "grl-0192f3d8-6b2e-7a41-9c05-7e3d1f8a2b65" }],
  },
];

const vendorPayments: Row[] = [
  {
    id: "pay-0192f4c1-5a8d-7e62-9b14-3f7c2d6a8e51",
    vendor_id: VENDOR,
    status: "posted",
    payment_date: "2026-10-23",
    currency: "IDR",
    amount: "2000000.00",
    reference: "TRF-90417",
    allocations: [{ invoice_id: "bil-0192f4a8-2d6f-7b41-9e73-4c8a1f5d2b90", amount: "2000000.00" }],
  },
  {
    // A down payment on a purchase order, on no bill yet: not a payment of any receipt.
    id: "pay-0192f3d4-7b2c-7a19-8d46-9e1f5c3a7b62",
    vendor_id: VENDOR,
    status: "posted",
    payment_date: "2026-10-11",
    currency: "IDR",
    amount: "500000.00",
    reference: "DP-PO-17",
    purchase_order_id: "po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19",
    allocations: [],
  },
];

const payments: Row[] = [
  {
    id: "rcp-0192f4f8-7c1e-7d24-8b63-5a9e2c4f1d80",
    number: "RCP-2026-00012",
    customer_id: CUSTOMER,
    status: "posted",
    payment_date: "2026-10-22",
    currency: "IDR",
    amount: "1000000.00",
    reference: "TRF-88120",
    allocations: [{ invoice_id: "inv-0192f4f2-4b8d-7c36-9a51-2e6c8f1d7a40", amount: "1000000.00" }],
  },
];

function reply(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

const notFound = (what = "record") => reply({ error: { message: `No such ${what}.` } }, 404);
const one = (data: unknown, status = 200) => reply({ data, meta: {} }, status);

function page(rows: unknown[], url: URL) {
  const perPage = Number(url.searchParams.get("per_page") ?? 25);
  const current = Number(url.searchParams.get("page") ?? 1);
  const totalPages = Math.max(1, Math.ceil(rows.length / perPage));
  const link = (n: number) => `https://api.zerpto.com${url.pathname}?page=${n}&per_page=${perPage}`;
  return reply({
    data: rows.slice((current - 1) * perPage, current * perPage),
    meta: {
      pagination: {
        page: current,
        per_page: perPage,
        total_items: rows.length,
        total_pages: totalPages,
        self: link(current),
        first: link(1),
        prev: current > 1 ? link(current - 1) : null,
        next: current < totalPages ? link(current + 1) : null,
        last: link(totalPages),
      },
    },
  });
}

/** Keeps rows whose `field` equals the query parameter `param`, when it is set. */
function where(rows: Row[], url: URL, param: string, field = param) {
  const value = url.searchParams.get(param);
  return value ? rows.filter((row) => row[field] === value) : rows;
}

function sorted(rows: Row[], url: URL) {
  const sort = url.searchParams.get("sort") ?? "-created_at";
  const ascending = !sort.startsWith("-");
  const field = sort.replace(/^-/, "");
  return [...rows].sort((a, b) => {
    const order = String(a[field] ?? "").localeCompare(String(b[field] ?? ""));
    return ascending ? order : -order;
  });
}

let counter = 100;
const newId = (prefix: string) => {
  counter += 1;
  return `${prefix}-0192f500-0000-7000-8000-${String(counter).padStart(12, "0")}`;
};

function body(init?: RequestInit): Row {
  return JSON.parse(String(init?.body ?? "{}")) as Row;
}

const poLine = (lineId: string) => {
  for (const order of purchaseOrders) {
    const line = (order.lines as Row[]).find((candidate) => candidate.id === lineId);
    if (line) return { order, line };
  }
  return undefined;
};

/** Receipt lines from input lines, refusing unknown order lines like the API (`unknown_po_line`). */
function receiptLines(input: Row[] | undefined) {
  const lines = (input ?? []).map((line) => ({ line, found: poLine(String(line.po_line_id)) }));
  if (lines.some(({ found }) => !found)) return null;
  return lines.map(({ line, found }) => ({
    id: newId("grl"),
    po_line_id: line.po_line_id,
    item_id: found?.line.item_id,
    quantity: line.quantity,
    returned_quantity: "0.00",
  }));
}

function withIncludes(receipt: Row, include: string | null) {
  const wanted = new Set((include ?? "").split(",").filter(Boolean));
  const embedded: Row = { ...receipt };
  if (wanted.has("vendor"))
    embedded.vendor = vendors.find((row) => row.id === receipt.vendor_id) ?? null;
  if (wanted.has("warehouse"))
    embedded.warehouse = warehouses.find((row) => row.id === receipt.warehouse_id) ?? null;
  if (wanted.has("purchase_orders") || wanted.has("purchase_orders.items")) {
    embedded.purchase_orders = purchaseOrders
      .filter((order) => (receipt.purchase_order_ids as string[]).includes(order.id))
      .map((order) => ({
        ...order,
        lines: (order.lines as Row[]).map((line) =>
          wanted.has("purchase_orders.items")
            ? { ...line, item: items.find((item) => item.id === line.item_id) ?? null }
            : line,
        ),
      }));
  }
  return embedded;
}

/** Adds `quantity` to the received / delivered quantity of an order line (posting). */
function bump(line: Row, field: string, quantity: string) {
  const sum = (parseQuantity(String(line[field] ?? "0")) ?? 0n) + (parseQuantity(quantity) ?? 0n);
  line[field] = quantityText(sum);
}

function receiptsApi(url: URL, method: string, parts: string[], init?: RequestInit) {
  const [id, action] = [parts[3], parts[4]];
  if (!id) {
    if (method === "GET") {
      let rows = where(receipts, url, "status");
      rows = where(rows, url, "billing_status");
      rows = where(rows, url, "vendor_id");
      const po = url.searchParams.get("purchase_order_id");
      if (po) rows = rows.filter((row) => (row.purchase_order_ids as string[]).includes(po));
      return page(sorted(rows, url), url);
    }
    const input = body(init);
    const lines = receiptLines(input.lines as Row[]);
    if (!lines) return reply({ error: { message: "unknown_po_line" } }, 422);
    const created: Row = {
      id: newId("gr"),
      number: `GR-2026-${String(counter).padStart(5, "0")}`,
      purchase_order_ids: [
        ...new Set(lines.map((line) => poLine(String(line.po_line_id))?.order.id)),
      ],
      vendor_id: input.vendor_id,
      warehouse_id: input.warehouse_id,
      received_date: input.received_date,
      status: "draft",
      billing_status: "unbilled",
      bill_id: null,
      lines,
      delivery_note: null,
      evidences: [],
      journal_entry_id: null,
      created_at: new Date().toISOString(),
    };
    receipts.push(created);
    return one(created, 201);
  }
  const receipt = receipts.find((row) => row.id === decodeURIComponent(id));
  if (!receipt) return notFound("goods receipt");
  if (!action && method === "GET")
    return one(withIncludes(receipt, url.searchParams.get("include")));
  if (!action && method === "PATCH") {
    if (receipt.status !== "draft")
      return reply({ error: { message: "receipt_not_editable" } }, 409);
    const input = body(init);
    if (input.lines) {
      const lines = receiptLines(input.lines as Row[]);
      if (!lines) return reply({ error: { message: "unknown_po_line" } }, 422);
      receipt.lines = lines;
      receipt.purchase_order_ids = [
        ...new Set(lines.map((line) => poLine(String(line.po_line_id))?.order.id)),
      ];
    }
    for (const field of ["warehouse_id", "received_date", "vendor_id"])
      if (input[field] !== undefined) receipt[field] = input[field];
    return one(receipt);
  }
  if (action === "confirm" || action === "cancel") {
    if (receipt.status !== "draft")
      return reply(
        {
          error: {
            message: `Only a draft receipt can be ${action === "confirm" ? "posted" : "cancelled"}.`,
          },
        },
        409,
      );
    receipt.status = action === "confirm" ? "posted" : "cancelled";
    if (action === "confirm") {
      for (const line of receipt.lines as Row[]) {
        const found = poLine(String(line.po_line_id));
        if (found) bump(found.line, "received_quantity", String(line.quantity));
      }
      receipt.journal_entry_id = newId("jen");
    }
    return one(receipt);
  }
  return reply({ error: { message: "Not mocked" } }, 404);
}

function deliveriesApi(url: URL, method: string, parts: string[], init?: RequestInit) {
  const [id, action] = [parts[3], parts[4]];
  if (!id) {
    if (method === "GET") {
      const rows = where(where(deliveries, url, "status"), url, "sales_order_id");
      return page(sorted(rows, url), url);
    }
    const input = body(init);
    const order = salesOrders.find((row) => row.id === input.sales_order_id);
    if (!order) return reply({ error: { message: "unknown_sales_order" } }, 422);
    const created: Row = {
      id: newId("dn"),
      number: `DN-2026-${String(counter).padStart(5, "0")}`,
      sales_order_id: order.id,
      warehouse_id: input.warehouse_id,
      delivery_date: input.delivery_date,
      status: "draft",
      lines: (input.lines as Row[]).map((line) => ({
        id: newId("dnl"),
        so_line_id: line.so_line_id,
        item_id: (order.lines as Row[]).find((candidate) => candidate.id === line.so_line_id)
          ?.item_id,
        quantity: line.quantity,
      })),
      journal_entry_id: null,
      created_at: new Date().toISOString(),
    };
    deliveries.push(created);
    return one(created, 201);
  }
  const delivery = deliveries.find((row) => row.id === decodeURIComponent(id));
  if (!delivery) return notFound("delivery");
  if (action === "confirm" && method === "POST") {
    if (delivery.status !== "draft")
      return reply({ error: { message: "delivery_not_postable" } }, 409);
    delivery.status = "posted";
    delivery.journal_entry_id = newId("jen");
    const order = salesOrders.find((row) => row.id === delivery.sales_order_id);
    for (const line of delivery.lines as Row[]) {
      const orderLine = (order?.lines as Row[] | undefined)?.find(
        (row) => row.id === line.so_line_id,
      );
      if (orderLine) bump(orderLine, "delivered_quantity", String(line.quantity));
    }
    return one(delivery);
  }
  // The contract has no GET one delivery: the screens must not need it.
  return reply({ error: { message: "Not mocked" } }, 404);
}

export const mockApiFetch: ExtensionApiFetch = async (path, init) => {
  const url = new URL(path, "http://mock");
  const method = (init?.method ?? "GET").toUpperCase();
  const parts = url.pathname.split("/").filter(Boolean); // v1, purchasing, receipts, id, action

  if (parts[1] === "purchasing" && parts[2] === "receipts")
    return receiptsApi(url, method, parts, init);
  if (parts[1] === "sales" && parts[2] === "deliveries")
    return deliveriesApi(url, method, parts, init);

  if (parts[1] === "partner" && (parts[2] === "vendors" || parts[2] === "customers")) {
    const rows = parts[2] === "vendors" ? vendors : customers;
    if (!parts[3]) return page(where(rows, url, "status"), url);
    const found = rows.find((row) => row.id === decodeURIComponent(parts[3]));
    return found ? one(found) : notFound();
  }
  if (parts[1] === "inventory" && parts[2] === "warehouses") {
    if (!parts[3]) return page(where(warehouses, url, "status"), url);
    const found = warehouses.find((row) => row.id === decodeURIComponent(parts[3]));
    return found ? one(found) : notFound("warehouse");
  }
  // Other extensions' entries: their pages are not part of this mock, so the links lead nowhere.
  if (url.pathname === "/v1/iam/menu")
    return one({
      items: [],
      groups: [
        { items: [{ key: "zerpto.order.purchase-orders", route: "/order/purchasing" }] },
        { items: [{ key: "zerpto.order.sales-orders", route: "/order/sales" }] },
        {
          items: ["invoices", "bills"].map((name) => ({
            key: `zerpto.invoicing.${name}`,
            route: `/invoicing/${name}`,
            create_route: `/invoicing/${name}/new`,
          })),
        },
      ],
    });
  // One posted invoice of the first delivery and one bill of the first receipt. A receipt posted
  // here has no bill, so "Create bill" shows on it.
  if (url.pathname === "/v1/ar/invoices") return page(invoices, url);
  if (url.pathname === "/v1/ap/invoices") return page(bills, url);
  if (url.pathname === "/v1/ap/payments")
    return page(where(where(vendorPayments, url, "vendor_id"), url, "status"), url);
  if (url.pathname === "/v1/ar/payments") return page(where(payments, url, "customer_id"), url);
  if (url.pathname === "/v1/catalog/items") return page(where(items, url, "status"), url);

  if ((parts[1] === "purchasing" || parts[1] === "sales") && parts[2] === "orders") {
    const rows = parts[1] === "purchasing" ? purchaseOrders : salesOrders;
    if (!parts[3]) {
      const party = parts[1] === "purchasing" ? "vendor_id" : "customer_id";
      return page(where(where(rows, url, "status"), url, party), url);
    }
    const found = rows.find((row) => row.id === decodeURIComponent(parts[3]));
    return found ? one(found) : notFound("order");
  }
  return reply({ error: { message: "Not mocked" } }, 404);
};
