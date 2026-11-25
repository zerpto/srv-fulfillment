# Zerpto fulfillment service

The fulfillment microservice of Zerpto: moving goods in and out: goods receipts against purchase orders, purchase returns to vendors, and sales deliveries against sales orders. Rust on [Loco](https://loco.rs), with
everything shared across services in the `zerpto-core` crate. Agents and
contributors: read [AGENTS.md](AGENTS.md) first.

## REST contract

The API this service implements is specified in
[`contract.openapi/specs/services/fulfillment.yaml`](../contract.openapi/specs/services/fulfillment.yaml).
The spec is the source of truth: change it first, then the code.

| Endpoint | State |
|---|---|
| `GET`, `POST /v1/purchasing/receipts` | Implemented |
| `GET`, `PATCH /v1/purchasing/receipts/{id}` | Implemented |
| `POST /v1/purchasing/receipts/{id}/confirm`, `/cancel` | Implemented |
| `POST /v1/purchasing/receipts/{id}/delivery-note`, `/evidences` | Off (see Files) |
| `GET /v1/purchasing/receipt-files/{id}/download` | Off (see Files) |
| `GET`, `POST /v1/sales/deliveries` | Implemented |
| `POST /v1/sales/deliveries/{id}/confirm` | Implemented |
| `/v1/purchasing/returns` (every route) | Not built |

Receipts need `purchasing.read` or `purchasing.manage` to read and
`purchasing.manage` to change; deliveries need the `sales.*` keys. Creates,
confirm and cancel take an `Idempotency-Key`. A document has 1 to
500 lines.

### Files

Delivery notes and evidence are off. This service has no object storage: it
cannot reach the outside world, so files are to go through the relay service,
which cannot take them yet. The upload and download routes are not mounted, and
a receipt always has `delivery_note: null` and `evidences: []`. Their tables and
code are kept (the modules are commented out) for when relay can take files.

What the implemented endpoints do not do yet:

- `billing_status` is always `unbilled` (`?billing_status=billed` finds
  nothing) and `bill_id` is `null` until invoicing can be asked.
- `journal_entry_id` is always `null`: accounting books from the event and cannot
  be asked for the entry.
- `returned_quantity` is always `0.00`: purchase returns are not built.

## gRPC

Served on `GRPC_PORT` next to health, from the contract in `contract.proto` (no authentication yet, as in
every service).

`zerpto.fulfillment.v1` `Deliveries`, read by invoicing:

| Call | Answers |
|---|---|
| `ListPostedDeliveryLines` | The lines of a sales order's posted deliveries, oldest `delivery_date` first, then by number. With `delivery_ids` (at most 100, else `INVALID_ARGUMENT`), the lines of those deliveries of the order, drafts included |
| `GetDelivery` | One delivery with its lines. `customer_id` is the one stored on the delivery; for a delivery without one (see Tasks) it is asked from order's `GetSalesOrder`: `UNAVAILABLE` when order cannot give it |

Ids are plain UUIDs. An unknown, foreign or malformed id is a normal answer without the record; a
failed query is `INTERNAL`. A delivery still being posted is `DELIVERY_STATUS_DRAFT`.

`zerpto.fulfillment.v1` `GoodsReceipts`, read by invoicing:

| Call | Answers |
|---|---|
| `BatchGetGoodsReceiptLines` | The receipt lines among at most 500 ids (else `INVALID_ARGUMENT`), each with its receipt's status, date, vendor and number. An id the tenant does not have is left out |
| `ListPostedGoodsReceiptLines` | The lines of a vendor's posted receipts, oldest `received_date` first, then by number: at most `page_size` (500, also when 0), then `next_page_token`. A token this service did not write is `INVALID_ARGUMENT` |

A receipt being posted is `GOODS_RECEIPT_STATUS_DRAFT`, as for deliveries.

`zerpto-proto` is pinned to a git tag in `Cargo.toml`; the path form (`../../contract.proto/crate`, which needs
`contract.proto` next to this repository) is the commented line below it. See "Docker" in the root README for switching.

## Posting a receipt or a delivery

Confirm does these steps; no database transaction is open during a gRPC call.

1. Ask the services that can refuse: accounting (period open) and order (order
   still receivable or confirmed, ordered quantities).
2. In one transaction holding the tenant's advisory lock: check that this
   service's posted and in-progress documents plus this one stay within each
   order line, then move the draft to `posting` and store the stock posting.
3. Ask inventory to apply it (`StockPostings/PostStockMovements`, applied once
   per document).
4. In one transaction: set `posted` and put the event in the outbox.

A refusal by inventory returns the document to draft. If the answer or the local
commit is lost, the document stays in `posting`: the API shows `draft`, `PATCH`
and `cancel` answer `409`, its quantities count as received or delivered, and
the same confirm sends the stored request again (nothing is re-checked, since
the stock may have moved already). One request holds a posting at a time; after
a crash the hold runs out in 60 seconds and until then confirm answers `409`.
Nothing retries by itself.

Known limits: an order cancelled or closed between steps 1 and 4 is not seen
(`order.v1` cannot reserve an order). If an attempt whose answer was lost were
applied by inventory only after a later attempt was refused, the draft would
have moved stock; the next confirm of an edited draft then answers `409` and is
logged.

## Events

The contracts live in `contract.event`; the JSON Schemas there are the only
source of truth for the payload (fields, types, examples). Read the
[contract.event README](../contract.event/README.md) for the envelope and the
consumer guidance. Changes are made there first.

Published through the core outbox, in the transaction that posts the document
(after inventory applied the stock movements), on the stream `FULFILLMENT`.
Delivery is at-least-once, so consumers must be idempotent.

| Subject | Published when | Schema |
|---|---|---|
| `zerpto.fulfillment.goods_receipt.posted` | `POST /v1/purchasing/receipts/{id}/confirm` posts a goods receipt | [schema](../contract.event/events/fulfillment/goods_receipt.posted.schema.json) |
| `zerpto.fulfillment.delivery.posted` | `POST /v1/sales/deliveries/{id}/confirm` posts a sales delivery | [schema](../contract.event/events/fulfillment/delivery.posted.schema.json) |


## Ports

| What | Port | Setting |
|---|---|---|
| HTTP (REST `/v1`, health probes) | `4010` | `PORT` |
| gRPC (service to service) | `5010` | `GRPC_PORT` |

Every Zerpto service has its own pair, so all of them run side by side: Kong
gateway `4000`, then HTTP `400N` and gRPC `500N` for service number N (see the
table in the monorepo README). Peer services are reached through the
`*_GRPC_URL` variables, which default to the peer's gRPC port.

## Run it

```sh
docker compose up -d                       # Postgres, Redis, NATS
cargo loco start --server-and-worker       # HTTP on :4010, gRPC on :5010
curl localhost:4010/_health                # {"ok":true}
```

Health probes are Loco's built-ins: `/_ping` and `/_health` (the process is up) and
`/_readiness` (also pings Postgres, Redis and the cache; `503` when one is down).
They use Loco's plain `{"ok": bool}` body, not the `/v1` envelope.

Needs `protoc` (`brew install protobuf`). Config is in `config/*.yaml` and every
value comes from an env var, so nothing is hard-coded per machine. Put local values
in a `.env` file (copy `.env.example`); it is read at startup and real environment
variables win over it.

| Variable | Used for |
|---|---|
| `DATABASE_URL` | This service's own Postgres database |
| `JWT_SECRET` | Token check; identical in every service |
| `REDIS_URL` | Queue jobs and (production) the idempotency cache |
| `IAM_GRPC_URL` | Permission checks against the IAM service |
| `PARTNER_GRPC_URL` | Partner: vendor checks (default port 5005) |
| `ACCOUNTING_GRPC_URL` | Accounting: period checks (5006) |
| `INVENTORY_GRPC_URL` | Inventory: warehouses, items, stock postings (5007) |
| `ORDER_GRPC_URL` | Order: purchase and sales order reads (5009) |
| `EVENTS_ENABLED`, `NATS_URL` | Event streaming (off by default in development) |
| `SENTRY_DSN` | Error reporting (off when empty) |
| `WEB_APP_URL` | CORS origin of the web app |

## Tasks

| Task | What it does |
|---|---|
| `outbox:cleanup days:7` | Deletes published outbox rows older than `days`. Scheduled daily |
| `deliveries:backfill_customer_id` | Stores `customer_id` on deliveries made before it was kept, asking order once per sales order, tenant by tenant. Run once after the migration; safe to run again. A sales order that order cannot answer for is logged and left for the next run. Until a delivery is filled, `GET /v1/sales/deliveries?customer_id=` does not find it |

```sh
cargo loco task deliveries:backfill_customer_id
```

It needs `DATABASE_URL` and `ORDER_GRPC_URL`, with `srv.order` running.

## Service dependencies

The gRPC contracts live in `contract.proto`; peers are reached through the
`*_GRPC_URL` variables (see the Ports table for their defaults). Keep both
tables current when a call is added or removed.

Status: **Wired** means this side makes the call or publishes for real (the
other side may not serve or consume it yet, as noted), **Stub** means a
placeholder stands in, **Not built** means neither a contract nor code exists
here.

### Services that depend on this service

Who calls or listens to this service, and what they need from it. This service
owns `zerpto.fulfillment.v1` in `contract.proto` and serves `Deliveries` and
`GoodsReceipts` there.

| Service | Communication | What it needs | Status now |
| --- | --- | --- | --- |
| Order | event `zerpto.fulfillment.goods_receipt.posted` ([schema](../contract.event/events/fulfillment/goods_receipt.posted.schema.json)) | `received_quantity` and the statuses `partially_received` and `received` | Wired (published by `POST /v1/purchasing/receipts/{id}/confirm`); order does not consume it yet (Not built: `srv.order` has no subscription) |
| Order | event `zerpto.fulfillment.delivery.posted` ([schema](../contract.event/events/fulfillment/delivery.posted.schema.json)) | `delivered_quantity` and the statuses `partially_delivered` and `delivered` | Wired (published by `POST /v1/sales/deliveries/{id}/confirm`); order does not consume it yet (Not built: `srv.order` has no subscription) |
| Accounting | event `zerpto.fulfillment.goods_receipt.posted` | Book inventory against goods received not yet invoiced | Wired (published); accounting does not consume it yet (Not built: `srv.accounting` subscribes only to IAM `extension.enabled`) |
| Accounting | event `zerpto.fulfillment.delivery.posted` | Book cost of goods sold against inventory | Wired (published); accounting does not consume it yet (Not built: `srv.accounting` subscribes only to IAM `extension.enabled`) |
| Order (its federated screens) | Link into this extension's screens: menu entries `zerpto.fulfillment.goods-receipts` and `.deliveries` of `GET /v1/iam/menu`, then `<create_route>?order=<po or so id>` ([convention](../federation/README.md#links-from-an-order-order)) | Start a receipt from a purchase order, a delivery from a sales order | Wired on this side; the buttons belong to `srv.order/federation` |
| Order (its federated screens) | REST via the host's `apiFetch`: `GET /v1/purchasing/receipts?purchase_order_id=&status=posted` | Received progress and receipts on the purchase order page (`srv.order/federation`) | Wired (the endpoint is served) |
| Invoicing | gRPC `zerpto.fulfillment.v1` `GoodsReceipts/BatchGetGoodsReceiptLines` (`contract.proto`) | Receipt lines (receipt and its number, status, vendor, order line, item, quantity, received date), to check a vendor bill | Wired: served, and `srv.invoicing` calls it |
| None known | gRPC `zerpto.fulfillment.v1` `GoodsReceipts/ListPostedGoodsReceiptLines` | A vendor's posted receipt lines, to offer them on a bill | Wired: served; `srv.invoicing` does not call it |
| Invoicing | gRPC `zerpto.fulfillment.v1` `Deliveries/ListPostedDeliveryLines` | Posted delivery lines, to invoice a sales order | Wired: served, and `srv.invoicing` calls it |
| None known | gRPC `zerpto.fulfillment.v1` `Deliveries/GetDelivery` | One delivery by id, for a caller that holds only the delivery id | Wired: served; `srv.invoicing` does not call it |
| Invoicing (its federated screens) | REST via the host's `apiFetch`: `GET /v1/sales/deliveries` | The deliveries to invoice, the one of `?delivery=`, delivery numbers and the sales flow bar (`srv.invoicing/federation`) | Wired (the endpoint is served) |
| Invoicing (its screens) | Links from this extension: `<create_route>?order=&delivery=` and `?receipt=`, `<route>/<id>` and `<route>?delivery=` or `?receipt=` of the menu entries `zerpto.invoicing.invoices` and `.bills` ([convention](../federation/README.md#links-to-invoicing)) | Start an invoice or bill from a delivery or receipt, and open them | Wired on this side |

### Services this service depends on

What this service needs from other services. Every gRPC call fails closed with
`503` when the peer cannot answer, `unimplemented` included, and is made outside
database transactions.

| Affected endpoint | Service needed | Communication | Reason | Status now |
| --- | --- | --- | --- | --- |
| All 11 implemented endpoints | IAM | gRPC `zerpto.iam.v1` `Authorization/Authorize` (through `zerpto-core`, `IAM_GRPC_URL`) | Permission checks (`purchasing.*`, `sales.*`) | Wired; `srv.iam` serves it |
| `POST /v1/purchasing/receipts`, `PATCH /v1/purchasing/receipts/{id}`; `GET .../{id}?include=vendor` | Partner | gRPC `zerpto.partner.v1` `Vendors/GetVendor` (`PARTNER_GRPC_URL`) | `unknown_vendor`; the embedded vendor | Wired; `srv.partner` serves it |
| `POST /v1/purchasing/receipts`, `PATCH .../{id}`, `POST /v1/sales/deliveries`; `GET .../receipts/{id}?include=warehouse` | Inventory | gRPC `zerpto.inventory.v1` `Warehouses/GetWarehouse` (`INVENTORY_GRPC_URL`) | `unknown_warehouse`; the embedded warehouse | Wired; `srv.inventory` serves it |
| `GET /v1/purchasing/receipts/{id}?include=purchase_orders.items` | Inventory | gRPC `zerpto.inventory.v1` `Items/BatchGetItems` (`INVENTORY_GRPC_URL`) | The embedded items | Wired; `srv.inventory` serves it |
| Both confirms | Inventory | gRPC `zerpto.inventory.v1` `StockPostings/PostStockMovements` (`INVENTORY_GRPC_URL`) | Move the stock and value it; `insufficient_stock`. Idempotent per document | Wired; `srv.inventory` serves it |
| Both confirms | Accounting | gRPC `zerpto.accounting.v1` `Periods/GetPeriodForDate` (`ACCOUNTING_GRPC_URL`) | `period_closed` | Wired; `srv.accounting` serves it |
| `POST /v1/purchasing/receipts`, `PATCH .../{id}`, `POST .../{id}/confirm` | Order | gRPC `zerpto.order.v1` `PurchaseOrders/BatchGetPurchaseOrderLines` (`ORDER_GRPC_URL`) | Lines, vendor, status, ordered quantity, price (`unknown_po_line`, `order_not_receivable`, `over_receipt`) | Wired; `srv.order` serves it |
| `GET /v1/purchasing/receipts/{id}?include=purchase_orders` | Order | gRPC `zerpto.order.v1` `PurchaseOrders/BatchGetPurchaseOrders` (`ORDER_GRPC_URL`) | The embedded orders | Wired; `srv.order` serves it |
| `POST /v1/sales/deliveries`, `POST .../{id}/confirm` | Order | gRPC `zerpto.order.v1` `SalesOrders/GetSalesOrder` (`ORDER_GRPC_URL`) | `unknown_sales_order`, `order_not_confirmed`, `unknown_order_line`, `over_delivery`; create also stores the order's `customer_id` | Wired; `srv.order` serves it |
| gRPC `Deliveries/GetDelivery` | Order | gRPC `zerpto.order.v1` `SalesOrders/GetSalesOrder` (`ORDER_GRPC_URL`) | The `customer_id` of a delivery that has none stored; fails with `UNAVAILABLE`, not `503` | Wired; `srv.order` serves it |
| Task `deliveries:backfill_customer_id` | Order | gRPC `zerpto.order.v1` `SalesOrders/GetSalesOrder` (`ORDER_GRPC_URL`) | The `customer_id` of older deliveries; a failed call leaves them for the next run | Wired; `srv.order` serves it |
| Every goods receipt response; `GET /v1/purchasing/receipts?billing_status=` | Invoicing | gRPC or event (not decided) | `billing_status`, `bill_id` | Not built: `unbilled` and `null` |
| Every goods receipt and delivery response | Accounting | gRPC or event (not decided) | `journal_entry_id` | Not built: `null` |
| Federated screens (`federation/`): receipts and deliveries, their lists, view and edit pages | Partner | REST via the host's `apiFetch`: `GET /v1/partner/vendors` (list, one), `GET /v1/partner/customers` (list, one) | Vendor and customer pickers; vendor and customer names, details, address and credit limit on the lists, document headers and "Ship to" | Wired in the UI (standalone mock only until web.app can load the extension) |
| Federated screens: forms, lists, details | Inventory | REST via `apiFetch`: `GET /v1/inventory/warehouses` (list, one), `GET /v1/catalog/items` | Warehouse picker and names; item names, codes, units and default warehouse | Wired in the UI, as above |
| Federated screens: forms, lists, details | Order | REST via `apiFetch`: `GET /v1/purchasing/orders` and `GET /v1/sales/orders` (list by status, and by vendor or customer; one) | Open-order pickers and open-order counts; lines and prices (received and delivered values are worked out from `line_subtotal` and `line_tax`); order numbers; the flow bars. Left out when the call fails or is forbidden | Wired in the UI, as above |
| Federated screens: flow bars | IAM, and Order's screens | REST via `apiFetch`: `GET /v1/iam/menu`, then a link to `<route>/<order id>` of `zerpto.order.purchase-orders` or `zerpto.order.sales-orders` | Open the order from a receipt or delivery; no link without the entry | Wired in the UI, as above |
| Federated screens: delivery and receipt views, flow bars | Invoicing | REST via `apiFetch`: `GET /v1/ar/invoices?delivery_id=`, `GET /v1/ap/invoices?goods_receipt_id=` (100 a page, 20 pages at most), and `GET /v1/iam/menu` | The Invoice and Bill steps and figures; whether "Create invoice" or "Create bill" shows | Wired in the UI; invoicing is adding the two filters |
| Federated screens: delivery view and edit flow bar | Payment | REST via `apiFetch`: `GET /v1/ar/payments?customer_id=` (every page), and a link to `/payment/ar/{id}` of its screens | The Payment step: payments allocated to the delivery's invoices; needs `zerpto.payment.ar.read` | Wired in the UI; `srv.payment` serves it |
| Federated screens: goods receipt view and edit flow bar | Payment | REST via `apiFetch`: `GET /v1/ap/payments?vendor_id=&status=posted` (every page), and a link to `/payment/ap/{id}` of its screens | The Payment step: payments allocated to the receipt's vendor bills; needs `zerpto.payment.ap.read` | Wired in the UI; `srv.payment` serves it |

## The HTTP layer

Every endpoint lives under `src/http/<version>/` in three folders, and the
pieces they use come from `zerpto_core::http`:

```
src/http/v1/
  requests/     what the client sends, with validate()
  response/     what the service returns (DTOs)
  controllers/  handlers: parse, call a model method, render
  routing.rs    which handler answers which path
```

Adding an endpoint, for example `POST /v1/widgets` (names are illustrative):

**1. Response** (`response/widgets.rs`). DTOs derive `TS` for TypeScript
bindings, and ids leave the service in their prefixed form.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::models::widgets;

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Widget {
    pub id: String,
    pub name: String,
}

impl From<&widgets::Model> for Widget {
    fn from(widget: &widgets::Model) -> Self {
        Self { id: ApiIds::new(widgets::PREFIX).encode(&widget.id), name: widget.name.clone() }
    }
}
```

**2. Request** (`requests/widgets.rs`). Rules go on the fields with the
`validator` crate, and `ValidatedJson` checks them before the handler runs.
Shared rules (`name`, `code`, `amount`, `tax_id`, `date`) are in
`zerpto_core::validation::rules`; a rule that spans fields is one struct-level
`schema` rule (for example `rules::date_range`). `into_domain()` then trims and
parses the checked body into the value the model takes.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateWidgetRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
}

impl CreateWidgetRequest {
    #[must_use]
    pub fn into_domain(self) -> String {
        self.name.trim().to_string()
    }
}
```

A failed rule never reaches the handler. The client gets a `422` with every
problem listed (see "What the client sees"). Rules that need the database, such
as uniqueness, belong on the model and return a `409`.

**3. Controller** (`controllers/widgets.rs`). Keep it thin: check who is calling,
take the checked body, call the model, render with `json(status, data, meta)`.

```rust
use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::EmptyMeta, ids::{ApiIds, TENANT}, problem::ApiResult,
        session::CurrentSession,
    },
    validation::ValidatedJson,
};

use crate::{http::v1::{requests::widgets::CreateWidgetRequest, response::widgets::Widget}, models::widgets};

#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    ValidatedJson(body): ValidatedJson<CreateWidgetRequest>,
) -> ApiResult {
    // Asks the IAM service, every time; 403 if not allowed.
    session.require_any(&ctx, &["widgets.manage"]).await?;
    let tenant_id = ApiIds::new(TENANT).require(session.require_tenant()?)?;

    let widget = widgets::Model::create(&ctx.db, tenant_id, body.into_domain()).await?;
    Ok(json(StatusCode::CREATED, Widget::from(&widget), EmptyMeta::default()))
}
```

**4. Route** (`routing.rs`). A route group has one prefix, so add one `Routes`
per controller to the returned list. Keep the `with_request_id` layer so errors
quote the request id.

```rust
Routes::new()
    .prefix("/v1/widgets")
    .add("/", post(widgets::create))
    .layer(from_fn(with_request_id)),
```

Declare each new file in its folder's `mod.rs`; a handler that is not routed
returns 404.

### What the client sees

Success is always `{ "data": ..., "meta": {...} }`. Errors are always
`{ "error": { "message", "request_id" } }`, plus `details` (a list of
`{field, message}`) on a failed validation (`422`); there is no `code` or
`field`, so clients go by the HTTP status. Build errors with `Problem::bad_request`, `unauthorized`, `forbidden`,
`not_found`, `conflict` or `unprocessable`. Any other error (a database failure,
for instance) becomes a generic `500 internal_error`, is logged and goes to
Sentry with the request id.

### Lists and paging

```rust
Query(paging): Query<Paging>,     // ?page=2&per_page=25 (default 25, max 100)
uri: Uri,
// ...
let page = widgets::Model::list(&ctx.db, tenant_id, &paging.resolve()?).await?;
Ok(json(
    StatusCode::OK,
    page.page.iter().map(Widget::from).collect::<Vec<_>>(),
    PageListMeta { pagination: PagePagination::new(&page.meta, &uri) },
))
```

For long or fast-changing lists use `CursorPaging` (`?limit=&cursor=`) and
`CursorListMeta` instead. `meta.pagination` carries `self`, `first`, `prev`,
`next` and `last` links.

### Ids

Inside the service, an id is a plain UUIDv7. Over HTTP it is prefixed:
`wdg-0191a3c2-...`. Encode with `ApiIds::new(PREFIX).encode(&id)`, decode with
`ApiIds::new(PREFIX).require(text)?` (a wrong prefix or a malformed id is a `404`).
Register a new prefix in `zerpto-core`'s `http/ids.rs`; prefixes are unique across
all services.

### Other helpers

- **Create endpoints that must not run twice:** `idempotency::IdempotencyKey`
  (`from_headers`, `recall`, `remember`) (the `Idempotency-Key` header, kept 24 hours).
- **PATCH bodies:** `Nullable<T>` tells a missing field from `null` from a value.
- **Query-string dates and timestamps:** `filters::QueryParam::new(value, name, code).timestamp()` / `.date()`.
- **Money and quantity:** strings, never floats; see `helpers::{format_amount,
  format_price, format_quantity, parse_amount}`.

### Testing an endpoint

Request tests boot the app against the test Postgres (`config/test.yaml`, which
recreates the database on each run). See `tests/requests/health.rs`, which checks the built-in probes:

```rust
request::<App, _, _>(|request, _ctx| async move {
    let response = request.get("/_health").await;
    assert_eq!(response.status_code(), 200);
}).await;
```

Endpoints that need a signed-in caller need a token signed with the test
`JWT_SECRET`, and a stand-in for the IAM service, since permission checks
call it over gRPC.

## More

- [AGENTS.md](AGENTS.md): architecture, rules and every building block (events,
  queue jobs, scheduler, relay, Sentry).
- [Loco documentation](https://loco.rs/docs/)
