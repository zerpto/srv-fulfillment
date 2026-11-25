# Fulfillment: what the screens need that is not served yet

The design (`web.app/src/components/dummy/`, routes `/dummy/fulfillment/`) shows more than the contracts give
the screens in `federation/`. This file lists the difference.

- Nothing here is built or faked. A missing item is either left out or shown disabled with a "Soon" badge.
- The file only describes changes. It applies none.
- Contracts: `contract.openapi/specs/services/fulfillment.yaml`, `contract.proto`, `contract.event`.

**Contents:** [1. Missing API](#1-missing-api-in-this-service) · [2. Other services](#2-what-other-services-must-provide) ·
[3. gRPC and events](#3-grpc-and-events) · [4. Shown as "Soon"](#4-what-the-screens-show-as-soon) ·
[5. Left out](#5-left-out-completely) · [6. Decisions](#6-decisions-to-make) · [7. Several orders per delivery](#7-later-one-delivery-for-several-sales-orders)

---

## 1. Missing API (in this service)

Owner of every row: the fulfillment service and `contract.openapi`, unless noted.

### Needed to make a screen work

| # | Missing | Effect today |
|---|---|---|
| 1 | `GET /v1/sales/deliveries/{id}` | The delivery view and edit pages page through the list to find one delivery. |
| 2 | `PATCH /v1/sales/deliveries/{id}` (draft only) | The delivery edit page cannot save. |
| 3 | `POST /v1/sales/deliveries/{id}/cancel` | A draft delivery cannot be dropped. |
| 4 | Receipt files: the upload routes (`/delivery-note`, `/evidences`) once relay can store files, then deleting and replacing saved ones (`DELETE /v1/purchasing/receipts/{id}/evidences/{evidence_id}`, delete the delivery note) | The files area is "Soon" on the new, edit and view pages. Nothing can be uploaded. |

### Fields the forms and views show

| # | Missing | Where |
|---|---|---|
| 5 | Delivery note number, vehicle and driver, received time, received by, warehouse notes | Goods receipt: `GoodsReceiptInput`, `GoodsReceiptUpdate`, `GoodsReceipt`. Whether the number is then required to post is decision 2. |
| 6 | Courier, tracking or vehicle number, recipient, notes | Delivery input and response. |
| 7 | Unit price and value per line | `GoodsReceiptLine`. Today the screen works it out from the order's `line_subtotal`. Needs fulfillment and order. |
| 8 | Who and when: `created_by`, `uploaded_by` | Files and documents. |

### Lists

| # | Missing | Effect today |
|---|---|---|
| 9 | Search: `q=` on `GET /v1/purchasing/receipts` and `GET /v1/sales/deliveries` (number, party, order, item) | The search box is disabled. |
| 10 | Counts per status in one call (`meta.counts`) | The receipt tabs make four extra `per_page=1` calls. |
| 11 | `?include=` for vendor, customer and order number on lists, and `customer_id` on `Delivery` | Each list row needs extra calls to other services. |

---

## 2. What other services must provide

Described only. None of it is applied here.

| Service | Needs |
|---|---|
| **invoicing** | Per-partner outstanding and overdue amounts (`customer-summaries`, `vendor-summaries`) that this extension can call. The `delivery_id` and `goods_receipt_id` filters of the invoice and bill lists (the screens also filter themselves until it has them), list pages that take `?delivery=` and `?receipt=`, and `billing_status` for the "Billed" and "Invoiced" tabs. |
| **order** | Open-order counts and the last order per partner. An order page at `<menu route>/<id>` (the flow bar links there by convention). `received_quantity` and `delivered_quantity` kept up to date: they are not updated yet, so "received before" is worked out from posted receipts. |
| **partner** | `GET /v1/partner/vendors` and `/customers` beyond the first 100: the pickers read only 100 active partners today. A `q` search would let the picker search on the server. |
| **iam / host** | A route agreement for links between extensions (today they follow `<menu route>/<id>` conventions). A decision that an extension may call other services' REST (the screens already read partner, order and inventory). `requires.services` in the manifest is empty and should list partner, order and inventory. |
| **audit** | An activities endpoint for the Activity card. |

---

## 3. gRPC and events

**gRPC.** The screens use REST, so they need none. `zerpto.fulfillment.v1` `Deliveries` is served (read by
invoicing). `Deliveries` and `GoodsReceipts` are served for invoicing.
Owner: fulfillment.

**Events.** `goods_receipt.posted` and `delivery.posted` exist. Missing:

| Event | Why | Owner |
|---|---|---|
| `goods_receipt.cancelled`, `delivery.created`, `delivery.updated`, file uploaded | The Activity card | fulfillment and `contract.event` (additive) |
| `bill.created`, `invoice.created`, consumed by fulfillment | Billing state of a receipt (`billing_status`, `bill_id`) and invoicing state of a delivery | invoicing and fulfillment |

---

## 4. What the screens show as "Soon"

These items carry a "Soon" (Indonesian: "Segera") badge from `federation/remote/components/soon.tsx`. The texts
are under `soon` in `messages.ts`.

| Item | Where | Waiting for |
|---|---|---|
| Flow bar step Quotation (the label carries "Soon", because the flow bar has no badge slot) | All view, new (`?order=`) and edit pages | A route agreement. Bill, Invoice and Payment are live, and off without invoicing's or payment's permission, without invoicing's menu entry, and on new pages |
| Order numbers are text, not links (the flow bar's order step does link) | Source pickers, line tables, document details, lists | A decision to link them too, with the same `<menu route>/<id>` convention |
| "Download PDF" | Delivery view | A service that serves the PDF (fulfillment or a print service) |
| Save | Delivery edit page | API row 2 |
| Files (delivery note, goods photos) | Receipt form and view | API row 4: relay storing files |
| Delivery note no., vehicle and driver, time, received by, warehouse notes | Receipt form and view | API row 5 |
| Courier, tracking, recipient, delivery notes | Delivery form and view | API row 6 |
| Outstanding, overdue, last purchase, open orders of a party | Party line | Invoicing and order, section 2 |
| Salesperson | Delivery view | The order service giving it to this screen |
| Search box (disabled) | Both lists | API row 9 |
| Tabs "To invoice" and "Invoiced" (disabled) | Delivery list | The invoice events in section 3 |
| Activity card | View pages | The audit service |

---

## 5. Left out completely

These are not shown at all:

- List columns: Received by, Delivery note no., Courier, Tracking, Recipient, Invoice.
- Figures in the vendor and customer pickers: Outstanding, Overdue, Open orders. The options still show address,
  contact, terms and, for customers, the credit limit.
- The number of the bill a receipt was billed into.

---

## 6. Decisions to make

| # | Question | Current state | Recommendation |
|---|---|---|---|
| 1 | May the extension read purchase and sales orders through `apiFetch`? | Decided yes. The contract points to `GET /v1/purchasing/orders` and `/v1/sales/orders` for ids, and the source pickers are live. | Confirm it, and list the services in the manifest `requires`. |
| 2 | Should a delivery note be required to post a receipt? | No. Posting needs no file, here or in the API. | The requirement can return once relay stores files: add it to the contract and enforce it in the service, not only in the UI. |
| 3 | What happens when a receipt is saved with a new delivery note or a failed upload? | Not reachable while files are off. | When files return: a new delivery note replaces the saved one, and a failed upload keeps the receipt as a draft with a message. |
| 4 | What does `/new?order=` show when that order is not open? | An explanation page, not the form. | Keep. |
| 5 | What is the main action on the receipt edit page? | "Post receipt", as on the new form, with Save draft and Cancel (back to the view page). | Keep. |
| 6 | How many partners do the vendor and customer pickers load? | The first 100 active ones. | Add server-side search (partner, section 2). |
| 7 | Must the sales orders of one delivery share the delivery address and currency? (section 7) | Not built: a delivery has one order. | Yes, require both. |

---

## 7. Later: one delivery for several sales orders

Deliveries should work like goods receipts: one delivery covering several sales orders of the same customer. A
receipt already has `purchase_order_ids`; a delivery takes exactly one `sales_order_id` today. Not to be built yet.

| Touches | What changes |
|---|---|
| `contract.openapi` | `Delivery` and its input take `sales_order_ids`. A breaking change. |
| Fulfillment database and service | The order moves from the delivery to its lines; the checks on status, quantity and customer run per order. |
| `contract.proto` | `zerpto.fulfillment.v1` `Delivery` has one `sales_order_id` and needs the list (additive only). Its lines (`DeliveryLineRef`) already carry `sales_order_id`; `ListPostedDeliveryLines` asks for one order and would filter by line. |
| invoicing | How it uses posted delivery lines. To be checked. |
| Screens | An order checklist on the new form, and a flow bar with several orders, as on receipts. |
| Events | None expected: `delivery.posted` already carries `order_ids`, and order consumes it line by line. |

Open question: should the orders have to share the delivery address and currency? Recommended: yes (decision 7).
